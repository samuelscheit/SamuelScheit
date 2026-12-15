use super::*;
use anyhow::{Context, ensure};
use chrono::{DateTime, Months};

pub fn day(s: &str) -> Result<NaiveDate> {
    let d = s.parse::<NaiveDate>()?;
    ensure!(d.to_string() == s, "date must be ISO YYYY-MM-DD");
    Ok(d)
}

pub fn months(since: NaiveDate, through: NaiveDate) -> Result<Vec<(String, NaiveDate, NaiveDate)>> {
    ensure!(
        since.year() >= 2008 && since <= through && through.year() < 10000,
        "invalid GitHub date range"
    );
    let mut start = since;
    let mut out = vec![];
    while start <= through {
        let next = start.with_day(1).unwrap() + Months::new(1);
        out.push((
            start.format("%Y-%m").to_string(),
            start,
            through.min(next.pred_opt().unwrap()),
        ));
        start = next;
    }
    Ok(out)
}
impl Github {
    pub fn validate(&self) -> Result<()> {
        let expected = months(self.since, self.through)?;
        ensure!(
            self.months.keys().eq(expected.iter().map(|v| &v.0)),
            "incomplete GitHub month series"
        );
        ensure!(
            self.years
                .keys()
                .copied()
                .eq(self.since.year()..=self.through.year()),
            "incomplete GitHub calendar"
        );
        for (&year, days) in &self.years {
            let last = if year == self.through.year() {
                self.through
            } else {
                NaiveDate::from_ymd_opt(year, 12, 31).unwrap()
            };
            ensure!(
                days.len() == last.ordinal() as usize && days.iter().all(|&n| n <= u32::MAX as u64),
                "invalid contribution year {year}"
            );
        }
        ensure!(
            self.months
                .values()
                .all(|m| m.commits.max(m.private) <= u32::MAX as u64),
            "invalid GitHub count"
        );
        Ok(())
    }
}
const MAX: u64 = (1 << 53) - 1;
fn sum<'a>(mut values: impl Iterator<Item = &'a u64>) -> Result<u64> {
    values.try_fold(0_u64, |acc, &v| {
        acc.checked_add(v)
            .filter(|n| *n <= MAX)
            .context("invalid activity count")
    })
}
impl Snapshot {
    pub fn validate(&self, projects: &BTreeMap<String, PublicProject>) -> Result<()> {
        let collected = DateTime::parse_from_rfc3339(&self.collected)?;
        ensure!(
            self.version == 1
                && collected.format("%Y-%m-%dT%H:%M:%S%:z").to_string() == self.collected
                && self.collected.ends_with("+00:00"),
            "invalid snapshot format"
        );
        ensure!(
            self.first_time <= self.dump_through
                && self.dump_through <= self.last_time
                && (1..=120).contains(&self.timeout),
            "invalid WakaTime range"
        );
        match (self.first_listening, self.last_listening) {
            (Some(first), Some(last)) => ensure!(first <= last, "invalid Spotify listening range"),
            (None, None) => {}
            _ => anyhow::bail!("incomplete Spotify listening range"),
        }
        ensure!(
            self.sources
                .keys()
                .all(|s| matches!(s.as_str(), "pi" | "codex" | "agy" | "claude")),
            "unknown usage source"
        );
        let labels = labels();
        let all = self.windows.get("all").context("missing overview")?;
        ensure!(
            self.windows.len() == RANGES.len() && all.from <= all.to,
            "invalid range count"
        );
        for (key, _) in RANGES {
            let w = self.windows.get(key).context("missing reporting range")?;
            let monthly = key == "all";
            ensure!(
                w.to == all.to
                    && w.period == if monthly { "monthly" } else { "daily" }
                    && (monthly || (w.to - w.from).num_days() + 1 == key.parse::<i64>()?),
                "invalid range {key}"
            );
            for k in w
                .time
                .keys()
                .chain(w.tokens.keys())
                .chain(w.listening.keys())
            {
                let date = if monthly {
                    day(&format!("{k}-01"))?
                } else {
                    day(k)?
                };
                ensure!(
                    date <= w.to
                        && date
                            >= if monthly {
                                w.from.with_day(1).unwrap()
                            } else {
                                w.from
                            },
                    "bucket outside range"
                );
            }
            ensure!(
                w.models
                    .keys()
                    .all(|m| m == "Other" || labels.models.iter().any(|(_, v)| v == m)),
                "unrecognized model"
            );
            ensure!(
                w.languages
                    .keys()
                    .all(|m| matches!(m.as_str(), "Other" | "Unassigned")
                        || labels.languages.contains(m)),
                "unrecognized language"
            );
            ensure!(
                w.categories
                    .keys()
                    .all(|m| m == "Other" || labels.categories.values().any(|v| v == m)),
                "unrecognized category"
            );
            let total = sum(w.usage[..4].iter())?;
            ensure!(
                w.usage.iter().all(|v| *v <= MAX)
                    && total == sum(w.models.values())?
                    && total == sum(w.tokens.values())?
                    && w.seconds == sum(w.time.values())?
                    && w.listening_seconds == sum(w.listening.values())?
                    && w.plays <= MAX
                    && sum(w.artists.values())? <= w.listening_seconds
                    && sum(w.devices.values())? <= w.listening_seconds,
                "inconsistent activity totals"
            );
            sum(w.languages.values())?;
            sum(w.categories.values())?;
            ensure!(
                w.projects.keys().all(|s| projects.contains_key(s)),
                "unreviewed project in public metrics"
            );
            for i in 0..6 {
                ensure!(
                    sum(w.projects.values().map(|m| &m[i]))? <= w.usage[i],
                    "project count exceeds overall figure"
                );
            }
            ensure!(
                w.projects.values().all(|p| p[6] <= MAX),
                "invalid tracked time"
            );
        }
        Ok(())
    }
}
impl Activity {
    pub fn validate(&self) -> Result<()> {
        self.snapshot.validate(&self.projects)?;
        self.github.validate()?;
        if let Some(t) = &self.personal.training {
            ensure!(
                t.from <= t.through
                    && t.activities > 0
                    && t.kilometres >= 0.0
                    && t.months.len() == t.through.month() as usize
                    && t.months.iter().all(|n| *n >= 0.0)
                    && (t.months.iter().sum::<f64>() - t.kilometres).abs()
                        <= 0.05 * (t.months.len() + 1) as f64,
                "invalid training summary"
            );
        }
        Ok(())
    }
}
