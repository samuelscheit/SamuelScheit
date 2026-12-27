//! Interactive NativeView glass stack: drag vertically (or click) to pull the three 3D glass
//! layers apart, revealing one shared button rendered simultaneously as iOS, Android, Windows,
//! and Web. Clicking any of the four toggles them all in lockstep.

use super::*;
use ::nativeview::{
    abi::{Dimension, InteractionEvent},
    physics::{RubberBandSpec, SpringSpec, SpringState},
    tables::{
        TouchAction,
        tables::{AriaTriState, PointerEvents, UserSelect, Visibility},
    },
    view::{EventCx, FrameLoop, NodeRef, use_frame_loop, use_node_rect, use_node_ref},
};
use std::cell::{Cell, RefCell};

const LAYER_BOTTOM: Part = Part::new(
    "/media/art/nv-bottom.webp",
    0.10463,
    0.37407,
    0.79074,
    0.50556,
);
const LAYER_MID: Part = Part::new("/media/art/nv-mid.webp", 0.10556, 0.26852, 0.78889, 0.49444);
const LAYER_TOP: Part = Part::new("/media/art/nv-top.webp", 0.10833, 0.15741, 0.78333, 0.50000);

/// Pure spring physics model for the NativeView glass stack.
#[derive(Clone, Copy, Debug)]
pub struct NativeViewModel {
    spread: SpringState,
    tilt_x: SpringState,
    tilt_y: SpringState,
    pulse: SpringState,
    dragging: bool,
    drag_start_spread: f32,
    expanded: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeViewPose {
    /// `0.0` = stacked cover, `1.0` = exploded glass strata (may rubber-band slightly past 0..1).
    pub spread: f32,
    pub tilt_x_deg: f32,
    pub tilt_y_deg: f32,
    pub button_pulse: f32,
    pub expanded: bool,
    pub dragging: bool,
}

fn layer_spring() -> SpringSpec {
    SpringSpec::new(250., 21., 1.).with_rest_thresholds(0.002, 0.01)
}

fn tilt_spring() -> SpringSpec {
    SpringSpec::new(220., 22., 1.).with_rest_thresholds(0.02, 0.05)
}

impl Default for NativeViewModel {
    fn default() -> Self {
        Self::new()
    }
}

impl NativeViewModel {
    pub fn new() -> Self {
        Self {
            spread: SpringState::settled(0.),
            tilt_x: SpringState::settled(0.),
            tilt_y: SpringState::settled(0.),
            pulse: SpringState::settled(0.),
            dragging: false,
            drag_start_spread: 0.,
            expanded: false,
        }
    }

    pub fn pose(&self) -> NativeViewPose {
        NativeViewPose {
            spread: self.spread.value,
            tilt_x_deg: self.tilt_x.value,
            tilt_y_deg: self.tilt_y.value,
            button_pulse: self.pulse.value,
            expanded: self.expanded,
            dragging: self.dragging,
        }
    }

    pub fn begin_drag(&mut self) {
        self.dragging = true;
        self.drag_start_spread = self.spread.value.clamp(0., 1.);
        self.spread.velocity = 0.;
    }

    /// Update pull spread from pointer delta `(dx, dy)` in pixels relative to studio square `side`.
    /// Dragging upward (`dy < 0`) pulls the glass layers apart; dragging downward closes them.
    pub fn drag(&mut self, dx: f32, dy: f32, side: f32) {
        let travel = (side * 0.48).max(70.);
        let raw = self.drag_start_spread + (-dy / travel);
        let damped = if raw < 0. {
            -RubberBandSpec::APPLE.forward(-raw * travel, travel) / travel
        } else if raw > 1. {
            1. + RubberBandSpec::APPLE.forward((raw - 1.) * travel, travel) / travel
        } else {
            raw
        };
        let prev = self.spread.value;
        self.spread.value = damped;
        self.spread.target = damped;
        self.spread.velocity = self.spread.velocity * 0.5 + (damped - prev) * 20.;
        self.tilt_y
            .retarget((dx / side.max(80.) * 16.).clamp(-9., 9.));
        self.tilt_x
            .retarget((dy / side.max(80.) * -12.).clamp(-7., 7.));
    }

    pub fn end_drag(&mut self) {
        if !self.dragging {
            return;
        }
        self.dragging = false;
        let open =
            self.spread.value > 0.34 || (self.spread.value > 0.18 && self.spread.velocity > 2.0);
        self.expanded = open;
        self.spread.retarget(if open { 1. } else { 0. });
        self.tilt_x.retarget(0.);
        self.tilt_y.retarget(0.);
    }

    pub fn toggle(&mut self) {
        self.dragging = false;
        self.expanded = !self.expanded;
        self.spread.retarget(if self.expanded { 1. } else { 0. });
        self.tilt_x.retarget(0.);
        self.tilt_y.retarget(0.);
    }

    pub fn pulse_buttons(&mut self) {
        self.pulse.velocity = 11.;
    }

    pub fn step(&mut self, dt: f32, instant: bool) -> bool {
        let dt = dt.clamp(0.001, 0.05);
        let ls = layer_spring();
        let ts = tilt_spring();
        let mut active = false;
        if !self.dragging && !self.spread.step_or_snap(&ls, dt, instant) {
            active = true;
        }
        if !self.tilt_x.step_or_snap(&ts, dt, instant) {
            active = true;
        }
        if !self.tilt_y.step_or_snap(&ts, dt, instant) {
            active = true;
        }
        if !self
            .pulse
            .step_or_snap(&SpringSpec::new(420., 22., 1.), dt, instant)
        {
            active = true;
        }
        active
    }
}

#[derive(Clone)]
struct NativeViewState {
    model: Rc<RefCell<NativeViewModel>>,
    pose: LocalSignal<NativeViewPose>,
    button_on: LocalSignal<bool>,
    frames: FrameLoop,
    hand: Rc<Cell<Option<DragHand>>>,
    up_at: Rc<Cell<Option<u64>>>,
    stage: NodeRef,
    rect: ::nativeview::reactive::ReadSignal<Option<::nativeview::engine::LayoutRect>>,
}

impl NativeViewState {
    fn new() -> Self {
        let model = Rc::new(RefCell::new(NativeViewModel::new()));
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
            button_on: LocalSignal::new(false),
            frames,
            hand: Rc::default(),
            up_at: Rc::default(),
            stage,
            rect: use_node_rect(stage),
        }
    }

    fn mutate(&self, f: impl FnOnce(&mut NativeViewModel)) {
        let mut m = self.model.borrow_mut();
        f(&mut m);
        let instant = calm();
        if instant {
            m.step(0.016, true);
        }
        self.pose.set_if_changed(m.pose());
        drop(m);
        if !instant {
            self.frames.start();
        }
    }

    fn down(&self, cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        if cx.event().pointer_button() != 0 || self.hand.get().is_some() {
            return;
        }
        self.hand.set(Some(DragHand {
            pointer: cx.event().pointer_id(),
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
        let pt = pointer_xy(cx);
        let dx = pt.0 - hand.start.0;
        let dy = pt.1 - hand.start.1;
        if !hand.dragged {
            if dx.hypot(dy) < DRAG_FROM {
                return;
            }
            hand.dragged = true;
            self.hand.set(Some(hand));
            self.mutate(NativeViewModel::begin_drag);
        }
        let side = studio_side(self.rect.peek(), 240.);
        self.mutate(|m| m.drag(dx, dy, side));
    }

    fn up(&self, cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>, cancelled: bool) {
        if !cancelled && cx.event().pointer_button() != 0 {
            return;
        }
        let ptr = cx.event().pointer_id();
        let Some(hand) = self.hand.get().filter(|h| h.pointer == ptr) else {
            return;
        };
        self.hand.set(None);
        self.up_at.set(Some(cx.event().timestamp().0));
        if hand.dragged {
            self.mutate(NativeViewModel::end_drag);
        } else if !cancelled {
            self.mutate(NativeViewModel::toggle);
        }
    }

    fn press(&self, now: u64) {
        if !is_recent_pointer_up(self.up_at.take(), now) {
            self.mutate(NativeViewModel::toggle);
        }
    }

    fn toggle_platform_button(&self) {
        self.button_on.set(!self.button_on.peek());
        self.mutate(NativeViewModel::pulse_buttons);
    }
}

#[derive(Clone, Copy)]
enum Platform {
    Ios,
    Android,
    Windows,
    Web,
}

impl Platform {
    const fn id(self) -> &'static str {
        match self {
            Self::Ios => "nv-btn-ios",
            Self::Android => "nv-btn-android",
            Self::Windows => "nv-btn-windows",
            Self::Web => "nv-btn-web",
        }
    }

    const fn tag(self) -> &'static str {
        match self {
            Self::Ios => "iOS",
            Self::Android => "Android",
            Self::Windows => "Win",
            Self::Web => "Web",
        }
    }

    const fn fg(self, on: bool) -> Color {
        match self {
            Self::Ios => rgb(0xffffff),
            Self::Android => {
                if on {
                    rgb(0xffffff)
                } else {
                    rgb(0x162b6b)
                }
            }
            Self::Windows => {
                if on {
                    rgb(0xffffff)
                } else {
                    rgb(0x181c24)
                }
            }
            Self::Web => {
                if on {
                    rgb(0xffffff)
                } else {
                    rgb(0x10265a)
                }
            }
        }
    }

    fn button_style(self, on: bool) -> TypedStyle {
        let base = row(4.)
            .padding_xy(8., 4.)
            .justify_content(FlexJustify::Center)
            .pointer_events(PointerEvents::Auto)
            .user_select(UserSelect::None)
            .cursor(CursorKind::Pointer);
        match self {
            // UIKit capsule pill
            Self::Ios => base
                .border_radius(999.)
                .bg(if on { rgb(0x16a34a) } else { rgb(0x007aff) })
                .text_color(rgb(0xffffff))
                .box_shadows([cover_box_shadow(rgba(0x0040a0, 56), false, 4., 10., 0.)]),
            // Material 3 tonal / filled pill
            Self::Android => base
                .border_radius(12.)
                .bg(if on { rgb(0x3050d8) } else { rgb(0xdde4ff) })
                .text_color(if on { rgb(0xffffff) } else { rgb(0x162b6b) })
                .box_shadows([cover_box_shadow(rgba(0x182b6e, 40), false, 3., 8., 0.)]),
            // WinUI 3 subtle Fluent chrome
            Self::Windows => base
                .border_radius(4.)
                .bg(if on {
                    rgb(0x0067c0)
                } else {
                    rgba(0xffffff, 238)
                })
                .text_color(if on { rgb(0xffffff) } else { rgb(0x181c24) })
                .border(
                    1.,
                    if on {
                        rgb(0x005299)
                    } else {
                        rgba(0x10265a, 54)
                    },
                )
                .box_shadows([cover_box_shadow(rgba(0x0b1636, 36), false, 2., 6., 0.)]),
            // Web crisp button
            Self::Web => base
                .border_radius(7.)
                .bg(if on { rgb(0x10265a) } else { rgb(0xffffff) })
                .text_color(if on { rgb(0xffffff) } else { rgb(0x10265a) })
                .border(1.5, rgb(0x3b60e4))
                .box_shadows([cover_box_shadow(rgba(0x233998, 34), false, 3., 8., 0.)]),
        }
    }
}

impl Ui {
    /// Homepage NativeView card with draggable exploding glass layers.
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
        let stage = self.nativeview_stage(art_box, Placement::Card);
        card_stage(card, place, stage)
    }

    /// Story-hero interactive NativeView glass stack.
    pub fn nativeview_hero(&self) -> Node {
        let art_box = col(0.)
            .position_relative()
            .width_pct(88.)
            .height_pct(88.)
            .drop_shadow(4., 23., 17., rgba(0x233998, 74));
        self.nativeview_stage(art_box, Placement::Hero)
    }

    fn nativeview_stage(&self, art_box: TypedStyle, placement: Placement) -> Node {
        let nv = NativeViewState::new();
        let pose = nv.pose;
        let rect = nv.rect;
        let btn_on = nv.button_on;

        let make_layer = |part: Part, shift_frac: f32| {
            Node::new()
                .style(move || {
                    let cur = pose.get();
                    let side = studio_side(rect.get(), 240.);
                    let dy = cur.spread * shift_frac * side;
                    part.box_style()
                        .translate(0., dy)
                        .rotate_x(cur.tilt_x_deg)
                        .rotate_y(cur.tilt_y_deg)
                })
                .child(part.layer_image())
        };

        // Four native platform renderings of one shared button state, emerging between the glass strata.
        let platform_button = |plat: Platform, left_pct: f32, top_pct: f32, spread_dy: f32| {
            let toggle = nv.clone();
            Node::new()
                .style(move || {
                    let cur = pose.get();
                    let vis = ((cur.spread - 0.18) / 0.55).clamp(0., 1.);
                    let side = studio_side(rect.get(), 240.);
                    let on = btn_on.get();
                    let scale = 0.72 + vis * 0.28 + cur.button_pulse * 0.08;
                    plat.button_style(on)
                        .position_absolute()
                        .inset_left(Dimension::Percent(left_pct))
                        .inset_top(Dimension::Percent(top_pct))
                        .opacity(vis)
                        .visibility(if vis > 0.05 {
                            Visibility::Visible
                        } else {
                            Visibility::Hidden
                        })
                        .pointer_events(if vis > 0.35 {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        })
                        .translate(0., cur.spread * spread_dy * side + (1. - vis) * 10.)
                        .scale_xy(scale, scale)
                })
                .aria(
                    AriaProps::new()
                        .role(AriaRole::Button)
                        .hidden(move || pose.get().spread <= 0.2)
                        .label(move || {
                            let state = if btn_on.get() { "on" } else { "off" };
                            format!(
                                "{} button, {state}. Shared across all platforms",
                                plat.tag()
                            )
                        })
                        .pressed(move || {
                            if btn_on.get() {
                                AriaTriState::True
                            } else {
                                AriaTriState::False
                            }
                        }),
                )
                .test_id(plat.id())
                .on_press(move |_| toggle.toggle_platform_button())
                .child(
                    Text(move || {
                        let dot = if btn_on.get() { "●" } else { "○" };
                        format!("{} {dot}", plat.tag())
                    })
                    .style(move || style(10.5, 620, plat.fg(btn_on.get())).letter_spacing(-0.1)),
                )
        };

        let [down, moved, up, cancel, lost, pressed] = std::array::from_fn(|_| nv.clone());
        let hit = Node::new()
            .style(move || {
                let cur = pose.get();
                TypedStyle::new()
                    .position_absolute()
                    .inset_left(Dimension::Percent(12.))
                    .inset_top(Dimension::Percent(16.))
                    .width_pct(76.)
                    .height_pct(72.)
                    .border_radius(18.)
                    .pointer_events(PointerEvents::Auto)
                    .user_select(UserSelect::None)
                    .touch_action(TouchAction::NONE)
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
                        if pose.get().expanded {
                            "NativeView glass layers expanded. Drag or press to stack".to_owned()
                        } else {
                            "NativeView glass layers. Drag or press to pull apart".to_owned()
                        }
                    })
                    .pressed(move || {
                        if pose.get().expanded {
                            AriaTriState::True
                        } else {
                            AriaTriState::False
                        }
                    }),
            )
            .test_id("nativeview-stack")
            .on_press(move |cx| pressed.press(cx.event().timestamp().0));

        // Draggable 3D glass layers live inside the capture owner; the 4 platform buttons sit in a
        // sibling overlay so clicking any button toggles all four without collapsing the stack.
        let inner = node(
            fill()
                .perspective(760.)
                .pointer_events(PointerEvents::None)
                .capture_on_primary_down(),
        )
        .on_pointer(InteractionEvent::PointerDown, move |cx| down.down(cx))
        .on_pointer(InteractionEvent::PointerMove, move |cx| moved.moved(cx))
        .on_pointer(InteractionEvent::PointerUp, move |cx| up.up(cx, false))
        .on_pointer(InteractionEvent::PointerCancel, move |cx| {
            cancel.up(cx, true)
        })
        .on_pointer(InteractionEvent::LostPointerCapture, move |cx| {
            lost.up(cx, true)
        })
        .children((
            make_layer(LAYER_BOTTOM, 0.04),
            make_layer(LAYER_MID, -0.08),
            make_layer(LAYER_TOP, -0.28),
            hit,
        ));

        let buttons = node(fill().pointer_events(PointerEvents::None)).children((
            platform_button(Platform::Ios, 14., 42., -0.07),
            platform_button(Platform::Android, 49., 42., -0.07),
            platform_button(Platform::Windows, 16., 58., 0.0),
            platform_button(Platform::Web, 52., 58., 0.0),
        ));

        let square = studio_square(
            art_box,
            nv.stage,
            nv.rect,
            self.web_shell,
            "nativeview-toy",
            node(fill().pointer_events(PointerEvents::None)).children((inner, buttons)),
        );
        node(stage_wrapper(placement)).child(square)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(m: &mut NativeViewModel, instant: bool) -> u32 {
        for step in 0..600 {
            if !m.step(1. / 60., instant) {
                return step;
            }
        }
        panic!("nativeview model failed to settle: {:?}", m.pose());
    }

    #[test]
    fn small_drag_snaps_back_and_large_drag_explodes_layers() {
        let mut m = NativeViewModel::new();
        m.begin_drag();
        m.drag(10., -15., 240.);
        assert!(m.pose().spread > 0. && m.pose().spread < 0.2);
        m.end_drag();
        settle(&mut m, false);
        assert!(!m.pose().expanded);
        assert!(m.pose().spread.abs() < 0.01);

        m.begin_drag();
        m.drag(-8., -90., 240.);
        assert!(m.pose().spread > 0.7);
        // Rubber-band past 1.0 stays bounded.
        m.drag(0., -300., 240.);
        assert!(m.pose().spread > 1.0 && m.pose().spread < 1.6);
        m.end_drag();
        settle(&mut m, false);
        assert!(m.pose().expanded);
        assert!((m.pose().spread - 1.).abs() < 0.01);
    }

    #[test]
    fn toggle_and_pulse_respect_reduced_motion() {
        let mut m = NativeViewModel::new();
        m.toggle();
        assert!(!m.step(1. / 60., true));
        assert_eq!(m.pose().spread, 1.);
        assert!(m.pose().expanded);

        m.pulse_buttons();
        assert!(settle(&mut m, false) > 5);
        assert!(m.pose().button_pulse.abs() < 0.01);

        m.toggle();
        assert!(!m.step(1. / 60., true));
        assert_eq!(m.pose().spread, 0.);
        assert!(!m.pose().expanded);
    }
}
