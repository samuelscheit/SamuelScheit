//! Interactive Spacebar Hot-Swap Mechanical Soul: two-stage Cherry MX tactile actuation with
//! off-center Spacebar stabilizer tilt, Cycles-rendered hot-swap PCB + coiled brass springs +
//! chrome wire stabilizer + physical gold `SND` DIP switch (zero floating HTML pills!), Cycles
//! cat expressions, subsurface PBT legend glow, and lightweight `•••` -> `→` -> Cat optical pulse.

mod physics;

use physics::{
    BAR_PARK_SCALE_DROP, CARD_BAR_LIFT_SHIFT_Y, CatMood, KeyId, LIFT_PARK_UV, LIFT_TILT_DEG,
    PRESS_DX, PRESS_DY, SpacebarModel, SpacebarPose,
};

use super::*;
use ::nativeview::{
    abi::{Dimension, InteractionEvent},
    modules::media_fit::ImageFit,
    reactive::{on_cleanup, untrack},
    tables::{
        TouchAction,
        tables::{Accessibility, AriaTriState, DebugId, PointerEvents, UserSelect},
    },
    view::{EventCx, FrameLoop, LeafNode, NodeRef, use_frame_loop, use_node_rect, use_node_ref},
};
use nativeview_shader::{NodeShaderExt, ShaderUniforms, ShaderView};
use nativeview_shader_macros::include_shader;
use std::cell::{Cell, RefCell};

#[cfg(any(feature = "web", feature = "browser"))]
include_shader! {
    #[allow(dead_code)]
    struct SpacebarFx;
    path = "shaders/spacebar.wesl";
    targets = [glsl_es300];
}
#[cfg(not(any(feature = "web", feature = "browser")))]
include_shader! {
    #[allow(dead_code)]
    struct SpacebarFx;
    path = "shaders/spacebar.wesl";
    targets = [sksl, glsl_es300, msl, hlsl];
}

const MONOLITH: &str = "/media/art/spacebar.webp";
// Exact 1080px bounds from `site/artwork/parts.json`.
const TOP_PCB: Part = Part::new(
    "/media/art/space-top-pcb.webp",
    0.18889,
    0.26111,
    0.75185,
    0.30370,
);
const BAR_PCB: Part = Part::new(
    "/media/art/space-bar-pcb.webp",
    0.08704,
    0.41019,
    0.77593,
    0.39074,
);
const KEY_ESC: Part = Part::new(
    "/media/art/space-esc.webp",
    0.20000,
    0.23333,
    0.26111,
    0.22778,
);
const KEY_DOTS: Part = Part::new(
    "/media/art/space-dots.webp",
    0.43426,
    0.27593,
    0.26111,
    0.22963,
);
const KEY_ARROW: Part = Part::new(
    "/media/art/space-arrow.webp",
    0.66759,
    0.32130,
    0.26111,
    0.22778,
);
const KEY_BAR: Part = Part::new(
    "/media/art/space-bar.webp",
    0.09815,
    0.38148,
    0.75370,
    0.40370,
);
const CAT_NORMAL: Part = Part::new(
    "/media/art/space-cat.webp",
    0.38981,
    0.47778,
    0.16111,
    0.11481,
);
const CAT_BLINK: Part = Part::new(
    "/media/art/space-cat-blink.webp",
    0.38981,
    0.47778,
    0.16111,
    0.11481,
);
const CAT_PERK: Part = Part::new(
    "/media/art/space-cat-perk.webp",
    0.38981,
    0.47222,
    0.16296,
    0.12037,
);

/// Calm inactivity delay (ms) before unseated keycaps gently snap back onto their MX stems.
const CALM_RESET_MS: u32 = 10_000;
/// Double-tap window (microseconds) for toggling hot-swap extraction without needing vertical drag.
const DOUBLE_TAP_US: u64 = 360_000;
/// Upward drag threshold (logical px) on mouse/pen before stem pull preview begins.
const PULL_START_PX: f32 = 12.0;
/// Upward drag distance (logical px) at which the keycap snaps free off its Cherry MX cross-stem.
const PULL_COMMIT_PX: f32 = 28.0;

fn key_part(id: KeyId) -> Part {
    match id {
        KeyId::Esc => KEY_ESC,
        KeyId::Dots => KEY_DOTS,
        KeyId::Arrow => KEY_ARROW,
        KeyId::Bar => KEY_BAR,
    }
}

/// Orthographic X-axis slant angle (degrees) matching Blender `covers.py` (`atan2(0.03244, 0.13155)`).
const KEY_SLANT_DEG: f32 = 13.85;

/// Rotated hit boxes `(left, top, width, height)` in studio UV aligned along `KEY_SLANT_DEG` so
/// `Bar` and top-row keys (`Esc`, `Dots`, `Arrow`) are 100% disjoint with zero overlap.
const KEY_HIT_RECTS: [(f32, f32, f32, f32); 4] = [
    (0.2239, 0.2495, 0.2114, 0.1640), // Esc
    (0.4574, 0.2937, 0.2114, 0.1698), // Dots
    (0.6909, 0.3379, 0.2114, 0.1698), // Arrow
    (0.1338, 0.4571, 0.6800, 0.2280), // Bar
];

/// Interactive button boxes for exposed Cherry MX cross-stems when their keycaps are pulled off
/// (strictly disjoint from parked top-row keycaps and `DIP_BOX`).
const STEM_BOXES: [(f32, f32, f32, f32); 4] = [
    (0.274, 0.285, 0.110, 0.100), // Esc stem
    (0.508, 0.329, 0.110, 0.100), // Dots stem
    (0.741, 0.373, 0.110, 0.100), // Arrow stem
    (0.415, 0.505, 0.120, 0.110), // Bar center stem
];

/// Interactive button box centered on the physical gold `SND` DIP switch (`dip_center = 0.603, 0.605`).
const DIP_BOX: (f32, f32, f32, f32) = (0.545, 0.555, 0.125, 0.105);

fn build_uniforms(pose: &SpacebarPose, pass: f32) -> ShaderUniforms {
    let master = if pass < 0.5 {
        if pose.top_pcb_fx_active { 1. } else { 0. }
    } else if pass < 1.5 {
        if pose.bar_pcb_fx_active { 1. } else { 0. }
    } else if pose.key_fx_active {
        1.
    } else {
        0.
    };
    ShaderUniforms::new()
        .with_vec4(
            "uMode",
            [
                pass,
                pose.sound_slide,
                pose.lift[KeyId::Bar as usize],
                master,
            ],
        )
        .with_vec4("uPress", pose.press)
        .with_vec4("uLift", pose.lift)
        .with_vec4(
            "uPulse",
            [
                pose.typing_wave,
                pose.gateway_pulse,
                pose.trace_pulse,
                pose.bar_tilt_norm,
            ],
        )
}

fn is_interactive_target(cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) -> bool {
    let store = cx.store();
    let mut cur = Some(cx.target());
    while let Some(id) = cur {
        if let Some(a) = store.try_row::<Accessibility>(id)
            && matches!(
                a.role(),
                Some(
                    AriaRole::Button
                        | AriaRole::Link
                        | AriaRole::Switch
                        | AriaRole::Checkbox
                        | AriaRole::Radio
                        | AriaRole::Slider
                        | AriaRole::TextBox
                        | AriaRole::SearchBox
                        | AriaRole::Tab
                )
            )
        {
            return true;
        }
        cur = store.parent(id);
    }
    false
}

fn is_own_spacebar_key_target(cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) -> bool {
    let store = cx.store();
    let mut cur = Some(cx.target());
    while let Some(id) = cur {
        if let Some(d) = store.try_row::<DebugId>(id)
            && d.test_id().starts_with("spacebar-key-")
        {
            return true;
        }
        cur = store.parent(id);
    }
    false
}

#[derive(Clone, Copy)]
struct KeyHand {
    id: KeyId,
    pointer: u32,
    is_touch: bool,
    target_node: ::nativeview::store::NodeId,
    captured: bool,
    start: (f32, f32),
    down_at: u64,
    started_unseated: bool,
    pulling: bool,
    pull_committed: bool,
}

#[derive(Clone)]
struct SpacebarState {
    model: Rc<RefCell<SpacebarModel>>,
    pose: LocalSignal<SpacebarPose>,
    stage: NodeRef,
    rect: ::nativeview::reactive::ReadSignal<Option<::nativeview::engine::LayoutRect>>,
    frames: FrameLoop,
    idle: IdleTimer,
    hands: Rc<[Cell<Option<KeyHand>>; 4]>,
    up_at: Rc<[Cell<Option<u64>>; 4]>,
    last_tap_at: Rc<[Cell<Option<u64>>; 4]>,
}

impl SpacebarState {
    fn new() -> Self {
        let model = Rc::new(RefCell::new(SpacebarModel::new()));
        let pose = LocalSignal::new(model.borrow().pose());
        let stage = use_node_ref();
        let rect = use_node_rect(stage);
        let hands: Rc<[Cell<Option<KeyHand>>; 4]> = Rc::new([
            Cell::new(None),
            Cell::new(None),
            Cell::new(None),
            Cell::new(None),
        ]);
        let idle_slot: Rc<RefCell<Option<IdleTimer>>> = Rc::new(RefCell::new(None));

        let m_tick = model.clone();
        let h_tick = hands.clone();
        let i_tick = idle_slot.clone();
        let frames = use_frame_loop(move |dt| {
            let mut m = m_tick.borrow_mut();
            let running = m.step(dt, calm());
            let next = m.pose();
            let any_hand = h_tick.iter().any(|h| h.get().is_some());
            let schedule_idle = !running && !any_hand && m.any_unseated();
            drop(m);
            pose.set_if_changed(next);
            if schedule_idle && let Some(timer) = i_tick.borrow().as_ref() {
                timer.arm(CALM_RESET_MS);
            }
            running
        });

        let m_idle = model.clone();
        let f_idle = frames.clone();
        let h_idle = hands.clone();
        let idle = IdleTimer::new(move || {
            if h_idle.iter().any(|h| h.get().is_some()) {
                return;
            }
            let mut m = m_idle.borrow_mut();
            if !m.any_unseated() {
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
            hands,
            up_at: Rc::new([
                Cell::new(None),
                Cell::new(None),
                Cell::new(None),
                Cell::new(None),
            ]),
            last_tap_at: Rc::new([
                Cell::new(None),
                Cell::new(None),
                Cell::new(None),
                Cell::new(None),
            ]),
        }
    }

    fn mutate<R>(&self, f: impl FnOnce(&mut SpacebarModel) -> R) -> R {
        let instant = calm();
        let mut m = self.model.borrow_mut();
        let out = f(&mut m);
        if instant {
            m.snap_for_reduced_motion();
        }
        let next = m.pose();
        let any_hand = self.hands.iter().any(|h| h.get().is_some());
        let needs_tick = !instant || m.has_pending_timers();
        let schedule_idle = !needs_tick && !any_hand && m.any_unseated();
        drop(m);
        self.pose.set_if_changed(next);
        if needs_tick {
            self.idle.cancel();
            self.frames.start();
        } else if schedule_idle {
            self.idle.arm(CALM_RESET_MS);
        } else {
            self.idle.cancel();
        }
        out
    }

    fn maybe_thock(&self, deep: bool) {
        if self.model.borrow().is_sound_on() {
            play_key_thock(deep);
        }
    }

    fn rearm_idle_if_needed(&self) {
        let any_hand = self.hands.iter().any(|h| h.get().is_some());
        if !any_hand && self.model.borrow().any_unseated() {
            self.idle.arm(CALM_RESET_MS);
        }
    }

    fn key_down(&self, id: KeyId, cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        if cx.event().pointer_button() != 0 {
            return;
        }
        let idx = id as usize;
        if self.hands[idx].get().is_some() {
            return;
        }
        self.idle.cancel();
        for (j, slot) in self.last_tap_at.iter().enumerate() {
            if j != idx {
                slot.set(None);
            }
        }
        let is_touch = cx.event().pointer_type() == 2;
        let target_node = cx.event().node();
        let started_unseated = self.model.borrow().is_unseated(id);
        let captured = if !is_touch {
            cx.set_pointer_capture(target_node)
        } else {
            false
        };
        let local_x = cx
            .event()
            .target_norm_x()
            .map_or(0., |nx| (nx * 2. - 1.).clamp(-1., 1.));

        self.hands[idx].set(Some(KeyHand {
            id,
            pointer: cx.event().pointer_id(),
            is_touch,
            target_node,
            captured,
            start: pointer_xy(cx),
            down_at: cx.event().timestamp().0,
            started_unseated,
            pulling: false,
            pull_committed: false,
        }));

        if !started_unseated {
            let pid = cx.event().pointer_id();
            self.mutate(|m| m.pointer_down(id, pid, local_x));
            self.maybe_thock(id == KeyId::Bar);
        }
    }

    fn key_move(&self, id: KeyId, cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        let idx = id as usize;
        let Some(mut hand) = self.hands[idx]
            .get()
            .filter(|h| h.pointer == cx.event().pointer_id())
        else {
            return;
        };
        if !hand.is_touch && (cx.event().pointer_buttons() & 1) == 0 {
            self.finish_key_hand(cx, hand, false);
            return;
        }
        let pt = pointer_xy(cx);
        let dx = pt.0 - hand.start.0;
        let dy = pt.1 - hand.start.1;

        // On touch, vertical swipes ALWAYS belong to mobile page scrolling (`TouchAction::PAN_Y`),
        // whether seated or unseated — yield cleanly so scrolling never re-seats or sticks a cap.
        if hand.is_touch {
            if dy.abs() > DRAG_FROM && dy.abs() > dx.abs() * 1.15 {
                self.hands[idx].set(None);
                self.last_tap_at[idx].set(None);
                if !hand.started_unseated {
                    self.mutate(|m| m.release_key(id));
                } else {
                    self.rearm_idle_if_needed();
                }
            }
            return;
        }
        if hand.started_unseated {
            return;
        }

        // On mouse & pen: pulling upward (`dy < -PULL_START_PX`) extracts the keycap off its MX stem!
        if !hand.pulling && dy < -PULL_START_PX && -dy > dx.abs() * 0.8 {
            hand.pulling = true;
            self.hands[idx].set(Some(hand));
        }
        if hand.pulling && !hand.pull_committed {
            let frac = ((-dy - PULL_START_PX) / (PULL_COMMIT_PX - PULL_START_PX)).clamp(0., 1.);
            if frac >= 1.0 {
                hand.pull_committed = true;
                self.hands[idx].set(Some(hand));
                self.mutate(|m| m.set_unseated(id, true));
                self.maybe_thock(false);
            } else {
                self.mutate(|m| m.preview_pull(id, frac * 0.42));
            }
        }
    }

    fn key_leave(&self, id: KeyId, cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        let idx = id as usize;
        if let Some(hand) = self.hands[idx].get()
            && hand.pointer == cx.event().pointer_id()
            && !hand.captured
            && !hand.pulling
        {
            self.hands[idx].set(None);
            self.mutate(|m| m.release_key(id));
        }
    }

    fn finish_key_hand(
        &self,
        cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
        hand: KeyHand,
        cancelled: bool,
    ) {
        let idx = hand.id as usize;
        self.hands[idx].set(None);
        if hand.captured {
            let _ = cx.release_pointer_capture(hand.target_node);
        }
        let now = cx.event().timestamp().0;
        if !cancelled || hand.pulling {
            self.up_at[idx].set(Some(now));
        }
        if hand.pull_committed {
            // If the lift spring already settled while held (or under ReducedMotion), arm the
            // calm inactivity return timer now that the last hand has released.
            self.rearm_idle_if_needed();
            return;
        }
        if hand.pulling {
            // Released before stem breakaway -> spring keycap smoothly back down onto stem
            self.mutate(|m| m.set_unseated(hand.id, false));
            return;
        }
        if hand.started_unseated {
            if !cancelled {
                self.last_tap_at[idx].set(None);
                self.mutate(|m| m.set_unseated(hand.id, false));
                self.maybe_thock(hand.id == KeyId::Bar);
            } else {
                self.rearm_idle_if_needed();
            }
            return;
        }
        let pid = hand.pointer;
        if cancelled {
            self.mutate(|m| m.release_key(hand.id));
            return;
        }
        self.mutate(|m| {
            m.pointer_up(hand.id, pid);
        });
        // On touch devices (where vertical swipes scroll the page), double-tapping a seated keycap
        // pops it cleanly off its Cherry MX stem; rapid mouse clicking stays pure mechanical typing!
        if hand.is_touch && now.saturating_sub(hand.down_at) <= DOUBLE_TAP_US {
            let prev = self.last_tap_at[idx].replace(Some(now));
            if prev.is_some_and(|p| now.saturating_sub(p) <= DOUBLE_TAP_US) {
                self.last_tap_at[idx].set(None);
                self.mutate(|m| m.set_unseated(hand.id, true));
            }
        }
    }

    fn key_up(
        &self,
        id: KeyId,
        cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
        cancelled: bool,
    ) {
        if !cancelled && cx.event().pointer_button() != 0 && cx.event().pointer_buttons() != 0 {
            return;
        }
        let idx = id as usize;
        let Some(hand) = self.hands[idx]
            .get()
            .filter(|h| h.pointer == cx.event().pointer_id())
        else {
            return;
        };
        self.finish_key_hand(cx, hand, cancelled);
    }

    fn container_up(
        &self,
        cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
        cancelled: bool,
    ) {
        for id in KeyId::ALL {
            self.key_up(id, cx, cancelled);
        }
    }

    fn key_press(&self, id: KeyId, now: u64) {
        let idx = id as usize;
        if is_recent_pointer_up(self.up_at[idx].take(), now) {
            return;
        }
        if self.model.borrow().is_unseated(id) {
            self.mutate(|m| m.set_unseated(id, false));
        } else {
            self.mutate(|m| m.tap(id, 0.));
        }
        self.maybe_thock(id == KeyId::Bar);
    }

    fn press_bare_stem(&self, id: KeyId) {
        self.mutate(|m| m.tap(id, 0.));
        self.maybe_thock(false);
    }

    fn toggle_dip_sound(&self) {
        let on = self.mutate(SpacebarModel::toggle_sound);
        if on {
            play_key_thock(false);
        }
    }
}

impl Ui {
    /// Homepage Spacebar card with hot-swap PCB, tactile MX switches, and zero HTML pills.
    pub fn with_spacebar(&self, card: Node, place: TypedStyle) -> Node {
        // Keep `drop_shadow` strictly off the outer `art_box` so glowing PCB/keycap shaders never
        // cast dark rectangular shadows.
        let art_box = col(0.)
            .position_absolute()
            .width_pct(85.)
            .height_pct(76.)
            .inset_right(Dimension::Percent(-12.))
            .inset_bottom(Dimension::Percent(-13.))
            .at_with(MediaQuery::compact(), |m| m.width_pct(62.))
            .rotate(-1.);
        let sb = SpacebarState::new();
        let stage = self.spacebar_stage(sb.clone(), art_box, Placement::Card);
        let fb_up = sb.clone();
        let fb_cancel = sb;
        card_stage(card, place, stage)
            .on_pointer(InteractionEvent::PointerUp, move |cx| {
                fb_up.container_up(cx, false)
            })
            .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                fb_cancel.container_up(cx, true)
            })
    }

    /// Story-hero interactive Spacebar keyboard.
    pub fn spacebar_hero(&self) -> Node {
        let art_box = col(0.)
            .position_relative()
            .width_pct(92.)
            .height_pct(90.)
            .rotate(-1.);
        let sb = SpacebarState::new();
        let fb_up = sb.clone();
        let fb_cancel = sb.clone();
        self.spacebar_stage(sb, art_box, Placement::Hero)
            .on_pointer(InteractionEvent::PointerUp, move |cx| {
                fb_up.container_up(cx, false)
            })
            .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                fb_cancel.container_up(cx, true)
            })
    }

    fn spacebar_stage(&self, sb: SpacebarState, art_box: TypedStyle, placement: Placement) -> Node {
        let pose = sb.pose;
        let rect = sb.rect;

        // 1. Calm resting Cycles monolith (`spacebar.webp`) matching the cover pixel-for-pixel.
        let rest_monolith = Node::new()
            .style(move || {
                fill()
                    .opacity(1. - pose.get().layer_swap)
                    .drop_shadow(1., 18., 14., rgba(0x493abb, 68))
                    .pointer_events(PointerEvents::None)
            })
            .test_id("spacebar-monolith")
            .child(image(
                MONOLITH,
                "",
                fill()
                    .width_pct(100.)
                    .height_pct(100.)
                    .pointer_events(PointerEvents::None),
                ImageFit::Contain,
            ));

        // Helper for top-row keycap visuals (moving along switch travel ONLY while seated, or
        // floating calmly in their inspection pose when unseated so bare-stem actuations never bob
        // detached keycaps in mid-air).
        let make_top_vis = |id: KeyId| {
            let part = key_part(id);
            let idx = id as usize;
            let park = LIFT_PARK_UV[idx];
            let tilt = LIFT_TILT_DEG[idx];
            Node::new()
                .style(move || {
                    let cur = pose.get();
                    let p = cur.press[idx];
                    let l = cur.lift[idx];
                    let seated = (1. - l).clamp(0., 1.);
                    let side = studio_side(rect.get(), 240.);
                    let dx = (PRESS_DX * p * seated + park.0 * l) * side;
                    let dy = (PRESS_DY * p * seated + park.1 * l) * side;
                    let s = 1. + 0.04 * l;
                    let mut st = part
                        .box_style()
                        .translate(dx, dy)
                        .scale_xy(s, s)
                        .rotate(tilt * l);
                    if l > 0.02 {
                        st = st.drop_shadow(
                            2. * l,
                            10. + 14. * l,
                            8. + 10. * l,
                            rgba(0x131842, (58. * l) as u8),
                        );
                    }
                    st
                })
                .child(part.layer_image())
        };

        // 2. Exposed top-row PCB + Pass 0 shader strictly BETWEEN top PCB and lifted top keycaps
        let top_pcb_vis = Node::new()
            .style(
                fill()
                    .drop_shadow(1., 18., 14., rgba(0x493abb, 68))
                    .pointer_events(PointerEvents::None),
            )
            .child(TOP_PCB.static_image());

        let top_pcb_fx = Show::new(
            move || pose.get().top_pcb_fx_active,
            move || {
                let sv = move || {
                    let cur = pose.get();
                    ShaderView::custom(SpacebarFx::source())
                        .uniforms(build_uniforms(&cur, 0.0))
                        .animate(false)
                };
                LeafNode::new()
                    .style(
                        fill()
                            .width_pct(100.)
                            .height_pct(100.)
                            .pointer_events(PointerEvents::None),
                    )
                    .shader(sv)
                    .aria(AriaProps::new().hidden(true))
                    .test_id("spacebar-top-pcb-fx")
            },
        );

        // 3. Exposed Spacebar PCB + central MX switch + chrome wire stabilizer + gold SND DIP switch
        let bar_pcb_vis = Node::new()
            .style(
                fill()
                    .drop_shadow(1., 18., 14., rgba(0x493abb, 68))
                    .pointer_events(PointerEvents::None),
            )
            .child(BAR_PCB.static_image());

        // 4. Pass 1 WESL shader (strictly BETWEEN `space-bar-pcb` and floating Spacebar keycap,
        // outside `drop_shadow`, mounted ONLY while Spacebar is lifted): sliding ivory-gold DIP
        // actuator + glowing amber SMD LED + exact 45° copper trace shimmer + Bar north-LED flare.
        let bar_pcb_fx = Show::new(
            move || pose.get().bar_pcb_fx_active,
            move || {
                let sv = move || {
                    let cur = pose.get();
                    ShaderView::custom(SpacebarFx::source())
                        .uniforms(build_uniforms(&cur, 1.0))
                        .animate(false)
                };
                LeafNode::new()
                    .style(
                        fill()
                            .width_pct(100.)
                            .height_pct(100.)
                            .pointer_events(PointerEvents::None),
                    )
                    .shader(sv)
                    .aria(AriaProps::new().hidden(true))
                    .test_id("spacebar-pcb-fx")
            },
        );

        // 5. Spacebar keycap + 3 Cycles cat expressions moving together (press gated by `seated`
        // + off-center stabilizer tilt + hot-swap park into the clean front inspection tray!).
        let cat_layer = |part: Part, when: CatMood| {
            Node::new()
                .style(move || {
                    let cur = pose.get();
                    part.box_style()
                        .opacity(if cur.mood == when { 1. } else { 0. })
                        .translate(0., cur.cat_hop * 1.1)
                        .rotate(cur.cat_tilt_deg)
                })
                .child(part.layer_image())
        };
        let bar_assembly = Node::new()
            .style(move || {
                let cur = pose.get();
                let idx = KeyId::Bar as usize;
                let p = cur.press[idx];
                let l = cur.lift[idx];
                let seated = (1. - l).clamp(0., 1.);
                let side = studio_side(rect.get(), 240.);
                let park = LIFT_PARK_UV[idx];
                let dx = (PRESS_DX * p * seated + park.0 * l) * side;
                let dy = (PRESS_DY * p * seated + park.1 * l) * side;
                let s = 1. - BAR_PARK_SCALE_DROP * l;
                let rot = cur.bar_tilt_deg * seated + LIFT_TILT_DEG[idx] * l;
                let mut st = fill()
                    .pointer_events(PointerEvents::None)
                    .translate(dx, dy)
                    .scale_xy(s, s)
                    .rotate(rot);
                if l > 0.02 {
                    st = st.drop_shadow(
                        2. * l,
                        10. + 16. * l,
                        8. + 12. * l,
                        rgba(0x092592, (62. * l) as u8),
                    );
                }
                st
            })
            .children((
                KEY_BAR.static_image(),
                cat_layer(CAT_NORMAL, CatMood::Normal),
                cat_layer(CAT_PERK, CatMood::Perk),
                cat_layer(CAT_BLINK, CatMood::Blink),
            ));

        let active_stack = Node::new()
            .style(move || {
                fill()
                    .opacity(pose.get().layer_swap)
                    .pointer_events(PointerEvents::None)
            })
            .children((
                top_pcb_vis,
                top_pcb_fx,
                make_top_vis(KeyId::Esc),
                make_top_vis(KeyId::Dots),
                make_top_vis(KeyId::Arrow),
                bar_pcb_vis,
                bar_pcb_fx,
                bar_assembly,
            ));

        // 6. Pass 2 WESL shader (strictly ON TOP of keycaps, outside `drop_shadow`, mounted ONLY
        // when keys press or optical pulses run): subsurface PBT legend glows, optical 3-dot
        // ripple, and lightweight `•••` -> `→` -> Cat gateway solenoid pulse.
        let key_fx = Show::new(
            move || pose.get().key_fx_active,
            move || {
                let sv = move || {
                    let cur = pose.get();
                    ShaderView::custom(SpacebarFx::source())
                        .uniforms(build_uniforms(&cur, 2.0))
                        .animate(false)
                };
                LeafNode::new()
                    .style(
                        fill()
                            .width_pct(100.)
                            .height_pct(100.)
                            .pointer_events(PointerEvents::None),
                    )
                    .shader(sv)
                    .aria(AriaProps::new().hidden(true))
                    .test_id("spacebar-key-fx")
            },
        );

        // 7. Physical gold `SND` DIP switch button on the Spacebar PCB (mounted via `Show::new`
        // ONLY while Spacebar is unseated — zero hidden DOM/SSR buttons at museum rest, valid
        // WAI-ARIA 1.2 `role="switch"` + `aria-checked`, zero floating HTML pills!).
        let dip_sb = sb.clone();
        let dip_btn = Show::new(
            move || pose.get().dip_exposed,
            move || {
                let dip_sb = dip_sb.clone();
                Node::new()
                    .style(
                        TypedStyle::new()
                            .position_absolute()
                            .inset_left(Dimension::Percent(DIP_BOX.0 * 100.))
                            .inset_top(Dimension::Percent(DIP_BOX.1 * 100.))
                            .width_pct(DIP_BOX.2 * 100.)
                            .height_pct(DIP_BOX.3 * 100.)
                            .border_radius(8.)
                            .pointer_events(PointerEvents::Auto)
                            .cursor(CursorKind::Pointer)
                            .user_select(UserSelect::None)
                            .touch_action(TouchAction::MANIPULATION),
                    )
                    .aria(
                        AriaProps::new()
                            .role(AriaRole::Switch)
                            .label(move || {
                                if pose.get().sound_on {
                                    "Sound DIP switch ON. Flip to mute mechanical switch clicks"
                                        .to_owned()
                                } else {
                                    "Sound DIP switch OFF. Flip to enable mechanical switch clicks"
                                        .to_owned()
                                }
                            })
                            .checked(move || {
                                if pose.get().sound_on {
                                    AriaTriState::True
                                } else {
                                    AriaTriState::False
                                }
                            }),
                    )
                    .test_id("spacebar-sound")
                    .on_press(move |_| dip_sb.toggle_dip_sound())
            },
        );

        // 8. Exposed Cherry MX cross-stem click targets (mounted via `Show::new` ONLY while their
        // keycap is unseated — zero hidden DOM/SSR buttons at rest!).
        let stem_hits = KeyId::ALL
            .into_iter()
            .map(|id| {
                let idx = id as usize;
                let (l, t, w, h) = STEM_BOXES[idx];
                let s_press = sb.clone();
                let tid = match id {
                    KeyId::Esc => "spacebar-stem-esc",
                    KeyId::Dots => "spacebar-stem-dots",
                    KeyId::Arrow => "spacebar-stem-arrow",
                    KeyId::Bar => "spacebar-stem-bar",
                };
                Show::new(
                    move || {
                        let cur = pose.get();
                        cur.unseated[idx] && cur.lift[idx] > 0.45
                    },
                    move || {
                        let s_press = s_press.clone();
                        Node::new()
                            .style(
                                TypedStyle::new()
                                    .position_absolute()
                                    .inset_left(Dimension::Percent(l * 100.))
                                    .inset_top(Dimension::Percent(t * 100.))
                                    .width_pct(w * 100.)
                                    .height_pct(h * 100.)
                                    .border_radius(10.)
                                    .pointer_events(PointerEvents::Auto)
                                    .cursor(CursorKind::Pointer)
                                    .user_select(UserSelect::None)
                                    .touch_action(TouchAction::MANIPULATION),
                            )
                            .aria(
                                AriaProps::new()
                                    .role(AriaRole::Button)
                                    .label("Actuate bare Cherry MX cross-stem"),
                            )
                            .test_id(tid)
                            .on_press(move |_| s_press.press_bare_stem(id))
                    },
                )
            })
            .collect::<Vec<_>>();

        // 9. Four slanted keycap semantic hit targets aligned along `KEY_SLANT_DEG` (13.85°) so
        // `Bar` and top-row keys never overlap, and never shift down on press. `Bar` is ordered
        // first (below top-row in hit Z-order) and wrapped in a `fill()` transform matching
        // `bar_assembly` in exact lockstep so parked scale + rotation align pixel-for-pixel.
        let make_key_hit = |id: KeyId| {
            let idx = id as usize;
            let (hl, ht, hw, hh) = KEY_HIT_RECTS[idx];
            let park = LIFT_PARK_UV[idx];
            let s_down = sb.clone();
            let s_move = sb.clone();
            let s_up = sb.clone();
            let s_leave = sb.clone();
            let s_cancel = sb.clone();
            let s_lost = sb.clone();
            let s_press = sb.clone();

            let hit = Node::new()
                .style(move || {
                    let cur = pose.get();
                    let l = cur.lift[idx];
                    let side = studio_side(rect.get(), 240.);
                    let mut st = TypedStyle::new()
                        .position_absolute()
                        .inset_left(Dimension::Percent(hl * 100.))
                        .inset_top(Dimension::Percent(ht * 100.))
                        .width_pct(hw * 100.)
                        .height_pct(hh * 100.)
                        .border_radius(14.)
                        .cursor(if cur.unseated[idx] {
                            CursorKind::Pointer
                        } else {
                            CursorKind::Grab
                        })
                        .pointer_events(PointerEvents::Auto)
                        .user_select(UserSelect::None)
                        .touch_action(TouchAction::PAN_Y);
                    if id == KeyId::Bar {
                        st = st.rotate(KEY_SLANT_DEG);
                    } else {
                        let s = 1. + 0.04 * l;
                        st = st
                            .translate(park.0 * l * side, park.1 * l * side)
                            .scale_xy(s, s)
                            .rotate(KEY_SLANT_DEG + LIFT_TILT_DEG[idx] * l);
                    }
                    st
                })
                .aria(
                    AriaProps::new()
                        .role(AriaRole::Button)
                        .label(move || id.label(pose.get().unseated[idx]).to_owned())
                        .pressed(move || {
                            let cur = pose.get();
                            if cur.down[idx] || cur.unseated[idx] {
                                AriaTriState::True
                            } else {
                                AriaTriState::False
                            }
                        }),
                )
                .test_id(id.test_id())
                .on_pointer(InteractionEvent::PointerDown, move |cx| {
                    s_down.key_down(id, cx)
                })
                .on_pointer(InteractionEvent::PointerMove, move |cx| {
                    s_move.key_move(id, cx)
                })
                .on_pointer(InteractionEvent::PointerUp, move |cx| {
                    s_up.key_up(id, cx, false)
                })
                .on_pointer(InteractionEvent::PointerLeave, move |cx| {
                    s_leave.key_leave(id, cx)
                })
                .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                    s_cancel.key_up(id, cx, true)
                })
                .on_pointer(InteractionEvent::LostPointerCapture, move |cx| {
                    s_lost.key_up(id, cx, true)
                })
                .on_press(move |cx| s_press.key_press(id, cx.event().timestamp().0));

            if id == KeyId::Bar {
                Node::new()
                    .style(move || {
                        let l = pose.get().lift[idx];
                        let side = studio_side(rect.get(), 240.);
                        let s = 1. - BAR_PARK_SCALE_DROP * l;
                        fill()
                            .pointer_events(PointerEvents::None)
                            .translate(park.0 * l * side, park.1 * l * side)
                            .scale_xy(s, s)
                            .rotate(LIFT_TILT_DEG[idx] * l)
                    })
                    .child(hit)
            } else {
                hit
            }
        };

        let key_hits = [KeyId::Bar, KeyId::Esc, KeyId::Dots, KeyId::Arrow]
            .into_iter()
            .map(make_key_hit)
            .collect::<Vec<_>>();

        // On `Placement::Card`, glide the whole assembly smoothly upward when Spacebar lifts so
        // 100% of the parked keycap + cat logo stay inside the card's clip box across desktop,
        // medium, and phone viewports while preserving pixel-exact cover alignment at rest!
        let layers = Node::new()
            .style(move || {
                let mut st = fill().pointer_events(PointerEvents::None);
                if placement == Placement::Card {
                    let l = pose.get().lift[KeyId::Bar as usize];
                    if l > 0.001 {
                        let side = studio_side(rect.get(), 240.);
                        st = st.translate(0., CARD_BAR_LIFT_SHIFT_Y * l * side);
                    }
                }
                st
            })
            .test_id("spacebar-layers")
            .children((
                rest_monolith,
                active_stack,
                key_fx,
                node(fill().pointer_events(PointerEvents::None)).children(key_hits),
                node(fill().pointer_events(PointerEvents::None)).children(stem_hits),
                dip_btn,
            ));

        let square = studio_square(
            art_box,
            sb.stage,
            sb.rect,
            self.web_shell,
            "spacebar-toy",
            layers,
        );

        // Global keyboard listener (never calls prevent_default so normal scrolling works).
        // Scoped to the active route, quiet behind Home overlays, and ignores focused controls.
        let nav = self.state.nav;
        let menu_open = self.state.menu_open;
        let sky = self.state.sky;
        let active_route = match placement {
            Placement::Card => Route::Home,
            Placement::Hero => untrack(|| nav.current_route()),
        };
        let is_listening = move || {
            untrack(|| nav.current_route()) == active_route
                && !untrack(|| menu_open.get())
                && (placement == Placement::Hero || !untrack(|| sky.overlay_open()))
        };
        let kd = sb.clone();
        let ku = sb.clone();
        let wrap = match placement {
            Placement::Card => stage_wrapper(placement)
                .border_radius(22.)
                .at_with(MediaQuery::compact(), |m| m.border_radius(18.))
                .overflow_clip(),
            Placement::Hero => stage_wrapper(placement),
        };
        node(wrap)
            .global_key_target(true)
            .on_key(InteractionEvent::KeyDown, move |cx| {
                if !is_listening()
                    || cx.event().has_primary_modifier()
                    || cx.event().alt()
                    || cx.event().in_text_input()
                {
                    return;
                }
                let key = cx.event().key().to_owned();
                let interactive = is_interactive_target(cx);
                let own_key = is_own_spacebar_key_target(cx);
                if cx.event().shift()
                    && matches!(key.as_str(), " " | "Spacebar" | "Space")
                    && (!interactive || own_key)
                {
                    cx.prevent_default();
                    let ts = cx.event().timestamp().0;
                    for slot in kd.up_at.iter() {
                        slot.set(Some(ts));
                    }
                    kd.mutate(|m| {
                        m.toggle_unseat(KeyId::Bar);
                    });
                    kd.maybe_thock(false);
                    return;
                }
                if interactive {
                    return;
                }
                let mut m = kd.model.borrow_mut();
                let Some(deep) = m.key_down(&key) else {
                    return;
                };
                let instant = calm();
                if instant {
                    m.snap_for_reduced_motion();
                }
                let needs_tick = !instant || m.has_pending_timers();
                kd.pose.set_if_changed(m.pose());
                drop(m);
                if needs_tick {
                    kd.idle.cancel();
                    kd.frames.start();
                }
                kd.maybe_thock(deep);
            })
            .on_key(InteractionEvent::KeyUp, move |cx| {
                if !is_listening() || cx.event().in_text_input() {
                    return;
                }
                let key = cx.event().key().to_owned();
                let mut m = ku.model.borrow_mut();
                if !m.key_up(&key) {
                    return;
                }
                let instant = calm();
                if instant {
                    m.snap_for_reduced_motion();
                }
                let needs_tick = !instant || m.has_pending_timers();
                ku.pose.set_if_changed(m.pose());
                drop(m);
                if needs_tick {
                    ku.frames.start();
                }
            })
            .child(square)
    }
}

#[cfg(test)]
mod shader_tests {
    use super::*;

    #[test]
    fn spacebar_shader_gets_every_uniform_it_asks_for() {
        let glsl = SpacebarFx::GLSL_ES300.expect("compiled GLSL ES300 target for spacebar.wesl");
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
            "spacebar.wesl must retain built-in `iScale: f32` for DPR-independent strokes"
        );
        #[cfg(not(any(feature = "web", feature = "browser")))]
        {
            let sksl = SpacebarFx::SKSL.expect("missing SKSL target");
            assert!(
                !sksl.contains("[i]"),
                "SKSL output must never contain non-constant `[i]` array indexing"
            );
            assert!(SpacebarFx::MSL.is_some(), "missing MSL target");
            assert!(SpacebarFx::HLSL.is_some(), "missing HLSL target");
        }
        let pose = SpacebarModel::new().pose();
        for pass in [0.0, 1.0, 2.0] {
            let given = build_uniforms(&pose, pass);
            assert_eq!(given.len(), asked.len());
            assert!(
                asked.iter().all(|name| given.get(name).is_some()),
                "missing uniform in build_uniforms: {asked:?}"
            );
        }
    }
}
