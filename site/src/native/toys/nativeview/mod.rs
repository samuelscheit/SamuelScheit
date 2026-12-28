//! Interactive NativeView Polarizing Platform Lens + Vertical Signal Pulse.
//!
//! At rest the card renders the exact Cycles monolith (`nativeview.webp`) with zero HTML chrome
//! and zero mounted shaders. Dragging across the deck (or tapping any of the six porcelain
//! `1–2–3` controls) lifts the middle crystal glass plate into a live beveled refractive
//! polarizing filter with four magnetic quadrant detents — iOS Cupertino (NW), Material 3 +
//! Ink-Ripple (NE), Windows Fluent + 1px Reveal border (SW), and Taffy Constraint Wireframe (SE)
//! — splitting straddled controls pixel-for-pixel while firing isolated vertical cobalt-cyan
//! signal pulses down onto the matching node pad of the bottom indigo plate.

mod physics;

use physics::{
    BLOCK_Z, NativeViewModel, NativeViewPose, block_local_hit, hit_block_at_world, uv_to_world,
};

use super::*;
use ::nativeview::{
    abi::{Dimension, InteractionEvent},
    modules::media_fit::ImageFit,
    reactive::on_cleanup,
    tables::{
        TouchAction,
        tables::{AriaTriState, PointerEvents, UserSelect, Visibility},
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

/// Non-overlapping central core hit boxes for keyboard/AT focusable `nv-block-0..5` buttons.
/// Outer beveled pixels of every block fall through to `nativeview-lens`, which resolves them
/// via exact isometric `hit_block_at_world(wx, wy)` with zero neighbor-stealing.
const BLOCK_CORE_BOXES: [(f32, f32, f32, f32); 6] = [
    (0.466, 0.270, 0.208, 0.076), // 0: wide header bar center
    (0.352, 0.316, 0.102, 0.056), // 1: mid-left switch center
    (0.546, 0.386, 0.102, 0.056), // 2: mid-right segmented center
    (0.265, 0.378, 0.072, 0.052), // 3: bottom-left tile center
    (0.394, 0.424, 0.072, 0.052), // 4: bottom-center tile center
    (0.522, 0.470, 0.072, 0.052), // 5: bottom-right tile center
];

/// Studio-frame box `(left, top, width, height)` of the outer deck / rim target.
const LENS_HIT_BOX: (f32, f32, f32, f32) = (0.12, 0.16, 0.76, 0.70);

/// Half-size `(w, h)` of the active crystal lens handle (`TouchAction::NONE` scoped strictly over
/// the lifted glass plate so mobile users can still scroll by swiping outside the crystal).
const HANDLE_SIZE_UV: (f32, f32) = (0.42, 0.32);

/// Calm inactivity delay (ms) after the pointer leaves the card before the polarizing crystal
/// plate docks itself cleanly back into the middle glass layer.
const CALM_RESET_MS: u32 = 5_000;

/// Double-tap window (microseconds) on the deck rim while already engaged to dock immediately.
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

/// Exact studio-frame `(left, top, width, height)` of the active `nv-lens-handle`, shared by
/// its layout style and `event_to_world` so `PointerDown` & captured `PointerMove` inside the
/// crystal plate always resolve via scroll-invariant `target_norm_x/y`.
fn handle_box_uv(pose: &NativeViewPose) -> (f32, f32, f32, f32) {
    let left = (pose.lens_center_uv.0 - HANDLE_SIZE_UV.0 * 0.5).clamp(0.06, 0.52);
    let top = (pose.lens_center_uv.1 - HANDLE_SIZE_UV.1 * 0.5).clamp(0.08, 0.56);
    (left, top, HANDLE_SIZE_UV.0, HANDLE_SIZE_UV.1)
}

/// Projects any pointer event into Blender world `(x, y)` on `BLOCK_Z = 1.007`.
///
/// Uses `target_norm_x/y` when present (scroll-invariant on `PointerDown` & captured moves).
/// When `norm` is `None` (uncaptured Web hover `PointerMove`/`PointerEnter`), reads the live
/// post-scroll bounding rect via `toys::live_stage_rect` so scrolled pages stay exact.
fn event_to_world(
    box_uv: Option<(f32, f32, f32, f32)>,
    stage_rect: Option<::nativeview::engine::LayoutRect>,
    cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
) -> Option<(f32, f32)> {
    if let (Some(b), Some(nx), Some(ny)) = (
        box_uv,
        cx.event().target_norm_x(),
        cx.event().target_norm_y(),
    ) {
        let u = b.0 + nx * b.2;
        let v = b.1 + ny * b.3;
        return Some(uv_to_world(u, v, BLOCK_Z));
    }
    let r = super::live_stage_rect("nativeview-toy", stage_rect)
        .filter(|r| r.width > 0. && r.height > 0.)?;
    let side = r.width.min(r.height).max(1.);
    let sq_x = r.x + (r.width - side) * 0.5;
    let sq_y = r.y + (r.height - side) * 0.5;
    let u = (cx.event().x() - sq_x) / side;
    let v = (cx.event().y() - sq_y) / side;
    Some(uv_to_world(u, v, BLOCK_Z))
}

#[derive(Clone, Copy)]
struct NativeViewHand {
    /// Resolved block under the initial down point (`Some(0..6)` via explicit block button OR
    /// exact isometric `hit_block_at_world`), or `None` when clicking empty deck rim.
    block: Option<usize>,
    /// Dedup slot (`0..6` for `nv-block-*`, `6` for `nativeview-lens`, `7` for `nv-lens-handle`).
    dedup_slot: usize,
    box_uv: Option<(f32, f32, f32, f32)>,
    pointer: u32,
    is_touch: bool,
    /// True when the down point landed on the active crystal handle (`TouchAction::NONE`), so
    /// 2D drags at any angle — including 58° NW/SE — are never rejected as vertical scroll.
    from_handle: bool,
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
    /// Per-target click deduplication (`0..6` for blocks, `6` for lens rim, `7` for handle).
    up_at: Rc<[Cell<Option<u64>>; 8]>,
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

    fn card_enter(&self, cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        // Touch emits synthetic PointerEnter on tap; never lock `hovered_card` on touch or
        // `IdleTimer` would stay suppressed on mobile after a tap/scroll.
        if cx.event().pointer_type() == 2 {
            return;
        }
        self.hovered_card.set(true);
        self.idle.cancel();
    }

    fn card_leave(&self, cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        if cx.event().pointer_type() == 2 {
            return;
        }
        self.hovered_card.set(false);
        self.mutate(|m| m.set_hover(false, None, false));
        let displaced = self.model.borrow().is_displaced();
        let cur = self.pose.peek();
        if displaced && cur.settled && !cur.dragging && self.hand.get().is_none() {
            self.idle.arm(CALM_RESET_MS);
        }
    }

    fn hover_enter(
        &self,
        box_uv: Option<(f32, f32, f32, f32)>,
        cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
    ) {
        if cx.event().pointer_type() == 2 {
            return;
        }
        self.hovered_card.set(true);
        self.idle.cancel();
        let world = event_to_world(box_uv, self.rect.peek(), cx);
        let allow_peek = !calm();
        self.mutate(|m| m.set_hover(true, world, allow_peek));
    }

    fn hover_leave(&self, cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        let ptr = cx.event().pointer_id();
        // If an uncaptured non-dragged touch/pen slid off the target, clear `hand` immediately
        // so pointer input and `IdleTimer` can never deadlock.
        if let Some(h) = self.hand.get()
            && h.pointer == ptr
            && !h.captured
            && !h.dragged
        {
            self.hand.set(None);
        }
        if cx.event().pointer_type() == 2 {
            return;
        }
        self.mutate(NativeViewModel::clear_peek);
    }

    fn hover_move(
        &self,
        box_uv: Option<(f32, f32, f32, f32)>,
        cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
    ) {
        if cx.event().pointer_type() == 2 || self.hand.get().is_some() {
            return;
        }
        let Some(world) = event_to_world(box_uv, self.rect.peek(), cx) else {
            return;
        };
        let mut m = self.model.borrow_mut();
        m.update_pointer_world(world, true);
        let next = m.pose();
        drop(m);
        if next.lens_fx_active {
            self.pose.set_if_changed(next);
        }
    }

    fn down(
        &self,
        explicit_block: Option<usize>,
        dedup_slot: usize,
        box_uv: Option<(f32, f32, f32, f32)>,
        from_handle: bool,
        cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
    ) {
        if cx.event().pointer_button() != 0 || self.hand.get().is_some() {
            return;
        }
        self.idle.cancel();
        let is_touch = cx.event().pointer_type() == 2;
        let target_node = cx.event().node();
        // Capture immediately for mouse, pen (`pointer_type != 2`), or touch inside the active
        // crystal handle (`TouchAction::NONE`). On docked/rim touch, defer capture until horizontal
        // intent so `TouchAction::PAN_Y` yields vertical page scroll cleanly on Web and Native.
        let captured = if !is_touch || from_handle {
            cx.set_pointer_capture(target_node)
        } else {
            false
        };
        let world = event_to_world(box_uv, self.rect.peek(), cx);
        if let Some(w) = world {
            self.model.borrow_mut().update_pointer_world(w, !is_touch);
        }
        // Resolve the true isometric block hit in Blender world XY (zero neighbor overlap!).
        let (block, local_hit) = match (explicit_block, world) {
            (Some(idx), Some((wx, wy))) => (Some(idx), block_local_hit(idx, wx, wy)),
            (Some(idx), None) => (Some(idx), (0., 0.)),
            (None, Some((wx, wy))) => match hit_block_at_world(wx, wy) {
                Some((idx, lh)) => (Some(idx), lh),
                None => (None, (0., 0.)),
            },
            (None, None) => (None, (0., 0.)),
        };
        self.hand.set(Some(NativeViewHand {
            block,
            dedup_slot,
            box_uv,
            pointer: cx.event().pointer_id(),
            is_touch,
            from_handle,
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
        if !hand.is_touch && (cx.event().pointer_buttons() & 1) == 0 {
            self.finish_hand(cx, hand, false);
            return;
        }
        // On Web, `CaptureSlots::owner_rect` caches `nv-lens-handle`'s rect at capture start rather
        // than tracking live CSS `left`/`top` moves, so pass `None` to project against the
        // stationary post-scroll `"nativeview-toy"` stage rect via `live_stage_rect`. On Skia /
        // Native, `target_norm_x/y` tracks live `visual_rect_of`, so re-evaluate `handle_box_uv`.
        let cur_box = if hand.from_handle {
            #[cfg(all(feature = "browser", target_arch = "wasm32"))]
            {
                None
            }
            #[cfg(not(all(feature = "browser", target_arch = "wasm32")))]
            {
                Some(handle_box_uv(&self.pose.peek()))
            }
        } else {
            hand.box_uv
        };
        if let Some(world) = event_to_world(cur_box, self.rect.peek(), cx) {
            self.model
                .borrow_mut()
                .update_pointer_world(world, !hand.is_touch);
        }
        let pt = pointer_xy(cx);
        let dx = pt.0 - hand.start.0;
        let dy = pt.1 - hand.start.1;
        if !hand.dragged {
            if dx.hypot(dy) < DRAG_FROM {
                return;
            }
            // When touch started on a `PAN_Y` surface (docked or outer rim), yield immediately to
            // vertical page scrolling; inside the engaged crystal handle (`from_handle == true`),
            // allow full 360° 2D drags (including 58° NW/SE isometric quadrants).
            if hand.is_touch && !hand.from_handle && dy.abs() > dx.abs() * 1.15 {
                self.hand.set(None);
                return;
            }
            hand.dragged = true;
            if !hand.captured {
                hand.captured = cx.set_pointer_capture(hand.target_node);
            }
            self.hand.set(Some(hand));
            let hint = event_to_world(cur_box, self.rect.peek(), cx);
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
        let now = cx.event().timestamp().0;
        if !cancelled || hand.dragged {
            self.up_at[hand.dedup_slot].set(Some(now));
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
        let was_engaged = self.model.borrow().is_engaged();
        if !was_engaged {
            // Entering from rest never starts a double-tap dock window, so rapid clicks advance
            // `Rest -> iOS -> Material 3` instead of immediately collapsing back to Rest.
            self.last_rim_tap.set(None);
            self.mutate(NativeViewModel::cycle_lens);
            return;
        }
        let prev = self.last_rim_tap.replace(Some(now));
        let is_double = prev.is_some_and(|p| now.saturating_sub(p) <= DOUBLE_TAP_US);
        if is_double {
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
            self.last_rim_tap.set(None);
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
            });
        let (stage, nv) = self.nativeview_stage(art_box, Placement::Card);
        let [enter, leave, up, cancel] = std::array::from_fn(|_| nv.clone());
        card_stage(card, place, stage)
            .on_pointer(InteractionEvent::PointerEnter, move |cx| {
                enter.card_enter(cx)
            })
            .on_pointer(InteractionEvent::PointerLeave, move |cx| {
                leave.card_leave(cx)
            })
            .on_pointer(InteractionEvent::PointerUp, move |cx| up.up(cx, false))
            .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                cancel.up(cx, true)
            })
    }

    /// Story-hero interactive NativeView Polarizing Platform Lens.
    pub fn nativeview_hero(&self) -> Node {
        let art_box = col(0.).position_relative().width_pct(88.).height_pct(88.);
        let (stage, nv) = self.nativeview_stage(art_box, Placement::Hero);
        let [enter, leave, up, cancel] = std::array::from_fn(|_| nv.clone());
        stage
            .on_pointer(InteractionEvent::PointerEnter, move |cx| {
                enter.card_enter(cx)
            })
            .on_pointer(InteractionEvent::PointerLeave, move |cx| {
                leave.card_leave(cx)
            })
            .on_pointer(InteractionEvent::PointerUp, move |cx| up.up(cx, false))
            .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                cancel.up(cx, true)
            })
    }

    fn nativeview_stage(
        &self,
        art_box: TypedStyle,
        placement: Placement,
    ) -> (Node, NativeViewState) {
        let nv = NativeViewState::new();
        let pose = nv.pose;
        let rect = nv.rect;

        // Pass 0 shader: strictly ABOVE `mid_vis` and BELOW `LAYER_TOP_DECK`, and OUTSIDE
        // `drop_shadow` so glowing cobalt-cyan beams and rim flares never cast dark shadows and
        // first-tap impacts on blocks `3..5` are immediately visible while `nv-mid` lifts.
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

        // Pass 1 shader: strictly ON TOP of `nv-top-deck` & `nv-blk-0..5` and OUTSIDE `drop_shadow`.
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

        // Monolith cover at exact museum rest with its studio drop-shadow; smoothly crossfades
        // into the split Cycles stack so hover peek never causes an abrupt luminance pop.
        let rest_monolith = Node::new()
            .style(move || {
                let swap = pose.get().layer_swap;
                fill()
                    .opacity((1. - swap).clamp(0., 1.))
                    .drop_shadow(4., 23., 17., rgba(0x233998, 74))
                    .pointer_events(PointerEvents::None)
            })
            .test_id("nv-monolith")
            .child(image(
                MONOLITH,
                "",
                fill()
                    .width_pct(100.)
                    .height_pct(100.)
                    .pointer_events(PointerEvents::None),
                ImageFit::Fill,
            ));

        let lower_plates = node(
            fill()
                .drop_shadow(4., 23., 17., rgba(0x233998, 74))
                .pointer_events(PointerEvents::None),
        )
        .children((LAYER_BOTTOM.static_image(), mid_vis));

        let upper_deck = node(
            fill()
                .drop_shadow(4., 18., 14., rgba(0x233998, 56))
                .pointer_events(PointerEvents::None),
        )
        .children((
            LAYER_TOP_DECK.static_image(),
            node(fill().pointer_events(PointerEvents::None)).children(block_visuals),
        ));

        let active_stack = Node::new()
            .style(move || {
                let cur = pose.get();
                fill()
                    .opacity(if cur.active_layers {
                        cur.layer_swap
                    } else {
                        0.
                    })
                    .pointer_events(PointerEvents::None)
            })
            .children((lower_plates, pulse_fx, upper_deck, lens_fx));

        // Outer deck & rim target: keeps `TouchAction::PAN_Y` ALWAYS so mobile users can scroll
        // freely past the card even while engaged, while resolving taps across all 6 blocks via
        // exact isometric `hit_block_at_world` with zero overlap!
        let [
            l_enter,
            l_leave,
            l_down,
            l_move,
            l_up,
            l_cancel,
            l_lost,
            l_press,
        ] = std::array::from_fn(|_| nv.clone());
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
                    .touch_action(TouchAction::PAN_Y)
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
                l_enter.hover_enter(Some(LENS_HIT_BOX), cx)
            })
            .on_pointer(InteractionEvent::PointerLeave, move |cx| {
                l_leave.hover_leave(cx)
            })
            .on_pointer(InteractionEvent::PointerDown, move |cx| {
                l_down.down(None, 6, Some(LENS_HIT_BOX), false, cx)
            })
            .on_pointer(InteractionEvent::PointerMove, move |cx| {
                l_move.hover_move(Some(LENS_HIT_BOX), cx);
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

        // Tightly-scoped 2D touch drag handle riding directly over the lifted crystal glass plate
        // (`TouchAction::NONE` ONLY over the glass plate while engaged; hidden & aria-hidden at
        // rest so it never traps mobile scroll or adds redundant keyboard tab stops).
        let [h_enter, h_leave, h_down, h_move, h_up, h_cancel, h_lost] =
            std::array::from_fn(|_| nv.clone());
        let handle_hit = Node::new()
            .style(move || {
                let cur = pose.get();
                let active = cur.engaged && cur.lens_alpha > 0.25;
                let (left, top, w, h) = handle_box_uv(&cur);
                TypedStyle::new()
                    .position_absolute()
                    .inset_left(Dimension::Percent(left * 100.))
                    .inset_top(Dimension::Percent(top * 100.))
                    .width_pct(w * 100.)
                    .height_pct(h * 100.)
                    .border_radius(18.)
                    .visibility(if active {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    })
                    .pointer_events(if active {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    })
                    .user_select(UserSelect::None)
                    .touch_action(TouchAction::NONE)
                    .cursor(if cur.dragging {
                        CursorKind::Grabbing
                    } else {
                        CursorKind::Grab
                    })
            })
            .aria(AriaProps::new().hidden(true))
            .test_id("nv-lens-handle")
            .on_pointer(InteractionEvent::PointerEnter, move |cx| {
                let b = handle_box_uv(&h_enter.pose.peek());
                h_enter.hover_enter(Some(b), cx)
            })
            .on_pointer(InteractionEvent::PointerLeave, move |cx| {
                h_leave.hover_leave(cx)
            })
            .on_pointer(InteractionEvent::PointerDown, move |cx| {
                let b = handle_box_uv(&h_down.pose.peek());
                h_down.down(None, 7, Some(b), true, cx)
            })
            .on_pointer(InteractionEvent::PointerMove, move |cx| {
                let b = handle_box_uv(&h_move.pose.peek());
                h_move.hover_move(Some(b), cx);
                h_move.moved(cx);
            })
            .on_pointer(InteractionEvent::PointerUp, move |cx| h_up.up(cx, false))
            .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                h_cancel.up(cx, true)
            })
            .on_pointer(InteractionEvent::LostPointerCapture, move |cx| {
                h_lost.up(cx, true)
            });

        // Six non-overlapping central focusable block buttons (`nv-block-0..5`) sitting above the
        // handle so tapping any block directly toggles it + fires its vertical signal pulse while
        // dragging from it slides the crystal plate smoothly across the isometric deck.
        let block_hits = (0..6)
            .map(|idx| {
                let box_uv = BLOCK_CORE_BOXES[idx];
                let [b_enter, b_leave, b_down, b_move, b_up, b_cancel, b_lost, b_press] =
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
                            .border_radius(8.)
                            .pointer_events(PointerEvents::Auto)
                            .user_select(UserSelect::None)
                            .touch_action(TouchAction::PAN_Y)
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
                        b_enter.hover_enter(Some(box_uv), cx)
                    })
                    .on_pointer(InteractionEvent::PointerLeave, move |cx| {
                        b_leave.hover_leave(cx)
                    })
                    .on_pointer(InteractionEvent::PointerDown, move |cx| {
                        b_down.down(Some(idx), idx, Some(box_uv), false, cx)
                    })
                    .on_pointer(InteractionEvent::PointerMove, move |cx| {
                        b_move.hover_move(Some(box_uv), cx);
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
            handle_hit,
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
        assert!(
            source.contains("uniform float iScale;"),
            "shader must declare built-in iScale for DPR-independent strokes"
        );
        #[cfg(not(any(feature = "web", feature = "browser")))]
        {
            assert!(NativeViewFx::SKSL.is_some(), "missing SKSL target");
            assert!(NativeViewFx::MSL.is_some(), "missing MSL target");
            assert!(NativeViewFx::HLSL.is_some(), "missing HLSL target");
        }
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

    #[test]
    fn block_core_hit_boxes_never_overlap_each_other() {
        for (i, &(l1, t1, w1, h1)) in BLOCK_CORE_BOXES.iter().enumerate() {
            for (j, &(l2, t2, w2, h2)) in BLOCK_CORE_BOXES.iter().enumerate().skip(i + 1) {
                let sep_x = l1 + w1 <= l2 || l2 + w2 <= l1;
                let sep_y = t1 + h1 <= t2 || t2 + h2 <= t1;
                assert!(
                    sep_x || sep_y,
                    "nv-block-{i} {:?} overlaps nv-block-{j} {:?}",
                    (l1, t1, w1, h1),
                    (l2, t2, w2, h2)
                );
            }
        }
    }
}
