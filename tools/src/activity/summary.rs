use super::{
    BTreeMap, Berlin, Context, DateTime, NaiveDate, Result, Utc, ensure,
    ledger::{Ledger, add_numbers, combine},
    local_day,
    wakatime::Report,
};
use chrono::{Days, SecondsFormat};
use portfolio::activity::{RANGES, Snapshot, Window};
use std::cmp::Reverse;
fn window(
    ledger: &Ledger,
    report: &Report,
    today: NaiveDate,
    duration: Option<u64>,
) -> Result<Window> {
    let ai = *ledger.days.keys().next().context("missing model calls")?;
    let time = *report.days.keys().next().context("missing WakaTime days")?;
    let from = duration.map_or(ai.min(time), |n| today - Days::new(n - 1));
    let mut w = Window {
        from,
        to: today,
        period: if duration.is_some() {
            "daily"
        } else {
            "monthly"
        }
        .into(),
        ..Default::default()
    };
    for d in from.iter_days().take_while(|d| *d <= today) {
        let key = if duration.is_some() {
            d.to_string()
        } else {
            d.format("%Y-%m").to_string()
        };
        if d >= ai || duration.is_some() {
            w.tokens.entry(key.clone()).or_default();
        }
        if let Some(rows) = ledger.days.get(&d) {
            w.ai_days += 1;
            for (slug, row) in rows {
                add_numbers(&mut w.usage, &row.counts);
                if !slug.is_empty() {
                    add_numbers(w.projects.entry(slug.clone()).or_default(), &row.counts)
                }
                combine(&mut w.models, &row.models);
                *w.tokens.entry(key.clone()).or_default() += row.counts[..4].iter().sum::<u64>();
            }
        }
        if d <= report.through && (d >= time || duration.is_some()) {
            w.time.entry(key.clone()).or_default();
        }
        if let Some(day) = report.days.get(&d) {
            w.time_days += u32::from(day.0 > 0);
            *w.time.entry(key).or_default() += day.0;
            w.seconds += day.0;
            combine(&mut w.categories, &day.3);
            combine(&mut w.languages, &day.2);
            for (slug, n) in &day.1 {
                w.projects.entry(slug.clone()).or_default()[6] += n;
            }
        }
    }
    for values in [&mut w.models, &mut w.categories, &mut w.languages] {
        values.sort_by_cached_key(|_, n| Reverse(*n))
    }
    Ok(w)
}
pub fn snapshot(ledger: &Ledger, time: &Report, now: DateTime<Utc>) -> Result<Snapshot> {
    let today = now.with_timezone(&Berlin).date_naive();
    ensure!(
        *ledger.days.keys().next_back().context("no AI data")? <= today && time.through <= today,
        "future dates in activity sources"
    );
    let mut sources = BTreeMap::new();
    for (k, &stamp) in &ledger.latest {
        sources.insert(k.clone(), local_day(stamp)?);
    }
    let mut windows = indexmap::IndexMap::new();
    for key in std::iter::once("all").chain(RANGES[..3].iter().map(|(k, _)| *k)) {
        windows.insert(
            key.to_string(),
            window(ledger, time, today, key.parse().ok())?,
        );
    }
    Ok(Snapshot {
        version: 1,
        collected: now.to_rfc3339_opts(SecondsFormat::Secs, false),
        sources,
        first_ai: *ledger.days.keys().next().unwrap(),
        first_time: *time.days.keys().next().context("no time data")?,
        last_time: time.through,
        dump_through: time.export_date,
        timeout: time.timeout,
        windows,
    })
}
