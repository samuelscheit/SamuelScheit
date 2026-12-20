//! Spotify export ingestion (Technical Log Information, Extended Streaming History,
//! Account Data) plus Spotify Web API live sync (`recently-played`, `currently-playing`,
//! and batched `/v1/tracks` artist resolution) backed by an append-only SQLite ledger.
use super::{
    BTreeMap, Berlin, Connection, Context, DateTime, NaiveDate, Path, PathBuf, Result, Utc, atomic,
    cache, ensure, fingerprint, local_day,
};
use base64::Engine;
use chrono::NaiveDateTime;
use portfolio::activity::{Counts, NowPlaying};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use walkdir::WalkDir;

const MIN_STREAM_MS: u64 = 30_000;
const REDIRECT_URI: &str = "http://127.0.0.1:8888/callback";
const SCOPES: &str = "user-read-recently-played user-read-currently-playing";
const TRACK_RESOLVE_BATCHES_PER_SYNC: usize = 4;

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Day {
    pub seconds: u64,
    pub plays: u64,
    pub artists: Counts,
    pub devices: Counts,
}

#[derive(Default, Clone, Debug)]
pub struct Report {
    pub days: BTreeMap<NaiveDate, Day>,
    pub now_playing: Option<NowPlaying>,
}

#[derive(Debug, Clone)]
pub struct Play {
    pub played_at_ms: i64,
    pub track_key: String,
    pub artist: String,
    pub track: String,
    pub ms_played: u64,
    pub device: String,
    pub source: &'static str,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AuthState {
    client_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client_secret: Option<String>,
    refresh_token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    access_token: Option<String>,
    #[serde(default)]
    expires_at: i64,
}

pub fn open(file: &Path) -> Result<Connection> {
    let db = Connection::open(file)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(file, fs::Permissions::from_mode(0o600))?;
    }
    db.busy_timeout(Duration::from_secs(15))?;
    db.execute_batch(
        "PRAGMA journal_mode=WAL;
        PRAGMA synchronous=NORMAL;
        CREATE TABLE IF NOT EXISTS spotify_imports (
            stamp TEXT PRIMARY KEY,
            imported_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS spotify_plays (
            played_at_ms INTEGER NOT NULL,
            track_key TEXT NOT NULL,
            artist TEXT NOT NULL DEFAULT '',
            track TEXT NOT NULL DEFAULT '',
            ms_played INTEGER NOT NULL,
            device TEXT NOT NULL DEFAULT '',
            source TEXT NOT NULL,
            PRIMARY KEY (played_at_ms, track_key)
        );
        CREATE TABLE IF NOT EXISTS spotify_tracks (
            uri TEXT PRIMARY KEY,
            artist TEXT NOT NULL,
            track TEXT NOT NULL,
            duration_ms INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS spotify_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_spotify_plays_track_ts
            ON spotify_plays (track_key, played_at_ms);",
    )?;
    Ok(db)
}

pub fn choose(home: &Path, provided: Option<&Path>) -> Result<Option<PathBuf>> {
    if let Some(path) = provided {
        let path = if let Ok(suffix) = path.strip_prefix("~") {
            home.join(suffix)
        } else {
            path.to_owned()
        };
        ensure!(
            path.exists(),
            "Spotify export not found: {}",
            path.display()
        );
        return Ok(Some(path));
    }
    let dir = home.join("Downloads");
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(err)
            if matches!(
                err.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied
            ) =>
        {
            return Ok(None);
        }
        Err(err) => return Err(err.into()),
    };
    let mut candidates = vec![];
    for entry in entries {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|v| v.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let is_export = (name.starts_with("my_spotify_data") && name.ends_with(".zip"))
            || (name.starts_with("spotify")
                && (name.contains("streaming")
                    || name.contains("technical")
                    || name.contains("account")));
        if !is_export {
            continue;
        }
        if let Ok(meta) = fs::metadata(&path)
            && let Ok(modified) = meta.modified()
        {
            candidates.push((modified, path));
        }
    }
    Ok(candidates.into_iter().max().map(|(_, p)| p))
}

fn normalize_device(raw: &str) -> &'static str {
    let lower = raw.to_ascii_lowercase();
    if lower.is_empty() || lower == "unknown" || lower == "not_applicable" {
        return "";
    }
    if lower.contains("mobile")
        || lower.contains("ios")
        || lower.contains("iphone")
        || lower.contains("ipad")
        || lower.contains("android")
    {
        "Mobile"
    } else if lower.contains("desktop")
        || lower.contains("osx")
        || lower.contains("os x")
        || lower.contains("macos")
        || lower.contains("mac")
        || lower.contains("windows")
        || lower.contains("linux")
        || lower.contains("web_player")
        || lower.contains("web")
    {
        "Desktop"
    } else {
        "Other"
    }
}

fn is_raw_core_stream(name: &str) -> bool {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    base.starts_with("RawCoreStream") && base.ends_with(".json")
}

fn is_extended_history(name: &str) -> bool {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    (base.starts_with("Streaming_History_Audio_") || base.starts_with("Streaming_History_Video_"))
        && base.ends_with(".json")
}

fn is_account_history(name: &str) -> bool {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    (base.starts_with("StreamingHistory_music_")
        || base.starts_with("StreamingHistory_podcast_")
        || base.starts_with("StreamingHistory"))
        && base.ends_with(".json")
        && !is_extended_history(name)
}

#[derive(Deserialize)]
struct RawCoreStreamRow {
    context_time: Option<i64>,
    timestamp_utc: Option<String>,
    message_ms_played: Option<u64>,
    message_content_uri: Option<String>,
    context_device_type: Option<String>,
}

#[derive(Deserialize)]
struct ExtendedHistoryRow {
    ts: String,
    ms_played: u64,
    master_metadata_album_artist_name: Option<String>,
    master_metadata_track_name: Option<String>,
    spotify_track_uri: Option<String>,
    episode_name: Option<String>,
    episode_show_name: Option<String>,
    spotify_episode_uri: Option<String>,
    audiobook_title: Option<String>,
    audiobook_uri: Option<String>,
    audiobook_chapter_uri: Option<String>,
    audiobook_chapter_title: Option<String>,
    platform: Option<String>,
}

#[derive(Deserialize)]
struct AccountHistoryRow {
    #[serde(rename = "endTime")]
    end_time: String,
    #[serde(rename = "msPlayed")]
    ms_played: u64,
    #[serde(rename = "artistName")]
    artist_name: Option<String>,
    #[serde(rename = "trackName")]
    track_name: Option<String>,
    #[serde(rename = "podcastName")]
    podcast_name: Option<String>,
    #[serde(rename = "episodeName")]
    episode_name: Option<String>,
}

fn parse_rfc3339_ms(s: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|dt| dt.timestamp_millis())
}

pub fn parse_raw_core_stream(reader: impl Read) -> Result<Vec<Play>> {
    let rows: Vec<RawCoreStreamRow> = serde_json::from_reader(BufReader::new(reader))?;
    let mut plays = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(ms) = row.message_ms_played.filter(|&v| v > 0) else {
            continue;
        };
        let ts = row
            .context_time
            .or_else(|| row.timestamp_utc.as_deref().and_then(parse_rfc3339_ms));
        let Some(played_at_ms) = ts.filter(|&t| t >= 946_684_800_000) else {
            continue;
        };
        let track_key = row
            .message_content_uri
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("unknown:{played_at_ms}"));
        let device = normalize_device(row.context_device_type.as_deref().unwrap_or_default());
        plays.push(Play {
            played_at_ms,
            track_key,
            artist: String::new(),
            track: String::new(),
            ms_played: ms,
            device: device.into(),
            source: "technical",
        });
    }
    Ok(plays)
}

pub fn parse_extended_history(reader: impl Read) -> Result<Vec<Play>> {
    let rows: Vec<ExtendedHistoryRow> = serde_json::from_reader(BufReader::new(reader))?;
    let mut plays = Vec::with_capacity(rows.len());
    for row in rows {
        if row.ms_played == 0 {
            continue;
        }
        let Some(played_at_ms) = parse_rfc3339_ms(&row.ts).filter(|&t| t >= 946_684_800_000) else {
            continue;
        };
        let artist = row
            .master_metadata_album_artist_name
            .or(row.episode_show_name)
            .or(row.audiobook_title)
            .unwrap_or_default();
        let track = row
            .master_metadata_track_name
            .or(row.episode_name)
            .or(row.audiobook_chapter_title)
            .unwrap_or_default();
        let track_key = row
            .spotify_track_uri
            .or(row.spotify_episode_uri)
            .or(row.audiobook_chapter_uri)
            .or(row.audiobook_uri)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("name:{artist}/{track}"));
        let device = normalize_device(row.platform.as_deref().unwrap_or_default());
        plays.push(Play {
            played_at_ms,
            track_key,
            artist,
            track,
            ms_played: row.ms_played,
            device: device.into(),
            source: "extended",
        });
    }
    Ok(plays)
}

pub fn parse_account_history(reader: impl Read) -> Result<Vec<Play>> {
    let rows: Vec<AccountHistoryRow> = serde_json::from_reader(BufReader::new(reader))?;
    let mut plays = Vec::with_capacity(rows.len());
    for row in rows {
        if row.ms_played == 0 {
            continue;
        }
        let Ok(dt) = NaiveDateTime::parse_from_str(&row.end_time, "%Y-%m-%d %H:%M") else {
            continue;
        };
        let played_at_ms = dt.and_utc().timestamp_millis();
        if played_at_ms < 946_684_800_000 {
            continue;
        }
        let artist = row.artist_name.or(row.podcast_name).unwrap_or_default();
        let track = row.track_name.or(row.episode_name).unwrap_or_default();
        let track_key = format!("name:{artist}/{track}");
        plays.push(Play {
            played_at_ms,
            track_key,
            artist,
            track,
            ms_played: row.ms_played,
            device: String::new(),
            source: "account",
        });
    }
    Ok(plays)
}

fn parse_named_reader(name: &str, reader: impl Read) -> Result<Option<Vec<Play>>> {
    if is_raw_core_stream(name) {
        Ok(Some(parse_raw_core_stream(reader)?))
    } else if is_extended_history(name) {
        Ok(Some(parse_extended_history(reader)?))
    } else if is_account_history(name) {
        Ok(Some(parse_account_history(reader)?))
    } else {
        Ok(None)
    }
}

fn export_stamp(path: &Path) -> Result<String> {
    if path.is_file() {
        return Ok(fingerprint(&serde_json::to_vec(&(
            "spotify-v2",
            cache::signature(path),
        ))?));
    }
    let mut sigs = vec![];
    for entry in WalkDir::new(path) {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        let name = entry.path().to_string_lossy();
        if is_raw_core_stream(&name) || is_extended_history(&name) || is_account_history(&name) {
            sigs.push((
                entry
                    .path()
                    .strip_prefix(path)
                    .unwrap_or(entry.path())
                    .to_string_lossy()
                    .into_owned(),
                cache::signature(entry.path()),
            ));
        }
    }
    sigs.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(fingerprint(&serde_json::to_vec(&("spotify-v2", sigs))?))
}

const CROSS_SOURCE_DEDUP_MS: i64 = 2_000;

fn source_range(tx: &rusqlite::Transaction<'_>, sql: &str) -> Result<Option<(i64, i64)>> {
    let (min_ts, max_ts): (Option<i64>, Option<i64>) =
        tx.query_row(sql, [], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(min_ts.zip(max_ts))
}

fn insert_plays(db: &mut Connection, plays: &[Play]) -> Result<usize> {
    let tx = db.transaction()?;
    let has_extended = plays.iter().any(|p| p.source == "extended");
    let has_other = plays.iter().any(|p| p.source != "extended");
    let non_ext_range = if has_extended {
        source_range(
            &tx,
            "SELECT MIN(played_at_ms), MAX(played_at_ms) FROM spotify_plays WHERE source != 'extended'",
        )?
    } else {
        None
    };
    let ext_range = if has_other {
        source_range(
            &tx,
            "SELECT MIN(played_at_ms), MAX(played_at_ms) FROM spotify_plays WHERE source = 'extended'",
        )?
    } else {
        None
    };
    let mut inserted = 0usize;
    {
        let mut del_non_ext = tx.prepare_cached(
            "DELETE FROM spotify_plays
             WHERE track_key = ?1
               AND played_at_ms BETWEEN ?2 AND ?3
               AND source != 'extended'",
        )?;
        let mut has_ext_dup = tx.prepare_cached(
            "SELECT 1 FROM spotify_plays
             WHERE track_key = ?1
               AND played_at_ms BETWEEN ?2 AND ?3
               AND source = 'extended'
             LIMIT 1",
        )?;
        let mut stmt = tx.prepare_cached(
            "INSERT INTO spotify_plays (played_at_ms, track_key, artist, track, ms_played, device, source)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(played_at_ms, track_key) DO UPDATE SET
               artist = CASE WHEN excluded.artist != '' THEN excluded.artist ELSE spotify_plays.artist END,
               track = CASE WHEN excluded.track != '' THEN excluded.track ELSE spotify_plays.track END,
               ms_played = CASE
                   WHEN excluded.source = 'extended' THEN excluded.ms_played
                   WHEN spotify_plays.source = 'extended' THEN spotify_plays.ms_played
                   ELSE MAX(spotify_plays.ms_played, excluded.ms_played)
               END,
               device = CASE
                   WHEN excluded.source = 'extended' AND excluded.device != '' THEN excluded.device
                   WHEN spotify_plays.device = '' THEN excluded.device
                   ELSE spotify_plays.device
               END,
               source = CASE WHEN excluded.source = 'extended' THEN 'extended' ELSE spotify_plays.source END",
        )?;
        let mut track_stmt = tx.prepare_cached(
            "INSERT INTO spotify_tracks (uri, artist, track, duration_ms)
             VALUES (?1, ?2, ?3, 0)
             ON CONFLICT(uri) DO UPDATE SET
               artist = CASE WHEN excluded.artist != '' THEN excluded.artist ELSE spotify_tracks.artist END,
               track = CASE WHEN excluded.track != '' THEN excluded.track ELSE spotify_tracks.track END",
        )?;
        for p in plays {
            if p.source == "extended" {
                if let Some((min_ts, max_ts)) = non_ext_range
                    && p.played_at_ms + CROSS_SOURCE_DEDUP_MS >= min_ts
                    && p.played_at_ms - CROSS_SOURCE_DEDUP_MS <= max_ts
                {
                    del_non_ext.execute(params![
                        p.track_key,
                        p.played_at_ms - CROSS_SOURCE_DEDUP_MS,
                        p.played_at_ms + CROSS_SOURCE_DEDUP_MS,
                    ])?;
                }
            } else if let Some((min_ts, max_ts)) = ext_range
                && p.played_at_ms + CROSS_SOURCE_DEDUP_MS >= min_ts
                && p.played_at_ms - CROSS_SOURCE_DEDUP_MS <= max_ts
                && has_ext_dup
                    .query_row(
                        params![
                            p.track_key,
                            p.played_at_ms - CROSS_SOURCE_DEDUP_MS,
                            p.played_at_ms + CROSS_SOURCE_DEDUP_MS,
                        ],
                        |_| Ok(()),
                    )
                    .optional()?
                    .is_some()
            {
                continue;
            }
            stmt.execute(params![
                p.played_at_ms,
                p.track_key,
                p.artist,
                p.track,
                p.ms_played as i64,
                p.device,
                p.source
            ])?;
            if p.track_key.starts_with("spotify:track:") && !p.artist.is_empty() {
                track_stmt.execute(params![p.track_key, p.artist, p.track])?;
            }
            inserted += 1;
        }
    }
    tx.commit()?;
    Ok(inserted)
}

pub fn import_export(db: &mut Connection, path: &Path) -> Result<usize> {
    let stamp = export_stamp(path)?;
    let seen: Option<i64> = db
        .query_row(
            "SELECT imported_at FROM spotify_imports WHERE stamp=?1",
            [&stamp],
            |r| r.get(0),
        )
        .optional()?;
    if seen.is_some() {
        return Ok(0);
    }

    let mut parsed = 0usize;
    let mut total = 0usize;
    if path.is_file()
        && path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
    {
        let file = fs::File::open(path)?;
        let mut archive = zip::ZipArchive::new(file)?;
        for i in 0..archive.len() {
            let entry = archive.by_index(i)?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().to_owned();
            if let Some(plays) = parse_named_reader(&name, entry)? {
                parsed += plays.len();
                total += insert_plays(db, &plays)?;
            }
        }
    } else if path.is_file() {
        let name = path.to_string_lossy();
        let file = fs::File::open(path)?;
        if let Some(plays) = parse_named_reader(&name, file)? {
            parsed += plays.len();
            total += insert_plays(db, &plays)?;
        } else {
            anyhow::bail!("unsupported Spotify export file: {}", path.display());
        }
    } else if path.is_dir() {
        for entry in WalkDir::new(path) {
            let entry = entry?;
            if !entry.file_type().is_file() {
                continue;
            }
            let name = entry.path().to_string_lossy().into_owned();
            let file = fs::File::open(entry.path())?;
            if let Some(plays) = parse_named_reader(&name, file)? {
                parsed += plays.len();
                total += insert_plays(db, &plays)?;
            }
        }
    }

    ensure!(
        parsed > 0,
        "no Spotify playback records found in {}",
        path.display()
    );
    db.execute(
        "INSERT OR REPLACE INTO spotify_imports (stamp, imported_at) VALUES (?1, ?2)",
        params![stamp, Utc::now().timestamp()],
    )?;
    eprintln!(
        "Imported {total} Spotify playback records from {}.",
        path.display()
    );
    Ok(total)
}

fn auth_file(cache_dir: &Path) -> PathBuf {
    cache_dir.join("spotify-auth.json")
}

fn load_auth(cache_dir: &Path) -> Result<Option<AuthState>> {
    if let (Ok(client_id), Ok(refresh_token)) = (
        std::env::var("SPOTIFY_CLIENT_ID"),
        std::env::var("SPOTIFY_REFRESH_TOKEN"),
    ) && !client_id.trim().is_empty()
        && !refresh_token.trim().is_empty()
    {
        return Ok(Some(AuthState {
            client_id: client_id.trim().to_owned(),
            client_secret: std::env::var("SPOTIFY_CLIENT_SECRET")
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty()),
            refresh_token: refresh_token.trim().to_owned(),
            access_token: None,
            expires_at: 0,
        }));
    }
    let path = auth_file(cache_dir);
    if path.is_file() {
        return Ok(Some(serde_json::from_slice(&fs::read(&path)?)?));
    }
    Ok(None)
}

fn save_auth(cache_dir: &Path, auth: &AuthState) -> Result<()> {
    let path = auth_file(cache_dir);
    atomic(&path, serde_json::to_vec_pretty(auth)?)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

fn http_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .new_agent()
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: i64,
    refresh_token: Option<String>,
}

fn ensure_access_token(cache_dir: &Path, auth: &mut AuthState) -> Result<String> {
    let now = Utc::now().timestamp();
    if let Some(token) = &auth.access_token
        && auth.expires_at > now + 60
    {
        return Ok(token.clone());
    }
    let agent = http_agent();
    let mut form = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", auth.refresh_token.as_str()),
        ("client_id", auth.client_id.as_str()),
    ];
    if let Some(secret) = auth.client_secret.as_deref() {
        form.push(("client_secret", secret));
    }
    let resp: TokenResponse = agent
        .post("https://accounts.spotify.com/api/token")
        .header("User-Agent", "samuelscheit.com/activity")
        .send_form(form)?
        .body_mut()
        .read_json()?;
    auth.access_token = Some(resp.access_token.clone());
    auth.expires_at = now + resp.expires_in;
    if let Some(next_refresh) = resp.refresh_token {
        auth.refresh_token = next_refresh;
    }
    if auth_file(cache_dir).is_file() {
        let _ = save_auth(cache_dir, auth);
    }
    Ok(resp.access_token)
}

#[derive(Deserialize)]
struct RecentlyPlayedResponse {
    items: Vec<RecentlyPlayedItem>,
}

#[derive(Deserialize)]
struct RecentlyPlayedItem {
    track: ApiTrack,
    played_at: String,
}

#[derive(Deserialize)]
struct ApiTrack {
    uri: String,
    name: String,
    duration_ms: u64,
    artists: Vec<ApiArtist>,
}

#[derive(Deserialize)]
struct ApiArtist {
    name: String,
}

#[derive(Deserialize)]
struct CurrentlyPlayingResponse {
    is_playing: bool,
    item: Option<ApiTrack>,
}

#[derive(Deserialize)]
struct TracksBatchResponse {
    tracks: Vec<Option<ApiTrack>>,
}

fn sync_recently_played(db: &mut Connection, agent: &ureq::Agent, token: &str) -> Result<usize> {
    let cursor: Option<i64> = db
        .query_row(
            "SELECT CAST(value AS INTEGER) FROM spotify_meta WHERE key='last_api_played_at_ms'",
            [],
            |r| r.get(0),
        )
        .optional()?;
    let url = match cursor {
        Some(after) => {
            format!("https://api.spotify.com/v1/me/player/recently-played?limit=50&after={after}")
        }
        None => "https://api.spotify.com/v1/me/player/recently-played?limit=50".to_owned(),
    };
    let batch: RecentlyPlayedResponse = agent
        .get(&url)
        .header("Authorization", format!("Bearer {token}"))
        .header("User-Agent", "samuelscheit.com/activity")
        .call()?
        .body_mut()
        .read_json()?;

    let mut plays = Vec::with_capacity(batch.items.len());
    let mut max_ts = cursor.unwrap_or(0);
    for item in batch.items {
        let Some(played_at_ms) = parse_rfc3339_ms(&item.played_at) else {
            continue;
        };
        max_ts = max_ts.max(played_at_ms);
        let artist = item
            .track
            .artists
            .first()
            .map(|a| a.name.clone())
            .unwrap_or_default();
        plays.push(Play {
            played_at_ms,
            track_key: item.track.uri,
            artist,
            track: item.track.name,
            ms_played: item.track.duration_ms,
            device: String::new(),
            source: "api",
        });
    }
    let count = insert_plays(db, &plays)?;
    if max_ts > cursor.unwrap_or(0) {
        db.execute(
            "INSERT OR REPLACE INTO spotify_meta (key, value) VALUES ('last_api_played_at_ms', ?1)",
            [max_ts.to_string()],
        )?;
    }
    Ok(count)
}

fn fetch_now_playing(agent: &ureq::Agent, token: &str) -> Result<Option<NowPlaying>> {
    let mut resp = agent
        .get("https://api.spotify.com/v1/me/player/currently-playing")
        .header("Authorization", format!("Bearer {token}"))
        .header("User-Agent", "samuelscheit.com/activity")
        .call()?;
    if resp.status() == 204 {
        return Ok(None);
    }
    let body: CurrentlyPlayingResponse = resp.body_mut().read_json()?;
    let Some(item) = body.item else {
        return Ok(None);
    };
    let artist = item
        .artists
        .first()
        .map(|a| a.name.clone())
        .unwrap_or_default();
    if item.name.is_empty() && artist.is_empty() {
        return Ok(None);
    }
    Ok(Some(NowPlaying {
        track: item.name,
        artist,
        playing: body.is_playing,
    }))
}

fn resolve_missing_tracks(db: &mut Connection, agent: &ureq::Agent, token: &str) -> Result<usize> {
    let limit = (TRACK_RESOLVE_BATCHES_PER_SYNC * 50) as i64;
    let uris: Vec<String> = {
        let mut stmt = db.prepare(
            "SELECT p.track_key
             FROM spotify_plays p
             LEFT JOIN spotify_tracks t ON t.uri = p.track_key
             WHERE p.track_key LIKE 'spotify:track:%'
               AND p.artist = ''
               AND t.uri IS NULL
             GROUP BY p.track_key
             ORDER BY MAX(p.played_at_ms) DESC
             LIMIT ?1",
        )?;
        stmt.query_map([limit], |r| r.get(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    if uris.is_empty() {
        return Ok(0);
    }
    let mut resolved = 0usize;
    for chunk in uris.chunks(50) {
        let ids = chunk
            .iter()
            .filter_map(|u| u.strip_prefix("spotify:track:"))
            .collect::<Vec<_>>()
            .join(",");
        if ids.is_empty() {
            continue;
        }
        let url = format!("https://api.spotify.com/v1/tracks?ids={ids}");
        let batch: TracksBatchResponse = agent
            .get(&url)
            .header("Authorization", format!("Bearer {token}"))
            .header("User-Agent", "samuelscheit.com/activity")
            .call()?
            .body_mut()
            .read_json()?;
        let tx = db.transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT OR REPLACE INTO spotify_tracks (uri, artist, track, duration_ms)
                 VALUES (?1, ?2, ?3, ?4)",
            )?;
            for track in batch.tracks.into_iter().flatten() {
                let artist = track
                    .artists
                    .first()
                    .map(|a| a.name.as_str())
                    .unwrap_or_default();
                stmt.execute(params![
                    track.uri,
                    artist,
                    track.name,
                    track.duration_ms as i64
                ])?;
                resolved += 1;
            }
        }
        tx.commit()?;
    }
    Ok(resolved)
}

fn rollup(db: &Connection, today: NaiveDate) -> Result<BTreeMap<NaiveDate, Day>> {
    let mut stmt = db.prepare(
        "SELECT p.played_at_ms, p.ms_played,
                CASE WHEN p.artist != '' THEN p.artist ELSE COALESCE(t.artist, '') END,
                p.device
         FROM spotify_plays p
         LEFT JOIN spotify_tracks t ON t.uri = p.track_key
         ORDER BY p.played_at_ms",
    )?;
    #[derive(Default)]
    struct Acc {
        total_ms: u64,
        plays: u64,
        artists_ms: BTreeMap<String, u64>,
        devices_ms: BTreeMap<String, u64>,
    }
    let mut acc: BTreeMap<NaiveDate, Acc> = BTreeMap::new();
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let played_at_ms: i64 = row.get(0)?;
        let ms_played: i64 = row.get(1)?;
        if ms_played <= 0 {
            continue;
        }
        let ms = ms_played as u64;
        let day = local_day(played_at_ms)?;
        if day > today {
            continue;
        }
        let artist: String = row.get(2)?;
        let device: String = row.get(3)?;
        let entry = acc.entry(day).or_default();
        entry.total_ms += ms;
        if ms >= MIN_STREAM_MS {
            entry.plays += 1;
        }
        if !artist.is_empty() {
            *entry.artists_ms.entry(artist).or_default() += ms;
        }
        if !device.is_empty() {
            *entry.devices_ms.entry(device).or_default() += ms;
        }
    }
    let mut days = BTreeMap::new();
    for (date, a) in acc {
        let seconds = a.total_ms / 1000;
        if seconds == 0 {
            continue;
        }
        let mut artists = Counts::new();
        for (k, ms) in a.artists_ms {
            let s = ms / 1000;
            if s > 0 {
                artists.insert(k, s);
            }
        }
        let mut devices = Counts::new();
        for (k, ms) in a.devices_ms {
            let s = ms / 1000;
            if s > 0 {
                devices.insert(k, s);
            }
        }
        days.insert(
            date,
            Day {
                seconds,
                plays: a.plays,
                artists,
                devices,
            },
        );
    }
    Ok(days)
}

pub fn read(
    export: Option<&Path>,
    cache_dir: &Path,
    today: NaiveDate,
    live: bool,
) -> Result<Option<Report>> {
    let db_path = cache_dir.join("spotify.sqlite");
    let has_auth = load_auth(cache_dir)?.is_some();
    if export.is_none() && !db_path.is_file() && !has_auth {
        return Ok(None);
    }
    let mut db = open(&db_path)?;
    if let Some(path) = export {
        import_export(&mut db, path)?;
    }
    let mut now_playing = None;
    if let Some(mut auth) = load_auth(cache_dir)? {
        match ensure_access_token(cache_dir, &mut auth) {
            Ok(token) => {
                let agent = http_agent();
                if let Err(err) = sync_recently_played(&mut db, &agent, &token) {
                    eprintln!("Spotify recently-played sync failed: {err}");
                }
                if live {
                    match fetch_now_playing(&agent, &token) {
                        Ok(np) => now_playing = np,
                        Err(err) => eprintln!("Spotify currently-playing check failed: {err}"),
                    }
                }
                if let Err(err) = resolve_missing_tracks(&mut db, &agent, &token) {
                    eprintln!("Spotify track metadata resolution failed: {err}");
                }
            }
            Err(err) => eprintln!("Spotify token refresh failed: {err}"),
        }
    }
    let days = rollup(&db, today)?;
    if days.is_empty() && now_playing.is_none() {
        return Ok(None);
    }
    Ok(Some(Report { days, now_playing }))
}

pub fn sync(export: Option<&Path>) -> Result<()> {
    let home = std::env::home_dir().context("missing home directory")?;
    let data_dir = super::data_dir(&home)?;
    let chosen = choose(&home, export)?;
    let today = Utc::now().with_timezone(&Berlin).date_naive();
    let report = read(chosen.as_deref(), &data_dir, today, true)?;
    match report {
        Some(r) => {
            let secs: u64 = r.days.values().map(|d| d.seconds).sum();
            let plays: u64 = r.days.values().map(|d| d.plays).sum();
            eprintln!(
                "Spotify ledger: {} days, {:.1} hours, {} streams.",
                r.days.len(),
                secs as f64 / 3600.,
                plays
            );
            if let Some(np) = r.now_playing {
                eprintln!(
                    "Now playing: {} — {} ({})",
                    np.artist,
                    np.track,
                    if np.playing { "playing" } else { "paused" }
                );
            }
        }
        None => eprintln!("No Spotify export or API credentials found."),
    }
    Ok(())
}

fn random_base64url(len: usize) -> String {
    let mut seed = Vec::new();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    seed.extend_from_slice(&now.to_le_bytes());
    seed.extend_from_slice(&std::process::id().to_le_bytes());
    let mut out = Vec::new();
    let mut counter: u64 = 0;
    while out.len() < len {
        let mut h = Sha256::new();
        h.update(&seed);
        h.update(counter.to_le_bytes());
        out.extend_from_slice(&h.finalize());
        counter += 1;
    }
    out.truncate(len);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(out)
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn auth(client_id: Option<&str>, client_secret: Option<&str>) -> Result<()> {
    let client_id = client_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            std::env::var("SPOTIFY_CLIENT_ID")
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        })
        .context("pass --client-id <SPOTIFY_CLIENT_ID> or set SPOTIFY_CLIENT_ID")?;
    let client_secret = client_secret
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            std::env::var("SPOTIFY_CLIENT_SECRET")
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        });

    let verifier = random_base64url(48);
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .encode(Sha256::digest(verifier.as_bytes()));
    let state = random_base64url(16);

    let auth_url = format!(
        "https://accounts.spotify.com/authorize?client_id={}&response_type=code&redirect_uri={}&scope={}&code_challenge_method=S256&code_challenge={}&state={}",
        url_encode(&client_id),
        url_encode(REDIRECT_URI),
        url_encode(SCOPES),
        url_encode(&challenge),
        url_encode(&state),
    );

    let listener = TcpListener::bind("127.0.0.1:8888")
        .context("failed to bind http://127.0.0.1:8888 for Spotify OAuth callback")?;
    eprintln!(
        "Authorize Spotify in your browser:\n{auth_url}\nWaiting for callback on {REDIRECT_URI}..."
    );
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(&auth_url).status();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open")
        .arg(&auth_url)
        .status();

    let (mut stream, _) = listener.accept()?;
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line)?;
    let path = line.split_whitespace().nth(1).unwrap_or_default();
    let query = path.split_once('?').map(|(_, q)| q).unwrap_or_default();
    let mut code = None;
    let mut returned_state = None;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            match k {
                "code" => code = Some(v.to_owned()),
                "state" => returned_state = Some(v.to_owned()),
                _ => {}
            }
        }
    }
    let body = if code.is_some() && returned_state.as_deref() == Some(state.as_str()) {
        "Spotify connected. You can close this tab."
    } else {
        "Spotify authorization failed. Check your terminal."
    };
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    ensure!(
        returned_state.as_deref() == Some(state.as_str()),
        "OAuth state mismatch"
    );
    let code = code.context("missing authorization code from Spotify callback")?;

    let agent = http_agent();
    let mut form = vec![
        ("grant_type", "authorization_code"),
        ("code", code.as_str()),
        ("redirect_uri", REDIRECT_URI),
        ("client_id", client_id.as_str()),
        ("code_verifier", verifier.as_str()),
    ];
    if let Some(secret) = client_secret.as_deref() {
        form.push(("client_secret", secret));
    }
    let resp: TokenResponse = agent
        .post("https://accounts.spotify.com/api/token")
        .header("User-Agent", "samuelscheit.com/activity")
        .send_form(form)?
        .body_mut()
        .read_json()?;

    let home = std::env::home_dir().context("missing home directory")?;
    let data_dir = super::data_dir(&home)?;
    let saved = AuthState {
        client_id,
        client_secret,
        refresh_token: resp
            .refresh_token
            .context("Spotify did not return a refresh_token")?,
        access_token: Some(resp.access_token),
        expires_at: Utc::now().timestamp() + resp.expires_in,
    };
    save_auth(&data_dir, &saved)?;
    eprintln!(
        "Saved Spotify OAuth tokens to {}.",
        auth_file(&data_dir).display()
    );
    sync(None)
}
