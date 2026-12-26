//! Lead pouring on New Year's Day: the dot melts, falls into cold water and sets as a figure that
//! says something about the year. Everybody gets one figure a year.
mod figures;

use super::{super::*, Moment, layer, night};
use figures::{COUNT, Figure, MOST, Point, Stroke, figure};
use nativeview::{
    interop::traits::{ContainerSize, ReducedMotion, use_trait},
    modules::motion::{EasingCurve, FadeIn, FadeOut, NodeMotionExt, Presence, PresenceMode},
    reactive::untrack,
    tables::tables::{AriaLive, PointerEvents, TextAlign},
    view::LeafNode,
};
use nativeview_shader::{NodeShaderExt, ShaderUniforms, ShaderView};
use nativeview_shader_macros::include_shader;

// A page needs no other language than its own.
#[cfg(any(feature = "web", feature = "browser"))]
include_shader! {
    #[allow(dead_code)]
    struct Lead;
    path = "shaders/lead.wesl";
    targets = [glsl_es300];
}
#[cfg(not(any(feature = "web", feature = "browser")))]
include_shader! {
    #[allow(dead_code)]
    struct Lead;
    path = "shaders/lead.wesl";
    targets = [sksl, glsl_es300, msl, hlsl];
}

/// When the figure has its shape and its meaning can be read.
const READ_MS: u32 = 2_350;
/// Darker than for the rocket: here are words to read.
const DARK: f32 = 1.06;
/// The seconds at which it lies still and the steam is gone, for whoever wants no motion.
const STILL: f32 = 4.6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pour {
    /// Center and radius of the dot that melts.
    pub dot: (f32, f32, f32),
    figure: usize,
}

/// Where the picture is in the window, and the water in the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stage {
    left: f32,
    top: f32,
    width: f32,
    height: f32,
    /// Center of the figure, in the window.
    pool: Point,
    /// Side of its square.
    side: f32,
}

impl Stage {
    /// Only as large as what happens in it: every pixel of it is computed anew in every frame.
    fn new((x, y, _): (f32, f32, f32), (width, height): Point) -> Self {
        let side = (width * 0.76).min(height * 0.42).clamp(1., 340.);
        let pool = (width / 2., height * 0.4);
        let around = 70.;
        let left = (x - around).min(pool.0 - side * 1.1).max(0.);
        let top = (y - around).min(pool.1 - side * 1.1).max(0.);
        let right = (x + around).max(pool.0 + side * 1.1).min(width);
        let bottom = (y + around).max(pool.1 + side * 1.1).min(height);
        Self {
            left,
            top,
            width: (right - left).max(1.),
            height: (bottom - top).max(1.),
            pool,
            side,
        }
    }

    /// Where the words begin, below the figure.
    fn words(&self) -> f32 {
        self.pool.1 + self.side * 0.54
    }
}

/// A number in `0..1` nobody can foresee.
fn chance() -> f64 {
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    return js_sys::Math::random();
    #[cfg(not(all(feature = "browser", target_arch = "wasm32")))]
    {
        use std::hash::BuildHasher;
        let random = std::hash::RandomState::new().hash_one(0);
        (random >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The figure of `year` in `stored`, which looks like `2027:3`, or a new one.
fn figure_of(stored: Option<&str>, year: u32, chance: f64) -> usize {
    stored
        .and_then(|text| {
            let (of, figure) = text.split_once(':')?;
            (of.parse() == Ok(year)).then_some(())?;
            figure.parse().ok().filter(|&i| i < COUNT)
        })
        .unwrap_or((chance * COUNT as f64) as usize % COUNT)
}

impl Pour {
    /// Today's pour. Whoever only looks at the day through the address keeps nothing.
    pub fn new(dot: (f32, f32, f32), day: Moment) -> Self {
        let fresh = chance();
        let mut figure = figure_of(None, day.year, fresh);
        if !day.asked {
            memory::update("lead", |stored| {
                figure = figure_of(stored.as_deref(), day.year, fresh);
                format!("{}:{figure}", day.year)
            });
        }
        Self { dot, figure }
    }

    /// Everything the shader has to know, except the time.
    fn uniforms(&self, sky: Point) -> ShaderUniforms {
        let stage = Stage::new(self.dot, sky);
        let Figure { strokes, eye, .. } = figure(self.figure);
        let (x, y, radius) = self.dot;
        let ((eye_x, eye_y), eye) = eye.unwrap_or_default();
        let (pool_x, pool_y) = (stage.pool.0 - stage.left, stage.pool.1 - stage.top);
        let mut all = ShaderUniforms::new()
            .with_vec2("uSize", [stage.width, stage.height])
            .with_vec3("uDot", [x - stage.left, y - stage.top, radius])
            .with_vec3("uPool", [pool_x, pool_y, stage.side])
            .with_float("uSeed", self.figure as f32 * 3.7 + 1.)
            .with_vec3("uEye", [eye_x, eye_y, eye]);
        let none = Stroke::default();
        let stroke = |i: usize| strokes.get(i).unwrap_or(&none);
        for i in 0..MOST {
            let Stroke { from, to, .. } = stroke(i);
            all = all.with_vec4(format!("uS{i}"), [from.0, from.1, to.0, to.1]);
        }
        for i in 0..MOST / 2 {
            let (a, b) = (stroke(2 * i).radius, stroke(2 * i + 1).radius);
            all = all.with_vec4(format!("uR{i}"), [a.0, a.1, b.0, b.1]);
        }
        all
    }
}

impl Ui {
    /// The layer over the window in which the lead is poured. A press anywhere puts it away.
    pub fn lead(&self) -> impl View + use<> {
        let pour = self.state.sky.lead;
        let close = move || pour.set(None);
        let view = move || {
            let Some(poured) = untrack(|| pour.get()) else {
                return any(());
            };
            let calm = untrack(use_trait::<ReducedMotion>);
            let sky = || {
                let size = use_trait::<ContainerSize>();
                (size.width, size.height)
            };
            let stage = move || Stage::new(poured.dot, sky());
            let Figure { name, fortune, .. } = figure(poured.figure);
            let dark = Node::new()
                .style(layer().bg(night(DARK)).cursor(CursorKind::Pointer))
                .aria(
                    AriaProps::new()
                        .role(AriaRole::Button)
                        .label("Back to the page"),
                )
                .on_press(move |_| close())
                .test_id("lead-close")
                .entering(FadeIn::new().duration_ms(500));
            let metal = LeafNode::new()
                .aria(AriaProps::new().hidden(true))
                .style(move || {
                    let stage = stage();
                    TypedStyle::new()
                        .position_absolute()
                        .inset_left_px(stage.left)
                        .inset_top_px(stage.top)
                        .width_px(stage.width)
                        .height_px(stage.height)
                        .pointer_events(PointerEvents::None)
                })
                .shader(move || {
                    ShaderView::custom(Lead::source())
                        .uniforms(poured.uniforms(sky()))
                        .time_s(if calm { STILL } else { 0. })
                        .animate(!calm)
                })
                .test_id("lead");
            let words = Node::new()
                .style(move || {
                    col(8.)
                        .position_absolute()
                        .inset_left_px(0.)
                        .inset_top_px(stage().words())
                        .width_pct(100.)
                        .padding_x(24.)
                        .align_items(FlexAlign::Center)
                        .pointer_events(PointerEvents::None)
                })
                .aria(
                    AriaProps::new()
                        .role(AriaRole::Status)
                        .live(AriaLive::Polite),
                )
                .children((
                    text(name, 30., 620, rgb(0xf4f4f2)),
                    Text(fortune)
                        .style(style(18., 400, rgb(0xc9c9c6)).text_align(TextAlign::Center)),
                ))
                .test_id("fortune")
                .entering(
                    FadeIn::new()
                        .duration_ms(700)
                        .delay_ms(READ_MS)
                        .easing(EasingCurve::EaseOut),
                );
            let all = node(layer().z_index(20)).children((dark, metal, words));
            any(on_escape(all, close).exiting(FadeOut::new().duration_ms(400)))
        };
        let open = move || pour.with(Option::is_some);
        Presence::show(PresenceMode::Sync, open, view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKIES: [Point; 6] = [
        (320., 568.),
        (390., 844.),
        (844., 390.),
        (1280., 720.),
        (1440., 900.),
        (3840., 2160.),
    ];

    #[test]
    fn everything_happens_inside_the_picture_and_the_window() {
        for sky in SKIES {
            for dot in [
                (12., 60., 3.),
                (sky.0 * 0.6, 190., 6.),
                (sky.0 - 12., 90., 6.),
            ] {
                let s = Stage::new(dot, sky);
                assert!(s.left >= 0. && s.top >= 0., "{sky:?} {s:?}");
                assert!(s.left + s.width <= sky.0 && s.top + s.height <= sky.1);
                assert!((s.left..=s.left + s.width).contains(&dot.0), "{sky:?}");
                assert!((s.top..=s.top + s.height).contains(&dot.1), "{sky:?}");
                assert!(s.pool.0 - s.side / 2. >= s.left && s.pool.1 - s.side / 2. >= s.top);
                assert!(s.pool.1 + s.side / 2. <= s.words());
                // A name and two lines.
                assert!(s.words() + 100. <= sky.1, "{sky:?}: {}", s.words());
            }
        }
    }

    #[test]
    fn a_window_without_a_size_is_no_reason_to_fail() {
        let s = Stage::new((0., 0., 0.), (0., 0.));
        assert!(s.width >= 1. && s.height >= 1. && s.side >= 1.);
    }

    #[test]
    fn everybody_keeps_their_figure_for_a_year() {
        assert_eq!(figure_of(Some("2027:3"), 2027, 0.99), 3);
        assert_eq!(figure_of(Some("2027:3"), 2028, 0.), 0);
        for other in [
            None,
            Some(""),
            Some("2027"),
            Some("2027:9"),
            Some("2027:-1"),
            Some("x:3"),
        ] {
            assert_eq!(figure_of(other, 2027, 0.5), COUNT / 2, "{other:?}");
        }
    }

    #[test]
    fn every_figure_can_come() {
        let all: std::collections::BTreeSet<_> = (0..100)
            .map(|i| figure_of(None, 2027, i as f64 / 100.))
            .collect();
        assert_eq!(all.len(), COUNT);
        assert!(figure_of(None, 2027, 1.) < COUNT);
        assert!((0..1000).all(|_| (0. ..1.).contains(&chance())));
    }

    #[test]
    fn the_shader_gets_every_value_it_asks_for() {
        // The host sets the size of the picture and the time.
        let source = Lead::GLSL_ES300.unwrap();
        let asked: std::collections::BTreeSet<_> = source
            .lines()
            .filter_map(|line| {
                line.strip_prefix("uniform ")?
                    .trim_end_matches(';')
                    .split_once(' ')
            })
            .map(|(_, name)| name)
            .filter(|name| name.starts_with('u'))
            .collect();
        assert!(asked.len() > MOST, "{source}");
        for figure in 0..COUNT {
            let dot = (500., 190., 6.);
            let given = Pour { dot, figure }.uniforms((1280., 800.));
            assert_eq!(given.len(), asked.len());
            assert!(asked.iter().all(|name| given.get(name).is_some()));
        }
    }
}
