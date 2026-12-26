//! Ink stamps on the back of the badge: one for every tradition of the site somebody was here for.
use super::super::{
    memory,
    occasion::{Occasion, Tradition},
    *,
};
use nativeview::{
    interop::traits::{ReducedMotion, use_trait},
    modules::motion::{
        EasingCurve,
        value::{use_animated_signal, with_delay, with_timing},
    },
    reactive::untrack,
    tables::tables::WhiteSpace,
};

/// The badge has room for this many. The oldest ones make place.
const MOST: usize = 10;
/// The badge is on its back when the stamp comes down.
const TURNED_MS: u32 = 620;
const DOWN_MS: u32 = 170;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stamps {
    /// From the oldest to the newest.
    pub all: Vec<Occasion>,
    /// Whether the newest one is from this very visit.
    pub fresh: bool,
}

fn slug(tradition: Tradition) -> &'static str {
    match tradition {
        Tradition::NewYear => "new-year",
        Tradition::Carnival => "carnival",
        Tradition::PiDay => "pi",
        Tradition::AprilFools => "april",
        Tradition::Easter => "easter",
        Tradition::Oktoberfest => "oktoberfest",
        Tradition::ClockChange => "clock",
        Tradition::Halloween => "halloween",
        Tradition::SaintNicholas => "nicholas",
        Tradition::Advent => "advent",
    }
}

/// Picture and ink.
fn look(tradition: Tradition) -> (&'static str, u32) {
    match tradition {
        Tradition::NewYear => ("rocket", 0x2743c9),
        Tradition::Carnival => ("party-popper", 0xb0207a),
        Tradition::PiDay => ("pi", 0x0c6b6b),
        Tradition::AprilFools => ("apple", 0xb3261e),
        Tradition::Easter => ("egg", 0x2f7a22),
        Tradition::Oktoberfest => ("heart", 0xb3261e),
        Tradition::ClockChange => ("clock", 0x34305c),
        Tradition::Halloween => ("ghost", 0xb24a00),
        Tradition::SaintNicholas => ("gift", 0x9c1f1f),
        Tradition::Advent => ("flame", 0x186345),
    }
}

impl Stamps {
    /// Reads `new-year:2027,pi:2027`. What it does not know is left out.
    fn read(text: &str) -> Vec<Occasion> {
        let mut all: Vec<_> = text
            .split(',')
            .filter_map(|stamp| {
                let (name, year) = stamp.split_once(':')?;
                Some(Occasion {
                    year: year.parse().ok()?,
                    tradition: Tradition::ALL.into_iter().find(|&t| slug(t) == name)?,
                })
            })
            .collect();
        all.dedup();
        all
    }

    fn write(all: &[Occasion]) -> String {
        let stamps: Vec<_> = all
            .iter()
            .map(|o| format!("{}:{}", slug(o.tradition), o.year))
            .collect();
        stamps.join(",")
    }

    /// The stored stamps, with the one of `today` if it is not there yet.
    fn collect(stored: Option<&str>, today: Option<Occasion>) -> Self {
        let mut all = stored.map(Self::read).unwrap_or_default();
        let fresh = today.filter(|o| !all.contains(o));
        all.extend(fresh);
        all.drain(..all.len().saturating_sub(MOST));
        Self {
            all,
            fresh: fresh.is_some(),
        }
    }

    /// Stamps the badge for today. `asked` is a day from the address: it shows its stamp, but only
    /// somebody who was really here keeps it.
    pub fn today(today: Option<Occasion>, asked: bool) -> Self {
        let mut stamps = Self::collect(None, today);
        memory::update("stamps", |stored| {
            stamps = Self::collect(stored.as_deref(), today);
            if asked {
                stored.unwrap_or_default()
            } else {
                Self::write(&stamps.all)
            }
        });
        stamps
    }

    pub fn spoken(&self) -> String {
        let names: Vec<_> = self
            .all
            .iter()
            .map(|o| format!("{} {}", o.tradition.name(), o.year))
            .collect();
        match names.len() {
            0 => String::new(),
            1 => format!(", stamped for {}", names[0]),
            _ => format!(", stamps for {}", names.join(", ")),
        }
    }

    /// Side of one stamp, and how many are in a row. All fit between the date and the lines.
    fn layout(&self) -> (f32, usize) {
        match self.all.len() {
            ..=3 => (33., 3),
            4 => (27., 4),
            _ => (17., 5),
        }
    }

    pub fn view(&self) -> Node {
        let (side, columns) = self.layout();
        let last = self.all.len().saturating_sub(1);
        let rows = self
            .all
            .chunks(columns)
            .enumerate()
            .map(|(row, stamps)| {
                let stamps = stamps.iter().enumerate().map(|(column, &occasion)| {
                    let i = row * columns + column;
                    stamp(occasion, side, i, self.fresh && i == last)
                });
                node(super::super::row(1.)).children(stamps.collect::<Vec<_>>())
            })
            .collect::<Vec<_>>();
        node(col(0.)).children(rows).test_id("stamps")
    }
}

/// One stamp of `side` pixels. Nobody stamps quite straight.
fn stamp(occasion: Occasion, side: f32, i: usize, fresh: bool) -> Node {
    let (picture, ink) = look(occasion.tradition);
    let ink = rgb(ink);
    // Too small to read on a small stamp.
    let dated = side > 20.;
    let tilt = [-9., 7., -4., 11., -13.][(i + occasion.year as usize) % 5];
    // Not on the badge yet at 0, pressed onto it at 1.
    let down = (fresh && !untrack(use_trait::<ReducedMotion>)).then(|| {
        let press = with_timing(1., DOWN_MS, EasingCurve::EaseIn);
        use_animated_signal(0., with_delay(TURNED_MS, press))
    });
    Node::new()
        .style(move || {
            let p = down.map_or(1., |down| down.get());
            col(0.)
                .width_px(side)
                .height_px(side)
                .align_items(FlexAlign::Center)
                .justify_content(FlexJustify::Center)
                .border(side * 0.045, ink)
                .border_radius(999.)
                .rotate(tilt)
                .scale_xy(2.4 - 1.4 * p, 2.4 - 1.4 * p)
                .opacity(0.86 * p)
        })
        .children((
            icon(picture, side * if dated { 0.44 } else { 0.62 }, ink),
            dated.then(|| {
                Text(occasion.year.to_string()).style(
                    style(side * 0.19, 700, ink)
                        .font_family(MONO_FONT)
                        .line_height_ratio(1.)
                        .white_space(WhiteSpace::NoWrap),
                )
            }),
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Between the date and the lines of the pass.
    const ROOM: (f32, f32) = (114., 34.);

    fn on(tradition: Tradition, year: u32) -> Occasion {
        Occasion { year, tradition }
    }

    #[test]
    fn a_day_is_stamped_once() {
        let eve = on(Tradition::NewYear, 2027);
        let first = Stamps::collect(None, Some(eve));
        assert_eq!((first.all.as_slice(), first.fresh), (&[eve][..], true));
        let stored = Stamps::write(&first.all);
        assert_eq!(stored, "new-year:2027");
        let again = Stamps::collect(Some(&stored), Some(eve));
        assert_eq!((again.all, again.fresh), (vec![eve], false));
        let ordinary = Stamps::collect(Some(&stored), None);
        assert_eq!((ordinary.all, ordinary.fresh), (vec![eve], false));
        let next = Stamps::collect(Some(&stored), Some(on(Tradition::NewYear, 2028)));
        assert_eq!((next.all.len(), next.fresh), (2, true));
        assert_eq!(Stamps::collect(None, None), Stamps::default());
    }

    #[test]
    fn every_stamp_is_read_as_it_was_written() {
        let all = Tradition::ALL.map(|t| on(t, 2027));
        assert_eq!(Stamps::read(&Stamps::write(&all)), all);
        for t in Tradition::ALL {
            icon(look(t).0, 10., rgb(look(t).1));
        }
    }

    #[test]
    fn a_damaged_memory_loses_only_what_is_damaged() {
        let read = Stamps::read("pi:2027,,:,x:2027,pi,easter:soon,easter:2028,easter:2028");
        assert_eq!(
            read,
            [on(Tradition::PiDay, 2027), on(Tradition::Easter, 2028)]
        );
        assert!(Stamps::read("").is_empty());
    }

    #[test]
    fn the_newest_stamps_stay_and_fit_on_the_badge() {
        let mut stamps = Stamps::default();
        for year in 2027..2030 {
            for t in Tradition::ALL {
                stamps = Stamps::collect(Some(&Stamps::write(&stamps.all)), Some(on(t, year)));
                assert!(stamps.fresh && stamps.all.last() == Some(&on(t, year)));
                let (side, columns) = stamps.layout();
                let rows = stamps.all.len().div_ceil(columns);
                assert!(
                    columns as f32 * (side + 1.) <= ROOM.0,
                    "{}",
                    stamps.all.len()
                );
                assert!(rows as f32 * side <= ROOM.1, "{}", stamps.all.len());
            }
        }
        assert_eq!(stamps.all.len(), MOST);
    }

    #[test]
    fn stamps_are_read_out() {
        let read = |text| Stamps::collect(Some(text), None).spoken();
        assert_eq!(read(""), "");
        assert_eq!(read("pi:2027"), ", stamped for Pi Day 2027");
        assert_eq!(
            read("pi:2027,easter:2027"),
            ", stamps for Pi Day 2027, Easter 2027"
        );
    }
}
