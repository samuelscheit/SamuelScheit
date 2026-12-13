//! Parse usage events only. No chat text or filesystem paths are returned or persisted.
use super::{Stamp, fingerprint, model, project};
use anyhow::{Context, Result, ensure};
use chrono::DateTime;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
    path::Path,
};

pub type Tokens = [u64; 4];
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Call(pub String, pub i64, pub String, pub Tokens);
#[derive(Default, Debug)]
pub struct Log {
    pub session: String,
    pub parent: String,
    pub project: String,
    pub calls: Vec<Call>,
    pub counts: BTreeMap<&'static str, usize>,
}
impl Log {
    fn note(&mut self, issue: &'static str) {
        *self.counts.entry(issue).or_default() += 1;
    }
}
fn stamp(value: &Value) -> Result<Stamp> {
    Ok(DateTime::parse_from_rfc3339(
        value["timestamp"]
            .as_str()
            .context("missing request timestamp")?,
    )?
    .timestamp_millis())
}
fn number(v: &Value) -> Result<u64> {
    if v.is_null() {
        return Ok(0);
    }
    v.as_u64()
        .filter(|n| *n <= 1 << 53)
        .context("invalid token count")
}
fn fields(obj: &Value, keys: [&str; 4]) -> Result<Tokens> {
    let [a, b, c, d] = keys.map(|k| number(&obj[k]));
    Ok([a?, b?, c?, d?])
}
fn vector(v: &Value) -> Result<Tokens> {
    fields(
        v,
        [
            "input_tokens",
            "cached_input_tokens",
            "cache_write_input_tokens",
            "output_tokens",
        ],
    )
}
fn id(raw: &str) -> String {
    fingerprint(raw.as_bytes())
}
fn field<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}
#[derive(Default)]
struct Codex {
    previous: Option<Tokens>,
    model: String,
}
impl Codex {
    fn read(&mut self, v: Value, log: &mut Log) -> Result<()> {
        let p = &v["payload"];
        match field(&v, "type") {
            "session_meta" if log.session.is_empty() => {
                if let Some(s) = p["id"].as_str().or_else(|| p["session_id"].as_str()) {
                    log.session = id(s)
                }
                if let Some(parent) = p["forked_from_id"]
                    .as_str()
                    .or_else(|| p["parent_thread_id"].as_str())
                    .or_else(|| p["history_base"]["thread_id"].as_str())
                {
                    log.parent = id(parent)
                }
                if log.project.is_empty() {
                    log.project = project(field(p, "cwd")).into()
                }
            }
            "turn_context" => {
                if let Some(value) = p["model"].as_str() {
                    self.model = model(value).into()
                }
            }
            "event_msg" if field(p, "type") == "token_count" && p["info"].is_object() => {
                let info = &p["info"];
                let cumulative = info["total_token_usage"]
                    .as_object()
                    .filter(|o| !o.is_empty())
                    .map(|_| vector(&info["total_token_usage"]))
                    .transpose()?;
                if cumulative.is_some() && self.previous == cumulative {
                    log.note("repeated_status");
                    return Ok(());
                }
                let old = std::mem::replace(&mut self.previous, cumulative);
                let delta = if info["last_token_usage"]
                    .as_object()
                    .is_some_and(|o| !o.is_empty())
                {
                    vector(&info["last_token_usage"])?
                } else if let (Some(previous), Some(current)) = (old, cumulative)
                    && previous.iter().zip(current).all(|(&a, b)| b >= a)
                {
                    log.note("fallback_delta");
                    std::array::from_fn(|i| current[i] - previous[i])
                } else {
                    log.note("no_delta");
                    return Ok(());
                };
                let [input, cached, written, output] = delta;
                if input == 0 && output == 0 {
                    return Ok(());
                }
                if cached + written > input {
                    log.note("overlapping_cache")
                }
                let cached = cached.min(input);
                let written = written.min(input - cached);
                let time = stamp(&v)?;
                // Cumulative counters survive a fork that rewrites all event timestamps.
                let key = if let Some(t) = cumulative {
                    fingerprint(&serde_json::to_vec(&(t, delta))?)
                } else {
                    fingerprint(&serde_json::to_vec(&(time, delta))?)
                };
                log.calls.push(Call(
                    key,
                    time,
                    self.model.clone(),
                    [input - cached - written, output, written, cached],
                ));
            }
            _ => {}
        }
        Ok(())
    }
}
fn claude(v: Value, log: &mut Log, rows: &mut IndexMap<String, Call>) -> Result<()> {
    let kind = field(&v, "type");
    if !matches!(kind, "assistant" | "user") {
        return Ok(());
    }
    if log.session.is_empty() {
        log.session = field(&v, "sessionId").to_string()
    }
    if log.project.is_empty() {
        log.project = project(field(&v, "cwd")).into()
    }
    let msg = &v["message"];
    if kind != "assistant" || field(msg, "model") == "<synthetic>" || !msg["usage"].is_object() {
        return Ok(());
    }
    let Some(identity) = msg["id"].as_str().or_else(|| v["uuid"].as_str()) else {
        return Ok(());
    };
    let values = fields(
        &msg["usage"],
        [
            "input_tokens",
            "output_tokens",
            "cache_creation_input_tokens",
            "cache_read_input_tokens",
        ],
    )?;
    if values == [0; 4] {
        return Ok(());
    }
    let key = id(identity);
    let mut time = stamp(&v)?;
    if let Some(old) = rows.get(&key) {
        log.note("stream_parts");
        time = old.1
    }
    rows.insert(
        key.clone(),
        Call(key, time, model(field(msg, "model")).into(), values),
    );
    Ok(())
}
pub fn read(path: &Path, source: &str, cwd: &str, fallback: &str) -> Result<Log> {
    let file = File::open(path)?;
    let input: Box<dyn Read> = if path.extension().is_some_and(|v| v == "zst") {
        Box::new(zstd::Decoder::new(file)?)
    } else {
        Box::new(file)
    };
    let mut src = BufReader::with_capacity(256 * 1024, input);
    let mut codex = Codex {
        previous: None,
        model: model(fallback).into(),
    };
    let mut log = Log {
        project: project(cwd).into(),
        ..Log::default()
    };
    let mut rows = IndexMap::new();
    let marks: &[&[u8]] = if source == "codex" {
        &[b"\"session_meta\"", b"\"turn_context\"", b"\"token_count\""]
    } else {
        &[b"\"assistant\"", b"\"user\""]
    };
    let mut buf = Vec::with_capacity(4096);
    loop {
        buf.clear();
        // Inspect only the type prefix of a line. Multi-megabyte tool output can be
        // skipped directly in the buffered stream without allocating a line-sized Vec.
        let len = src.by_ref().take(240).read_until(b'\n', &mut buf)?;
        if len == 0 {
            break;
        }
        if !marks
            .iter()
            .any(|needle| memchr::memmem::find(&buf, needle).is_some())
        {
            if !buf.ends_with(b"\n") {
                src.skip_until(b'\n')?;
            }
            continue;
        }
        if !buf.ends_with(b"\n") {
            src.read_until(b'\n', &mut buf)?;
        }
        let event = match serde_json::from_slice::<Value>(&buf) {
            Ok(v) => v,
            Err(_) if !buf.ends_with(b"\n") => {
                log.note("partial");
                break;
            }
            Err(e) => return Err(e.into()),
        };
        if source == "codex" {
            codex.read(event, &mut log)?
        } else {
            claude(event, &mut log, &mut rows)?
        }
    }
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    if source == "claude" {
        if log.session.is_empty() {
            log.session = stem.to_string()
        }
        if path.components().any(|v| v.as_os_str() == "subagents") {
            log.session.push('/');
            log.session.push_str(&stem)
        }
        log.session = id(&log.session);
        log.calls = rows.into_values().collect()
    } else if log.session.is_empty() {
        log.session = id(&stem)
    }
    ensure!(log.session.len() == 32, "missing session ID");
    Ok(log)
}
