//! Interactive Spacebar mechanical keycaps: press any of the four 3D keycaps with pointer or
//! real keyboard (`Space`, `Escape`, `ArrowRight`, or typing), watch the cat react and the
//! typing dots ripple, with optional sound (off by default).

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

const TOP_BASES: Part = Part::new(
    "/media/art/space-top-bases.webp",
    0.18889,
    0.26111,
    0.75185,
    0.30370,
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
const BAR_BASE: Part = Part::new(
    "/media/art/space-bar-base.webp",
    0.08704,
    0.41019,
    0.77593,
    0.39074,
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

/// Normalized travel vector along the orthographic `-Z` switch axis (`parts.json` × 1.8).
const PRESS_DX: f32 = 0.00203;
const PRESS_DY: f32 = 0.04378;

/// Exact projected centers of the 3 dots on the `•••` keycap.
const DOTS_POS: [(f32, f32); 3] = [(0.5415, 0.3445), (0.5625, 0.3500), (0.5835, 0.3555)];

/// Indices of the four interactive keycaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyId {
    Esc = 0,
    Dots = 1,
    Arrow = 2,
    Bar = 3,
}

impl KeyId {
    #[cfg(test)]
    pub const ALL: [Self; 4] = [Self::Esc, Self::Dots, Self::Arrow, Self::Bar];

    const fn part(self) -> Part {
        match self {
            Self::Esc => KEY_ESC,
            Self::Dots => KEY_DOTS,
            Self::Arrow => KEY_ARROW,
            Self::Bar => KEY_BAR,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Esc => "Press Escape keycap",
            Self::Dots => "Press typing indicator keycap",
            Self::Arrow => "Press Send arrow keycap",
            Self::Bar => "Press Spacebar keycap",
        }
    }

    const fn test_id(self) -> &'static str {
        match self {
            Self::Esc => "spacebar-key-esc",
            Self::Dots => "spacebar-key-dots",
            Self::Arrow => "spacebar-key-arrow",
            Self::Bar => "spacebar-key-bar",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatMood {
    Normal,
    Perk,
    Blink,
}

/// Pure physics & state machine for the Spacebar keyboard toy (unit-tested directly).
#[derive(Clone, Copy, Debug)]
pub struct SpacebarModel {
    springs: [SpringState; 4],
    held_pointer: [Option<u32>; 4],
    tap_timers: [f32; 4],
    cat_hop: SpringState,
    cat_tilt: SpringState,
    mood: CatMood,
    mood_timer: f32,
    typing_wave: f32,
    keystrokes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpacebarPose {
    pub press: [f32; 4],
    pub down: [bool; 4],
    pub cat_hop: f32,
    pub cat_tilt_deg: f32,
    pub mood: CatMood,
    pub typing_wave: f32,
}

fn switch_spring() -> SpringSpec {
    SpringSpec::new(720., 32., 1.).with_rest_thresholds(0.002, 0.01)
}

fn cat_spring() -> SpringSpec {
    SpringSpec::new(340., 18., 1.).with_rest_thresholds(0.002, 0.01)
}

impl Default for SpacebarModel {
    fn default() -> Self {
        Self::new()
    }
}

impl SpacebarModel {
    pub fn new() -> Self {
        Self {
            springs: [SpringState::settled(0.); 4],
            held_pointer: [None; 4],
            tap_timers: [0.; 4],
            cat_hop: SpringState::settled(0.),
            cat_tilt: SpringState::settled(0.),
            mood: CatMood::Normal,
            mood_timer: 0.,
            typing_wave: 0.,
            keystrokes: 0,
        }
    }

    pub fn pose(&self) -> SpacebarPose {
        let press = std::array::from_fn(|i| self.springs[i].value.clamp(-0.08, 1.12));
        let down =
            std::array::from_fn(|i| self.held_pointer[i].is_some() || self.tap_timers[i] > 0.);
        SpacebarPose {
            press,
            down,
            cat_hop: self.cat_hop.value,
            cat_tilt_deg: self.cat_tilt.value,
            mood: self.mood,
            typing_wave: self.typing_wave,
        }
    }

    fn retarget_key(&mut self, i: usize) {
        let active = self.held_pointer[i].is_some() || self.tap_timers[i] > 0.;
        self.springs[i].retarget(if active { 1. } else { 0. });
    }

    /// True while a discrete hold/mood timer needs future frames to settle back to rest.
    pub fn has_pending_timers(&self) -> bool {
        self.tap_timers.iter().any(|&t| t > 0.) || self.mood_timer > 0.
    }

    fn react_cat(&mut self, blink: bool, energy: f32) {
        self.keystrokes = self.keystrokes.wrapping_add(1);
        let dir = if self.keystrokes.is_multiple_of(2) {
            1.
        } else {
            -1.
        };
        if blink || self.keystrokes.is_multiple_of(5) {
            self.mood = CatMood::Blink;
            self.mood_timer = 0.24;
        } else {
            self.mood = CatMood::Perk;
            self.mood_timer = 0.42;
        }
        self.cat_hop.velocity -= 18. * energy;
        self.cat_tilt.velocity += dir * 95. * energy;
    }

    /// Press a keycap with primary pointer `pointer_id`. Returns `true` if newly pressed.
    pub fn pointer_down(&mut self, id: KeyId, pointer_id: u32) -> bool {
        let i = id as usize;
        if self.held_pointer[i].is_some() {
            return false;
        }
        self.held_pointer[i] = Some(pointer_id);
        self.tap_timers[i] = self.tap_timers[i].max(0.085);
        self.springs[i].velocity = self.springs[i].velocity.max(6.5);
        self.retarget_key(i);
        match id {
            KeyId::Bar => self.react_cat(false, 1.0),
            KeyId::Esc => self.react_cat(true, 0.65),
            KeyId::Dots => {
                self.typing_wave = 1.0;
                self.react_cat(false, 0.75);
            }
            KeyId::Arrow => {
                self.typing_wave = 0.6;
                self.react_cat(false, 0.8);
            }
        }
        true
    }

    /// Release a held keycap when the owning `pointer_id` lifts, leaves, or is cancelled.
    pub fn pointer_up(&mut self, id: KeyId, pointer_id: u32) -> bool {
        let i = id as usize;
        if self.held_pointer[i] != Some(pointer_id) {
            return false;
        }
        self.held_pointer[i] = None;
        self.retarget_key(i);
        true
    }

    pub fn tap(&mut self, id: KeyId) {
        let i = id as usize;
        self.tap_timers[i] = 0.13;
        self.springs[i].velocity = self.springs[i].velocity.max(7.0);
        self.retarget_key(i);
        match id {
            KeyId::Bar => self.react_cat(false, 1.0),
            KeyId::Esc => self.react_cat(true, 0.65),
            KeyId::Dots => {
                self.typing_wave = 1.0;
                self.react_cat(false, 0.75);
            }
            KeyId::Arrow => {
                self.typing_wave = 0.6;
                self.react_cat(false, 0.8);
            }
        }
    }

    /// React to a physical `KeyDown` event. Returns `Some(is_deep)` when a keycap freshly reacted.
    ///
    /// Uses a short auto-release timer refreshed while held so keys never stick down when a host
    /// only delivers `KeyDown` globally or the window loses focus mid-hold, while still releasing
    /// early if `KeyUp` arrives.
    pub fn key_down(&mut self, key: &str) -> Option<bool> {
        match key {
            " " | "Space" | "Spacebar" => {
                let i = KeyId::Bar as usize;
                let fresh = self.tap_timers[i] == 0.;
                self.tap_timers[i] = 0.18;
                if fresh {
                    self.springs[i].velocity = self.springs[i].velocity.max(7.0);
                    self.react_cat(false, 1.0);
                }
                self.retarget_key(i);
                fresh.then_some(true)
            }
            "Escape" => {
                let i = KeyId::Esc as usize;
                let fresh = self.tap_timers[i] == 0.;
                self.tap_timers[i] = 0.16;
                if fresh {
                    self.springs[i].velocity = self.springs[i].velocity.max(6.5);
                    self.react_cat(true, 0.7);
                }
                self.retarget_key(i);
                fresh.then_some(false)
            }
            "ArrowRight" => {
                let i = KeyId::Arrow as usize;
                let fresh = self.tap_timers[i] == 0.;
                self.tap_timers[i] = 0.16;
                if fresh {
                    self.springs[i].velocity = self.springs[i].velocity.max(6.5);
                    self.react_cat(false, 0.75);
                }
                self.retarget_key(i);
                fresh.then_some(false)
            }
            "Enter" => {
                self.tap(KeyId::Arrow);
                Some(false)
            }
            other if other.chars().count() == 1 || other == "Backspace" => {
                self.tap(KeyId::Dots);
                Some(false)
            }
            _ => None,
        }
    }

    /// Release a physical `KeyUp` event early when delivered by the host.
    pub fn key_up(&mut self, key: &str) -> bool {
        let id = match key {
            " " | "Space" | "Spacebar" => Some(KeyId::Bar),
            "Escape" => Some(KeyId::Esc),
            "ArrowRight" => Some(KeyId::Arrow),
            _ => None,
        };
        if let Some(id) = id {
            let i = id as usize;
            if self.tap_timers[i] > 0. {
                self.tap_timers[i] = 0.;
                self.retarget_key(i);
                return true;
            }
        }
        false
    }

    pub fn step(&mut self, dt: f32, instant: bool) -> bool {
        let dt = dt.clamp(0.001, 0.05);
        let sw = switch_spring();
        let cs = cat_spring();
        let mut active = false;

        for i in 0..4 {
            if self.tap_timers[i] > 0. {
                self.tap_timers[i] = (self.tap_timers[i] - dt).max(0.);
                if self.tap_timers[i] == 0. {
                    self.retarget_key(i);
                } else {
                    active = true;
                }
            }
            if !self.springs[i].step_or_snap(&sw, dt, instant) {
                active = true;
            }
        }

        if !self.cat_hop.step_or_snap(&cs, dt, instant) {
            active = true;
        }
        if !self.cat_tilt.step_or_snap(&cs, dt, instant) {
            active = true;
        }

        if self.mood_timer > 0. {
            self.mood_timer = (self.mood_timer - dt).max(0.);
            if self.mood_timer == 0. {
                self.mood = CatMood::Normal;
            } else {
                active = true;
            }
        }

        if self.typing_wave > 0. {
            if instant {
                self.typing_wave = 0.;
            } else {
                self.typing_wave = (self.typing_wave - dt * 1.35).max(0.);
                if self.typing_wave > 0. {
                    active = true;
                }
            }
        }

        active
    }

    /// Under Reduced Motion, snap spring positions immediately while preserving discrete timers so
    /// keycap depressions and cat mood swaps remain visible without spring oscillation.
    fn snap_for_reduced_motion(&mut self) {
        for s in &mut self.springs {
            s.snap_to_target();
        }
        self.cat_hop.snap_to_target();
        self.cat_tilt.snap_to_target();
        self.typing_wave = 0.;
    }
}

#[derive(Clone)]
struct SpacebarState {
    model: Rc<RefCell<SpacebarModel>>,
    pose: LocalSignal<SpacebarPose>,
    sound: LocalSignal<bool>,
    frames: FrameLoop,
    stage: NodeRef,
    rect: ::nativeview::reactive::ReadSignal<Option<::nativeview::engine::LayoutRect>>,
    up_at: Rc<[Cell<Option<u64>>; 4]>,
}

impl SpacebarState {
    fn new() -> Self {
        let model = Rc::new(RefCell::new(SpacebarModel::new()));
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
            sound: LocalSignal::new(false),
            frames,
            stage,
            rect: use_node_rect(stage),
            up_at: Rc::new(std::array::from_fn(|_| Cell::new(None))),
        }
    }

    fn mutate<R>(&self, f: impl FnOnce(&mut SpacebarModel) -> R) -> R {
        let mut m = self.model.borrow_mut();
        let out = f(&mut m);
        let instant = calm();
        if instant {
            m.snap_for_reduced_motion();
        }
        let needs_tick = !instant || m.has_pending_timers();
        self.pose.set_if_changed(m.pose());
        drop(m);
        if needs_tick {
            self.frames.start();
        }
        out
    }

    fn maybe_thock(&self, deep: bool) {
        if self.sound.peek() {
            play_key_thock(deep);
        }
    }

    fn pointer_down(&self, id: KeyId, pointer_id: u32) {
        if self.mutate(|m| m.pointer_down(id, pointer_id)) {
            self.maybe_thock(id == KeyId::Bar);
        }
    }

    fn pointer_up(&self, id: KeyId, pointer_id: u32, ts: u64, record_click_guard: bool) {
        if record_click_guard {
            self.up_at[id as usize].set(Some(ts));
        }
        let mut m = self.model.borrow_mut();
        if !m.pointer_up(id, pointer_id) {
            return;
        }
        let instant = calm();
        if instant {
            m.snap_for_reduced_motion();
        }
        let needs_tick = !instant || m.has_pending_timers();
        self.pose.set_if_changed(m.pose());
        drop(m);
        if needs_tick {
            self.frames.start();
        }
    }

    fn press(&self, id: KeyId, now: u64) {
        if !is_recent_pointer_up(self.up_at[id as usize].take(), now) {
            self.mutate(|m| m.tap(id));
            self.maybe_thock(id == KeyId::Bar);
        }
    }
}

fn is_interactive_target(cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) -> bool {
    let store = cx.store();
    let mut cur = Some(cx.target());
    while let Some(id) = cur {
        if let Some(a) = store.try_row::<::nativeview::tables::tables::Accessibility>(id)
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

impl Ui {
    /// Homepage Spacebar card with live pressable 3D keycaps and reacting cat.
    pub fn with_spacebar(&self, card: Node, place: TypedStyle) -> Node {
        let art_box = col(0.)
            .position_absolute()
            .width_pct(85.)
            .height_pct(76.)
            .inset_right(Dimension::Percent(-12.))
            .inset_bottom(Dimension::Percent(-13.))
            .at_with(MediaQuery::compact(), |m| m.width_pct(62.))
            .rotate(-1.)
            .drop_shadow(1., 18., 14., rgba(0x493abb, 68));
        let stage = self.spacebar_stage(art_box, Placement::Card);
        card_stage(card, place, stage)
    }

    /// Story-hero interactive Spacebar keyboard.
    pub fn spacebar_hero(&self) -> Node {
        let art_box = col(0.)
            .position_relative()
            .width_pct(92.)
            .height_pct(90.)
            .rotate(-1.)
            .drop_shadow(1., 18., 14., rgba(0x493abb, 68));
        self.spacebar_stage(art_box, Placement::Hero)
    }

    fn spacebar_stage(&self, art_box: TypedStyle, placement: Placement) -> Node {
        let sb = SpacebarState::new();
        let pose = sb.pose;
        let rect = sb.rect;

        let make_key = |id: KeyId| {
            let part = id.part();
            let idx = id as usize;
            let s_down = sb.clone();
            let s_up = sb.clone();
            let s_leave = sb.clone();
            let s_cancel = sb.clone();
            let s_press = sb.clone();

            let key_visual = Node::new()
                .style(move || {
                    let p = pose.get().press[idx];
                    let side = studio_side(rect.get(), 240.);
                    part.box_style()
                        .translate(PRESS_DX * p * side, PRESS_DY * p * side)
                })
                .child(part.layer_image());

            let pressed_state = move || {
                if pose.get().down[idx] {
                    AriaTriState::True
                } else {
                    AriaTriState::False
                }
            };
            // Stationary hit box over the keycap so pressing the upper edge never shifts the hit
            // target out from under a stationary cursor, and `MANIPULATION` preserves mobile scroll.
            let hit = Node::new()
                .style(
                    TypedStyle::new()
                        .position_absolute()
                        .inset_left(Dimension::Percent((part.left + part.width * 0.08) * 100.))
                        .inset_top(Dimension::Percent((part.top + part.height * 0.08) * 100.))
                        .width_pct(part.width * 84.)
                        .height_pct(part.height * 78.)
                        .border_radius(10.)
                        .pointer_events(PointerEvents::Auto)
                        .user_select(UserSelect::None)
                        .touch_action(TouchAction::MANIPULATION)
                        .cursor(CursorKind::Pointer),
                )
                .aria(
                    AriaProps::new()
                        .role(AriaRole::Button)
                        .label(id.label().to_owned())
                        .pressed(pressed_state),
                )
                .test_id(id.test_id())
                .on_pointer(InteractionEvent::PointerDown, move |cx| {
                    if cx.event().pointer_button() == 0 {
                        s_down.pointer_down(id, cx.event().pointer_id());
                    }
                })
                .on_pointer(InteractionEvent::PointerUp, move |cx| {
                    if cx.event().pointer_button() == 0 {
                        s_up.pointer_up(
                            id,
                            cx.event().pointer_id(),
                            cx.event().timestamp().0,
                            true,
                        );
                    }
                })
                .on_pointer(InteractionEvent::PointerLeave, move |cx| {
                    s_leave.pointer_up(
                        id,
                        cx.event().pointer_id(),
                        cx.event().timestamp().0,
                        false,
                    );
                })
                .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                    s_cancel.pointer_up(
                        id,
                        cx.event().pointer_id(),
                        cx.event().timestamp().0,
                        false,
                    );
                })
                .on_press(move |cx| s_press.press(id, cx.event().timestamp().0));

            (key_visual, hit)
        };

        let (esc_vis, esc_hit) = make_key(KeyId::Esc);
        let (dots_vis, dots_hit) = make_key(KeyId::Dots);
        let (arrow_vis, arrow_hit) = make_key(KeyId::Arrow);
        let (bar_vis, bar_hit) = make_key(KeyId::Bar);

        // Live pulsing dots riding on top of the `•••` keycap when typing.
        let typing_dots = DOTS_POS
            .into_iter()
            .enumerate()
            .map(|(i, (dx, dy))| {
                Node::new().style(move || {
                    let cur = pose.get();
                    let p = cur.press[KeyId::Dots as usize];
                    let side = studio_side(rect.get(), 240.);
                    let phase = (1.0 - cur.typing_wave) * 3.0 - i as f32 * 0.55;
                    let pulse = if cur.typing_wave > 0. && phase > 0. && phase < 1.2 {
                        (phase * std::f32::consts::PI / 1.2).sin().max(0.)
                    } else {
                        0.
                    };
                    TypedStyle::new()
                        .position_absolute()
                        .inset_left(Dimension::Percent((dx - 0.009) * 100.))
                        .inset_top(Dimension::Percent((dy - 0.008) * 100.))
                        .width_pct(1.8)
                        .height_pct(1.5)
                        .border_radius(999.)
                        .bg(rgba(0x4f46e5, (pulse * 235.) as u8))
                        .box_shadows([cover_box_shadow(
                            rgba(0x4f46e5, (pulse * 160.) as u8),
                            false,
                            0.,
                            6.,
                            1.,
                        )])
                        .opacity(pulse)
                        .pointer_events(PointerEvents::None)
                        .translate(PRESS_DX * p * side, PRESS_DY * p * side - pulse * 1.8)
                        .scale_xy(1. + pulse * 0.25, 1. + pulse * 0.25)
                })
            })
            .collect::<Vec<_>>();

        // Three Cycles-shaded cat expressions riding on the Spacebar top face.
        let cat_layer = |part: Part, when: CatMood| {
            Node::new()
                .style(move || {
                    let cur = pose.get();
                    let p = cur.press[KeyId::Bar as usize];
                    let side = studio_side(rect.get(), 240.);
                    part.box_style()
                        .opacity(if cur.mood == when { 1. } else { 0. })
                        .translate(PRESS_DX * p * side, PRESS_DY * p * side + cur.cat_hop * 1.1)
                        .rotate(cur.cat_tilt_deg)
                })
                .child(part.layer_image())
        };

        let layers = node(fill().pointer_events(PointerEvents::None)).children((
            TOP_BASES.static_image(),
            esc_vis,
            dots_vis,
            node(fill().pointer_events(PointerEvents::None)).children(typing_dots),
            arrow_vis,
            BAR_BASE.static_image(),
            bar_vis,
            cat_layer(CAT_NORMAL, CatMood::Normal),
            cat_layer(CAT_PERK, CatMood::Perk),
            cat_layer(CAT_BLINK, CatMood::Blink),
            esc_hit,
            dots_hit,
            arrow_hit,
            bar_hit,
        ));

        let square = studio_square(
            art_box,
            sb.stage,
            sb.rect,
            self.web_shell,
            "spacebar-toy",
            layers,
        );

        // Optional sound toggle pill (off by default), placed in clear lavender space above
        // "Read story" on cards (zero heading/keycap overlap at any width) and top-right on Hero.
        let sound_sig = sb.sound;
        let sound_toggle = Node::new()
            .style(move || {
                let on = sound_sig.get();
                let pill = row(4.)
                    .position_absolute()
                    .padding_xy(9., 4.)
                    .border_radius(999.)
                    .bg(if on {
                        rgb(0x2a214e)
                    } else {
                        rgba(0xffffff, 186)
                    })
                    .border(
                        1.,
                        if on {
                            rgb(0x2a214e)
                        } else {
                            rgba(0x2a214e, 32)
                        },
                    )
                    .text_color(if on { rgb(0xffffff) } else { rgb(0x2a214e) })
                    .backdrop_blur(8.)
                    .pointer_events(PointerEvents::Auto)
                    .cursor(CursorKind::Pointer)
                    .z_index(5);
                match placement {
                    Placement::Card => pill
                        .inset_bottom_px(58.)
                        .inset_left_px(26.)
                        .at_with(MediaQuery::max_width(860), |m| {
                            m.inset_top_px(134.)
                                .inset_right_px(18.)
                                .inset_bottom(Dimension::Auto)
                                .inset_left(Dimension::Auto)
                        })
                        .at_with(MediaQuery::compact(), |m| {
                            m.inset_top(Dimension::Auto)
                                .inset_right(Dimension::Auto)
                                .inset_bottom_px(50.)
                                .inset_left_px(21.)
                        }),
                    Placement::Hero => pill.inset_top_px(16.).inset_right_px(16.),
                }
            })
            .aria(
                AriaProps::new()
                    .role(AriaRole::Button)
                    .label(move || {
                        if sound_sig.get() {
                            "Mute keycap sound".to_owned()
                        } else {
                            "Enable keycap sound".to_owned()
                        }
                    })
                    .pressed(move || {
                        if sound_sig.get() {
                            AriaTriState::True
                        } else {
                            AriaTriState::False
                        }
                    }),
            )
            .test_id("spacebar-sound")
            .on_press(move |_| {
                let next = !sound_sig.peek();
                sound_sig.set(next);
                if next {
                    play_key_thock(false);
                }
            })
            .child(
                Text(move || {
                    if sound_sig.get() {
                        "Sound on".to_owned()
                    } else {
                        "Muted".to_owned()
                    }
                })
                .style(move || {
                    let fg = if sound_sig.get() {
                        rgb(0xffffff)
                    } else {
                        rgb(0x2a214e)
                    };
                    style(11., 560, fg).letter_spacing(0.1)
                }),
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
        node(stage_wrapper(placement))
            .global_key_target(true)
            .on_key(InteractionEvent::KeyDown, move |cx| {
                if !is_listening()
                    || cx.event().has_primary_modifier()
                    || cx.event().alt()
                    || cx.event().in_text_input()
                    || is_interactive_target(cx)
                {
                    return;
                }
                let key = cx.event().key().to_owned();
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
            .children((square, sound_toggle))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(m: &mut SpacebarModel, instant: bool) -> u32 {
        for step in 0..600 {
            if !m.step(1. / 60., instant) {
                return step;
            }
        }
        panic!("spacebar model failed to settle: {:?}", m.pose());
    }

    #[test]
    fn pointer_press_and_release_settles_with_cat_reaction() {
        let mut m = SpacebarModel::new();
        assert!(m.pointer_down(KeyId::Bar, 1));
        // Second finger on the same key is ignored and cannot prematurely release pointer 1.
        assert!(!m.pointer_down(KeyId::Bar, 2));
        assert!(!m.pointer_up(KeyId::Bar, 2));
        assert_eq!(m.pose().mood, CatMood::Perk);
        assert!(m.pose().down[KeyId::Bar as usize]);
        for _ in 0..20 {
            m.step(1. / 60., false);
        }
        assert!(m.pose().press[KeyId::Bar as usize] > 0.7);
        assert!(m.pointer_up(KeyId::Bar, 1));
        assert!(settle(&mut m, false) > 5);
        let rest = m.pose();
        assert!(rest.press.iter().all(|p| p.abs() < 0.01));
        assert_eq!(rest.mood, CatMood::Normal);
        assert_eq!(rest.typing_wave, 0.);
    }

    #[test]
    fn physical_keyboard_maps_keys_and_typing_wave() {
        let mut m = SpacebarModel::new();
        assert_eq!(m.key_down(" "), Some(true));
        assert!(m.pose().down[KeyId::Bar as usize]);
        // Repeat while held does not re-trigger thock.
        assert_eq!(m.key_down(" "), None);
        assert!(m.key_up(" "));
        assert!(!m.pose().down[KeyId::Bar as usize]);

        assert_eq!(m.key_down("Escape"), Some(false));
        assert_eq!(m.pose().mood, CatMood::Blink);
        assert!(m.key_up("Escape"));

        assert_eq!(m.key_down("ArrowRight"), Some(false));
        assert!(m.key_up("ArrowRight"));

        assert_eq!(m.key_down("a"), Some(false));
        assert!(m.pose().typing_wave > 0.9);
        assert!(m.key_down("Shift").is_none());

        settle(&mut m, false);
        assert_eq!(m.pose().typing_wave, 0.);
        assert_eq!(KeyId::ALL.len(), 4);
    }

    #[test]
    fn reduced_motion_shows_discrete_press_and_settles() {
        let mut m = SpacebarModel::new();
        assert_eq!(m.key_down(" "), Some(true));
        m.snap_for_reduced_motion();
        // Key snaps cleanly down and cat perks visibly without bounce.
        assert!((m.pose().press[KeyId::Bar as usize] - 1.).abs() < 0.01);
        assert_eq!(m.pose().cat_hop, 0.);
        assert_eq!(m.pose().mood, CatMood::Perk);
        assert!(m.has_pending_timers());

        // Discrete timers expire cleanly back to rest.
        settle(&mut m, true);
        assert!(m.pose().press[KeyId::Bar as usize].abs() < 0.01);
        assert_eq!(m.pose().mood, CatMood::Normal);
        assert!(!m.has_pending_timers());
    }
}
