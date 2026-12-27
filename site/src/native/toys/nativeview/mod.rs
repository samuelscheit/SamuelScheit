//! Interactive NativeView Polarizing Platform Lens + Vertical Signal Pulse.
//!
//! At rest the card renders the exact Cycles monolith (`nativeview.webp`) with zero HTML chrome
//! and zero mounted shaders. Dragging anywhere across the deck (or tapping any of the six
//! porcelain `1–2–3` controls) lifts the middle crystal glass plate into a live beveled refractive
//! polarizing filter with four magnetic quadrant detents — iOS Cupertino (NW), Material 3 +
//! Ink-Ripple (NE), Windows Fluent + 1px Reveal border (SW), and Taffy Constraint Wireframe (SE)
//! — splitting straddled controls pixel-for-pixel while firing isolated vertical cobalt-cyan
//! signal pulses down onto the matching node pad of the bottom indigo plate.

mod physics;

use physics::{BLOCK_Z, NativeViewModel, NativeViewPose, uv_to_world};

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
    struct NativeViewFx;
    path = "shaders/nativeview.wesl";
    targets = [glsl_es300];
}
#[cfg(not(any(feature = "web", feature = "browser")))]
include_shader! {
    #[allow(dead_code)]
    struct NativeViewFx;
    path = "shaders/nativeview.wesl";
    targets = [sksl, glsl_es300, msl, hlsl];
}

const MONOLITH: &str = "/media/art/nativeview.webp";
const LAYER_BOTTOM: Part = Part::new(
    "/media/art/nv-bottom.webp",
    0.10463,
    0.37407,
    0.79074,
    0.50556,
);
const LAYER_MID: Part = Part::new("/media/art/nv-mid.webp", 0.10556, 0.26852, 0.78889, 0.49444);
const LAYER_TOP_DECK: Part = Part::new(
    "/media/art/nv-top-deck.webp",
    0.10833,
    0.15741,
    0.78333,
    0.50000,
);
const BLOCK_PARTS: [Part; 6] = [
    Part::new(
        "/media/art/nv-blk-0.webp",
        0.37130,
        0.21204,
        0.39815,
        0.19074,
    ),
    Part::new(
        "/media/art/nv-blk-1.webp",
        0.30093,
        0.28426,
        0.20556,
        0.12037,
    ),
    Part::new(
        "/media/art/nv-blk-2.webp",
        0.49444,
        0.35370,
        0.20370,
        0.12037,
    ),
    Part::new(
        "/media/art/nv-blk-3.webp",
        0.23056,
        0.35463,
        0.14074,
        0.09815,
    ),
    Part::new(
        "/media/art/nv-blk-4.webp",
        0.36019,
        0.40093,
        0.14074,
        0.09815,
    ),
    Part::new(
        "/media/art/nv-blk-5.webp",
        0.48889,
        0.44630,
        0.14074,
        0.09815,
    ),
];

/// Studio-frame box `(left, top, width, height)` of the outer lens / rim hit area.
const LENS_HIT_BOX: (f32, f32, f32, f32) = (0.12, 0.16, 0.76, 0.70);

/// Calm inactivity delay (ms) after the pointer leaves the card before the polarizing crystal
/// plate docks itself cleanly back into the middle glass layer.
const CALM_RESET_MS: u32 = 5_000;

/// Double-tap window (microseconds) on the deck rim to dock the polarizing lens immediately.
const DOUBLE_TAP_US: u64 = 360_000;

/// Full studio `[0..1]×[0..1]` canvas frame with explicit `Dimension::Percent(100.)` so `<canvas>`
/// never falls back to CSS replaced-element `300×150` intrinsic sizing.
fn fx_fill() -> TypedStyle {
    TypedStyle::new()
        .position_absolute()
        .inset_left(Dimension::Percent(0.))
        .inset_top(Dimension::Percent(0.))
        .width(Dimension::Percent(100.))
        .height(Dimension::Percent(100.))
        .pointer_events(PointerEvents::None)
}

fn build_uniforms(pose: &NativeViewPose, pass: f32) -> ShaderUniforms {
    ShaderUniforms::new()
        .with_vec4(
            "uMode",
            [pass, pose.lens_alpha, pose.lens_lift, pose.hover_glint],
        )
        .with_vec4(
            "uLens",
            [
                pose.lens_xy.0,
                pose.lens_xy.1,
                pose.pointer_xy.0,
                pose.pointer_xy.1,
            ],
        )
        .with_vec4("uWeights", pose.weights)
        .with_vec4(
            "uToggle0",
            [
                pose.toggles[0],
                pose.toggles[1],
                pose.toggles[2],
                pose.toggles[3],
            ],
        )
        .with_vec4(
            "uToggle1",
            [
                pose.toggles[4],
                pose.toggles[5],
                pose.ripple_block as f32,
                pose.ripple_age,
            ],
        )
        .with_vec4(
            "uPress0",
            [pose.press[0], pose.press[1], pose.press[2], pose.press[3]],
        )
        .with_vec4(
            "uPress1",
            [
                pose.press[4],
                pose.press[5],
                pose.ripple_local.0,
                pose.ripple_local.1,
            ],
        )
        .with_vec4(
            "uPulse0",
            [
                pose.pulses[0],
                pose.pulses[1],
                pose.pulses[2],
                pose.pulses[3],
            ],
        )
        .with_vec4(
            "uPulse1",
            [
                pose.pulses[4],
                pose.pulses[5],
                if pose.pointer_hovering { 1. } else { 0. },
                0.,
            ],
        )
}

/// Maps normalized coordinates `(nx, ny)` inside a hit node's studio sub-rectangle to Blender
/// world `(x, y)` on the top block plane — 100% scroll-invariant across Web, iOS, and Headless.
fn hit_norm_to_world(
    box_uv: (f32, f32, f32, f32),
    cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
) -> Option<(f32, f32)> {
    let nx = cx.event().target_norm_x()?;
    let ny = cx.event().target_norm_y()?;
    let u = box_uv.0 + nx * box_uv.2;
    let v = box_uv.1 + ny * box_uv.3;
    Some(uv_to_world(u, v, BLOCK_Z))
}

#[derive(Clone, Copy)]
struct NativeViewHand {
    /// `Some(0..6)` when pointer-down started on a porcelain block, `None` when on deck rim.
    block: Option<usize>,
    box_uv: (f32, f32, f32, f32),
    pointer: u32,
    is_mouse: bool,
    target_node: ::nativeview::store::NodeId,
    captured: bool,
    start: (f32, f32),
    local_hit: (f32, f32),
    dragged: bool,
}

#[derive(Clone)]
struct NativeViewState {
    model: Rc<RefCell<NativeViewModel>>,
    pose: LocalSignal<NativeViewPose>,
    frames: FrameLoop,
    idle: IdleTimer,
    hovered_card: Rc<Cell<bool>>,
    hand: Rc<Cell<Option<NativeViewHand>>>,
    /// Per-target click deduplication (`0..6` for blocks, `6` for lens rim).
    up_at: Rc<[Cell<Option<u64>>; 7]>,
    last_rim_tap: Rc<Cell<Option<u64>>>,
    stage: NodeRef,
    rect: ::nativeview::reactive::ReadSignal<Option<::nativeview::engine::LayoutRect>>,
}

impl NativeViewState {
    fn new() -> Self {
        let model = Rc::new(RefCell::new(NativeViewModel::new()));
        let pose = LocalSignal::new(model.borrow().pose());
        let hovered_card = Rc::new(Cell::new(false));
        let hand: Rc<Cell<Option<NativeViewHand>>> = Rc::default();
        let idle_slot: Rc<RefCell<Option<IdleTimer>>> = Rc::new(RefCell::new(None));

        let moved = Rc::clone(&model);
        let hovered_for_loop = Rc::clone(&hovered_card);
        let hand_for_loop = Rc::clone(&hand);
        let idle_for_loop = Rc::clone(&idle_slot);
        let frames = use_frame_loop(move |dt| {
            let mut m = moved.borrow_mut();
            let goes = m.step(dt, calm());
            let next = m.pose();
            pose.set_if_changed(next);
            if !goes
                && m.is_displaced()
                && !next.dragging
                && hand_for_loop.get().is_none()
                && !hovered_for_loop.get()
                && let Some(t) = idle_for_loop.borrow().as_ref()
            {
                t.arm(CALM_RESET_MS);
            }
            goes
        });

        let model_for_idle = Rc::clone(&model);
        let hovered_for_idle = Rc::clone(&hovered_card);
        let hand_for_idle = Rc::clone(&hand);
        let frames_for_idle = frames.clone();
        let idle = IdleTimer::new(move || {
            if hovered_for_idle.get() || hand_for_idle.get().is_some() {
                return;
            }
            let mut m = model_for_idle.borrow_mut();
            if !m.is_displaced() {
                return;
            }
            m.reset_calm();
            let instant = calm();
            if instant {
                m.step(0.016, true);
            }
            pose.set_if_changed(m.pose());
            drop(m);
            if !instant {
                frames_for_idle.start();
            }
        });
        *idle_slot.borrow_mut() = Some(idle.clone());
        let slot_cleanup = Rc::clone(&idle_slot);
        on_cleanup(move || {
            if let Some(t) = slot_cleanup.borrow_mut().take() {
                t.cancel();
            }
        });

        let stage = use_node_ref();
        Self {
            model,
            pose,
            frames,
            idle,
            hovered_card,
            hand,
            up_at: Rc::new(std::array::from_fn(|_| Cell::new(None))),
            last_rim_tap: Rc::default(),
            stage,
            rect: use_node_rect(stage),
        }
    }

    fn mutate(&self, f: impl FnOnce(&mut NativeViewModel)) {
        self.idle.cancel();
        let mut m = self.model.borrow_mut();
        f(&mut m);
        let instant = calm();
        if instant {
            m.step(0.016, true);
        }
        let next = m.pose();
        let displaced = m.is_displaced();
        self.pose.set_if_changed(next);
        drop(m);
        if !instant {
            self.frames.start();
        } else if displaced
            && !next.dragging
            && self.hand.get().is_none()
            && !self.hovered_card.get()
        {
            self.idle.arm(CALM_RESET_MS);
        }
    }

    fn card_enter(&self) {
        self.hovered_card.set(true);
        self.idle.cancel();
    }

    fn card_leave(&self) {
        self.hovered_card.set(false);
        self.mutate(|m| m.set_hover(false, None));
        let displaced = self.model.borrow().is_displaced();
        let cur = self.pose.peek();
        if displaced && cur.settled && !cur.dragging && self.hand.get().is_none() {
            self.idle.arm(CALM_RESET_MS);
        }
    }

    fn hover_enter(
        &self,
        box_uv: (f32, f32, f32, f32),
        cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
    ) {
        self.hovered_card.set(true);
        self.idle.cancel();
        let world = hit_norm_to_world(box_uv, cx);
        self.mutate(|m| m.set_hover(true, world));
    }

    fn hover_move(
        &self,
        box_uv: (f32, f32, f32, f32),
        cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
    ) {
        let Some(world) = hit_norm_to_world(box_uv, cx) else {
            return;
        };
        // Update cursor position directly without restarting the frame loop unless Fluent Reveal
        // or the polarizing lens is currently mounted.
        let mut m = self.model.borrow_mut();
        m.update_pointer_world(world);
        let next = m.pose();
        drop(m);
        if next.lens_fx_active {
            self.pose.set_if_changed(next);
        }
    }

    fn down(
        &self,
        block: Option<usize>,
        box_uv: (f32, f32, f32, f32),
        cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
    ) {
        if cx.event().pointer_button() != 0 || self.hand.get().is_some() {
            return;
        }
        self.idle.cancel();
        let is_mouse = cx.event().pointer_type() == 0;
        let target_node = cx.event().node();
        let already_engaged = self.model.borrow().is_engaged();
        // Capture directly on the hit node immediately for mouse or when the lens is already
        // engaged; on docked touch/pen defer capture until horizontal drag intent so `PAN_Y`
        // yields vertical page scrolling cleanly on Web and Native.
        let captured = if is_mouse || already_engaged {
            cx.set_pointer_capture(target_node)
        } else {
            false
        };
        let local_hit = match (cx.event().target_norm_x(), cx.event().target_norm_y()) {
            (Some(nx), Some(ny)) => ((nx - 0.5) * 2., (ny - 0.5) * 2.),
            _ => (0., 0.),
        };
        if let Some(world) = hit_norm_to_world(box_uv, cx) {
            self.model.borrow_mut().update_pointer_world(world);
        }
        self.hand.set(Some(NativeViewHand {
            block,
            box_uv,
            pointer: cx.event().pointer_id(),
            is_mouse,
            target_node,
            captured,
            start: pointer_xy(cx),
            local_hit,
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
        if hand.is_mouse && (cx.event().pointer_buttons() & 1) == 0 {
            self.finish_hand(cx, hand, false);
            return;
        }
        if let Some(world) = hit_norm_to_world(hand.box_uv, cx) {
            self.model.borrow_mut().update_pointer_world(world);
        }
        let pt = pointer_xy(cx);
        let dx = pt.0 - hand.start.0;
        let dy = pt.1 - hand.start.1;
        if !hand.dragged {
            if dx.hypot(dy) < DRAG_FROM {
                return;
            }
            // When docked on touch/pen, yield immediately to vertical page scrolling.
            if !hand.is_mouse && !self.model.borrow().is_engaged() && dy.abs() > dx.abs() * 1.15 {
                self.hand.set(None);
                return;
            }
            hand.dragged = true;
            if !hand.captured {
                hand.captured = cx.set_pointer_capture(hand.target_node);
            }
            self.hand.set(Some(hand));
            let hint = hit_norm_to_world(hand.box_uv, cx);
            self.mutate(|m| m.begin_drag(hint));
        }
        let side = studio_side(self.rect.peek(), 260.);
        self.mutate(|m| m.drag(dx, dy, side));
    }

    fn finish_hand(
        &self,
        cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
        hand: NativeViewHand,
        cancelled: bool,
    ) {
        self.hand.set(None);
        if hand.captured {
            let _ = cx.release_pointer_capture(hand.target_node);
        }
        let slot = hand.block.unwrap_or(6);
        let now = cx.event().timestamp().0;
        if !cancelled || hand.dragged {
            self.up_at[slot].set(Some(now));
        }
        if hand.dragged {
            self.mutate(NativeViewModel::end_drag);
        } else if !cancelled {
            match hand.block {
                Some(idx) => self.mutate(|m| m.tap_block(idx, hand.local_hit)),
                None => self.tap_rim(now),
            }
        }
    }

    fn tap_rim(&self, now: u64) {
        let prev = self.last_rim_tap.replace(Some(now));
        let is_double = prev.is_some_and(|p| now.saturating_sub(p) <= DOUBLE_TAP_US);
        if is_double && self.model.borrow().is_engaged() {
            self.last_rim_tap.set(None);
            self.mutate(NativeViewModel::dock);
        } else {
            self.mutate(NativeViewModel::cycle_lens);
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

    fn press_block(&self, idx: usize, now: u64) {
        if !is_recent_pointer_up(self.up_at[idx].take(), now) {
            self.mutate(|m| m.tap_block(idx, (0., 0.)));
        }
    }

    fn press_rim(&self, now: u64) {
        if !is_recent_pointer_up(self.up_at[6].take(), now) {
            self.mutate(NativeViewModel::cycle_lens);
        }
    }
}

impl Ui {
    /// Homepage NativeView card: exact calm Cycles cover at rest; zero-chrome Polarizing Platform
    /// Lens + isolated vertical signal pulses on hover, drag, or tap.
    pub fn with_nativeview(&self, card: Node, place: TypedStyle) -> Node {
        let art_box = col(0.)
            .position_absolute()
            .width_pct(72.)
            .height_pct(74.)
            .inset_right(Dimension::Percent(-8.))
            .inset_bottom(Dimension::Percent(-9.))
            .at_with(MediaQuery::compact(), |m| {
                m.width_pct(60.).inset_bottom(Dimension::Percent(-6.))
            })
            .drop_shadow(4., 23., 17., rgba(0x233998, 74));
        let (stage, nv) = self.nativeview_stage(art_box, Placement::Card);
        let [enter, leave] = std::array::from_fn(|_| nv.clone());
        card_stage(card, place, stage)
            .on_pointer(InteractionEvent::PointerEnter, move |_| enter.card_enter())
            .on_pointer(InteractionEvent::PointerLeave, move |_| leave.card_leave())
    }

    /// Story-hero interactive NativeView Polarizing Platform Lens.
    pub fn nativeview_hero(&self) -> Node {
        let art_box = col(0.)
            .position_relative()
            .width_pct(88.)
            .height_pct(88.)
            .drop_shadow(4., 23., 17., rgba(0x233998, 74));
        let (stage, nv) = self.nativeview_stage(art_box, Placement::Hero);
        let [enter, leave] = std::array::from_fn(|_| nv.clone());
        stage
            .on_pointer(InteractionEvent::PointerEnter, move |_| enter.card_enter())
            .on_pointer(InteractionEvent::PointerLeave, move |_| leave.card_leave())
    }

    fn nativeview_stage(
        &self,
        art_box: TypedStyle,
        placement: Placement,
    ) -> (Node, NativeViewState) {
        let nv = NativeViewState::new();
        let pose = nv.pose;
        let rect = nv.rect;

        // Pass 0 shader: strictly BETWEEN `nv-bottom` and `nv-top-deck`, mounted only while a
        // vertical cobalt-cyan fiber-optic pulse illuminates the bottom indigo plate.
        let pulse_fx = Show::new(
            move || pose.with(|p| p.pulse_fx_active),
            move || {
                LeafNode::new()
                    .aria(AriaProps::new().hidden(true))
                    .style(fx_fill())
                    .shader(move || {
                        let cur = pose.get();
                        ShaderView::custom(NativeViewFx::source())
                            .uniforms(build_uniforms(&cur, 0.0))
                            .animate(false)
                    })
                    .test_id("nv-pulse-fx")
            },
        );

        // Pass 1 shader: strictly ON TOP of `nv-top-deck` & `nv-blk-0..5`, rendering the floating
        // crystal cast shadow, bare-porcelain active indicator, and live refractive polarizing lens.
        let lens_fx = Show::new(
            move || pose.with(|p| p.lens_fx_active),
            move || {
                LeafNode::new()
                    .aria(AriaProps::new().hidden(true))
                    .style(fx_fill())
                    .shader(move || {
                        let cur = pose.get();
                        ShaderView::custom(NativeViewFx::source())
                            .uniforms(build_uniforms(&cur, 1.0))
                            .animate(false)
                    })
                    .test_id("nv-lens-fx")
            },
        );

        let mid_vis = Node::new()
            .style(move || {
                let cur = pose.get();
                let side = studio_side(rect.get(), 260.);
                LAYER_MID
                    .box_style()
                    .opacity(cur.mid_opacity)
                    .translate(cur.mid_offset_uv.0 * side, cur.mid_offset_uv.1 * side)
            })
            .child(LAYER_MID.layer_image());

        let block_visuals = (0..6)
            .map(|idx| {
                let part = BLOCK_PARTS[idx];
                Node::new()
                    .style(move || {
                        let cur = pose.get();
                        let side = studio_side(rect.get(), 260.);
                        part.box_style().translate(0., cur.block_dy_uv[idx] * side)
                    })
                    .child(part.layer_image())
            })
            .collect::<Vec<_>>();

        // Monolith cover at exact museum rest (zero extra layers, zero seam); swaps cleanly to
        // live split Cycles plates + shaders on hover, drag, or tap.
        let rest_monolith = Node::new()
            .style(move || {
                fill()
                    .opacity(if pose.get().active_layers { 0. } else { 1. })
                    .pointer_events(PointerEvents::None)
            })
            .child(image(
                MONOLITH,
                "",
                fill()
                    .width_pct(100.)
                    .height_pct(100.)
                    .pointer_events(PointerEvents::None),
                ImageFit::Fill,
            ));

        let active_stack = Node::new()
            .style(move || {
                fill()
                    .opacity(if pose.get().active_layers { 1. } else { 0. })
                    .pointer_events(PointerEvents::None)
            })
            .children((
                LAYER_BOTTOM.static_image(),
                pulse_fx,
                mid_vis,
                LAYER_TOP_DECK.static_image(),
                node(fill().pointer_events(PointerEvents::None)).children(block_visuals),
                lens_fx,
            ));

        // Outer polarizing-lens drag & rim-cycle target.
        let [l_enter, l_down, l_move, l_up, l_cancel, l_lost, l_press] =
            std::array::from_fn(|_| nv.clone());
        let lens_hit = Node::new()
            .style(move || {
                let cur = pose.get();
                TypedStyle::new()
                    .position_absolute()
                    .inset_left(Dimension::Percent(LENS_HIT_BOX.0 * 100.))
                    .inset_top(Dimension::Percent(LENS_HIT_BOX.1 * 100.))
                    .width_pct(LENS_HIT_BOX.2 * 100.)
                    .height_pct(LENS_HIT_BOX.3 * 100.)
                    .border_radius(22.)
                    .pointer_events(PointerEvents::Auto)
                    .user_select(UserSelect::None)
                    .touch_action(if cur.engaged {
                        TouchAction::NONE
                    } else {
                        TouchAction::PAN_Y
                    })
                    .cursor(if cur.dragging {
                        CursorKind::Grabbing
                    } else {
                        CursorKind::Grab
                    })
            })
            .aria(
                AriaProps::new()
                    .role(AriaRole::Button)
                    .label(move || {
                        let cur = pose.get();
                        match cur.detent {
                            Some(det) if cur.engaged => format!(
                                "NativeView polarizing crystal lens over {}. Drag across quadrants or press to switch platform",
                                det.name()
                            ),
                            _ => "NativeView polarizing crystal lens. Drag or press to inspect native iOS, Android, Windows, and Taffy rendering".to_owned(),
                        }
                    })
                    .pressed(move || {
                        if pose.get().engaged {
                            AriaTriState::True
                        } else {
                            AriaTriState::False
                        }
                    }),
            )
            .test_id("nativeview-lens")
            .on_pointer(InteractionEvent::PointerEnter, move |cx| {
                l_enter.hover_enter(LENS_HIT_BOX, cx)
            })
            .on_pointer(InteractionEvent::PointerDown, move |cx| {
                l_down.down(None, LENS_HIT_BOX, cx)
            })
            .on_pointer(InteractionEvent::PointerMove, move |cx| {
                l_move.hover_move(LENS_HIT_BOX, cx);
                l_move.moved(cx);
            })
            .on_pointer(InteractionEvent::PointerUp, move |cx| l_up.up(cx, false))
            .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                l_cancel.up(cx, true)
            })
            .on_pointer(InteractionEvent::LostPointerCapture, move |cx| {
                l_lost.up(cx, true)
            })
            .on_press(move |cx| l_press.press_rim(cx.event().timestamp().0));

        // Six direct control hit targets sitting above the rim target: tapping toggles the shared
        // control (through the glass or bare porcelain) + fires its isolated vertical signal pulse;
        // dragging from any block seamlessly slides the polarizing crystal plate across the deck.
        let block_hits = (0..6)
            .map(|idx| {
                let part = BLOCK_PARTS[idx];
                let box_uv = (
                    part.left + part.width * 0.06,
                    part.top + part.height * 0.08,
                    part.width * 0.88,
                    part.height * 0.82,
                );
                let [b_enter, b_down, b_move, b_up, b_cancel, b_lost, b_press] =
                    std::array::from_fn(|_| nv.clone());
                Node::new()
                    .style(move || {
                        let cur = pose.get();
                        TypedStyle::new()
                            .position_absolute()
                            .inset_left(Dimension::Percent(box_uv.0 * 100.))
                            .inset_top(Dimension::Percent(box_uv.1 * 100.))
                            .width_pct(box_uv.2 * 100.)
                            .height_pct(box_uv.3 * 100.)
                            .border_radius(10.)
                            .pointer_events(PointerEvents::Auto)
                            .user_select(UserSelect::None)
                            .touch_action(if cur.engaged {
                                TouchAction::NONE
                            } else {
                                TouchAction::PAN_Y
                            })
                            .cursor(if cur.dragging {
                                CursorKind::Grabbing
                            } else {
                                CursorKind::Pointer
                            })
                    })
                    .aria(
                        AriaProps::new()
                            .role(AriaRole::Button)
                            .label(move || {
                                let state = if pose.get().toggles_on[idx] { "on" } else { "off" };
                                format!(
                                    "NativeView control {}, {state}. Press to toggle and send signal pulse, or drag to slide polarizing lens",
                                    idx + 1
                                )
                            })
                            .pressed(move || {
                                if pose.get().toggles_on[idx] {
                                    AriaTriState::True
                                } else {
                                    AriaTriState::False
                                }
                            }),
                    )
                    .test_id(format!("nv-block-{idx}"))
                    .on_pointer(InteractionEvent::PointerEnter, move |cx| {
                        b_enter.hover_enter(box_uv, cx)
                    })
                    .on_pointer(InteractionEvent::PointerDown, move |cx| {
                        b_down.down(Some(idx), box_uv, cx)
                    })
                    .on_pointer(InteractionEvent::PointerMove, move |cx| {
                        b_move.hover_move(box_uv, cx);
                        b_move.moved(cx);
                    })
                    .on_pointer(InteractionEvent::PointerUp, move |cx| {
                        b_up.up(cx, false)
                    })
                    .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                        b_cancel.up(cx, true)
                    })
                    .on_pointer(InteractionEvent::LostPointerCapture, move |cx| {
                        b_lost.up(cx, true)
                    })
                    .on_press(move |cx| b_press.press_block(idx, cx.event().timestamp().0))
            })
            .collect::<Vec<_>>();

        let inner = node(fill().pointer_events(PointerEvents::None)).children((
            rest_monolith,
            active_stack,
            lens_hit,
            node(fill().pointer_events(PointerEvents::None)).children(block_hits),
        ));

        let square = studio_square(
            art_box,
            nv.stage,
            nv.rect,
            self.web_shell,
            "nativeview-toy",
            inner,
        );
        (node(stage_wrapper(placement)).child(square), nv)
    }
}

#[cfg(test)]
mod shader_tests {
    use super::*;

    #[test]
    fn nativeview_shader_gets_every_uniform_it_asks_for() {
        let source = NativeViewFx::GLSL_ES300.unwrap();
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
        // uMode + uLens + uWeights + uToggle0/1 + uPress0/1 + uPulse0/1 = 9 uniforms
        assert_eq!(asked.len(), 9, "{source}");
        let pose = NativeViewModel::new().pose();
        for pass in [0.0, 1.0] {
            let given = build_uniforms(&pose, pass);
            assert_eq!(given.len(), asked.len());
            assert!(
                asked.iter().all(|name| given.get(name).is_some()),
                "missing uniform in build_uniforms: {asked:?}"
            );
        }
    }
}
