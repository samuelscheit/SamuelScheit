//! Interactive Respond icon: poke the graphite icon or red notification pill and colored
//! message bubbles from different messaging apps burst out in spring arcs, hover briefly,
//! then swoop back in and merge into Respond's single unified inbox.

use super::*;
use ::nativeview::{
    abi::{Dimension, InteractionEvent},
    physics::{SpringSpec, SpringState},
    tables::{
        TouchAction,
        tables::{AriaTriState, PointerEvents, UserSelect},
    },
    view::{EventCx, FrameLoop, NodeRef, use_frame_loop, use_node_rect, use_node_ref},
};
use std::cell::{Cell, RefCell};

const BODY: Part = Part::new(
    "/media/art/respond-body.webp",
    0.15000,
    0.17037,
    0.70556,
    0.66296,
);
const BADGE: Part = Part::new(
    "/media/art/respond-badge.webp",
    0.67593,
    0.20000,
    0.20926,
    0.17593,
);
const ICON_CENTER: (f32, f32) = (0.48814, 0.48245);

const BUBBLE_COUNT: usize = 6;
const POP_END: f32 = 0.64;
const MERGE_END: f32 = 1.18;

#[derive(Clone, Copy)]
struct AppBubbleSpec {
    short: &'static str,
    bg: Color,
    fg: Color,
    /// Outward landing offset in normalized studio-frame coordinates from `ICON_CENTER`.
    out: (f32, f32),
    /// Slight curved control-point bias during return merge.
    curve: (f32, f32),
    delay: f32,
}

const APPS: [AppBubbleSpec; BUBBLE_COUNT] = [
    AppBubbleSpec {
        short: "WA",
        bg: Color::rgb(0x25, 0xd3, 0x66),
        fg: Color::rgb(0xff, 0xff, 0xff),
        out: (-0.49, -0.22),
        curve: (-0.28, -0.42),
        delay: 0.00,
    },
    AppBubbleSpec {
        short: "TG",
        bg: Color::rgb(0x26, 0xa5, 0xe4),
        fg: Color::rgb(0xff, 0xff, 0xff),
        out: (-0.21, -0.34),
        curve: (0.06, -0.40),
        delay: 0.04,
    },
    AppBubbleSpec {
        short: "SG",
        bg: Color::rgb(0x3a, 0x76, 0xf0),
        fg: Color::rgb(0xff, 0xff, 0xff),
        out: (0.04, -0.41),
        curve: (0.28, -0.32),
        delay: 0.08,
    },
    AppBubbleSpec {
        short: "iM",
        bg: Color::rgb(0x34, 0xc7, 0x59),
        fg: Color::rgb(0xff, 0xff, 0xff),
        out: (-0.52, 0.07),
        curve: (-0.40, 0.28),
        delay: 0.05,
    },
    AppBubbleSpec {
        short: "DC",
        bg: Color::rgb(0x58, 0x65, 0xf2),
        fg: Color::rgb(0xff, 0xff, 0xff),
        out: (-0.36, 0.28),
        curve: (-0.12, 0.34),
        delay: 0.10,
    },
    AppBubbleSpec {
        short: "EM",
        bg: Color::rgb(0xff, 0x95, 0x00),
        fg: Color::rgb(0xff, 0xff, 0xff),
        out: (0.26, -0.35),
        curve: (0.38, -0.08),
        delay: 0.12,
    },
];

#[derive(Clone, Copy, Debug)]
struct BubbleState {
    age: f32,
    active: bool,
    merged_notified: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BubblePose {
    pub dx: f32,
    pub dy: f32,
    pub scale: f32,
    pub opacity: f32,
    pub rotate_deg: f32,
}

impl BubblePose {
    const HIDDEN: Self = Self {
        dx: 0.,
        dy: 0.,
        scale: 0.2,
        opacity: 0.,
        rotate_deg: 0.,
    };
}

/// Pure physics & animation state machine for the Respond icon.
#[derive(Clone, Copy, Debug)]
pub struct RespondModel {
    icon_scale: SpringState,
    tilt_x: SpringState,
    tilt_y: SpringState,
    badge_y: SpringState,
    badge_scale: SpringState,
    bubbles: [BubbleState; BUBBLE_COUNT],
    calm_open: bool,
    merged: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RespondPose {
    pub icon_scale: f32,
    pub tilt_x_deg: f32,
    pub tilt_y_deg: f32,
    pub badge_dy: f32,
    pub badge_scale: f32,
    pub bubbles: [BubblePose; BUBBLE_COUNT],
    pub active_bubbles: usize,
    pub merged: u32,
}

fn icon_spring() -> SpringSpec {
    SpringSpec::new(420., 18., 1.).with_rest_thresholds(0.002, 0.01)
}

fn badge_spring() -> SpringSpec {
    SpringSpec::new(340., 14., 1.).with_rest_thresholds(0.002, 0.01)
}

impl Default for RespondModel {
    fn default() -> Self {
        Self::new()
    }
}

impl RespondModel {
    pub fn new() -> Self {
        Self {
            icon_scale: SpringState::settled(1.),
            tilt_x: SpringState::settled(0.),
            tilt_y: SpringState::settled(0.),
            badge_y: SpringState::settled(0.),
            badge_scale: SpringState::settled(1.),
            bubbles: [BubbleState {
                age: 0.,
                active: false,
                merged_notified: false,
            }; BUBBLE_COUNT],
            calm_open: false,
            merged: 0,
        }
    }

    /// Poke the icon at normalized offset `(nx, ny)` in `[-1..1]`.
    pub fn poke(&mut self, nx: f32, ny: f32, instant: bool) {
        if instant {
            self.calm_open = !self.calm_open;
            if !self.calm_open {
                self.merged = self.merged.wrapping_add(BUBBLE_COUNT as u32);
            }
            for b in &mut self.bubbles {
                b.active = self.calm_open;
                b.age = if self.calm_open { 0.45 } else { 0. };
                b.merged_notified = false;
            }
            return;
        }
        self.icon_scale.value = (self.icon_scale.value - 0.08).max(0.86);
        self.icon_scale.velocity = -1.6;
        self.tilt_y.velocity += (nx.clamp(-1., 1.)) * 180.;
        self.tilt_x.velocity += (-ny.clamp(-1., 1.)) * 180.;
        self.badge_y.velocity -= 180.;
        self.badge_scale.velocity += 2.6;

        for (i, b) in self.bubbles.iter_mut().enumerate() {
            b.active = true;
            b.age = -APPS[i].delay;
            b.merged_notified = false;
        }
    }

    pub fn step(&mut self, dt: f32, instant: bool) -> bool {
        let dt = dt.clamp(0.001, 0.05);
        let is = icon_spring();
        let bs = badge_spring();
        let mut active = false;

        if !self.icon_scale.step_or_snap(&is, dt, instant) {
            active = true;
        }
        if !self.tilt_x.step_or_snap(&is, dt, instant) {
            active = true;
        }
        if !self.tilt_y.step_or_snap(&is, dt, instant) {
            active = true;
        }
        if !self.badge_y.step_or_snap(&bs, dt, instant) {
            active = true;
        }
        if !self.badge_scale.step_or_snap(&bs, dt, instant) {
            active = true;
        }

        if !instant {
            for b in &mut self.bubbles {
                if !b.active {
                    continue;
                }
                b.age += dt;
                if b.age >= MERGE_END {
                    b.active = false;
                    if !b.merged_notified {
                        b.merged_notified = true;
                        self.merged = self.merged.wrapping_add(1);
                        self.icon_scale.velocity += 0.9;
                        self.badge_scale.velocity += 1.4;
                        self.badge_y.velocity -= 48.;
                    }
                } else {
                    active = true;
                }
            }
        }
        active
    }

    pub fn pose(&self) -> RespondPose {
        let mut bubbles = [BubblePose::HIDDEN; BUBBLE_COUNT];
        let mut active_bubbles = 0;
        for (i, b) in self.bubbles.iter().enumerate() {
            if !b.active || b.age < 0. {
                continue;
            }
            active_bubbles += 1;
            let spec = APPS[i];
            let t = b.age;
            if t < POP_END {
                // Springy pop-out overshoot curve.
                let u = (t / 0.30).min(1.);
                let ease = 1. - (1. - u).powi(3);
                let overshoot = if u < 1. {
                    (u * std::f32::consts::PI).sin() * 0.14
                } else {
                    ((t - 0.30) * 6.5 + i as f32).sin() * 0.025
                };
                let reach = ease + overshoot;
                bubbles[i] = BubblePose {
                    dx: spec.out.0 * reach,
                    dy: spec.out.1 * reach,
                    scale: 0.32 + 0.68 * ease + overshoot * 0.4,
                    opacity: (u * 3.2).min(1.),
                    rotate_deg: spec.out.0 * 14. * (1. - u * 0.5),
                };
            } else {
                // Smooth quadratic bezier swoop back into the unified Respond icon.
                let u = ((t - POP_END) / (MERGE_END - POP_END)).clamp(0., 1.);
                let m = u * u * (3. - 2. * u);
                let inv = 1. - m;
                let dx = inv * inv * spec.out.0 + 2. * inv * m * spec.curve.0;
                let dy = inv * inv * spec.out.1 + 2. * inv * m * spec.curve.1;
                bubbles[i] = BubblePose {
                    dx,
                    dy,
                    scale: (1. - m * 0.78).max(0.18),
                    opacity: (1. - ((m - 0.55).max(0.) / 0.45)).clamp(0., 1.),
                    rotate_deg: -spec.out.0 * 24. * m,
                };
            }
        }
        RespondPose {
            icon_scale: self.icon_scale.value.clamp(0.82, 1.15),
            tilt_x_deg: self.tilt_x.value.clamp(-18., 18.),
            tilt_y_deg: self.tilt_y.value.clamp(-18., 18.),
            badge_dy: self.badge_y.value,
            badge_scale: self.badge_scale.value.clamp(0.8, 1.35),
            bubbles,
            active_bubbles,
            merged: self.merged,
        }
    }
}

#[derive(Clone)]
struct RespondState {
    model: Rc<RefCell<RespondModel>>,
    pose: LocalSignal<RespondPose>,
    frames: FrameLoop,
    /// Last primary `PointerDown` hit offset in `[-1..1]` so `on_press` tilts accurately without
    /// firing on scroll-starts or double-firing on long presses.
    last_hit: Rc<Cell<Option<(f32, f32)>>>,
    stage: NodeRef,
    rect: ::nativeview::reactive::ReadSignal<Option<::nativeview::engine::LayoutRect>>,
}

impl RespondState {
    fn new() -> Self {
        let model = Rc::new(RefCell::new(RespondModel::new()));
        let pose = LocalSignal::new(model.borrow().pose());
        let moved = Rc::clone(&model);
        let frames = use_frame_loop(move |dt| {
            let mut m = moved.borrow_mut();
            let goes = m.step(dt, calm());
            pose.set_if_changed(m.pose());
            goes
        });
        let stage = use_node_ref();
        Self {
            model,
            pose,
            frames,
            last_hit: Rc::default(),
            stage,
            rect: use_node_rect(stage),
        }
    }

    fn poke(&self, nx: f32, ny: f32) {
        let instant = calm();
        let mut m = self.model.borrow_mut();
        m.poke(nx, ny, instant);
        self.pose.set_if_changed(m.pose());
        drop(m);
        if !instant {
            self.frames.start();
        }
    }

    fn record_down(&self, cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        if cx.event().pointer_button() != 0 {
            return;
        }
        let hit = match (cx.event().target_norm_x(), cx.event().target_norm_y()) {
            (Some(x), Some(y)) => ((x - 0.5) * 2., (y - 0.5) * 2.),
            _ => (0.2, -0.2),
        };
        self.last_hit.set(Some(hit));
    }

    fn press(&self) {
        let (nx, ny) = self.last_hit.take().unwrap_or((0.25, -0.25));
        self.poke(nx, ny);
    }
}

impl Ui {
    /// Homepage Respond card with pokeable 3D icon and merging multi-app bubbles.
    pub fn with_respond(&self, card: Node, place: TypedStyle) -> Node {
        let art_box = col(0.)
            .position_absolute()
            .width_pct(78.)
            .height_pct(74.)
            .inset_right(Dimension::Percent(-9.))
            .inset_bottom(Dimension::Percent(-8.))
            .at_with(MediaQuery::compact(), |m| m.width_pct(60.))
            .drop_shadow(2., 16., 13., rgba(0x905307, 74));
        let stage = self.respond_stage(art_box, Placement::Card);
        card_stage(card, place, stage)
    }

    /// Story-hero interactive Respond icon.
    pub fn respond_hero(&self) -> Node {
        let art_box = col(0.)
            .position_relative()
            .width_pct(90.)
            .height_pct(88.)
            .drop_shadow(2., 16., 13., rgba(0x905307, 74));
        self.respond_stage(art_box, Placement::Hero)
    }

    fn respond_stage(&self, art_box: TypedStyle, placement: Placement) -> Node {
        let rs = RespondState::new();
        let pose = rs.pose;
        let rect = rs.rect;

        // Multi-app bubbles bursting out from behind the icon and merging back in.
        let bubbles = APPS
            .into_iter()
            .enumerate()
            .map(|(i, app)| {
                Node::new()
                    .style(move || {
                        let b = pose.get().bubbles[i];
                        let side = studio_side(rect.get(), 230.);
                        row(0.)
                            .position_absolute()
                            .inset_left(Dimension::Percent((ICON_CENTER.0 - 0.08) * 100.))
                            .inset_top(Dimension::Percent((ICON_CENTER.1 - 0.062) * 100.))
                            .width_pct(16.)
                            .height_pct(12.5)
                            .border_radius(999.)
                            .bg(app.bg)
                            .text_color(app.fg)
                            .justify_content(FlexJustify::Center)
                            .box_shadows([cover_box_shadow(
                                rgba(0x31220c, 68),
                                false,
                                5.,
                                12.,
                                -2.,
                            )])
                            .opacity(b.opacity)
                            .pointer_events(PointerEvents::None)
                            .translate(b.dx * side, b.dy * side)
                            .scale_xy(b.scale, b.scale)
                            .rotate(b.rotate_deg)
                    })
                    .aria(AriaProps::new().hidden(true))
                    .test_id(format!("respond-bubble-{i}"))
                    .child(text(app.short, 10., 700, app.fg))
            })
            .collect::<Vec<_>>();

        let body_vis = Node::new()
            .style(move || {
                let cur = pose.get();
                BODY.box_style()
                    .scale_xy(cur.icon_scale, cur.icon_scale)
                    .rotate_x(cur.tilt_x_deg)
                    .rotate_y(cur.tilt_y_deg)
            })
            .child(BODY.layer_image());

        let badge_vis = Node::new()
            .style(move || {
                let cur = pose.get();
                BADGE
                    .box_style()
                    .translate(0., cur.badge_dy * 0.25)
                    .scale_xy(cur.badge_scale, cur.badge_scale)
                    .rotate(cur.tilt_y_deg * 0.35)
            })
            .child(BADGE.layer_image());

        let down = rs.clone();
        let pressed = rs.clone();
        let hit = Node::new()
            .style(
                TypedStyle::new()
                    .position_absolute()
                    .inset_left(Dimension::Percent(15.))
                    .inset_top(Dimension::Percent(17.))
                    .width_pct(74.)
                    .height_pct(67.)
                    .border_radius(28.)
                    .pointer_events(PointerEvents::Auto)
                    .user_select(UserSelect::None)
                    .touch_action(TouchAction::MANIPULATION)
                    .cursor(CursorKind::Pointer),
            )
            .aria(
                AriaProps::new()
                    .role(AriaRole::Button)
                    .label(move || {
                        let cur = pose.get();
                        if cur.active_bubbles > 0 {
                            "Respond icon. App message bubbles merging into one inbox".to_owned()
                        } else if cur.merged > 0 {
                            format!(
                                "Respond icon. {} messages merged into one inbox. Poke again",
                                cur.merged
                            )
                        } else {
                            "Respond icon. Poke to pop out and merge messages".to_owned()
                        }
                    })
                    .pressed(move || {
                        if pose.get().active_bubbles > 0 {
                            AriaTriState::True
                        } else {
                            AriaTriState::False
                        }
                    }),
            )
            .test_id("respond-icon")
            .on_pointer(InteractionEvent::PointerDown, move |cx| {
                down.record_down(cx)
            })
            .on_press(move |_| pressed.press());

        let inner = node(fill().perspective(720.).pointer_events(PointerEvents::None)).children((
            node(fill().pointer_events(PointerEvents::None)).children(bubbles),
            body_vis,
            badge_vis,
            hit,
        ));

        let square = studio_square(
            art_box,
            rs.stage,
            rs.rect,
            self.web_shell,
            "respond-toy",
            inner,
        );
        node(stage_wrapper(placement)).child(square)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poke_pops_all_six_bubbles_and_merges_them_back_to_rest() {
        let mut m = RespondModel::new();
        m.poke(0.5, -0.4, false);
        let mut max_visible = 0;
        let mut frames = 0;
        for _ in 0..600 {
            let goes = m.step(1. / 60., false);
            max_visible = max_visible.max(m.pose().active_bubbles);
            frames += 1;
            if !goes {
                break;
            }
        }
        assert_eq!(max_visible, BUBBLE_COUNT);
        assert!(
            frames > 40 && frames < 400,
            "unexpected settle frames {frames}"
        );
        let end = m.pose();
        assert_eq!(end.active_bubbles, 0);
        assert_eq!(end.merged, BUBBLE_COUNT as u32);
        assert!((end.icon_scale - 1.).abs() < 0.01);
        assert!(end.badge_dy.abs() < 0.05);
    }

    #[test]
    fn reduced_motion_toggles_clean_spread_without_animation() {
        let mut m = RespondModel::new();
        m.poke(0., 0., true);
        assert_eq!(m.pose().active_bubbles, BUBBLE_COUNT);
        assert!(!m.step(1. / 60., true));
        m.poke(0., 0., true);
        assert_eq!(m.pose().active_bubbles, 0);
        assert_eq!(m.pose().merged, BUBBLE_COUNT as u32);
    }
}
