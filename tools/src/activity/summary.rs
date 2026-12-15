use super::{
    BTreeMap, Berlin, Context, DateTime, NaiveDate, Result, Utc, ensure,
    ledger::{Ledger, add_numbers, combine},
    local_day, spotify,
    wakatime::Report,
};
use chrono::{Days, SecondsFormat};
use portfolio::activity::{Counts, RANGES, Snapshot, Window};
use std::cmp::Reverse;

fn cap_counts(mut counts: Counts, max: usize) -> Counts {
    counts.sort_by_cached_key(|_, n| Reverse(*n));
    if counts.len() <= max {
        return counts;
    }
    let mut out = Counts::new();
    let mut other = 0u64;
    for (i, (k, v)) in counts.into_iter().enumerate() {
        if i + 1 < max && k != "Other" {
            out.insert(k, v);
        } else {
            other += v;
        }
    }
    if other > 0 {
        *out.entry("Other".into()).or_default() += other;
    }
    out
}

fn window(
    ledger: &Ledger,
    report: &Report,
    listening: Option<&spotify::Report>,
    today: NaiveDate,
    duration: Option<u64>,
) -> Result<Window> {
    let ai = *ledger.days.keys().next().context("missing model calls")?;
    let time = *report.days.keys().next().context("missing WakaTime days")?;
    let first_listen = listening.and_then(|l| l.days.keys().next().copied());
    let last_listen = listening.and_then(|l| l.days.keys().next_back().copied());
    let earliest = first_listen.map_or(ai.min(time), |l| ai.min(time).min(l));
    let from = duration.map_or(earliest, |n| today - Days::new(n - 1));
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
            *w.time.entry(key.clone()).or_default() += day.0;
            w.seconds += day.0;
            combine(&mut w.categories, &day.3);
            combine(&mut w.languages, &day.2);
            for (slug, n) in &day.1 {
                w.projects.entry(slug.clone()).or_default()[6] += n;
            }
        }
        if let (Some(l_report), Some(l_first), Some(l_last)) =
            (listening, first_listen, last_listen)
        {
            if d <= l_last && (d >= l_first || duration.is_some()) {
                w.listening.entry(key.clone()).or_default();
            }
            if let Some(day) = l_report.days.get(&d) {
                w.listening_days += u32::from(day.seconds > 0);
                *w.listening.entry(key).or_default() += day.seconds;
                w.listening_seconds += day.seconds;
                w.plays += day.plays;
                combine(&mut w.artists, &day.artists);
                combine(&mut w.devices, &day.devices);
            }
        }
    }
    for values in [
        &mut w.models,
        &mut w.categories,
        &mut w.languages,
        &mut w.devices,
    ] {
        values.sort_by_cached_key(|_, n| Reverse(*n))
    }
    w.artists = cap_counts(w.artists, 12);
    Ok(w)
}
pub fn snapshot(
    ledger: &Ledger,
    time: &Report,
    listening: Option<&spotify::Report>,
    now: DateTime<Utc>,
) -> Result<Snapshot> {
    let today = now.with_timezone(&Berlin).date_naive();
    ensure!(
        *ledger.days.keys().next_back().context("no AI data")? <= today && time.through <= today,
        "future dates in activity sources"
    );
    let first_listening = listening.and_then(|l| l.days.keys().next().copied());
    let last_listening = listening.and_then(|l| l.days.keys().next_back().copied());
    if let Some(last) = last_listening {
        ensure!(last <= today, "future dates in Spotify listening data");
    }
    let mut sources = BTreeMap::new();
    for (k, &stamp) in &ledger.latest {
        sources.insert(k.clone(), local_day(stamp)?);
    }
    let mut windows = indexmap::IndexMap::new();
    for key in std::iter::once("all").chain(RANGES[..3].iter().map(|(k, _)| *k)) {
        windows.insert(
            key.to_string(),
            window(ledger, time, listening, today, key.parse().ok())?,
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
        first_listening,
        last_listening,
        now_playing: listening.and_then(|l| l.now_playing.clone()),
        windows,
    })
}
