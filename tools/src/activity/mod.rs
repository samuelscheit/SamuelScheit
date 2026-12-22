//! Optional local import. The publisher never ships this crate or its cache to visitors.
mod cache;
mod ledger;
mod live;
mod records;
pub mod spotify;
mod summary;
#[cfg(test)]
mod tests;
mod wakatime;
use crate::files::{Site, atomic};
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Europe::Berlin;
pub use live::watch;
use portfolio::activity::{Snapshot, digits, labels, tokens};
use regex::Regex;
use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::LazyLock,
    time::Instant,
};
type Stamp = i64;

static ALIASES: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    let projects: BTreeMap<String, Vec<String>> =
        serde_json::from_str(include_str!("../../data/projects.json")).unwrap();
    let mut aliases = BTreeMap::new();
    for (slug, names) in projects {
        for name in names {
            assert!(
                aliases.insert(name, slug.clone()).is_none(),
                "duplicate alias"
            )
        }
    }
    aliases
});
pub fn project(raw: &str) -> &'static str {
    raw.rsplit(['/', '\\'])
        .find_map(|name| ALIASES.get(&name.to_ascii_lowercase()).map(String::as_str))
        .unwrap_or("")
}
static MODELS: LazyLock<Vec<(Regex, String)>> = LazyLock::new(|| {
    labels()
        .models
        .into_iter()
        .map(|(pattern, name)| (Regex::new(&format!("^{pattern}")).unwrap(), name))
        .collect()
});
fn model(raw: &str) -> &'static str {
    let last = raw.rsplit('/').next().unwrap().to_ascii_lowercase();
    MODELS
        .iter()
        .find(|(pattern, _)| pattern.is_match(&last))
        .map_or("Other", |(_, v)| v)
}
fn fingerprint(value: &[u8]) -> String {
    format!("{:x}", Sha256::digest(value))[..32].to_owned()
}
fn local_day(stamp: i64) -> Result<NaiveDate> {
    ensure!(stamp >= 946684800000, "invalid request timestamp");
    Ok(DateTime::from_timestamp_millis(stamp)
        .context("invalid timestamp")?
        .with_timezone(&Berlin)
        .date_naive())
}
fn readonly(path: &Path) -> Result<Connection> {
    let db = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    db.busy_timeout(std::time::Duration::from_secs(4))?;
    db.pragma_update(None, "query_only", true)?;
    Ok(db)
}
fn cache_dir(home: &Path) -> Result<PathBuf> {
    let path = home.join(".cache/samuelscheit/activity-v2");
    std::fs::create_dir_all(&path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(path)
}
pub(crate) fn data_dir(home: &Path) -> Result<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share"));
    let path = base.join("samuelscheit/activity");
    std::fs::create_dir_all(&path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(path)
}
pub fn collect(
    site: &Site,
    export: Option<&Path>,
    spotify_export: Option<&Path>,
    live: bool,
) -> Result<Snapshot> {
    let start = Instant::now();
    let home = std::env::home_dir().context("missing home directory")?;
    let cache_dir = cache_dir(&home)?;
    let data_dir = data_dir(&home)?;
    let export = wakatime::choose(&home, export)?;
    let spotify_export = spotify::choose(&home, spotify_export)?;
    let previous: Snapshot = site.read("activity")?;
    let mut db = cache::open(&cache_dir.join("usage.sqlite"))?;
    let (added, gone) = cache::index(&home, &mut db)?;
    let ledger = ledger::load(&home, &mut db)?;
    let now = Utc::now();
    let today = now.with_timezone(&Berlin).date_naive();
    let time_file = wakatime_store(&cache_dir, &data_dir)?;
    let time = wakatime::read(export.as_deref(), &time_file, Some(&data_dir), today)?;
    let listening = spotify::read(spotify_export.as_deref(), &data_dir, today, live)?;
    let next = summary::snapshot(&ledger, &time, listening.as_ref(), now)?;
    next.validate(&site.app()?.activity.projects)?;
    ensure!(
        previous
            .sources
            .keys()
            .all(|s| next.sources.contains_key(s)),
        "a previously available usage source is missing"
    );
    ensure!(
        next.first_time <= previous.first_time && previous.last_time <= next.last_time,
        "incomplete WakaTime range"
    );
    let all = &next.windows["all"];
    let listening_note = if all.listening_seconds > 0 {
        format!(
            ", {:.1} h listening ({} streams)",
            all.listening_seconds as f64 / 3600.,
            digits(all.plays)
        )
    } else {
        String::new()
    };
    eprintln!(
        "Read {added} changed logs, removed {gone}. {} tokens in {} calls, {:.1} hours tracked{listening_note}. {:.1}s.",
        digits(tokens(&all.usage)),
        digits(all.usage[4]),
        all.seconds as f64 / 3600.,
        start.elapsed().as_secs_f32()
    );
    Ok(next)
}
pub fn publish(
    site: &Site,
    export: Option<&Path>,
    spotify_export: Option<&Path>,
    stdout: bool,
) -> Result<()> {
    let report = collect(site, export, spotify_export, false)?;
    let mut json = serde_json::to_string(&report)?;
    if stdout {
        println!("{json}");
        Ok(())
    } else {
        json.push('\n');
        atomic(&site.data("activity"), json)
    }
}
fn wakatime_store(cache_dir: &Path, data_dir: &Path) -> Result<PathBuf> {
    let target = data_dir.join("wakatime.json");
    let legacy = cache_dir.join("time.json");
    if !target.is_file() && legacy.is_file() {
        atomic(&target, std::fs::read(&legacy)?)?;
    }
    Ok(target)
}
pub fn collect_local(export: Option<&Path>, spotify_export: Option<&Path>) -> Result<()> {
    let start = Instant::now();
    let home = std::env::home_dir().context("missing home directory")?;
    let cache_dir = cache_dir(&home)?;
    let data_dir = data_dir(&home)?;
    let today = Utc::now().with_timezone(&Berlin).date_naive();

    let mut db = cache::open(&cache_dir.join("usage.sqlite"))?;
    let (added, gone) = cache::index(&home, &mut db)?;

    let export = wakatime::choose(&home, export)?;
    let time_file = wakatime_store(&cache_dir, &data_dir)?;
    let waka_note = if export.is_some() || time_file.is_file() {
        match wakatime::read(export.as_deref(), &time_file, Some(&data_dir), today) {
            Ok(r) => format!(", WakaTime through {}", r.through),
            Err(err) => {
                eprintln!("WakaTime collect skipped: {err}");
                String::new()
            }
        }
    } else {
        String::new()
    };

    let spotify_export = spotify::choose(&home, spotify_export)?;
    let spotify_note = match spotify::read(spotify_export.as_deref(), &data_dir, today, false) {
        Ok(Some(r)) => {
            let secs: u64 = r.days.values().map(|d| d.seconds).sum();
            let plays: u64 = r.days.values().map(|d| d.plays).sum();
            format!(", Spotify {:.1} h ({} streams)", secs as f64 / 3600., plays)
        }
        Ok(None) => String::new(),
        Err(err) => {
            eprintln!("Spotify collect failed: {err}");
            String::new()
        }
    };

    eprintln!(
        "Collected local activity: {added} changed AI logs, {gone} removed{waka_note}{spotify_note}. {:.1}s.",
        start.elapsed().as_secs_f32()
    );
    Ok(())
}
pub fn available(provided: Option<&Path>) -> Result<bool> {
    let home = std::env::home_dir().context("missing home directory")?;
    let data_dir = data_dir(&home)?;
    Ok(provided.is_some()
        || (home.join(".pi/agent/metrics.db").is_file()
            && (wakatime::choose(&home, provided)?.is_some()
                || data_dir.join("wakatime.json").is_file()
                || home
                    .join(".cache/samuelscheit/activity-v2/time.json")
                    .is_file())))
}
