//! Days on which one thing on the site is different.
mod firework;

use super::{clock::Moment, *};
use firework::{DURATION, Firework, LANDED, night};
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Occasion {
    /// The dot after the name is a rocket that writes this year into the sky.
    NewYear(u32),
}

impl Occasion {
    pub fn of(day: Moment) -> Option<Self> {
        match (day.month, day.day) {
            (12, 31) => Some(Self::NewYear(day.year + 1)),
            (1, 1) => Some(Self::NewYear(day.year)),
            _ => None,
        }
    }

    pub fn today() -> Option<Self> {
        Moment::now().and_then(Self::of)
    }
}

/// What the rocket has done so far, shared by the dot, the sky and the footer.
#[derive(Clone, Copy)]
pub struct Sky {
    firework: LocalSignal<Option<Firework>>,
    time: LocalSignal<f32>,
    /// The year the footer shows.
    pub year: LocalSignal<u32>,
}

impl Sky {
    pub fn new() -> Self {
        Self {
            firework: LocalSignal::new(None),
            time: LocalSignal::new(0.),
            year: LocalSignal::new(crate::YEAR),
        }
    }

    fn is_empty(self) -> bool {
        self.firework.with(Option::is_none)
    }
}

impl Ui {
    /// The dot after the name. It is only a dot, except on New Year's.
    pub fn hero_dot(&self) -> Node {
        let ui = self.clone();
        let sky = self.state.sky;
        // The rendered page has no date: the visitor's own day is known once the page runs.
        let occasion = LocalSignal::new(None);
        nativeview::reactive::on_post_mount(move || {
            if let Some(now) = Moment::now() {
                sky.year.set_if_changed(sky.year.peek().max(now.year));
            }
            occasion.set(Occasion::today());
        });
        let place = use_node_ref();
        let rect = use_node_rect(place);
        let dot = self
            .title_dot(84., Some(62.), 48.)
            .node_ref(place)
            .child(KeyedRemount::new(
                move || occasion.get(),
                move |&today| match today {
                    Some(Occasion::NewYear(year)) => any(ui.fuse(year, rect)),
                    None => any(node(TypedStyle::new())),
                },
            ));
        Node::new()
            .style(move || {
                let away = !sky.is_empty() && sky.time.get() < LANDED;
                col(0.).opacity(if away { 0. } else { 1. })
            })
            .child(dot)
    }

    /// A glow around the dot that asks for a click, and the button that lights it.
    fn fuse(
        &self,
        year: u32,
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
            TypedStyle::new()
                .position_absolute()
                .inset_left_px(0.)
                .inset_top_px(0.)
                .width_pct(100.)
                .height_pct(100.)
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
            .aria(
                AriaProps::new()
                    .role(AriaRole::Button)
                    .label(format!("Light the rocket for {year}")),
            )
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
                sky.time.set(0.);
                sky.firework.set(Some(Firework {
                    from,
                    sky: (size.width, size.height),
                    radius,
                    year,
                    calm: untrack(use_trait::<ReducedMotion>),
                }));
                sky.year.set(year);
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
            if !sky.is_empty() {
                frames.start();
            }
        });
        let layer = || {
            TypedStyle::new()
                .position_absolute()
                .inset_top_px(0.)
                .inset_left_px(0.)
                .width_pct(100.)
                .height_pct(100.)
                .pointer_events(PointerEvents::None)
        };
        node(layer().z_index(20)).child(Show::new(
            move || !sky.is_empty(),
            move || {
                LeafNode::new()
                    .aria(AriaProps::new().hidden(true))
                    .style(move || layer().bg(night(sky.time.get())))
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
    fn new_year_is_the_eve_and_the_day() {
        let on = |year, month, day| {
            Occasion::of(Moment {
                year,
                month,
                day,
                hour: 0,
                minute: 0,
                offset: 60,
            })
        };
        assert_eq!(on(2026, 12, 31), Some(Occasion::NewYear(2027)));
        assert_eq!(on(2027, 1, 1), Some(Occasion::NewYear(2027)));
        for (month, day) in [(12, 30), (1, 2), (1, 31), (12, 1), (6, 15)] {
            assert_eq!(on(2026, month, day), None, "{month}-{day}");
        }
    }
}
