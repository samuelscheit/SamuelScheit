//! The visitor pass on the back of the badge, filled in the moment it is turned over.
use super::{
    super::{clock::Moment, memory, occasion::Occasion, *},
    stamps::Stamps,
};
use nativeview::{abi::Dimension, tables::tables::WhiteSpace};
use std::cell::OnceCell;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    pub at: Moment,
    /// How often this browser has opened the site.
    pub visit: Option<u32>,
    pub stamps: Stamps,
}

impl Pass {
    /// The visitor has arrived. The badge counts that also when nobody ever looks at its back.
    pub fn issue() {
        arrival();
    }

    /// The pass as it is now. The stamp of today comes down the first time somebody looks.
    pub fn now(looked: bool) -> Option<Self> {
        let at = Moment::now()?;
        let (visit, mut stamps) = arrival();
        stamps.fresh &= !looked;
        Some(Self { at, visit, stamps })
    }

    pub fn date(&self) -> String {
        let month = MONTHS[(self.at.month.clamp(1, 12) - 1) as usize];
        format!("{} {month}", self.at.day)
    }

    pub fn time(&self) -> String {
        format!("{:02}:{:02}", self.at.hour, self.at.minute)
    }

    pub fn zone(&self) -> String {
        let offset = self.at.offset;
        let sign = if offset < 0 { '−' } else { '+' };
        let (hours, minutes) = (offset.abs() / 60, offset.abs() % 60);
        match (hours, minutes) {
            (0, 0) => "UTC".to_owned(),
            (_, 0) => format!("UTC{sign}{hours}"),
            _ => format!("UTC{sign}{hours}:{minutes:02}"),
        }
    }

    fn rows(&self) -> Vec<(&'static str, String)> {
        let mut rows = vec![("Time", self.time()), ("Zone", self.zone())];
        rows.extend(self.visit.map(|n| ("Visit", format!("#{n}"))));
        rows
    }

    pub fn spoken(&self) -> String {
        let visit = self.visit.map_or(String::new(), |n| format!(", visit {n}"));
        format!(
            "Visitor pass, {}, {}{visit}{}",
            self.date(),
            self.time(),
            self.stamps.spoken()
        )
    }
}

/// What is only done once in a page load, however often it is asked: the visit is counted, and the
/// badge is stamped.
fn arrival() -> (Option<u32>, Stamps) {
    thread_local!(static ARRIVAL: OnceCell<(Option<u32>, Stamps)> = const { OnceCell::new() });
    ARRIVAL.with(|arrival| {
        arrival
            .get_or_init(|| {
                let visits = memory::update("visits", |before| {
                    let before = before.and_then(|n| n.parse::<u32>().ok()).unwrap_or(0);
                    before.saturating_add(1).to_string()
                });
                let asked = Moment::now().is_some_and(|now| now.asked);
                (
                    visits.and_then(|n| n.parse().ok()),
                    Stamps::today(Occasion::today(), asked),
                )
            })
            .clone()
    })
}

pub fn panel(pass: LocalSignal<Option<Pass>>) -> Node {
    let ink = rgb(0x18094a);
    let mono = move |size: f32| {
        style(size, 500, ink)
            .font_family(MONO_FONT)
            .white_space(WhiteSpace::NoWrap)
    };
    node(
        col(0.)
            .position_absolute()
            .inset_left(Dimension::Percent(9.3))
            .inset_right(Dimension::Percent(9.3))
            .inset_top(Dimension::Percent(29.7))
            .inset_bottom(Dimension::Percent(8.4))
            .padding_x(9.5)
            .padding_top(9.)
            .padding_bottom(7.),
    )
    .child(KeyedRemount::new(
        move || pass.get(),
        move |pass| {
            let Some(pass) = pass else {
                return any(node(TypedStyle::new()));
            };
            let rows = pass
                .rows()
                .into_iter()
                .map(|(name, value)| {
                    node(col(0.)).children((
                        line(rgba(0x18094a, 51)),
                        node(spread().height_px(16.))
                            .children((Text(name).style(mono(9.6)), Text(value).style(mono(9.6)))),
                    ))
                })
                .collect::<Vec<_>>();
            any(node(
                col(0.)
                    .height_pct(100.)
                    .justify_content(FlexJustify::SpaceBetween),
            )
            .children((
                node(col(3.)).children((
                    Text("VISITOR").style(mono(8.7).letter_spacing(0.9)),
                    Text(pass.date()).style(
                        style(30., 640, ink)
                            .letter_spacing(-1.6)
                            .line_height_ratio(1.)
                            .white_space(WhiteSpace::NoWrap),
                    ),
                )),
                pass.stamps.view(),
                node(col(0.)).children(rows),
            )))
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pass(offset: i32, visit: Option<u32>) -> Pass {
        let at = Moment {
            month: 12,
            day: 6,
            hour: 9,
            minute: 5,
            offset,
            ..Moment::noon(2026)
        };
        Pass {
            at,
            visit,
            stamps: Stamps::default(),
        }
    }

    #[test]
    fn writes_the_visit_down() {
        let p = pass(60, Some(3));
        assert_eq!((p.date().as_str(), p.time().as_str()), ("6 Dec", "09:05"));
        assert_eq!(p.rows().last(), Some(&("Visit", "#3".to_owned())));
        assert_eq!(p.spoken(), "Visitor pass, 6 Dec, 09:05, visit 3");
        assert_eq!(pass(60, None).rows().len(), 2, "no count without storage");
    }

    #[test]
    fn names_every_kind_of_time_zone() {
        for (offset, name) in [
            (0, "UTC"),
            (60, "UTC+1"),
            (330, "UTC+5:30"),
            (-210, "UTC−3:30"),
            (-480, "UTC−8"),
            (845, "UTC+14:05"),
        ] {
            assert_eq!(pass(offset, None).zone(), name);
        }
    }
}
