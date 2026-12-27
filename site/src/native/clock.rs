//! The visitor's own date and time.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub year: u32,
    /// `1` is January.
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    /// Minutes east of UTC.
    pub offset: i32,
    /// The day is from the address, and not today.
    pub asked: bool,
}

#[cfg(test)]
thread_local! {
    /// The day it is for a test. Without one there is no visitor.
    pub static TODAY: std::cell::Cell<Option<Moment>> = const { std::cell::Cell::new(None) };
}

impl Moment {
    /// New Year's Day of `year` in Munich, for tests to change.
    #[cfg(test)]
    pub fn noon(year: u32) -> Self {
        Self {
            year,
            month: 1,
            day: 1,
            hour: 12,
            minute: 0,
            offset: 60,
            asked: false,
        }
    }

    #[cfg(test)]
    pub fn now() -> Option<Self> {
        TODAY.get()
    }

    /// Now, where the visitor is. `?date=2026-12-31` shows the page as on that day.
    #[cfg(all(not(test), feature = "browser", target_arch = "wasm32"))]
    pub fn now() -> Option<Self> {
        let now = js_sys::Date::new_0();
        let moment = Self {
            year: now.get_full_year(),
            month: now.get_month() + 1,
            day: now.get_date(),
            hour: now.get_hours(),
            minute: now.get_minutes(),
            offset: -(now.get_timezone_offset() as i32),
            asked: false,
        };
        let asked = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .and_then(|query| asked_date(&query));
        Some(asked.map_or(moment, |(year, month, day)| Self {
            year,
            month,
            day,
            asked: true,
            ..moment
        }))
    }

    #[cfg(all(
        not(test),
        feature = "native",
        not(feature = "web"),
        not(target_arch = "wasm32")
    ))]
    pub fn now() -> Option<Self> {
        use chrono::{Datelike, Timelike};
        let now = chrono::Local::now();
        Some(Self {
            year: now.year().unsigned_abs(),
            month: now.month(),
            day: now.day(),
            hour: now.hour(),
            minute: now.minute(),
            offset: now.offset().local_minus_utc() / 60,
            asked: false,
        })
    }

    /// A page that is only rendered has no visitor, and must not show the day it was built on.
    #[cfg(all(
        not(test),
        not(any(
            all(feature = "browser", target_arch = "wasm32"),
            all(feature = "native", not(feature = "web"), not(target_arch = "wasm32"))
        ))
    ))]
    pub fn now() -> Option<Self> {
        None
    }
}

/// The `date` of a query string, if it is a day of the calendar.
#[cfg(any(test, all(feature = "browser", target_arch = "wasm32")))]
fn asked_date(query: &str) -> Option<(u32, u32, u32)> {
    let value = query
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("date="))?;
    let date = chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()?;
    use chrono::Datelike;
    Some((u32::try_from(date.year()).ok()?, date.month(), date.day()))
}

#[cfg(test)]
mod tests {
    use super::asked_date;

    #[test]
    fn a_page_can_be_asked_for_as_on_another_day() {
        assert_eq!(asked_date("?date=2026-12-31"), Some((2026, 12, 31)));
        assert_eq!(asked_date("?a=b&date=2028-02-29&c"), Some((2028, 2, 29)));
        for no in [
            "",
            "?",
            "?date=",
            "?date=2027-02-29",
            "?date=today",
            "?update=2026-12-31",
        ] {
            assert_eq!(asked_date(no), None, "{no}");
        }
    }
}
