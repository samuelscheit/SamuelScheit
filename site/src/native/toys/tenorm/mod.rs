//! Interactive Tenorm column: real dry-stack Greek masonry with true center-of-mass equilibrium,
//! Cycles-carved `§ 935 / § 929 / § 932 / § 985` stone beds + antique-bronze *empolion* pins,
//! strictly Z-ordered shadow & dust layers, and zero HTML chrome.

mod physics;

use physics::{
    BASE_TILT_RAD, BODY_CENTERS, JOINT_CENTERS, JOINT_RADII, JOINT_RY, SLIDE_AXIS, TenormModel,
    TenormPose,
};

use super::*;
use ::nativeview::{
    abi::{Dimension, InteractionEvent},
    modules::media_fit::ImageFit,
    reactive::on_cleanup,
    tables::{
        TouchAction,
        paint::GradientStop,
        shape::{BoxShape, DimCoord},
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
    struct TenormFx;
    path = "shaders/tenorm.wesl";
    targets = [glsl_es300];
}
#[cfg(not(any(feature = "web", feature = "browser")))]
include_shader! {
    #[allow(dead_code)]
    struct TenormFx;
    path = "shaders/tenorm.wesl";
    targets = [sksl, glsl_es300, msl, hlsl];
}

const MONOLITH: &str = "/media/art/tenorm.webp";
const BASE: Part = Part::new(
    "/media/art/tenorm-base.webp",
    0.24259,
    0.67407,
    0.43333,
    0.32593,
);
const DRUMS: [Part; 3] = [
    Part::new(
        "/media/art/tenorm-drum-1.webp",
        0.27130,
        0.54907,
        0.42593,
        0.32593,
    ),
    Part::new(
        "/media/art/tenorm-drum-2.webp",
        0.30185,
        0.42593,
        0.41481,
        0.32037,
    ),
    Part::new(
        "/media/art/tenorm-drum-3.webp",
        0.33519,
        0.30185,
        0.40000,
        0.31296,
    ),
];
const CAPITAL: Part = Part::new(
    "/media/art/tenorm-capital.webp",
    0.22870,
    0.05926,
    0.70926,
    0.42778,
);

/// Calm inactivity delay (ms) after the pointer leaves the Tenorm card before displaced or
/// collapsed masonry automatically re-stacks itself bottom-to-top.
const CALM_RESET_MS: u32 = 6_000;

/// Exact `transform-origin` inside any sub-rectangle `(left, top, width, height)` in studio
/// coordinates so both visual sprites and cropped hit boxes pivot around `BODY_CENTERS[body_idx]`.
fn origin_for_rect(left: f32, top: f32, width: f32, height: f32, body_idx: usize) -> (f32, f32) {
    let (cx, cy) = BODY_CENTERS[body_idx];
    ((cx - left) / width, (cy - top) / height)
}

/// Expanded `-20%..120%` FX canvas frame using explicit `Dimension::Percent(140.)` (bypassing
/// `width_pct`'s `0..=100` clamp AND avoiding CSS replaced-element `300×150` intrinsic sizing on
/// `<canvas>`) so rubble floor shadows and dust never clip at the `[0..1]` studio box.
fn fx_fill() -> TypedStyle {
    TypedStyle::new()
        .position_absolute()
        .inset_left(Dimension::Percent(-20.))
        .inset_top(Dimension::Percent(-20.))
        .width(Dimension::Percent(140.))
        .height(Dimension::Percent(140.))
        .pointer_events(PointerEvents::None)
}

fn build_uniforms(pose: &TenormPose, mode: f32) -> ShaderUniforms {
    let js = pose.base_shadow;
    let mut u = ShaderUniforms::new()
        .with_vec4("uParams", [SLIDE_AXIS.0, SLIDE_AXIS.1, mode, 0.])
        .with_vec4(
            "uJoint0",
            [
                js.lower_center[0],
                js.lower_center[1],
                js.upper_center[0],
                js.upper_center[1],
            ],
        )
        .with_vec4("uJointR0", [js.rx, js.ry, js.strength, 0.]);
    for (i, fl) in pose.floor_shadows.iter().enumerate() {
        u = u.with_vec4(
            format!("uFloor{i}"),
            [fl.center[0], fl.center[1], fl.half_w, fl.strength],
        );
    }
    for (i, d) in pose.dust.iter().enumerate() {
        u = u.with_vec4(format!("uDust{i}"), [d.x, d.y, d.age, d.radius]);
    }
    u
}

/// Active drag gesture on a standing drum (`0..3`), capturing directly on the drum hit node so
/// both Web DOM and Native implicit touch/pen capture deliver `PointerMove`/`Up`/`Cancel` cleanly
/// while `TouchAction::PAN_Y` yields vertical touch swipes to the page scroll container.
#[derive(Clone, Copy)]
struct TenormHand {
    idx: usize,
    pointer: u32,
    is_mouse: bool,
    target_node: ::nativeview::store::NodeId,
    captured: bool,
    start: (f32, f32),
    dragged: bool,
}

#[derive(Clone)]
struct TenormState {
    model: Rc<RefCell<TenormModel>>,
    pose: LocalSignal<TenormPose>,
    frames: FrameLoop,
    idle: IdleTimer,
    hovered_card: Rc<Cell<bool>>,
    hand: Rc<Cell<Option<TenormHand>>>,
    up_at: Rc<[Cell<Option<u64>>; 3]>,
    stage: NodeRef,
    rect: ::nativeview::reactive::ReadSignal<Option<::nativeview::engine::LayoutRect>>,
}

impl TenormState {
    fn new() -> Self {
        let model = Rc::new(RefCell::new(TenormModel::new()));
        let pose = LocalSignal::new(model.borrow().pose());
        let hovered_card = Rc::new(Cell::new(false));
        let hand: Rc<Cell<Option<TenormHand>>> = Rc::default();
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
                && next.displaced
                && next.dragging.is_none()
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
            move_capital_focus_to_drum();
            m.start_reassemble();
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
        // Break the `FrameLoop -> idle_slot -> IdleTimer -> FrameLoop` strong cycle on unmount.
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
            stage,
            rect: use_node_rect(stage),
        }
    }

    fn mutate(&self, f: impl FnOnce(&mut TenormModel)) {
        self.idle.cancel();
        let mut m = self.model.borrow_mut();
        f(&mut m);
        let instant = calm();
        if instant {
            m.step(0.016, true);
        }
        let next = m.pose();
        self.pose.set_if_changed(next);
        drop(m);
        if !instant {
            self.frames.start();
        } else if next.displaced
            && next.dragging.is_none()
            && self.hand.get().is_none()
            && !self.hovered_card.get()
        {
            self.idle.arm(CALM_RESET_MS);
        }
    }

    fn enter_drum(&self, idx: usize) {
        self.hovered_card.set(true);
        self.idle.cancel();
        self.mutate(|m| m.enter_hover(idx));
    }

    fn leave_drum(&self, idx: usize) {
        self.mutate(|m| m.leave_hover(idx));
    }

    fn card_enter(&self) {
        self.hovered_card.set(true);
        self.idle.cancel();
    }

    fn card_leave(&self) {
        self.hovered_card.set(false);
        self.mutate(TenormModel::clear_hover);
        let cur = self.pose.peek();
        if cur.displaced && cur.settled && cur.dragging.is_none() && self.hand.get().is_none() {
            self.idle.arm(CALM_RESET_MS);
        }
    }

    fn drum_down(&self, idx: usize, cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        if cx.event().pointer_button() != 0 || self.hand.get().is_some() {
            return;
        }
        // Fallen drums are tap/click-only rebuild targets: let `on_press` handle them directly so
        // an uncaptured drag-off can never leave `self.hand` stuck.
        if idx >= 3 || self.model.borrow().is_drum_free(idx) {
            return;
        }
        self.idle.cancel();
        let is_mouse = cx.event().pointer_type() == 0;
        let target_node = cx.event().node();
        // Capture directly on the drum hit node (which owns PointerMove/Up/Cancel/LostPointerCapture)
        // immediately for mouse, while deferring touch/pen capture until horizontal intent so
        // `TouchAction::PAN_Y` lets vertical touch scrolling win.
        let captured = if is_mouse {
            cx.set_pointer_capture(target_node)
        } else {
            false
        };
        self.hand.set(Some(TenormHand {
            idx,
            pointer: cx.event().pointer_id(),
            is_mouse,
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
        // Chorded mouse release: if primary button was released while another button stayed held,
        // finalize the drag cleanly instead of continuing with the secondary button.
        if hand.is_mouse && (cx.event().pointer_buttons() & 1) == 0 {
            self.finish_hand(cx, hand, false);
            return;
        }
        if self.model.borrow().is_drum_free(hand.idx) {
            self.finish_hand(cx, hand, true);
            return;
        }
        let pt = pointer_xy(cx);
        let dx = pt.0 - hand.start.0;
        let dy = pt.1 - hand.start.1;
        if !hand.dragged {
            if dx.hypot(dy) < DRAG_FROM {
                return;
            }
            // On touch/pen, yield immediately to the page scroll container on vertical swipes.
            if !hand.is_mouse && dy.abs() > dx.abs() * 1.15 {
                self.hand.set(None);
                return;
            }
            hand.dragged = true;
            if !hand.captured {
                hand.captured = cx.set_pointer_capture(hand.target_node);
            }
            self.hand.set(Some(hand));
            self.mutate(|m| m.begin_drag(hand.idx));
        }
        let side = studio_side(self.rect.peek(), 280.);
        self.mutate(|m| m.drag(dx, dy, side));
    }

    fn finish_hand(
        &self,
        cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>,
        hand: TenormHand,
        cancelled: bool,
    ) {
        self.hand.set(None);
        if hand.captured {
            let _ = cx.release_pointer_capture(hand.target_node);
        }
        // Only suppress the follow-up synthetic `Press` when we handled a real `PointerUp` or a
        // completed/cancelled drag; a bare `LostPointerCapture` on an un-dragged touch tap must
        // allow `on_press` to fire normally.
        if !cancelled || hand.dragged {
            self.up_at[hand.idx].set(Some(cx.event().timestamp().0));
        }
        if hand.dragged {
            self.mutate(TenormModel::end_drag);
        } else if !cancelled {
            self.mutate(|m| m.tap_drum(hand.idx));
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

    fn press_drum(&self, idx: usize, now: u64) {
        if !is_recent_pointer_up(self.up_at[idx].take(), now) {
            self.mutate(|m| m.tap_drum(idx));
        }
    }

    fn press_capital(&self) {
        move_capital_focus_to_drum();
        self.mutate(TenormModel::start_reassemble);
    }
}

/// Transfers browser keyboard focus from `tenorm-capital` to sibling `tenorm-drum-1` before the
/// capital reset target hides itself on reassembly, preventing focus from dropping to `<body>`.
fn move_capital_focus_to_drum() {
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    {
        use wasm_bindgen::JsCast;
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let Some(active) = doc.active_element() else {
            return;
        };
        let is_cap = active.get_attribute("data-nv-test-id").as_deref() == Some("tenorm-capital")
            || active.get_attribute("data-testid").as_deref() == Some("tenorm-capital");
        if !is_cap {
            return;
        }
        if let Ok(Some(toy)) =
            active.closest(r#"[data-nv-test-id="tenorm-toy"], [data-testid="tenorm-toy"]"#)
            && let Ok(Some(drum)) = toy.query_selector(
                r#"[data-nv-test-id="tenorm-drum-1"], [data-testid="tenorm-drum-1"]"#,
            )
            && let Ok(el) = drum.dyn_into::<web_sys::HtmlElement>()
        {
            let _ = el.focus();
        }
    }
}

impl Ui {
    /// Homepage Tenorm card: exact calm Cycles monolith at rest; carved dry-stack drums,
    /// tipping `§` capital, and GPU shadow/dust shaders come alive on touch or hover with zero
    /// HTML chrome.
    pub fn with_tenorm(&self, card: Node, place: TypedStyle) -> Node {
        let art_box = || {
            col(0.)
                .position_absolute()
                .width_pct(69.)
                .height_pct(90.)
                .inset_right(Dimension::Percent(-7.))
                .inset_top(Dimension::Percent(15.))
                .at_with(MediaQuery::compact(), |m| {
                    m.width_pct(66.).inset_top(Dimension::Percent(18.))
                })
        };
        let (stage, tm) = self.tenorm_stage(art_box(), art_box(), Placement::Card);
        let [enter, leave] = std::array::from_fn(|_| tm.clone());
        card_stage(card, place, stage)
            .on_pointer(InteractionEvent::PointerEnter, move |_| enter.card_enter())
            .on_pointer(InteractionEvent::PointerLeave, move |_| leave.card_leave())
    }

    /// Story-hero interactive Tenorm column.
    pub fn tenorm_hero(&self) -> Node {
        let art_box = || {
            col(0.)
                .position_relative()
                .width_pct(94.)
                .height_pct(90.)
                .margin_top(16.)
        };
        let (stage, tm) = self.tenorm_stage(art_box(), art_box(), Placement::Hero);
        let [enter, leave] = std::array::from_fn(|_| tm.clone());
        stage
            .on_pointer(InteractionEvent::PointerEnter, move |_| enter.card_enter())
            .on_pointer(InteractionEvent::PointerLeave, move |_| leave.card_leave())
    }

    fn tenorm_stage(
        &self,
        art_box: TypedStyle,
        clipped_base_box: TypedStyle,
        placement: Placement,
    ) -> (Node, TenormState) {
        let tm = TenormState::new();
        let pose = tm.pose;
        let rect = tm.rect;
        let tilt_deg = BASE_TILT_RAD.to_degrees();

        let make_drum = |idx: usize| {
            let part = DRUMS[idx];
            let (ox, oy) = origin_for_rect(part.left, part.top, part.width, part.height, idx);

            // Top stone-bed ellipse inside this drum's local coordinate box (`joint = idx + 1`),
            // clipping the cast overhang shadow of the upper body cleanly onto this drum's bed.
            // Because the next piece renders AFTER this drum, the upper piece's real Blender alpha
            // naturally masks its own front wall!
            let j = idx + 1;
            let bed_w = (2. * JOINT_RADII[j]) / part.width;
            let bed_h = (2. * JOINT_RY[j]) / part.height;
            let bed_l = (JOINT_CENTERS[j].0 - JOINT_RADII[j] - part.left) / part.width;
            let bed_t = (JOINT_CENTERS[j].1 - JOINT_RY[j] - part.top) / part.height;
            let bed_rx_px_factor = JOINT_RADII[j];
            let bed_ry_px_factor = JOINT_RY[j];

            let bed_shadow_node = Node::new()
                .style(move || {
                    let bs = pose.get().bed_shadows[idx];
                    TypedStyle::new()
                        .position_absolute()
                        .inset_left(Dimension::Percent(bed_l * 100.))
                        .inset_top(Dimension::Percent(bed_t * 100.))
                        .width_pct(bed_w * 100.)
                        .height_pct(bed_h * 100.)
                        .clip_path(BoxShape::ellipse(
                            DimCoord::pct(50.),
                            DimCoord::pct(50.),
                            DimCoord::pct(49.),
                            DimCoord::pct(49.),
                        ))
                        .rotate(tilt_deg)
                        .opacity(if bs.strength > 0.002 { 1. } else { 0. })
                        .pointer_events(PointerEvents::None)
                })
                .child(Node::new().style(move || {
                    let bs = pose.get().bed_shadows[idx];
                    let side = studio_side(rect.get(), 280.);
                    TypedStyle::new()
                        .position_absolute()
                        .inset_left(Dimension::Percent(-12.))
                        .inset_right(Dimension::Percent(-12.))
                        .inset_top(Dimension::Percent(-16.))
                        .inset_bottom(Dimension::Percent(-16.))
                        .border_radius(999.)
                        .radial_gradient(
                            0.5,
                            0.5,
                            0.95,
                            [
                                GradientStop::new(0., rgba(0x5c1205, 118)),
                                GradientStop::new(0.62, rgba(0x5c1205, 92)),
                                GradientStop::new(1., rgba(0x5c1205, 0)),
                            ],
                        )
                        .opacity(bs.strength)
                        .translate(
                            bs.offset_u * bed_rx_px_factor * side,
                            bs.offset_v * bed_ry_px_factor * side,
                        )
                        .pointer_events(PointerEvents::None)
                }));

            let vis = Node::new()
                .style(move || {
                    let p = pose.get().drums[idx];
                    let side = studio_side(rect.get(), 280.);
                    part.box_style()
                        .transform_origin(ox, oy)
                        .translate(p.dx * side, p.dy * side)
                        .rotate(p.rot_deg)
                })
                .children((part.layer_image(), bed_shadow_node));

            // Cropped hit band uses `origin_for_rect` with its OWN exact bounds so rotated fallen
            // drums keep their hit target 100% locked to the artwork (zero pivot drift!).
            let hit_l = part.left + part.width * 0.04;
            let hit_t = part.top + part.height * 0.34;
            let hit_w = part.width * 0.92;
            let hit_h = part.height * 0.58;
            let (hox, hoy) = origin_for_rect(hit_l, hit_t, hit_w, hit_h, idx);

            let [down, moved, up, cancel, lost, pressed, enter, leave] =
                std::array::from_fn(|_| tm.clone());
            let hit = Node::new()
                .style(move || {
                    let cur = pose.get();
                    let p = cur.drums[idx];
                    let side = studio_side(rect.get(), 280.);
                    TypedStyle::new()
                        .position_absolute()
                        .inset_left(Dimension::Percent(hit_l * 100.))
                        .inset_top(Dimension::Percent(hit_t * 100.))
                        .width_pct(hit_w * 100.)
                        .height_pct(hit_h * 100.)
                        .border_radius(12.)
                        .transform_origin(hox, hoy)
                        .pointer_events(PointerEvents::Auto)
                        .user_select(UserSelect::None)
                        .touch_action(TouchAction::PAN_Y)
                        .cursor(if cur.dragging == Some(idx) {
                            CursorKind::Grabbing
                        } else if p.free {
                            CursorKind::Pointer
                        } else {
                            CursorKind::Grab
                        })
                        .translate(p.dx * side, p.dy * side)
                        .rotate(p.rot_deg)
                })
                .aria(
                    AriaProps::new()
                        .role(AriaRole::Button)
                        .label(move || {
                            let d = pose.get().drums[idx];
                            if d.free {
                                "Rebuild Tenorm column".to_owned()
                            } else if d.dx.hypot(d.dy) > 0.04 {
                                format!(
                                    "Column drum {}, cantilevered. Press or drag further to topple",
                                    idx + 1
                                )
                            } else {
                                format!(
                                    "Column drum {}, balanced. Press or drag horizontally to shift",
                                    idx + 1
                                )
                            }
                        })
                        .pressed(move || {
                            let d = pose.get().drums[idx];
                            if d.free || d.dx.hypot(d.dy) > 0.04 {
                                AriaTriState::True
                            } else {
                                AriaTriState::False
                            }
                        }),
                )
                .test_id(format!("tenorm-drum-{}", idx + 1))
                .on_pointer(InteractionEvent::PointerEnter, move |_| {
                    enter.enter_drum(idx)
                })
                .on_pointer(InteractionEvent::PointerLeave, move |_| {
                    leave.leave_drum(idx)
                })
                .on_pointer(InteractionEvent::PointerDown, move |cx| {
                    down.drum_down(idx, cx)
                })
                .on_pointer(InteractionEvent::PointerMove, move |cx| moved.moved(cx))
                .on_pointer(InteractionEvent::PointerUp, move |cx| up.up(cx, false))
                .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                    cancel.up(cx, true)
                })
                .on_pointer(InteractionEvent::LostPointerCapture, move |cx| {
                    lost.up(cx, true)
                })
                .on_press(move |cx| pressed.press_drum(idx, cx.event().timestamp().0));

            (vis, hit)
        };

        let (d0_vis, d0_hit) = make_drum(0);
        let (d1_vis, d1_hit) = make_drum(1);
        let (d2_vis, d2_hit) = make_drum(2);

        let (cap_ox, cap_oy) =
            origin_for_rect(CAPITAL.left, CAPITAL.top, CAPITAL.width, CAPITAL.height, 3);
        let capital_vis = Node::new()
            .style(move || {
                let p = pose.get().capital;
                let side = studio_side(rect.get(), 280.);
                CAPITAL
                    .box_style()
                    .transform_origin(cap_ox, cap_oy)
                    .translate(p.dx * side, p.dy * side)
                    .rotate(p.rot_deg)
            })
            .child(CAPITAL.layer_image());

        let cap_hit_l = CAPITAL.left + CAPITAL.width * 0.08;
        let cap_hit_t = CAPITAL.top + CAPITAL.height * 0.08;
        let cap_hit_w = CAPITAL.width * 0.84;
        let cap_hit_h = CAPITAL.height * 0.84;
        let (cap_hox, cap_hoy) = origin_for_rect(cap_hit_l, cap_hit_t, cap_hit_w, cap_hit_h, 3);

        // Zero-chrome natural recovery directly on the `§` capital: hidden at museum rest (so
        // clicks there open the story), active whenever the column is displaced or collapsed.
        // Click/tap/keyboard only via `on_press` (never populates drag `hand`).
        let cap_press = tm.clone();
        let capital_hit = Node::new()
            .style(move || {
                let cur = pose.get();
                let p = cur.capital;
                let side = studio_side(rect.get(), 280.);
                let active = cur.displaced;
                TypedStyle::new()
                    .position_absolute()
                    .inset_left(Dimension::Percent(cap_hit_l * 100.))
                    .inset_top(Dimension::Percent(cap_hit_t * 100.))
                    .width_pct(cap_hit_w * 100.)
                    .height_pct(cap_hit_h * 100.)
                    .border_radius(16.)
                    .transform_origin(cap_hox, cap_hoy)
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
                    .touch_action(TouchAction::MANIPULATION)
                    .cursor(CursorKind::Pointer)
                    .translate(p.dx * side, p.dy * side)
                    .rotate(p.rot_deg)
            })
            .aria(
                AriaProps::new()
                    .role(AriaRole::Button)
                    .hidden(move || !pose.get().displaced)
                    .label("Re-stack Tenorm column".to_owned()),
            )
            .test_id("tenorm-capital")
            .on_press(move |_| cap_press.press_capital());

        // Back shadow pass: strictly BEHIND all dynamic drums/capital and OUTSIDE `drop_shadow`.
        let back_fx = Show::new(
            move || pose.with(|p| p.back_fx_active),
            move || {
                LeafNode::new()
                    .aria(AriaProps::new().hidden(true))
                    .style(fx_fill())
                    .shader(move || {
                        let cur = pose.get();
                        ShaderView::custom(TenormFx::source())
                            .uniforms(build_uniforms(&cur, 0.0))
                            .animate(false)
                    })
                    .test_id("tenorm-back-fx")
            },
        );

        // Front dust pass: strictly IN FRONT of all drums/capital and OUTSIDE `drop_shadow`,
        // mounted only for the ~0.7s while terracotta puffs are flying.
        let dust_fx = Show::new(
            move || pose.with(|p| p.dust_active),
            move || {
                LeafNode::new()
                    .aria(AriaProps::new().hidden(true))
                    .style(fx_fill())
                    .shader(move || {
                        let cur = pose.get();
                        ShaderView::custom(TenormFx::source())
                            .uniforms(build_uniforms(&cur, 1.0))
                            .animate(false)
                    })
                    .test_id("tenorm-dust-fx")
            },
        );

        // Dynamic piece layers sit inside their own drop-shadow group (matching `rest_monolith`'s
        // studio shadow angle & strength, and strictly separate from `fx` layers).
        let pieces_layer = Node::new()
            .style(move || {
                fill()
                    .opacity(if pose.get().active_pieces { 1. } else { 0. })
                    .drop_shadow(-12., 22., 18., rgba(0xaf4012, 41))
                    .pointer_events(PointerEvents::None)
            })
            .children((d0_vis, d1_vis, d2_vis, capital_vis));

        let inner = node(fill().pointer_events(PointerEvents::None)).children((
            back_fx,
            pieces_layer,
            dust_fx,
            d0_hit,
            d1_hit,
            d2_hit,
            capital_hit,
        ));

        let square = studio_square(
            art_box,
            tm.stage,
            tm.rect,
            self.web_shell,
            "tenorm-toy",
            inner,
        );

        // Clipped card-frame layer: renders the 100% seamless monolithic `tenorm.webp` at rest
        // (zero joint lips, zero double drop-shadow) and switches cleanly to the carved `BASE`
        // plinth the instant any drum wakes up.
        let rest_monolith = Node::new()
            .style(move || {
                fill()
                    .opacity(if pose.get().active_pieces { 0. } else { 1. })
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
        let active_base = Node::new()
            .style(move || {
                fill()
                    .opacity(if pose.get().active_pieces { 1. } else { 0. })
                    .pointer_events(PointerEvents::None)
            })
            .child(BASE.static_image());

        let base_sq = square_node(
            tm.rect,
            self.web_shell,
            node(fill().pointer_events(PointerEvents::None)).children((rest_monolith, active_base)),
        );
        let mut base_wrap = clipped_base_box
            .display(Display::Flex)
            .align_items(FlexAlign::Center)
            .justify_content(FlexJustify::Center)
            .drop_shadow(-12., 22., 18., rgba(0xaf4012, 41))
            .pointer_events(PointerEvents::None);
        if self.web_shell {
            base_wrap = base_wrap.container_size();
        }
        let positioned = node(base_wrap).child(base_sq);
        let clip = match placement {
            Placement::Card => fill()
                .border_radius(22.)
                .at_with(MediaQuery::compact(), |m| m.border_radius(18.))
                .overflow_clip()
                .pointer_events(PointerEvents::None),
            Placement::Hero => fill()
                .display(Display::Flex)
                .align_items(FlexAlign::Center)
                .justify_content(FlexJustify::Center)
                .border_radius(24.)
                .at_with(MediaQuery::max_width(750), |m| m.border_radius(19.))
                .overflow_clip()
                .pointer_events(PointerEvents::None),
        };
        let clipped_base = node(clip).child(positioned);

        (
            node(stage_wrapper(placement)).children((clipped_base, square)),
            tm,
        )
    }
}

#[cfg(test)]
mod shader_tests {
    use super::{physics::DUST_SLOTS, *};

    #[test]
    fn tenorm_shader_gets_every_uniform_it_asks_for() {
        let source = TenormFx::GLSL_ES300.unwrap();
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
        // uParams + uJoint0 + uJointR0 + 4 floor shadows + 8 dust puffs = 15 uniforms
        assert_eq!(asked.len(), 3 + 4 + DUST_SLOTS, "{source}");
        let pose = TenormModel::new().pose();
        for mode in [0.0, 1.0] {
            let given = build_uniforms(&pose, mode);
            assert_eq!(given.len(), asked.len());
            assert!(
                asked.iter().all(|name| given.get(name).is_some()),
                "missing uniform in build_uniforms: {asked:?}"
            );
        }
    }
}
