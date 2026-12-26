//! The days on which the site celebrates something, as they are kept in Munich.
use super::super::clock::Moment;
use chrono::{Datelike, Days, NaiveDate, Weekday};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tradition {
    NewYear,
    Carnival,
    PiDay,
    AprilFools,
    Easter,
    Oktoberfest,
    ClockChange,
    Halloween,
    SaintNicholas,
    Advent,
}

impl Tradition {
    pub const ALL: [Self; 10] = [
        Self::NewYear,
        Self::Carnival,
        Self::PiDay,
        Self::AprilFools,
        Self::Easter,
        Self::Oktoberfest,
        Self::ClockChange,
        Self::Halloween,
        Self::SaintNicholas,
        Self::Advent,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::NewYear => "New Year",
            Self::Carnival => "Carnival",
            Self::PiDay => "Pi Day",
            Self::AprilFools => "April Fools’ Day",
            Self::Easter => "Easter",
            Self::Oktoberfest => "Oktoberfest",
            Self::ClockChange => "Clock change",
            Self::Halloween => "Halloween",
            Self::SaintNicholas => "St Nicholas’ Day",
            Self::Advent => "Advent",
        }
    }
}

/// One celebration, and the year it belongs to: 31 December is already the new year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Occasion {
    pub year: u32,
    pub tradition: Tradition,
}

impl Occasion {
    /// What is celebrated on `day`. A single day comes before the weeks it falls into.
    pub fn of(day: Moment) -> Option<Self> {
        use Tradition::*;
        let date = NaiveDate::from_ymd_opt(i32::try_from(day.year).ok()?, day.month, day.day)?;
        let after_easter = (date - easter(date.year())?).num_days();
        let tradition = match (day.month, day.day) {
            (12, 31) | (1, 1) => NewYear,
            (3, 14) => PiDay,
            (4, 1) => AprilFools,
            (10, 31) => Halloween,
            (12, 6) => SaintNicholas,
            // The last Sunday of March and of October.
            (3 | 10, 25..) if date.weekday() == Weekday::Sun => ClockChange,
            // From the Thursday before Ash Wednesday to the day before it.
            _ if (-52..=-47).contains(&after_easter) => Carnival,
            // From Good Friday to Easter Monday.
            _ if (-2..=1).contains(&after_easter) => Easter,
            _ if is_oktoberfest(date) => Oktoberfest,
            _ if is_advent(date) => Advent,
            _ => return None,
        };
        Some(Self {
            year: day.year + u32::from(day.month == 12 && tradition == NewYear),
            tradition,
        })
    }

    pub fn today() -> Option<Self> {
        Moment::now().and_then(Self::of)
    }
}

/// Easter Sunday of the Gregorian calendar, after Meeus, Jones and Butcher.
fn easter(year: i32) -> Option<NaiveDate> {
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let n = h + l - 7 * m + 114;
    NaiveDate::from_ymd_opt(year, (n / 31) as u32, (n % 31 + 1) as u32)
}

/// The first `weekday` on or after a day of the year.
fn first(weekday: Weekday, year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    let from = NaiveDate::from_ymd_opt(year, month, day)?;
    from.checked_add_days(Days::new(u64::from(weekday.days_since(from.weekday()))))
}

/// From the Saturday after 15 September to the first Sunday in October, and at least to the 3rd.
fn is_oktoberfest(date: NaiveDate) -> bool {
    let year = date.year();
    let begins = first(Weekday::Sat, year, 9, 16);
    let ends = first(Weekday::Sun, year, 10, 1).max(NaiveDate::from_ymd_opt(year, 10, 3));
    begins.is_some_and(|d| d <= date) && ends.is_some_and(|d| date <= d)
}

/// From the fourth Sunday before Christmas to Christmas Eve.
fn is_advent(date: NaiveDate) -> bool {
    first(Weekday::Sun, date.year(), 11, 27).is_some_and(|d| d <= date)
        && (date.month(), date.day()) <= (12, 24)
}

#[cfg(test)]
mod tests {
    use super::{Tradition::*, *};

    fn on(year: u32, month: u32, day: u32) -> Option<Occasion> {
        Occasion::of(Moment {
            month,
            day,
            ..Moment::noon(year)
        })
    }

    /// The first and the last day of a tradition in a year, and how many days it has.
    fn days(year: u32, tradition: Tradition) -> Vec<(u32, u32)> {
        let all = (1..=12).flat_map(|month| (1..=31).map(move |day| (month, day)));
        all.filter(|&(m, d)| on(year, m, d).is_some_and(|o| o.tradition == tradition))
            .collect()
    }

    fn span(year: u32, tradition: Tradition) -> ((u32, u32), (u32, u32), usize) {
        let days = days(year, tradition);
        (days[0], days[days.len() - 1], days.len())
    }

    #[test]
    fn easter_is_right_in_every_kind_of_year() {
        for (year, month, day) in [
            (1961, 4, 2),
            (2000, 4, 23),
            (2024, 3, 31),
            (2026, 4, 5),
            (2027, 3, 28),
            (2038, 4, 25), // the latest possible date
            (2285, 3, 22), // the earliest
        ] {
            assert_eq!(easter(year), NaiveDate::from_ymd_opt(year, month, day));
        }
    }

    #[test]
    fn movable_feasts_fall_on_their_days() {
        // Thursday 4 February to Tuesday 9 February 2027.
        assert_eq!(span(2027, Carnival), ((2, 4), (2, 9), 6));
        assert_eq!(span(2026, Easter), ((4, 3), (4, 6), 4));
        assert_eq!(span(2026, Oktoberfest), ((9, 19), (10, 4), 16));
        assert_eq!(span(2026, ClockChange), ((3, 29), (10, 25), 2));
        assert_eq!(
            span(2026, Advent),
            ((11, 29), (12, 24), 25),
            "without 6 December"
        );
        assert_eq!(
            span(2022, Advent).0,
            (11, 27),
            "Christmas Eve is a Saturday"
        );
        assert_eq!(
            span(2023, Advent).0,
            (12, 3),
            "Christmas Eve is the fourth Sunday"
        );
    }

    #[test]
    fn oktoberfest_lasts_until_the_third_of_october() {
        // The first Sunday is the 1st, the 2nd, and the 7th.
        assert_eq!(span(2023, Oktoberfest), ((9, 16), (10, 3), 18));
        assert_eq!(span(2022, Oktoberfest), ((9, 17), (10, 3), 17));
        assert_eq!(span(2029, Oktoberfest), ((9, 22), (10, 7), 16));
    }

    #[test]
    fn a_single_day_comes_before_a_season() {
        let found = |y, m, d| on(y, m, d).map(|o| o.tradition);
        assert_eq!(found(2026, 12, 6), Some(SaintNicholas));
        assert_eq!(found(2026, 12, 7), Some(Advent));
        assert_eq!(found(2027, 10, 31), Some(Halloween), "also the last Sunday");
        assert_eq!(found(2027, 3, 28), Some(ClockChange), "also Easter Sunday");
        assert_eq!(found(2029, 4, 1), Some(AprilFools), "also Easter Sunday");
    }

    #[test]
    fn new_year_is_the_eve_and_the_day() {
        let new_year = |year| {
            Some(Occasion {
                year,
                tradition: NewYear,
            })
        };
        assert_eq!(on(2026, 12, 31), new_year(2027));
        assert_eq!(on(2027, 1, 1), new_year(2027));
    }

    #[test]
    fn most_days_are_ordinary_and_every_tradition_comes_every_year() {
        for (month, day) in [
            (12, 30),
            (1, 2),
            (12, 25),
            (12, 26),
            (6, 15),
            (2, 29),
            (2, 30),
        ] {
            assert_eq!(on(2026, month, day), None, "{month}-{day}");
        }
        for year in 2024..2100 {
            for tradition in Tradition::ALL {
                assert!(!days(year, tradition).is_empty(), "{tradition:?} {year}");
            }
        }
    }
}
