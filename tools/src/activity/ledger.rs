//! Deduplicate only within a fork family. Identical counts in two independent
//! requests are real work. A copied prefix ends at the first new request.
use super::{
    BTreeMap, Connection, NaiveDate, Path, Result, Stamp, cache, fingerprint, local_day, model,
    project, readonly,
    records::{Call, Tokens},
};
use anyhow::ensure;
use portfolio::activity::{Counts, Usage};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Default, Serialize, Deserialize)]
pub struct Bucket {
    pub counts: Usage,
    pub models: Counts,
}
#[derive(Default, Serialize, Deserialize)]
pub struct Ledger {
    pub days: BTreeMap<NaiveDate, BTreeMap<String, Bucket>>,
    pub latest: BTreeMap<String, Stamp>,
    #[serde(skip)]
    sessions: HashSet<String>,
}
pub fn add_numbers(target: &mut [u64], input: &[u64]) {
    for (a, n) in target.iter_mut().zip(input) {
        *a += n;
    }
}
pub fn combine(target: &mut Counts, values: &Counts) {
    for (k, n) in values {
        *target.entry(k.clone()).or_default() += n;
    }
}
impl Ledger {
    pub fn add(
        &mut self,
        source: &str,
        sid: &str,
        slug: &str,
        stamp: Stamp,
        name: &str,
        counts: Tokens,
    ) -> Result<()> {
        if counts == [0; 4] {
            return Ok(());
        }
        let day = local_day(stamp)?;
        self.latest
            .entry(source.into())
            .and_modify(|t| *t = (*t).max(stamp))
            .or_insert(stamp);
        let first = self.sessions.insert(format!("{source}/{sid}"));
        let bucket = self
            .days
            .entry(day)
            .or_default()
            .entry(slug.to_owned())
            .or_default();
        add_numbers(&mut bucket.counts, &counts);
        bucket.counts[4] += 1;
        bucket.counts[5] += u64::from(first);
        *bucket.models.entry(name.into()).or_default() += counts.iter().sum::<u64>();
        Ok(())
    }
    fn merge(&mut self, other: Self) {
        for (day, entries) in other.days {
            let target = self.days.entry(day).or_default();
            for (slug, b) in entries {
                let existing = target.entry(slug).or_default();
                add_numbers(&mut existing.counts, &b.counts);
                combine(&mut existing.models, &b.models)
            }
        }
        for (k, v) in other.latest {
            self.latest
                .entry(k)
                .and_modify(|t| *t = (*t).max(v))
                .or_insert(v);
        }
    }
}
#[derive(Serialize)]
struct Record {
    key: String,
    version: String,
    source: String,
    sid: String,
    parent: String,
    project: String,
    family: String,
    copied: bool,
    shared: bool,
}
fn root<'a>(mut id: &'a str, parents: &'a HashMap<String, String>) -> &'a str {
    let mut visited = HashSet::new();
    while let Some(p) = parents.get(id) {
        if !visited.insert(id) {
            return visited.into_iter().min().unwrap_or(id);
        }
        id = p
    }
    id
}
fn rollups(db: &Connection) -> Result<BTreeMap<String, Vec<Record>>> {
    let mut stmt = db.prepare(
        "SELECT key,version,provider,session,parent,project,n FROM logs ORDER BY first,n DESC,key",
    )?;
    let mut cursor = stmt.query([])?;
    let mut parents = HashMap::new();
    let mut counts = HashMap::new();
    let mut records = vec![];
    while let Some(row) = cursor.next()? {
        let record = Record {
            key: row.get(0)?,
            version: row.get(1)?,
            source: row.get(2)?,
            sid: row.get(3)?,
            parent: row.get(4)?,
            project: row.get(5)?,
            family: String::new(),
            copied: false,
            shared: false,
        };
        if record.source == "codex" && !record.parent.is_empty() && record.sid != record.parent {
            parents.insert(record.sid.clone(), record.parent.clone());
        }
        *counts.entry(record.sid.clone()).or_insert(0_u32) += 1;
        if row.get::<_, usize>(6)? > 0 {
            records.push(record)
        }
    }
    let shared = parents
        .values()
        .map(|p| root(p, &parents))
        .collect::<HashSet<_>>();
    let mut groups = BTreeMap::<String, Vec<Record>>::new();
    for mut r in records {
        r.family = root(&r.sid, &parents).into();
        r.copied = counts[&r.sid] > 1;
        r.shared = shared.contains(r.family.as_str());
        let group = if r.source == "claude" {
            "claude".into()
        } else {
            format!("codex-{}", &r.family[..2])
        };
        groups.entry(group).or_default().push(r);
    }
    Ok(groups)
}
fn fold(db: &Connection, rows: &[Record]) -> Result<Ledger> {
    let mut ledger = Ledger::default();
    let mut messages = HashSet::new();
    let mut prefixes = HashMap::<&str, HashSet<String>>::new();
    let mut stmt = db.prepare_cached("SELECT calls FROM logs WHERE key=?1")?;
    for row in rows {
        let blob: Vec<u8> = stmt.query_row([&row.key], |r| r.get(0))?;
        let calls: Vec<Call> = cache::decode(&blob)?;
        let mut inherited = !row.parent.is_empty() || row.copied;
        for Call(key, t, model, counts) in calls {
            if row.source == "codex" {
                if row.shared || row.copied {
                    let family = prefixes.entry(&row.family).or_default();
                    if inherited && family.contains(&key) {
                        continue;
                    }
                    inherited = false;
                    family.insert(key);
                }
            } else if !messages.insert(key) {
                continue;
            }
            ledger.add(&row.source, &row.sid, &row.project, t, &model, counts)?;
        }
    }
    Ok(ledger)
}
fn pi(file: &Path) -> Result<Ledger> {
    let db = readonly(file)?;
    let mut ledger = Ledger::default();
    let mut sessions = HashMap::<String, (String, &str)>::new();
    let mut stmt = db.prepare("SELECT id,source,cwd FROM sessions WHERE source IN ('agy','pi')")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let cwd = row.get::<_, Option<String>>(2)?.unwrap_or_default();
        sessions.insert(row.get(0)?, (row.get(1)?, project(&cwd)));
    }
    let mut seen = HashSet::new();
    let mut stmt=db.prepare("SELECT r.session_id, CAST(r.entry_id AS TEXT), r.ts, r.model, r.input, r.output, r.cache_write, r.cache_read
        FROM requests r JOIN sessions s ON s.id=r.session_id
        WHERE s.source IN ('pi','agy') AND r.kind='turn' AND r.provider!='faux'
          AND (r.input+r.output+r.cache_read+r.cache_write)>0
        ORDER BY r.ts, s.started_at, r.session_id")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let sid = row.get::<_, String>(0)?;
        let (source, slug) = &sessions[&sid];
        let time: Stamp = row.get(2)?;
        if source == "pi" && !seen.insert((time, row.get::<_, Option<String>>(1)?)) {
            continue;
        }
        let name = model(&row.get::<_, Option<String>>(3)?.unwrap_or_default());
        let counts = [row.get(4)?, row.get(5)?, row.get(6)?, row.get(7)?];
        ledger.add(source, &sid, slug, time, name, counts)?;
    }
    Ok(ledger)
}
fn cached(
    db: &Connection,
    group: &str,
    version: &str,
    read: impl FnOnce() -> Result<Ledger>,
) -> Result<Ledger> {
    let hit = db
        .query_row(
            "SELECT summary FROM batches WHERE name=?1 AND version=?2",
            [group, version],
            |r| r.get::<_, Vec<u8>>(0),
        )
        .optional()?;
    if let Some(bytes) = hit {
        return cache::decode(&bytes);
    }
    let ledger = read()?;
    db.execute(
        "INSERT OR REPLACE INTO batches VALUES (?1,?2,?3)",
        params![group, version, cache::encode(&ledger)?],
    )?;
    Ok(ledger)
}
pub fn load(home: &Path, db: &mut Connection) -> Result<Ledger> {
    let mut ledger = Ledger::default();
    let tx = db.transaction()?;
    for (key, batch) in rollups(&tx)? {
        let version = fingerprint(&serde_json::to_vec(&batch)?);
        ledger.merge(cached(&tx, &key, &version, || fold(&tx, &batch))?);
    }
    let path = home.join(".pi/agent/metrics.db");
    if path.is_file() {
        let wal = path.with_file_name("metrics.db-wal");
        let version = fingerprint(&serde_json::to_vec(&(
            cache::configuration(),
            cache::signature(&path),
            cache::signature(&wal),
        ))?);
        ledger.merge(cached(&tx, "pi", &version, || pi(&path))?);
    }
    ensure!(!ledger.days.is_empty(), "no usage records available");
    tx.commit()?;
    Ok(ledger)
}
