use super::*;
use chrono::DateTime;
use chrono_tz::Europe::Berlin;
pub fn digits(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',')
        }
        out.push(c)
    }
    out
}
pub fn rounded(n: f64, places: i32) -> String {
    let scale = 10f64.powi(places);
    ((n * scale).round() / scale).to_string()
}
pub fn short(n: u64) -> String {
    if n < 1000 {
        return n.to_string();
    }
    for (scale, suffix) in [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "K")] {
        let units = n as f64 / scale;
        if units >= 0.9995 {
            let places = if units < 10.0 {
                2
            } else if units < 100.0 {
                1
            } else {
                0
            };
            return format!("{}{suffix}", rounded(units, places));
        }
    }
    n.to_string()
}
pub fn hours(seconds: u64, precise: bool) -> String {
    let minutes = seconds / 60 + u64::from(seconds % 60 >= 30);
    match minutes {
        0 if seconds > 0 => "<1 min".into(),
        0..60 => format!("{minutes} min"),
        _ if precise && !minutes.is_multiple_of(60) => {
            format!("{} h {} min", digits(minutes / 60), minutes % 60)
        }
        _ => format!(
            "{} h",
            digits((minutes + if precise { 0 } else { 30 }) / 60)
        ),
    }
}
pub fn tokens(a: &[u64]) -> u64 {
    a[..4].iter().sum()
}
pub fn percent(n: u64, of: u64) -> String {
    if of == 0 {
        "0%".into()
    } else {
        format!("{:.1}%", 100.0 * n as f64 / of as f64)
    }
}
pub fn date(day: NaiveDate) -> String {
    day.format("%-d %b %Y")
        .to_string()
        .replace(" Sep ", " Sept ")
}
pub fn month(day: NaiveDate) -> String {
    day.format("%b %Y").to_string().replace("Sep ", "Sept ")
}
pub fn key_date(key: &str) -> NaiveDate {
    if key.len() == 7 {
        day(&format!("{key}-01"))
    } else {
        day(key)
    }
    .expect("validated activity bucket")
}
pub fn bucket(key: &str) -> String {
    if key.len() == 7 {
        month(key_date(key))
    } else {
        date(key_date(key))
    }
}
pub fn axis_label(key: &str) -> String {
    key_date(key)
        .format(if key.len() == 7 { "%b ’%y" } else { "%-d %b" })
        .to_string()
        .replace("Sep", "Sept")
}
pub fn range(from: NaiveDate, to: NaiveDate) -> String {
    if from > to {
        return "No coverage".into();
    }
    if from == to {
        return date(to);
    }
    let start = if from.year() == to.year() {
        from.format("%-d %b").to_string().replace("Sep", "Sept")
    } else {
        date(from)
    };
    format!("{start} – {}", date(to))
}
pub fn stamp(value: &str) -> String {
    let dt = DateTime::parse_from_rfc3339(value)
        .unwrap()
        .with_timezone(&Berlin);
    format!("{}, {}", date(dt.date_naive()), dt.format("%H:%M"))
}
pub fn top_shares(values: &Counts, max: usize) -> (Vec<(&str, u64)>, u64) {
    let mut items: Vec<_> = values
        .iter()
        .filter(|(_, n)| **n != 0)
        .map(|(k, n)| (k.as_str(), *n))
        .collect();
    items.sort_by_key(|v| std::cmp::Reverse(v.1));
    let total = items.iter().map(|v| v.1).sum::<u64>();
    let top = if items.len() > max {
        max.saturating_sub(1)
    } else {
        max
    };
    items.retain(|(k, _)| *k != "Other");
    items.truncate(top);
    let rest = total - items.iter().map(|v| v.1).sum::<u64>();
    if rest > 0 {
        items.push(("Other", rest))
    }
    (items, total)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundary_units() {
        for (n, v) in [
            (0, "0"),
            (999, "999"),
            (1000, "1K"),
            (999500, "1M"),
            (336529044321, "337B"),
        ] {
            assert_eq!(short(n), v)
        }
        for (n, v) in [
            (0, "0 min"),
            (1, "<1 min"),
            (30, "1 min"),
            (3570, "1 h"),
            (3700, "1 h 2 min"),
        ] {
            assert_eq!(hours(n, true), v)
        }
        assert_eq!(stamp("2026-03-29T01:00:00+00:00"), "29 Mar 2026, 03:00");
    }
}
