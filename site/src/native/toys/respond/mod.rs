//! Interactive Respond MagSafe Convergence Field: peel and drag the coral `•••` pill off its
//! recessed obsidian + brushed-gold MagSafe cradle to expose three gold pogo pins, liquefy the
//! porcelain teardrop via GPU smooth-min (`smin`) metaballs into five refractive liquid-glass
//! droplets gliding along the golden card rings, herd them magnetically with the pill, and snap
//! the pill home to fire an expanding golden convergence wave back to museum repose.

mod physics;

use physics::{RespondModel, RespondPose};

use super::*;
use ::nativeview::{
    abi::{Dimension, InteractionEvent},
    modules::media_fit::ImageFit,
    reactive::on_cleanup,
    tables::{
        TouchAction,
        tables::{AriaTriState, PointerEvents, UserSelect},
    },
    view::{EventCx, FrameLoop, LeafNode, NodeRef, use_frame_loop, use_node_rect, use_node_ref},
};
use nativeview_shader::{NodeShaderExt, ShaderUniforms, ShaderView};
use nativeview_shader_macros::include_shader;
use std::cell::{Cell, RefCell};

#[cfg(any(feature = "web", feature = "browser"))]
include_shader! {
    #[allow(dead_code)]
    struct RespondFx;
    path = "shaders/respond.wesl";
    targets = [glsl_es300];
}
#[cfg(not(any(feature = "web", feature = "browser")))]
include_shader! {
    #[allow(dead_code)]
    struct RespondFx;
    path = "shaders/respond.wesl";
    targets = [sksl, glsl_es300, msl, hlsl];
}

const MONOLITH: &str = "/media/art/respond.webp";
const BODY_WELL: Part = Part::new(
    "/media/art/respond-body-well.webp",
    0.15000,
    0.17037,
    0.70556,
    0.66296,
);
const TEARDROP: Part = Part::new(
    "/media/art/respond-teardrop.webp",
    0.47130,
    0.50833,
    0.17963,
    0.18704,
);
const BADGE: Part = Part::new(
    "/media/art/respond-badge.webp",
    0.67593,
    0.20000,
    0.20926,
    0.17593,
);

/// Calm inactivity delay (ms) before a static `ReducedMotion` open pose returns to museum rest.
const CALM_RESET_MS: u32 = 6_000;

/// Expanded `-20%..120%` FX canvas frame using explicit `Dimension::Percent(140.)` so orbiting
/// liquid-glass droplets and expanding golden convergence rings glide seamlessly onto the card's
/// concentric golden background rings without ever clipping at the `[0..1]` studio box.
fn fx_fill() -> TypedStyle {
    TypedStyle::new()
        .position_absolute()
        .inset_left(Dimension::Percent(-20.))
        .inset_top(Dimension::Percent(-20.))
        .width(Dimension::Percent(140.))
        .height(Dimension::Percent(140.))
        .pointer_events(PointerEvents::None)
}

fn build_uniforms(pose: &RespondPose) -> ShaderUniforms {
    ShaderUniforms::new()
        .with_vec4(
            "uState",
            [pose.peel, pose.liquify, pose.wave_age, pose.snap_flash],
        )
        .with_vec4(
            "uPill",
            [
                pose.pill_world.0,
                pose.pill_world.1,
                pose.pill_lift,
                pose.fx_alpha,
            ],
        )
        .with_vec4("uBead0", pose.beads[0])
        .with_vec4("uBead1", pose.beads[1])
        .with_vec4("uBead2", pose.beads[2])
        .with_vec4("uBead3", pose.beads[3])
        .with_vec4("uBead4", pose.beads[4])
        .with_vec4(
            "uField",
            [pose.drop_scale, pose.smin_k, pose.field_intensity, 0.],
        )
}

#[derive(Clone, Copy)]
struct RespondHand {
    /// True when dragging the coral MagSafe pill (`respond-badge`), false for icon body tap.
    draggable: bool,
    /// Dedup slot (`0` = `respond-icon`, `1` = `respond-badge`).
    dedup_slot: usize,
    pointer: u32,
    is_touch: bool,
    target_node: ::nativeview::store::NodeId,
    captured: bool,
    start: (f32, f32),
    dragged: bool,
}

#[derive(Clone)]
struct RespondState {
    model: Rc<RefCell<RespondModel>>,
    pose: LocalSignal<RespondPose>,
    stage: NodeRef,
    rect: ::nativeview::reactive::ReadSignal<Option<::nativeview::engine::LayoutRect>>,
    frames: FrameLoop,
    idle: IdleTimer,
    hand: Rc<Cell<Option<RespondHand>>>,
    up_at: Rc<[Cell<Option<u64>>; 2]>,
}

impl RespondState {
    fn new() -> Self {
        let model = Rc::new(RefCell::new(RespondModel::new()));
        let pose = LocalSignal::new(model.borrow().pose());
        let stage = use_node_ref();
        let rect = use_node_rect(stage);
        let hand: Rc<Cell<Option<RespondHand>>> = Rc::new(Cell::new(None));
        let idle_slot: Rc<RefCell<Option<IdleTimer>>> = Rc::new(RefCell::new(None));

        let m_tick = model.clone();
        let h_tick = hand.clone();
        let i_tick = idle_slot.clone();
        let frames = use_frame_loop(move |dt| {
            let mut m = m_tick.borrow_mut();
            let running = m.step(dt, calm());
            let next = m.pose();
            let schedule_idle = !running && h_tick.get().is_none() && m.needs_idle_reset();
            drop(m);
            pose.set_if_changed(next);
            if schedule_idle && let Some(timer) = i_tick.borrow().as_ref() {
                timer.arm(CALM_RESET_MS);
            }
            running
        });

        let m_idle = model.clone();
        let f_idle = frames.clone();
        let h_idle = hand.clone();
        let idle = IdleTimer::new(move || {
            if h_idle.get().is_some() {
                return;
            }
            let mut m = m_idle.borrow_mut();
            if !m.needs_idle_reset() {
                return;
            }
            m.calm_reset();
            let instant = calm();
            let running = m.step(1. / 60., instant);
            pose.set_if_changed(m.pose());
            drop(m);
            if running {
                f_idle.start();
            }
        });
        *idle_slot.borrow_mut() = Some(idle.clone());
        let clear_idle = idle_slot.clone();
        on_cleanup(move || {
            // Cancel any pending native/web timer and break the `FrameLoop -> idle_slot ->
            // IdleTimer -> FrameLoop` strong cycle on unmount.
            if let Some(t) = clear_idle.borrow_mut().take() {
                t.cancel();
            }
        });

        Self {
            model,
            pose,
            stage,
            rect,
            frames,
            idle,
            hand,
            up_at: Rc::new([Cell::new(None), Cell::new(None)]),
        }
    }

    fn mutate<R>(&self, f: impl FnOnce(&mut RespondModel) -> R) -> R {
        let instant = calm();
        let mut m = self.model.borrow_mut();
        let out = f(&mut m);
        let running = if instant {
            m.step(1. / 60., true)
        } else {
            true
        };
        let next = m.pose();
        let schedule_idle = !running && self.hand.get().is_none() && m.needs_idle_reset();
        drop(m);
        self.pose.set_if_changed(next);
        if running {
            self.idle.cancel();
            self.frames.start();
        } else if schedule_idle {
            self.idle.arm(CALM_RESET_MS);
        } else {
            self.idle.cancel();
        }
        out
    }

    fn down(
        &self,
        draggable: bool,
        dedup_slot: usize,
        cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
    ) {
        if cx.event().pointer_button() != 0 || self.hand.get().is_some() {
            return;
        }
        self.idle.cancel();
        let is_touch = cx.event().pointer_type() == 2;
        let target_node = cx.event().node();
        // Capture immediately for mouse, pen (`pointer_type != 2`), or touch on an already-
        // detached pill (`TouchAction::NONE` while drifting/peeled so `PointerLeave` never drops a
        // tap-to-snap). On seated touch, defer capture until horizontal/diagonal peel intent so
        // `TouchAction::PAN_Y` yields vertical mobile page scrolls cleanly.
        let pill_detached = draggable && self.pose.peek().pill_detached;
        let captured = if !is_touch || pill_detached {
            cx.set_pointer_capture(target_node)
        } else {
            false
        };
        self.hand.set(Some(RespondHand {
            draggable,
            dedup_slot,
            pointer: cx.event().pointer_id(),
            is_touch,
            target_node,
            captured,
            start: pointer_xy(cx),
            dragged: false,
        }));
    }

    fn moved(&self, cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        let Some(mut hand) = self
            .hand
            .get()
            .filter(|h| h.pointer == cx.event().pointer_id())
        else {
            return;
        };
        if !hand.is_touch && (cx.event().pointer_buttons() & 1) == 0 {
            self.finish_hand(cx, hand, false);
            return;
        }
        let pt = pointer_xy(cx);
        let dx = pt.0 - hand.start.0;
        let dy = pt.1 - hand.start.1;
        if !hand.draggable {
            // On the tap-only graphite body, sliding away yields cleanly to touch scroll.
            if hand.is_touch && dy.abs() > DRAG_FROM && dy.abs() > dx.abs() * 1.15 {
                self.hand.set(None);
            }
            return;
        }
        if !hand.dragged {
            if dx.hypot(dy) < DRAG_FROM {
                return;
            }
            // Yield steep vertical touch swipes on the seated pill to mobile page scrolling.
            if hand.is_touch && !self.pose.peek().pill_detached && dy.abs() > dx.abs() * 1.15 {
                self.hand.set(None);
                return;
            }
            hand.dragged = true;
            if !hand.captured {
                hand.captured = cx.set_pointer_capture(hand.target_node);
            }
            self.hand.set(Some(hand));
            self.mutate(RespondModel::begin_drag);
        }
        let side = studio_side(self.rect.peek(), 230.);
        self.mutate(|m| m.drag(dx, dy, side));
    }

    fn leave(&self, cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        let ptr = cx.event().pointer_id();
        if let Some(h) = self.hand.get()
            && h.pointer == ptr
            && !h.captured
            && !h.dragged
        {
            self.hand.set(None);
        }
    }

    fn finish_hand(
        &self,
        cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
        hand: RespondHand,
        cancelled: bool,
    ) {
        self.hand.set(None);
        if hand.captured {
            let _ = cx.release_pointer_capture(hand.target_node);
        }
        let now = cx.event().timestamp().0;
        // Always record `up_at` at `PointerUp`/`PointerCancel` (never `PointerDown`) so even
        // presses held >= 300ms never double-fire through synthetic `Press`.
        if !cancelled || hand.dragged {
            self.up_at[hand.dedup_slot].set(Some(now));
        }
        if hand.dragged {
            self.mutate(RespondModel::end_drag);
        } else if !cancelled {
            let instant = calm();
            self.mutate(|m| m.pulse(instant));
        }
    }

    fn up(&self, cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>, cancelled: bool) {
        if !cancelled && cx.event().pointer_button() != 0 && cx.event().pointer_buttons() != 0 {
            return;
        }
        let ptr = cx.event().pointer_id();
        let Some(hand) = self.hand.get().filter(|h| h.pointer == ptr) else {
            return;
        };
        self.finish_hand(cx, hand, cancelled);
    }

    fn press(&self, dedup_slot: usize, now: u64) {
        if !is_recent_pointer_up(self.up_at[dedup_slot].take(), now) {
            let instant = calm();
            self.mutate(|m| m.pulse(instant));
        }
    }
}

impl Ui {
    /// Homepage Respond card with peelable MagSafe pill & liquid-glass convergence shader.
    pub fn with_respond(&self, card: Node, place: TypedStyle) -> Node {
        // Keep `drop_shadow` strictly off the outer `art_box` so glowing MagSafe & metaball
        // shader layers never cast dark rectangular shadows.
        let art_box = col(0.)
            .position_absolute()
            .width_pct(78.)
            .height_pct(74.)
            .inset_right(Dimension::Percent(-9.))
            .inset_bottom(Dimension::Percent(-8.))
            .at_with(MediaQuery::compact(), |m| m.width_pct(60.));
        let rs = RespondState::new();
        let stage = self.respond_stage(rs.clone(), art_box, Placement::Card);
        let fb_up = rs.clone();
        let fb_cancel = rs;
        card_stage(card, place, stage)
            .on_pointer(InteractionEvent::PointerUp, move |cx| fb_up.up(cx, false))
            .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                fb_cancel.up(cx, true)
            })
    }

    /// Story-hero interactive Respond MagSafe convergence field.
    pub fn respond_hero(&self) -> Node {
        let art_box = col(0.).position_relative().width_pct(90.).height_pct(88.);
        let rs = RespondState::new();
        let fb_up = rs.clone();
        let fb_cancel = rs.clone();
        self.respond_stage(rs, art_box, Placement::Hero)
            .on_pointer(InteractionEvent::PointerUp, move |cx| fb_up.up(cx, false))
            .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                fb_cancel.up(cx, true)
            })
    }

    fn respond_stage(&self, rs: RespondState, art_box: TypedStyle, placement: Placement) -> Node {
        let pose = rs.pose;
        let rect = rs.rect;

        // 1. Resting Cycles monolith (`respond.webp`): 100% pixel-exact calm cover at rest,
        // crossfading seamlessly into split body-well + teardrop + floating pill once engaged.
        let rest_monolith = Node::new()
            .style(move || {
                fill()
                    .opacity(1. - pose.get().layer_swap)
                    .drop_shadow(2., 16., 13., rgba(0x905307, 74))
                    .pointer_events(PointerEvents::None)
            })
            .test_id("respond-monolith")
            .child(image(
                MONOLITH,
                "",
                fill()
                    .width_pct(100.)
                    .height_pct(100.)
                    .pointer_events(PointerEvents::None),
                ImageFit::Contain,
            ));

        // 2. Active graphite body with recessed obsidian + brushed-gold MagSafe cradle & milled
        // teardrop cavity, plus the solid porcelain teardrop cross-dissolving into GPU metaballs.
        let teardrop_vis = Node::new()
            .style(move || TEARDROP.box_style().opacity(pose.get().teardrop_opacity))
            .child(TEARDROP.layer_image());

        let active_body = Node::new()
            .style(move || {
                let cur = pose.get();
                fill()
                    .opacity(cur.layer_swap)
                    .scale_xy(cur.body_scale, cur.body_scale)
                    .drop_shadow(2., 16., 13., rgba(0x905307, 74))
                    .pointer_events(PointerEvents::None)
            })
            .children((BODY_WELL.static_image(), teardrop_vis));

        // 3. GPU WESL shader (strictly outside `drop_shadow`, mounted ONLY while active):
        // MagSafe cradle amber halo, gossamer dipole flux arcs, smooth-min liquid-glass droplets,
        // and expanding golden convergence ring wave across the `-20%..120%` expanded stage!
        let fx_layer = Show::new(
            move || pose.get().fx_active,
            move || {
                let sv = move || {
                    let cur = pose.get();
                    ShaderView::custom(RespondFx::source()).uniforms(build_uniforms(&cur))
                };
                LeafNode::new()
                    .style(fx_fill())
                    .shader(sv)
                    .aria(AriaProps::new().hidden(true))
                    .test_id("respond-fx")
            },
        );

        // 4. Floating coral `•••` pill riding ON TOP of the dipole flux arcs & liquid-glass beads
        // with dynamic elevation shadow as it peels off the golden MagSafe cradle.
        let badge_vis = Node::new()
            .style(move || {
                let cur = pose.get();
                let side = studio_side(rect.get(), 230.);
                let lift = cur.pill_lift;
                let s = 1. + 0.085 * lift;
                BADGE
                    .box_style()
                    .opacity(cur.layer_swap)
                    .translate(cur.pill_duv.0 * side, cur.pill_duv.1 * side)
                    .scale_xy(s, s)
                    .rotate(cur.pill_rotate_deg)
                    .drop_shadow(
                        2. + 6. * lift,
                        10. + 18. * lift,
                        10. + 12. * lift,
                        rgba(0x31220c, (50. + 52. * lift) as u8),
                    )
            })
            .child(BADGE.layer_image());

        // 5. Invisible semantic hit target over the graphite body & teardrop (`TouchAction::PAN_Y`
        // keeps mobile vertical page scrolling completely unblocked).
        let i_down = rs.clone();
        let i_move = rs.clone();
        let i_up = rs.clone();
        let i_leave = rs.clone();
        let i_cancel = rs.clone();
        let i_lost = rs.clone();
        let i_press = rs.clone();
        let body_hit = Node::new()
            .style(
                TypedStyle::new()
                    .position_absolute()
                    .inset_left(Dimension::Percent(15.5))
                    .inset_top(Dimension::Percent(17.5))
                    .width_pct(69.)
                    .height_pct(65.)
                    .border_radius(28.)
                    .cursor(CursorKind::Pointer)
                    .pointer_events(PointerEvents::Auto)
                    .user_select(UserSelect::None)
                    .touch_action(TouchAction::PAN_Y),
            )
            .aria(
                AriaProps::new()
                    .role(AriaRole::Button)
                    .label("Pulse Respond MagSafe convergence field")
                    .pressed(move || {
                        if pose.get().engaged {
                            AriaTriState::True
                        } else {
                            AriaTriState::False
                        }
                    }),
            )
            .test_id("respond-icon")
            .on_pointer(InteractionEvent::PointerDown, move |cx| {
                i_down.down(false, 0, cx)
            })
            .on_pointer(InteractionEvent::PointerMove, move |cx| i_move.moved(cx))
            .on_pointer(InteractionEvent::PointerUp, move |cx| i_up.up(cx, false))
            .on_pointer(InteractionEvent::PointerLeave, move |cx| i_leave.leave(cx))
            .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                i_cancel.up(cx, true)
            })
            .on_pointer(InteractionEvent::LostPointerCapture, move |cx| {
                i_lost.up(cx, true)
            })
            .on_press(move |cx| i_press.press(0, cx.event().timestamp().0));

        // 6. Invisible semantic hit target tracking the peelable coral `•••` pill on top of body.
        // Uses `TouchAction::PAN_Y` at rest so vertical mobile scroll glides smoothly; switches to
        // `TouchAction::NONE` once actively peeled so 360° magnetic herding works on touch too.
        let b_down = rs.clone();
        let b_move = rs.clone();
        let b_up = rs.clone();
        let b_leave = rs.clone();
        let b_cancel = rs.clone();
        let b_lost = rs.clone();
        let b_press = rs.clone();
        let badge_hit = Node::new()
            .style(move || {
                let cur = pose.get();
                let side = studio_side(rect.get(), 230.);
                TypedStyle::new()
                    .position_absolute()
                    .inset_left(Dimension::Percent((BADGE.left - 0.015) * 100.))
                    .inset_top(Dimension::Percent((BADGE.top - 0.015) * 100.))
                    .width_pct((BADGE.width + 0.03) * 100.)
                    .height_pct((BADGE.height + 0.03) * 100.)
                    .border_radius(18.)
                    .translate(cur.pill_duv.0 * side, cur.pill_duv.1 * side)
                    .cursor(if cur.dragging {
                        CursorKind::Grabbing
                    } else {
                        CursorKind::Grab
                    })
                    .pointer_events(PointerEvents::Auto)
                    .user_select(UserSelect::None)
                    .touch_action(if cur.pill_detached {
                        TouchAction::NONE
                    } else {
                        TouchAction::PAN_Y
                    })
            })
            .aria(
                AriaProps::new()
                    .role(AriaRole::Button)
                    .label("Peel and drag Respond notification pill off MagSafe cradle to separate liquid streams")
                    .pressed(move || {
                        if pose.get().engaged {
                            AriaTriState::True
                        } else {
                            AriaTriState::False
                        }
                    }),
            )
            .test_id("respond-badge")
            .on_pointer(InteractionEvent::PointerDown, move |cx| {
                b_down.down(true, 1, cx)
            })
            .on_pointer(InteractionEvent::PointerMove, move |cx| b_move.moved(cx))
            .on_pointer(InteractionEvent::PointerUp, move |cx| b_up.up(cx, false))
            .on_pointer(InteractionEvent::PointerLeave, move |cx| b_leave.leave(cx))
            .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                b_cancel.up(cx, true)
            })
            .on_pointer(InteractionEvent::LostPointerCapture, move |cx| {
                b_lost.up(cx, true)
            })
            .on_press(move |cx| b_press.press(1, cx.event().timestamp().0));

        let layers = node(fill().pointer_events(PointerEvents::None)).children((
            rest_monolith,
            active_body,
            fx_layer,
            badge_vis,
            body_hit,
            badge_hit,
        ));

        let square = studio_square(
            art_box,
            rs.stage,
            rs.rect,
            self.web_shell,
            "respond-toy",
            layers,
        );

        let wrap = match placement {
            Placement::Card => stage_wrapper(placement)
                .border_radius(22.)
                .at_with(MediaQuery::compact(), |m| m.border_radius(18.))
                .overflow_clip(),
            Placement::Hero => stage_wrapper(placement),
        };
        node(wrap).child(square)
    }
}

#[cfg(test)]
mod shader_tests {
    use super::*;

    #[test]
    fn respond_shader_gets_every_uniform_it_asks_for() {
        let glsl = RespondFx::GLSL_ES300.expect("compiled GLSL ES300 target for respond.wesl");
        let asked: Vec<&str> = glsl
            .lines()
            .filter_map(|line| {
                let name = line
                    .trim()
                    .strip_prefix("uniform ")?
                    .split_whitespace()
                    .nth(1)?
                    .trim_end_matches(';');
                (!matches!(name, "iResolution" | "iTime" | "iScale")).then_some(name)
            })
            .collect();
        assert!(!asked.is_empty());
        assert!(
            glsl.contains("uniform float iScale;"),
            "respond.wesl must retain built-in `iScale: f32` for DPR-independent strokes"
        );
        #[cfg(not(any(feature = "web", feature = "browser")))]
        {
            let sksl = RespondFx::SKSL.expect("missing SKSL target");
            assert!(
                !sksl.contains("[i]"),
                "SKSL output must never contain non-constant `[i]` array indexing"
            );
            assert!(RespondFx::MSL.is_some(), "missing MSL target");
            assert!(RespondFx::HLSL.is_some(), "missing HLSL target");
        }
        let pose = RespondModel::new().pose();
        let given = build_uniforms(&pose);
        assert_eq!(given.len(), asked.len());
        assert!(
            asked.iter().all(|name| given.get(name).is_some()),
            "missing uniform in build_uniforms: {asked:?}"
        );
    }
}
