//! Single-pass WakaTime import. serde drops unknown fields (including paths and AI
//! counters) as it reads them, then we release the day's heartbeats before the next day.
use super::{
    BTreeMap, Context, NaiveDate, Path, PathBuf, Result, atomic, cache, ensure, labels, project,
};
use chrono::Days;
use portfolio::activity::{Counts, Labels};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{DeserializeSeed, Error, IgnoredAny, MapAccess, SeqAccess, Visitor},
};
use std::{
    fmt, fs,
    io::{BufRead, BufReader, Read},
    sync::LazyLock,
    time::Duration,
};

#[derive(Deserialize, Debug)]
pub struct Beat {
    pub time: f64,
    pub is_write: Option<bool>,
    pub project: Option<String>,
    pub language: Option<String>,
    pub category: Option<String>,
}
#[derive(Deserialize)]
struct Day {
    date: NaiveDate,
    heartbeats: Vec<Beat>,
}
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq, Eq)]
pub struct Time(pub u64, pub Counts, pub Counts, pub Counts);
impl Time {
    pub fn resolve(&self) -> Self {
        fn map_counts(src: &Counts, resolve: impl Fn(&str) -> &str) -> Counts {
            let mut out = Counts::new();
            for (k, &v) in src {
                let target = resolve(k);
                if v > 0 && !target.is_empty() {
                    *out.entry(target.to_owned()).or_default() += v;
                }
            }
            out
        }
        Self(
            self.0,
            map_counts(&self.1, |v| project(v)),
            map_counts(&self.2, language),
            map_counts(&self.3, category),
        )
    }
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Report {
    pub timeout: u16,
    pub through: NaiveDate,
    pub export_date: NaiveDate,
    pub days: BTreeMap<NaiveDate, Time>,
    pub stamp: String,
    #[serde(default)]
    pub raw: bool,
}
impl Report {
    pub fn resolve(mut self) -> Self {
        if !self.raw {
            return self;
        }
        for day in self.days.values_mut() {
            *day = day.resolve();
        }
        self.raw = false;
        self
    }
}
#[derive(Default, Deserialize)]
struct Settings {
    timeout: Option<u16>,
    timezone: Option<String>,
    writes_only: Option<bool>,
}
static LABELS: LazyLock<Labels> = LazyLock::new(labels);
fn language(k: &str) -> &str {
    match k {
        "" | "Unknown" | "Other" | "Other Language" | "Text" => "Unassigned",
        label if LABELS.languages.iter().any(|v| v == label) => label,
        _ => "Other",
    }
}
fn category(k: &str) -> &str {
    LABELS.categories.get(k).map_or("Other", String::as_str)
}
#[derive(Default)]
struct Timer {
    seconds: f64,
    projects: BTreeMap<String, f64>,
    languages: BTreeMap<String, f64>,
    categories: BTreeMap<String, f64>,
}
fn check(v: f64) -> Result<()> {
    ensure!(
        v.is_finite() && (0.0..=90001.).contains(&v),
        "invalid WakaTime duration"
    );
    Ok(())
}
impl Timer {
    fn finish(self) -> Result<Time> {
        check(self.seconds)?;
        fn round(map: BTreeMap<String, f64>) -> Result<Counts> {
            let mut out = Counts::new();
            for (k, v) in map {
                check(v)?;
                let n = v.round_ties_even() as u64;
                if n > 0 && !k.is_empty() {
                    out.insert(k, n);
                }
            }
            Ok(out)
        }
        Ok(Time(
            self.seconds.round_ties_even() as u64,
            round(self.projects)?,
            round(self.languages)?,
            round(self.categories)?,
        ))
    }
}
fn from_beats_raw(mut events: Vec<Beat>, timeout: u16, writes: bool) -> Result<Time> {
    if writes {
        events.retain(|b| b.is_write == Some(true))
    }
    ensure!(
        events.iter().all(|v| v.time.is_finite() && v.time >= 0.),
        "invalid WakaTime heartbeat"
    );
    events.sort_by(|a, b| a.time.total_cmp(&b.time));
    let mut timer = Timer::default();
    for pair in events.windows(2) {
        let first = &pair[0];
        let gap = pair[1].time - first.time;
        if gap <= 0. || gap > f64::from(timeout) * 60. {
            continue;
        }
        timer.seconds += gap;
        let proj = first.project.as_deref().unwrap_or_default();
        let lang = first
            .language
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("Unassigned");
        let kind = first
            .category
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("Other");
        *timer.projects.entry(proj.into()).or_default() += gap;
        *timer.languages.entry(lang.into()).or_default() += gap;
        *timer.categories.entry(kind.into()).or_default() += gap;
    }
    timer.finish()
}
#[cfg(test)]
pub fn from_beats(events: Vec<Beat>, timeout: u16, writes: bool) -> Result<Time> {
    Ok(from_beats_raw(events, timeout, writes)?.resolve())
}
struct DayStream {
    timeout: u16,
    writes: bool,
}
impl<'de> DeserializeSeed<'de> for DayStream {
    type Value = BTreeMap<NaiveDate, Time>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> std::result::Result<Self::Value, D::Error> {
        d.deserialize_seq(self)
    }
}
impl<'de> Visitor<'de> for DayStream {
    type Value = BTreeMap<NaiveDate, Time>;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an array of WakaTime days")
    }
    fn visit_seq<S: SeqAccess<'de>>(
        self,
        mut seq: S,
    ) -> std::result::Result<Self::Value, S::Error> {
        let mut out = BTreeMap::new();
        while let Some(day) = seq.next_element::<Day>()? {
            let time =
                from_beats_raw(day.heartbeats, self.timeout, self.writes).map_err(Error::custom)?;
            if out.insert(day.date, time).is_some() {
                return Err(Error::custom("duplicate day in WakaTime dump"));
            }
        }
        Ok(out)
    }
}
struct Dump;
impl<'de> Visitor<'de> for Dump {
    type Value = Report;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a WakaTime account dump")
    }
    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> std::result::Result<Report, M::Error> {
        let mut user = Settings::default();
        let mut result = None;
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "user" if result.is_none() => user = map.next_value()?,
                "days" if result.is_none() => {
                    let timeout = user.timeout.unwrap_or(15);
                    if !(1..=120).contains(&timeout)
                        || user.timezone.as_deref().unwrap_or("Europe/Berlin") != "Europe/Berlin"
                    {
                        return Err(Error::custom("check the WakaTime timeout and time zone"));
                    }
                    let days = map.next_value_seed(DayStream {
                        timeout,
                        writes: user.writes_only.unwrap_or(false),
                    })?;
                    let through = *days
                        .keys()
                        .next_back()
                        .ok_or_else(|| Error::custom("no WakaTime days"))?;
                    result = Some(Report {
                        timeout,
                        through,
                        export_date: through,
                        days,
                        stamp: String::new(),
                        raw: true,
                    });
                }
                "user" | "days" => return Err(Error::custom("unexpected WakaTime export order")),
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        result.ok_or_else(|| Error::custom("missing WakaTime days"))
    }
}
pub fn parse(input: impl Read) -> Result<Report> {
    let mut reader = BufReader::with_capacity(256 * 1024, input);
    if reader.fill_buf()?.starts_with(&[0xef, 0xbb, 0xbf]) {
        reader.consume(3);
    }
    let mut d = serde_json::Deserializer::from_reader(reader);
    let value = (&mut d).deserialize_map(Dump)?;
    d.end()?;
    Ok(value)
}
pub fn choose(home: &Path, provided: Option<&Path>) -> Result<Option<PathBuf>> {
    if let Some(path) = provided {
        let path = if let Ok(suffix) = path.strip_prefix("~") {
            home.join(suffix)
        } else {
            path.to_owned()
        };
        ensure!(path.is_file(), "WakaTime file not found");
        return Ok(Some(path));
    }
    let dir = home.join("Downloads");
    let entries = match fs::read_dir(dir) {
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
    let mut account = None;
    let mut files = vec![];
    for entry in entries {
        let file = entry?.path();
        let stem = file
            .file_stem()
            .and_then(|v| v.to_str())
            .unwrap_or_default();
        if !stem.starts_with("wakatime-")
            || file.extension().is_none_or(|v| v != "json")
            || !file.is_file()
        {
            continue;
        }
        let user = stem.split(" (").next().unwrap();
        ensure!(
            account.as_ref().is_none_or(|v: &String| v == user),
            "several WakaTime accounts found. Select one with --wakatime"
        );
        account = Some(user.to_string());
        files.push((fs::metadata(&file)?.modified()?, file));
    }
    Ok(files.into_iter().max().map(|(_, f)| f))
}

#[derive(Deserialize)]
pub struct Batch {
    data: Vec<Summary>,
}
#[derive(Deserialize)]
struct Summary {
    range: Range,
    grand_total: Seconds,
    projects: Vec<Seconds>,
    languages: Vec<Seconds>,
    categories: Vec<Seconds>,
}
#[derive(Deserialize)]
struct Range {
    date: NaiveDate,
}
#[derive(Deserialize)]
struct Seconds {
    name: Option<String>,
    total_seconds: f64,
}
impl Summary {
    fn time(self) -> Result<Time> {
        let mut t = Timer {
            seconds: self.grand_total.total_seconds,
            ..Default::default()
        };
        fn add(rows: Vec<Seconds>, map: &mut BTreeMap<String, f64>, empty: &str) -> Result<()> {
            for v in rows {
                check(v.total_seconds)?;
                let name = v.name.as_deref().filter(|s| !s.is_empty()).unwrap_or(empty);
                *map.entry(name.to_owned()).or_default() += v.total_seconds;
            }
            Ok(())
        }
        add(self.projects, &mut t.projects, "")?;
        add(self.languages, &mut t.languages, "Unassigned")?;
        add(self.categories, &mut t.categories, "Other")?;
        t.finish()
    }
}
pub fn supplement(
    mut base: Report,
    today: NaiveDate,
    mut request: impl FnMut(NaiveDate, NaiveDate) -> Result<Batch>,
) -> Result<Report> {
    let mut start = base.through;
    ensure!(start <= today, "future WakaTime range");
    while start <= today {
        let end = (start + Days::new(6)).min(today);
        let mut updated = BTreeMap::new();
        for row in request(start, end)?.data {
            let d = row.range.date;
            let time = if base.raw {
                row.time()?
            } else {
                row.time()?.resolve()
            };
            ensure!(
                (start..=end).contains(&d) && updated.insert(d, time).is_none(),
                "unexpected WakaTime day"
            );
        }
        ensure!(
            updated.len() as i64 == (end - start).num_days() + 1,
            "incomplete WakaTime response"
        );
        base.days.append(&mut updated);
        start = end + Days::new(1);
    }
    base.through = today;
    Ok(base)
}
fn oauth_token(data_dir: Option<&Path>) -> Option<String> {
    if let Ok(token) = std::env::var("WAKATIME_OAUTH_TOKEN")
        && !token.trim().is_empty()
    {
        return Some(token.trim().to_owned());
    }
    let path = data_dir?.join("wakatime-token");
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}
pub fn read(
    file: Option<&Path>,
    cache_file: &Path,
    data_dir: Option<&Path>,
    today: NaiveDate,
) -> Result<Report> {
    let mut report: Option<Report> = if cache_file.exists() {
        Some(serde_json::from_slice(&fs::read(cache_file)?)?)
    } else {
        None
    };
    if let Some(path) = file {
        let stamp = super::fingerprint(&serde_json::to_vec(&(
            "wakatime-raw-v1",
            cache::signature(path),
        ))?);
        if report.as_ref().is_none_or(|r| r.stamp != stamp) {
            let mut next = parse(fs::File::open(path)?)?;
            ensure!(next.through <= today, "WakaTime dump ends in the future");
            if let Some(previous) = &report {
                ensure!(
                    next.through >= previous.export_date
                        && next.days.keys().next() <= previous.days.keys().next(),
                    "older WakaTime export"
                );
                // Keep complete API-only days following the replacement export.
                if previous.raw {
                    for (&d, v) in previous.days.range((
                        std::ops::Bound::Excluded(next.through),
                        std::ops::Bound::Unbounded,
                    )) {
                        next.days.insert(d, v.clone());
                    }
                    next.through = next.through.max(previous.through);
                }
            }
            next.stamp = stamp;
            atomic(cache_file, serde_json::to_vec(&next)?)?;
            report = Some(next);
        }
    }
    let mut base = report.context("supply the WakaTime JSON dump with --wakatime")?;
    if let Some(token) = oauth_token(data_dir) {
        let agent = ureq::Agent::config_builder()
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(20)))
            .build()
            .new_agent();
        let result = supplement(base.clone(), today, |start, end| {
            let url = format!(
                "https://api.wakatime.com/api/v1/users/current/summaries?start={start}&end={end}&timezone=Europe%2FBerlin"
            );
            Ok(agent
                .get(url)
                .header("Authorization", format!("Bearer {token}"))
                .header("User-Agent", "samuelscheit.com/activity")
                .call()?
                .body_mut()
                .read_json::<Batch>()?)
        });
        if let Ok(next) = result {
            atomic(cache_file, serde_json::to_vec(&next)?)?;
            base = next
        } else {
            eprintln!("WakaTime refresh failed. Retaining last verified time totals.")
        }
    }
    Ok(base.resolve())
}
