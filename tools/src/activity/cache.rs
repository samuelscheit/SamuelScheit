use super::{BTreeMap, Connection, Path, PathBuf, Result, fingerprint, readonly, records};
use anyhow::Context;
use rayon::prelude::*;
use rusqlite::params;
use serde::{Serialize, de::DeserializeOwned};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use walkdir::WalkDir;

pub fn encode(v: &impl Serialize) -> Result<Vec<u8>> {
    Ok(zstd::bulk::compress(&serde_json::to_vec(v)?, 1)?)
}
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    Ok(serde_json::from_slice(&zstd::stream::decode_all(bytes)?)?)
}
pub fn open(file: &Path) -> Result<Connection> {
    let db = Connection::open(file)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(file, fs::Permissions::from_mode(0o600))?;
    }
    db.busy_timeout(std::time::Duration::from_secs(15))?;
    db.execute_batch(
        "PRAGMA journal_mode=WAL;
        PRAGMA synchronous=NORMAL;
        PRAGMA cache_size=-32768;
        CREATE TABLE IF NOT EXISTS logs (
          key TEXT PRIMARY KEY, version TEXT, provider TEXT, session TEXT, parent TEXT,
          project TEXT, first INTEGER, n INTEGER, calls BLOB
        );
        CREATE TABLE IF NOT EXISTS batches (
          name TEXT PRIMARY KEY, version TEXT, summary BLOB
        );",
    )?;
    Ok(db)
}
#[derive(Debug)]
struct Job {
    path: PathBuf,
    key: String,
    version: String,
    provider: &'static str,
    cwd: String,
    model: String,
}
pub fn signature(path: &Path) -> Option<(u64, u128, u64)> {
    let m = fs::metadata(path).ok()?;
    #[cfg(unix)]
    let id = {
        use std::os::unix::fs::MetadataExt;
        m.ino()
    };
    #[cfg(not(unix))]
    let id = 0;
    Some((
        m.len(),
        m.modified()
            .ok()?
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_nanos(),
        id,
    ))
}
pub fn configuration() -> String {
    fingerprint(
        concat!(
            "v2",
            include_str!("../../data/projects.json"),
            include_str!("../../../site/data/labels.json")
        )
        .as_bytes(),
    )
}
fn job_list(home: &Path) -> Result<Vec<Job>> {
    let codex = home.join(".codex");
    let mut known: BTreeMap<PathBuf, (String, String)> = BTreeMap::new();
    let state = codex.join("state_5.sqlite");
    if state.is_file() {
        let db = readonly(&state)?;
        let mut stmt = db.prepare("SELECT rollout_path,cwd,model FROM threads")?;
        for entry in stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?.unwrap_or_default(),
            ))
        })? {
            let (path, cwd, model) = entry?;
            known.insert(PathBuf::from(path.trim_end_matches(".zst")), (cwd, model));
        }
    }
    let mut files = known.keys().cloned().collect::<BTreeSet<_>>();
    for dir in ["sessions", "archived_sessions"] {
        let dir = codex.join(dir);
        if !dir.is_dir() {
            continue;
        }
        for entry in WalkDir::new(dir) {
            let entry = entry?;
            if !entry.file_type().is_file() {
                continue;
            }
            let file = entry.path();
            let base = if file.extension().is_some_and(|s| s == "zst") {
                file.with_extension("")
            } else {
                file.to_owned()
            };
            if base.extension().is_some_and(|s| s == "jsonl") {
                files.insert(base);
            }
        }
    }
    let config = configuration();
    let mut jobs = vec![];
    let mut add = |provider, path: PathBuf, cwd: String, model: String| {
        if let Some(meta) = signature(&path) {
            let key = fingerprint(path.as_os_str().as_encoded_bytes());
            let version = fingerprint(format!("{config}|{meta:?}|{cwd}|{model}").as_bytes());
            jobs.push(Job {
                path,
                key,
                version,
                provider,
                cwd,
                model,
            });
        }
    };
    for file in files {
        let (cwd, model) = known.remove(&file).unwrap_or_default();
        let path = if file.is_file() {
            file
        } else {
            let mut os = file.into_os_string();
            os.push(".zst");
            PathBuf::from(os)
        };
        if path.is_file() {
            add("codex", path, cwd, model)
        }
    }
    let claude = home.join(".claude/projects");
    if claude.is_dir() {
        for file in WalkDir::new(&claude) {
            let file = file?;
            if !file.file_type().is_file() || file.path().extension().is_none_or(|s| s != "jsonl") {
                continue;
            }
            let parts = file.path().strip_prefix(&claude)?.components();
            if parts.clone().count() == 2 || parts.into_iter().any(|d| d.as_os_str() == "subagents")
            {
                add("claude", file.into_path(), String::new(), String::new())
            }
        }
    }
    Ok(jobs)
}
pub fn index(home: &Path, db: &mut Connection) -> Result<(usize, usize)> {
    let mut existing = db
        .prepare("SELECT key,version FROM logs")?
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<rusqlite::Result<HashMap<_, _>>>()?;
    let mut jobs = job_list(home)?;
    jobs.retain(|job| existing.remove(&job.key).as_ref() != Some(&job.version));
    let pool = rayon::ThreadPoolBuilder::new().num_threads(5).build()?;
    let mut done = 0;
    for batch in jobs.chunks(160) {
        let rows = pool.install(|| {
            batch
                .par_iter()
                .map(|job| {
                    let log = records::read(&job.path, job.provider, &job.cwd, &job.model)
                        .with_context(|| format!("reading {} log {}", job.provider, job.key))?;
                    let first = log.calls.first().map_or(0, |v| v.1);
                    Ok((
                        &job.key,
                        &job.version,
                        job.provider,
                        log.session,
                        log.parent,
                        log.project,
                        first,
                        log.calls.len(),
                        encode(&log.calls)?,
                    ))
                })
                .collect::<Result<Vec<_>>>()
        })?;
        let tx = db.transaction()?;
        {
            let mut statement = tx.prepare_cached(
                "INSERT OR REPLACE INTO logs VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            )?;
            for (key, stamp, provider, sid, parent, slug, first, n, calls) in rows {
                statement.execute(params![
                    key, stamp, provider, sid, parent, slug, first, n, calls
                ])?;
            }
        }
        tx.commit()?;
        done += batch.len();
        if done % 1600 == 0 {
            eprintln!("Indexed {done} of {} changed usage files", jobs.len());
        }
    }
    let tx = db.transaction()?;
    for key in existing.keys() {
        tx.execute("DELETE FROM logs WHERE key=?1", [key])?;
    }
    tx.commit()?;
    Ok((done, existing.len()))
}
