//! Days on which one thing on the site is different.
mod calendar;
mod firework;
mod lead;

use super::{clock::Moment, *};
pub use calendar::{Occasion, Tradition};
use firework::{DURATION, Firework, LANDED, nightfall};
use lead::Pour;
use nativeview::{
    abi::Dimension,
    interop::traits::{ContainerSize, ReducedMotion, use_trait},
    modules::motion::{
        EasingCurve,
        value::{Repeat, use_animated_signal, with_repeat, with_timing},
    },
    reactive::untrack,
    tables::tables::PointerEvents,
    view::{LeafNode, Prop, table_value, use_frame_loop, use_node_rect, use_node_ref},
};
use nativeview_svg::SvgValue;

/// The smallest side of something a finger can hit.
const TOUCH: f32 = 44.;

/// What the dot does when it is pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    /// It flies up on New Year's Eve and writes the year into the sky.
    Rocket(u32),
    /// It melts on New Year's Day and says what the year brings.
    Lead(Moment),
}

impl Act {
    fn on(day: Moment) -> Option<Self> {
        match Occasion::of(day)? {
            Occasion {
                tradition: Tradition::NewYear,
                year,
            } if year > day.year => Some(Self::Rocket(year)),
            Occasion {
                tradition: Tradition::NewYear,
                ..
            } => Some(Self::Lead(day)),
            _ => None,
        }
    }

    fn label(self) -> String {
        match self {
            Self::Rocket(year) => format!("Light the rocket for {year}"),
            Self::Lead(day) => format!("Pour the lead for {}", day.year),
        }
    }
}

/// The dark that covers the page, from 0 to 1.
fn night(amount: f32) -> Color {
    Color::rgba(9, 11, 20, (amount * 226.) as u8)
}

/// Covers the whole of what it is in.
fn layer() -> TypedStyle {
    TypedStyle::new()
        .position_absolute()
        .inset_top_px(0.)
        .inset_left_px(0.)
        .width_pct(100.)
        .height_pct(100.)
}

/// What the dot has done so far, shared by the dot, the sky and the footer.
#[derive(Clone, Copy)]
pub struct Sky {
    firework: LocalSignal<Option<Firework>>,
    time: LocalSignal<f32>,
    lead: LocalSignal<Option<Pour>>,
    /// The year the footer shows.
    pub year: LocalSignal<u32>,
}

impl Sky {
    pub fn new() -> Self {
        Self {
            firework: LocalSignal::new(None),
            time: LocalSignal::new(0.),
            lead: LocalSignal::new(None),
            year: LocalSignal::new(crate::YEAR),
        }
    }

    /// True while a full-page occasion overlay (e.g. New Year's Day lead pour) is open.
    pub fn overlay_open(&self) -> bool {
        self.lead.with(Option::is_some)
    }

    fn is_empty(self) -> bool {
        self.firework.with(Option::is_none) && self.lead.with(Option::is_none)
    }

    /// Whether the dot is somewhere else.
    fn dot_is_away(self) -> bool {
        self.lead.with(Option::is_some)
            || self.firework.with(Option::is_some) && self.time.get() < LANDED
    }
}

impl Ui {
    /// The dot after the name. It is only a dot, except on New Year's.
    pub fn hero_dot(&self) -> Node {
        let ui = self.clone();
        let sky = self.state.sky;
        // The rendered page has no date: the visitor's own day is known once the page runs.
        let act = LocalSignal::new(None);
        nativeview::reactive::on_post_mount(move || {
            if let Some(now) = Moment::now() {
                sky.year.set_if_changed(sky.year.peek().max(now.year));
                act.set(Act::on(now));
            }
        });
        let place = use_node_ref();
        let rect = use_node_rect(place);
        let dot = self
            .title_dot(84., Some(62.), 48.)
            .node_ref(place)
            .child(KeyedRemount::new(
                move || act.get(),
                move |&today| match today {
                    Some(act) => any(ui.fuse(act, rect)),
                    None => any(node(TypedStyle::new())),
                },
            ));
        Node::new()
            .style(move || col(0.).opacity(if sky.dot_is_away() { 0. } else { 1. }))
            .child(dot)
    }

    /// A glow around the dot that asks for a click, and the button for it.
    fn fuse(
        &self,
        act: Act,
        rect: nativeview::reactive::ReadSignal<Option<nativeview::engine::LayoutRect>>,
    ) -> Node {
        let sky = self.state.sky;
        let blue = self.ink.blue;
        let pulse = use_animated_signal(
            0.,
            with_repeat(
                with_timing(1., 1_100, EasingCurve::EaseInOut),
                Repeat::Infinite,
                true,
            ),
        );
        let glow = Node::new().style(move || {
            let p = if sky.is_empty() { pulse.get() } else { 0. };
            layer()
                .border_radius(999.)
                .opacity(if sky.is_empty() { 1. } else { 0. })
                .box_shadows([nativeview::tables::tables::BoxShadow {
                    offset_x: 0.,
                    offset_y: 0.,
                    blur_radius: 8. + 14. * p,
                    spread_radius: 1. + 4. * p,
                    color: Color::rgba(blue.r, blue.g, blue.b, 150).into(),
                    inset: false,
                }])
        });
        let light = Node::new()
            .style(
                col(0.)
                    .position_absolute()
                    .inset_left(Dimension::Percent(50.))
                    .inset_top(Dimension::Percent(50.))
                    .margin_left(-TOUCH / 2.)
                    .margin_top(-TOUCH / 2.)
                    .width_px(TOUCH)
                    .height_px(TOUCH)
                    .cursor(CursorKind::Pointer),
            )
            .aria(AriaProps::new().role(AriaRole::Button).label(act.label()))
            .on_press(move |cx| {
                if !untrack(|| sky.is_empty()) {
                    return;
                }
                let press = (cx.event().x(), cx.event().y());
                let size = untrack(use_trait::<ContainerSize>);
                let (from, radius) = match rect.peek() {
                    Some(r) => ((r.x + r.width / 2., r.y + r.height / 2.), r.width / 2.),
                    None => (press, 5.),
                };
                match act {
                    Act::Rocket(year) => {
                        sky.time.set(0.);
                        sky.firework.set(Some(Firework {
                            from,
                            sky: (size.width, size.height),
                            radius,
                            year,
                            calm: untrack(use_trait::<ReducedMotion>),
                        }));
                        sky.year.set(year);
                    }
                    Act::Lead(day) => sky.lead.set(Some(Pour::new((from.0, from.1, radius), day))),
                }
            })
            .test_id("new-year");
        node(TypedStyle::new()).children((glow, light))
    }

    /// The layer over the whole window in which it flies.
    pub fn sky(&self) -> Node {
        let sky = self.state.sky;
        let frames = use_frame_loop(move |dt| {
            let t = sky.time.peek() + dt;
            sky.time.set(t);
            if t >= DURATION {
                sky.firework.set(None);
            }
            t < DURATION
        });
        nativeview::reactive::create_effect(move || {
            if sky.firework.with(Option::is_some) {
                frames.start();
            }
        });
        let layer = || layer().pointer_events(PointerEvents::None);
        node(layer().z_index(20)).child(Show::new(
            move || sky.firework.with(Option::is_some),
            move || {
                LeafNode::new()
                    .aria(AriaProps::new().hidden(true))
                    .style(move || layer().bg(nightfall(sky.time.get())))
                    .with(table_value::<SvgValue, _>(Prop::Derived(Box::new(
                        move || SvgValue {
                            picture: sky.firework.get().and_then(|f| f.picture(sky.time.get())),
                            tint: None,
                            mirror_directional: false,
                        },
                    ))))
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rocket_is_for_the_eve_and_the_lead_for_the_day() {
        let day = Moment::noon(2027);
        let on = |year, month, day| {
            Act::on(Moment {
                month,
                day,
                ..Moment::noon(year)
            })
        };
        assert_eq!(on(2026, 12, 31), Some(Act::Rocket(2027)));
        assert_eq!(on(2027, 1, 1), Some(Act::Lead(day)));
        for (month, day) in [(12, 30), (1, 2), (3, 14), (10, 31)] {
            assert_eq!(on(2027, month, day), None, "{month}-{day}");
        }
        assert_eq!(Act::Rocket(2027).label(), "Light the rocket for 2027");
        assert_eq!(Act::Lead(day).label(), "Pour the lead for 2027");
    }
}
