//! Pure physics & state machine for the redesigned Spacebar Hot-Swap Mechanical Soul card.
//!
//! Models a genuine two-stage Cherry MX tactile actuation curve, off-center Spacebar stabilizer
//! tilt, hot-swap keycap extraction exposing the matte-indigo Cycles PCB + coiled brass springs +
//! chrome wire stabilizer + physical gold `SND` DIP switch, Cycles cat expressions, and a
//! lightweight `•••` -> `→` -> Cat optical gateway pulse.

use ::nativeview::physics::{SpringSpec, SpringState};

/// Normalized travel vector along the orthographic `-Z` switch axis (`parts.json` × 1.8).
pub const PRESS_DX: f32 = 0.00203;
pub const PRESS_DY: f32 = 0.04378;

/// Exploded inspection parking offsets `(du, dv)` in studio UV when each keycap is pulled off its
/// Cherry MX cross-stem. Top row lifts clear above its switch with zero stem overlap; Spacebar
/// parks cleanly below the front lip while `Placement::Card` glides the assembly upward so both
/// PCB + `SND` DIP switch and the entire parked Spacebar remain 100% unclipped across viewports.
pub const LIFT_PARK_UV: [(f32, f32); 4] = [
    (-0.032, -0.175), // Esc: lift up-left clear of royal-blue MX stem
    (0.000, -0.180),  // Dots: lift up clear of cyan MX stem
    (0.028, -0.175),  // Arrow: lift up-right clear of violet MX stem
    (0.008, 0.245),   // Spacebar: park cleanly at front lip exposing entire PCB + SND DIP
];

/// Scale reduction for the parked Spacebar keycap (`1.0 - BAR_PARK_SCALE_DROP = 0.84`).
pub const BAR_PARK_SCALE_DROP: f32 = 0.16;

/// Upward shift in studio UV applied to the whole assembly on `Placement::Card` as Spacebar lifts,
/// keeping 100% of the parked keycap and cat logo strictly inside `v_clip = 0.829` on desktop &
/// mobile cards while staying cleanly below the card subtitle.
pub const CARD_BAR_LIFT_SHIFT_Y: f32 = -0.185;

/// Subtle inspection tilt (degrees) for each unseated keycap.
pub const LIFT_TILT_DEG: [f32; 4] = [-6.0, 3.5, 6.0, -3.5];

/// Indices of the four interactive mechanical switches/keycaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyId {
    Esc = 0,
    Dots = 1,
    Arrow = 2,
    Bar = 3,
}

impl KeyId {
    pub const ALL: [Self; 4] = [Self::Esc, Self::Dots, Self::Arrow, Self::Bar];

    pub const fn label(self, unseated: bool) -> &'static str {
        match (self, unseated) {
            (Self::Esc, false) => "Press Escape keycap or drag up to pull off MX switch",
            (Self::Esc, true) => "Escape keycap unseated. Press to snap back onto MX switch",
            (Self::Dots, false) => "Press typing indicator keycap or drag up to pull off MX switch",
            (Self::Dots, true) => "Typing keycap unseated. Press to snap back onto MX switch",
            (Self::Arrow, false) => "Press Send arrow keycap or drag up to pull off MX switch",
            (Self::Arrow, true) => "Send arrow keycap unseated. Press to snap back onto MX switch",
            (Self::Bar, false) => {
                "Press Spacebar keycap, drag up, or press Shift+Space to inspect PCB and sound DIP switch"
            }
            (Self::Bar, true) => "Spacebar keycap unseated. Press to snap back onto stabilizer",
        }
    }

    pub const fn test_id(self) -> &'static str {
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpacebarPose {
    /// Smooth crossfade `0 = spacebar.webp monolith`, `1 = live split PCB + keycaps`.
    pub layer_swap: f32,
    /// Per-key switch travel (`0..1`).
    pub press: [f32; 4],
    /// Per-key pressed ARIA/visual state.
    pub down: [bool; 4],
    /// Per-key hot-swap lift (`0 = seated .. 1 = unseated inspection pose`).
    pub lift: [f32; 4],
    /// Per-key unseated boolean.
    pub unseated: [bool; 4],
    /// Live off-center stabilizer tilt on the Spacebar keycap (degrees).
    pub bar_tilt_deg: f32,
    /// Normalized Spacebar press eccentricity (`-1..1`).
    pub bar_tilt_norm: f32,
    /// Physical `SND` DIP switch state (`false = muted`, `true = sound on`).
    pub sound_on: bool,
    /// Smooth sliding DIP actuator position (`0.0 = left/OFF .. 1.0 = right/ON`).
    pub sound_slide: f32,
    /// Cat hop offset (logical px) & tilt (deg).
    pub cat_hop: f32,
    pub cat_tilt_deg: f32,
    pub mood: CatMood,
    /// Optical typing dot ripple (`0..1`) on `•••`.
    pub typing_wave: f32,
    /// Lightweight optical gateway solenoid pulse (`0..1`) along `•••` -> `→` -> Cat.
    pub gateway_pulse: f32,
    /// Electrical copper PCB trace shimmer (`0..1`) when a switch fires while unseated.
    pub trace_pulse: f32,
    /// True when the top-row PCB shader (Pass 0: top switch LEDs) should mount.
    pub top_pcb_fx_active: bool,
    /// True when the Spacebar PCB shader (Pass 1: DIP actuator, amber LED, traces) should mount.
    pub bar_pcb_fx_active: bool,
    /// True when the keycap-plane shader (Pass 2: PBT legend glow, dots, gateway pulse) should mount.
    pub key_fx_active: bool,
    /// True when the physical `SND` DIP switch button is exposed and interactive.
    pub dip_exposed: bool,
}

fn switch_down_spring() -> SpringSpec {
    SpringSpec::new(680., 28., 1.).with_rest_thresholds(0.002, 0.01)
}

fn switch_up_spring() -> SpringSpec {
    SpringSpec::new(820., 34., 1.).with_rest_thresholds(0.002, 0.01)
}

fn lift_spring() -> SpringSpec {
    SpringSpec::new(310., 23., 1.).with_rest_thresholds(0.002, 0.01)
}

fn dip_spring() -> SpringSpec {
    SpringSpec::new(520., 28., 1.).with_rest_thresholds(0.002, 0.01)
}

fn cat_spring() -> SpringSpec {
    SpringSpec::new(340., 18., 1.).with_rest_thresholds(0.002, 0.01)
}

/// Pure physics & state machine for Spacebar.
#[derive(Clone, Copy, Debug)]
pub struct SpacebarModel {
    press: [SpringState; 4],
    lift: [SpringState; 4],
    unseated: [bool; 4],
    tactile_fired: [bool; 4],
    held_pointer: [Option<u32>; 4],
    tap_timers: [f32; 4],
    bar_tilt: SpringState,
    sound_on: bool,
    sound_slide: SpringState,
    cat_hop: SpringState,
    cat_tilt: SpringState,
    mood: CatMood,
    mood_timer: f32,
    typing_wave: f32,
    gateway_pulse: f32,
    trace_pulse: f32,
    #[cfg(test)]
    keystrokes: u32,
}

impl Default for SpacebarModel {
    fn default() -> Self {
        Self::new()
    }
}

impl SpacebarModel {
    pub fn new() -> Self {
        Self {
            press: [SpringState::settled(0.); 4],
            lift: [SpringState::settled(0.); 4],
            unseated: [false; 4],
            tactile_fired: [false; 4],
            held_pointer: [None; 4],
            tap_timers: [0.; 4],
            bar_tilt: SpringState::settled(0.),
            sound_on: false,
            sound_slide: SpringState::settled(0.),
            cat_hop: SpringState::settled(0.),
            cat_tilt: SpringState::settled(0.),
            mood: CatMood::Normal,
            mood_timer: 0.,
            typing_wave: 0.,
            gateway_pulse: 0.,
            trace_pulse: 0.,
            #[cfg(test)]
            keystrokes: 0,
        }
    }

    pub fn is_sound_on(&self) -> bool {
        self.sound_on
    }

    pub fn is_unseated(&self, id: KeyId) -> bool {
        self.unseated[id as usize]
    }

    pub fn any_unseated(&self) -> bool {
        self.unseated.iter().any(|&u| u)
    }

    pub fn has_pending_timers(&self) -> bool {
        self.tap_timers.iter().any(|&t| t > 0.)
            || self.mood_timer > 0.
            || self.typing_wave > 0.
            || self.gateway_pulse > 0.
            || self.trace_pulse > 0.
    }

    /// Press a seated keycap (or bare exposed MX switch stem!) down with optional off-center
    /// horizontal offset `local_x` in `[-1..1]` for Spacebar stabilizer tilt.
    pub fn pointer_down(&mut self, id: KeyId, pointer_id: u32, local_x: f32) {
        let i = id as usize;
        self.held_pointer[i] = Some(pointer_id);
        self.tap_timers[i] = 0.;
        if self.press[i].value < 0.36 {
            self.tactile_fired[i] = false;
        }
        self.press[i].retarget(1.0);
        // Initial pre-travel push velocity toward the MX tactile bump at 0.36
        self.press[i].velocity = self.press[i].velocity.max(2.8);
        self.on_key_fired(id, local_x);
    }

    /// Release a keycap if `pointer_id` matches the active holder.
    pub fn pointer_up(&mut self, id: KeyId, pointer_id: u32) -> bool {
        let i = id as usize;
        if self.held_pointer[i] != Some(pointer_id) {
            return false;
        }
        self.held_pointer[i] = None;
        self.press[i].retarget(0.0);
        if id == KeyId::Bar {
            self.bar_tilt.retarget(0.0);
        }
        true
    }

    /// Force-release a keycap regardless of pointer id (e.g. `PointerCancel`/`LostPointerCapture`).
    pub fn release_key(&mut self, id: KeyId) {
        let i = id as usize;
        self.held_pointer[i] = None;
        self.press[i].retarget(0.0);
        if id == KeyId::Bar {
            self.bar_tilt.retarget(0.0);
        }
    }

    /// Brief mechanical tap (keyboard or accessibility activation).
    pub fn tap(&mut self, id: KeyId, local_x: f32) {
        let i = id as usize;
        if self.press[i].value < 0.36 {
            self.tactile_fired[i] = false;
        }
        self.press[i].retarget(1.0);
        self.press[i].velocity = self.press[i].velocity.max(3.6);
        self.tap_timers[i] = 0.13;
        self.on_key_fired(id, local_x);
    }

    /// Pull a keycap off its Cherry MX stem (or snap it back down onto the stem!).
    /// Returns `true` if the keycap is now unseated, `false` if re-seated.
    pub fn toggle_unseat(&mut self, id: KeyId) -> bool {
        let i = id as usize;
        let next = !self.unseated[i];
        self.set_unseated(id, next);
        next
    }

    pub fn set_unseated(&mut self, id: KeyId, unseated: bool) {
        let i = id as usize;
        self.unseated[i] = unseated;
        self.held_pointer[i] = None;
        self.tap_timers[i] = 0.;
        self.press[i].retarget(0.0);
        self.lift[i].retarget(if unseated { 1.0 } else { 0.0 });
        if unseated {
            // Crisp upward pop impulse off the MX cross-stem
            self.lift[i].velocity += 2.2;
        } else {
            // Crisp seating compression pulse onto the switch housing
            self.press[i].velocity += 3.2;
        }
        if id == KeyId::Bar {
            self.bar_tilt.retarget(0.0);
        }
    }

    /// Live stem-pull preview while dragging a keycap upward prior to breakaway.
    pub fn preview_pull(&mut self, id: KeyId, fraction: f32) {
        let i = id as usize;
        let f = fraction.clamp(0., 1.);
        self.held_pointer[i] = None;
        self.press[i].retarget(0.0);
        self.lift[i].retarget(f);
        if id == KeyId::Bar {
            self.bar_tilt.retarget(0.0);
        }
    }

    /// Toggle the physical gold `SND` DIP switch on the exposed Spacebar PCB.
    pub fn toggle_sound(&mut self) -> bool {
        self.sound_on = !self.sound_on;
        self.sound_slide
            .retarget(if self.sound_on { 1.0 } else { 0.0 });
        self.trace_pulse = 1.0;
        self.sound_on
    }

    /// Calm inactivity reset: gently snaps any unseated keycaps back onto their stems while
    /// preserving the visitor's physical `SND` DIP switch state.
    pub fn calm_reset(&mut self) {
        for id in KeyId::ALL {
            if self.unseated[id as usize] {
                self.set_unseated(id, false);
            }
        }
    }

    /// Physical keyboard key-down handler; returns `Some(deep_thock)` if mapped, `None` otherwise.
    pub fn key_down(&mut self, key: &str) -> Option<bool> {
        let (id, local_x) = match key {
            " " | "Spacebar" | "Space" => (KeyId::Bar, 0.0),
            "Escape" => (KeyId::Esc, 0.0),
            "ArrowRight" | "Enter" => (KeyId::Arrow, 0.0),
            k if k.chars().count() == 1 && k.chars().next().is_some_and(|c| !c.is_whitespace()) => {
                (KeyId::Dots, 0.0)
            }
            _ => return None,
        };
        self.tap(id, local_x);
        Some(id == KeyId::Bar)
    }

    pub fn key_up(&mut self, key: &str) -> bool {
        let id = match key {
            " " | "Spacebar" | "Space" => KeyId::Bar,
            "Escape" => KeyId::Esc,
            "ArrowRight" | "Enter" => KeyId::Arrow,
            k if k.chars().count() == 1 && k.chars().next().is_some_and(|c| !c.is_whitespace()) => {
                KeyId::Dots
            }
            _ => return false,
        };
        let i = id as usize;
        if self.held_pointer[i].is_none() && self.tap_timers[i] <= 0. {
            return false;
        }
        self.tap_timers[i] = self.tap_timers[i].min(0.03);
        true
    }

    /// Under `ReducedMotion`, snap springs cleanly to discrete target values and clear optical
    /// waves immediately while preserving pending tap & mood timers so presses remain visible.
    pub fn snap_for_reduced_motion(&mut self) {
        self.typing_wave = 0.;
        self.gateway_pulse = 0.;
        self.trace_pulse = 0.;
        let sp = switch_up_spring();
        let ls = lift_spring();
        let ds = dip_spring();
        let cs = cat_spring();
        for (press, lift) in self.press.iter_mut().zip(&mut self.lift) {
            let _ = press.step_or_snap(&sp, 0.016, true);
            let _ = lift.step_or_snap(&ls, 0.016, true);
        }
        let _ = self.bar_tilt.step_or_snap(&cs, 0.016, true);
        let _ = self.sound_slide.step_or_snap(&ds, 0.016, true);
        let _ = self.cat_hop.step_or_snap(&cs, 0.016, true);
        let _ = self.cat_tilt.step_or_snap(&cs, 0.016, true);
    }

    fn on_key_fired(&mut self, id: KeyId, local_x: f32) {
        #[cfg(test)]
        {
            self.keystrokes = self.keystrokes.wrapping_add(1);
        }
        if self.any_unseated() {
            self.trace_pulse = 1.0;
        }
        match id {
            KeyId::Esc => {
                self.mood = CatMood::Normal;
                self.mood_timer = 0.0;
                self.cat_tilt.velocity -= 55.;
            }
            KeyId::Dots => {
                self.typing_wave = 0.001;
                self.gateway_pulse = 0.001;
                self.mood = CatMood::Perk;
                self.mood_timer = 0.95;
                self.cat_hop.velocity -= 26.;
                self.cat_tilt.velocity += 22.;
            }
            KeyId::Arrow => {
                // Fire second leg (`→` -> Cat) of the lightweight gateway optical pulse!
                self.gateway_pulse = 0.46;
                self.mood = CatMood::Blink;
                self.mood_timer = 0.55;
                self.cat_hop.velocity -= 42.;
                self.cat_tilt.velocity += 44.;
            }
            KeyId::Bar => {
                let lx = local_x.clamp(-1., 1.);
                self.bar_tilt.retarget(lx * 2.3);
                self.bar_tilt.velocity += lx * 28.;
                self.mood = CatMood::Blink;
                self.mood_timer = 0.45;
                self.cat_hop.velocity -= 54.;
                self.cat_tilt.velocity += if lx.abs() > 0.15 { lx * 36. } else { -28. };
            }
        }
    }

    pub fn step(&mut self, dt: f32, instant: bool) -> bool {
        let dt = dt.clamp(0.001, 0.05);
        let mut active = false;

        // 1. Tap hold timers expire cleanly even under ReducedMotion so presses visibly show & release
        for id in KeyId::ALL {
            let i = id as usize;
            if self.tap_timers[i] > 0. {
                self.tap_timers[i] = (self.tap_timers[i] - dt).max(0.);
                if self.tap_timers[i] == 0. && self.held_pointer[i].is_none() {
                    self.press[i].retarget(0.0);
                    if id == KeyId::Bar {
                        self.bar_tilt.retarget(0.0);
                    }
                }
                active = true;
            }
        }

        if self.mood_timer > 0. {
            self.mood_timer = (self.mood_timer - dt).max(0.);
            if self.mood_timer == 0. {
                self.mood = CatMood::Normal;
            } else {
                active = true;
            }
        }

        if instant {
            self.typing_wave = 0.;
            self.gateway_pulse = 0.;
            self.trace_pulse = 0.;
            self.snap_for_reduced_motion();
            return active;
        }

        // 2. Two-stage Cherry MX tactile switch curve + hot-swap lift springs
        let down_s = switch_down_spring();
        let up_s = switch_up_spring();
        let ls = lift_spring();
        for id in KeyId::ALL {
            let i = id as usize;
            let going_down = self.press[i].target > 0.5;
            // Tactile leaf breakaway snap right as the stem crosses 0.36 pre-travel!
            if going_down && !self.tactile_fired[i] && self.press[i].value >= 0.36 {
                self.tactile_fired[i] = true;
                self.press[i].velocity += 3.1;
            }
            let spec = if going_down { &down_s } else { &up_s };
            if !self.press[i].step(spec, dt) {
                active = true;
            }
            if !self.lift[i].step(&ls, dt) {
                active = true;
            }
        }

        let ds = dip_spring();
        let cs = cat_spring();
        if !self.bar_tilt.step(&cs, dt) {
            active = true;
        }
        if !self.sound_slide.step(&ds, dt) {
            active = true;
        }
        if !self.cat_hop.step(&cs, dt) {
            active = true;
        }
        if !self.cat_tilt.step(&cs, dt) {
            active = true;
        }

        // 3. Optical typing dots, lightweight `•••` -> `→` -> Cat gateway pulse, & copper trace pulse
        if self.typing_wave > 0. {
            self.typing_wave += dt * 1.45;
            if self.typing_wave >= 1.0 {
                self.typing_wave = 0.;
            } else {
                active = true;
            }
        }
        if self.gateway_pulse > 0. {
            self.gateway_pulse += dt * 1.35;
            if self.gateway_pulse >= 1.0 {
                self.gateway_pulse = 0.;
            } else {
                active = true;
            }
        }
        if self.trace_pulse > 0.005 {
            self.trace_pulse = (self.trace_pulse - dt * 2.4).max(0.);
            active = true;
        } else {
            self.trace_pulse = 0.;
        }

        active
    }

    pub fn pose(&self) -> SpacebarPose {
        let press = std::array::from_fn(|i| self.press[i].value.clamp(-0.06, 1.10));
        let lift = std::array::from_fn(|i| self.lift[i].value.clamp(0., 1.12));
        let down =
            std::array::from_fn(|i| self.held_pointer[i].is_some() || self.tap_timers[i] > 0.);
        let max_press = press.iter().copied().fold(0_f32, f32::max);
        let max_lift = lift.iter().copied().fold(0_f32, f32::max);
        let cat_motion = self.cat_hop.value.abs() + self.cat_tilt.value.abs();
        let any_fx = max_press
            .max(max_lift)
            .max(self.typing_wave)
            .max(self.gateway_pulse)
            .max(self.trace_pulse)
            .max(if self.mood != CatMood::Normal || cat_motion > 0.08 {
                1.
            } else {
                0.
            });
        let layer_swap = (any_fx * 6.0).clamp(0., 1.);
        let top_pcb_fx_active = lift[0].max(lift[1]).max(lift[2]) > 0.015;
        let bar_pcb_fx_active = lift[KeyId::Bar as usize] > 0.015;
        let key_fx_active =
            max_press > 0.015 || self.typing_wave > 0.005 || self.gateway_pulse > 0.005;
        let dip_exposed = self.unseated[KeyId::Bar as usize] && lift[KeyId::Bar as usize] > 0.45;
        let bar_tilt_deg = self.bar_tilt.value.clamp(-3.2, 3.2);

        SpacebarPose {
            layer_swap,
            press,
            down,
            lift,
            unseated: self.unseated,
            bar_tilt_deg,
            bar_tilt_norm: (bar_tilt_deg / 2.3).clamp(-1., 1.),
            sound_on: self.sound_on,
            sound_slide: self.sound_slide.value.clamp(0., 1.),
            cat_hop: self.cat_hop.value,
            cat_tilt_deg: self.cat_tilt.value,
            mood: self.mood,
            typing_wave: self.typing_wave,
            gateway_pulse: self.gateway_pulse,
            trace_pulse: self.trace_pulse,
            top_pcb_fx_active,
            bar_pcb_fx_active,
            key_fx_active,
            dip_exposed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(m: &mut SpacebarModel, instant: bool) -> u32 {
        for step in 0..700 {
            if !m.step(1. / 60., instant) {
                return step;
            }
        }
        panic!("spacebar model failed to settle: {:?}", m.pose());
    }

    #[test]
    fn tactile_mx_press_and_off_center_stabilizer_tilt_settle_to_museum_rest() {
        let mut m = SpacebarModel::new();
        assert_eq!(m.pose().layer_swap, 0.);
        assert!(
            !m.pose().top_pcb_fx_active && !m.pose().bar_pcb_fx_active && !m.pose().key_fx_active
        );

        m.pointer_down(KeyId::Bar, 1, -0.85);
        for _ in 0..16 {
            assert!(m.step(1. / 60., false));
        }
        let held = m.pose();
        assert!(held.press[KeyId::Bar as usize] > 0.75);
        assert!(held.bar_tilt_deg < -1.0, "left press should tilt bar left");
        assert!(held.key_fx_active);
        assert_eq!(held.mood, CatMood::Blink);

        // Releasing a top-row key during multi-touch must not clear the held Spacebar tilt.
        m.pointer_down(KeyId::Esc, 2, 0.);
        assert!(m.pointer_up(KeyId::Esc, 2));
        for _ in 0..4 {
            let _ = m.step(1. / 60., false);
        }
        assert!(
            m.pose().bar_tilt_deg < -1.0,
            "releasing Esc must preserve held Spacebar tilt"
        );

        assert!(m.pointer_up(KeyId::Bar, 1));
        settle(&mut m, false);
        let rest = m.pose();
        assert_eq!(rest.layer_swap, 0.);
        assert!(!rest.key_fx_active && !rest.bar_pcb_fx_active && !rest.top_pcb_fx_active);
        assert_eq!(rest.mood, CatMood::Normal);
        assert_eq!(m.keystrokes, 2);
    }

    #[test]
    fn pulling_spacebar_exposes_pcb_and_physical_sound_dip_switch() {
        let mut m = SpacebarModel::new();
        assert!(!m.pose().dip_exposed);
        assert!(!m.is_sound_on());

        assert!(m.toggle_unseat(KeyId::Bar));
        settle(&mut m, false);
        let open = m.pose();
        assert!(open.dip_exposed);
        assert!(open.bar_pcb_fx_active);
        assert!(!open.top_pcb_fx_active);
        assert!(open.lift[KeyId::Bar as usize] > 0.98);
        assert_eq!(open.sound_slide, 0.);

        // Flip physical SND DIP switch ON -> slides right & lights amber SMD LED
        assert!(m.toggle_sound());
        settle(&mut m, false);
        assert!(m.pose().sound_on);
        assert!(m.pose().sound_slide > 0.98);

        // Calm reset re-seats keycap cleanly while preserving physical DIP sound setting
        m.calm_reset();
        settle(&mut m, false);
        assert!(!m.pose().dip_exposed);
        assert!(!m.pose().bar_pcb_fx_active);
        assert_eq!(m.pose().layer_swap, 0.);
        assert!(m.is_sound_on());
    }

    #[test]
    fn typing_dots_fires_lightweight_gateway_pulse_and_cat_perk() {
        let mut m = SpacebarModel::new();
        assert_eq!(m.key_down("a"), Some(false));
        for _ in 0..8 {
            assert!(m.step(1. / 60., false));
        }
        let mid = m.pose();
        assert!(mid.typing_wave > 0.1);
        assert!(mid.gateway_pulse > 0.1);
        assert_eq!(mid.mood, CatMood::Perk);
        assert!(mid.key_fx_active);

        settle(&mut m, false);
        assert_eq!(m.pose().layer_swap, 0.);
        assert!(!m.pose().key_fx_active);
    }

    #[test]
    fn reduced_motion_shows_discrete_press_without_optical_flash_and_settles() {
        let mut m = SpacebarModel::new();
        assert_eq!(m.key_down("ArrowRight"), Some(false));
        m.snap_for_reduced_motion();
        let snapped = m.pose();
        assert!(snapped.down[KeyId::Arrow as usize]);
        assert!(snapped.press[KeyId::Arrow as usize] > 0.95);
        assert_eq!(snapped.gateway_pulse, 0.);
        assert_eq!(snapped.typing_wave, 0.);
        assert_eq!(snapped.trace_pulse, 0.);
        assert_eq!(snapped.mood, CatMood::Blink);

        settle(&mut m, true);
        assert!(!m.pose().down[KeyId::Arrow as usize]);
        assert_eq!(m.pose().press[KeyId::Arrow as usize], 0.);
        assert_eq!(m.pose().mood, CatMood::Normal);

        // Sound toggle under ReducedMotion must not leave trace_pulse pending.
        assert!(m.toggle_sound());
        m.snap_for_reduced_motion();
        assert_eq!(m.pose().trace_pulse, 0.);
        assert!(!m.has_pending_timers());
    }

    #[test]
    fn preview_pull_clears_bar_tilt_and_mid_travel_retap_does_not_rearm_bump() {
        let mut m = SpacebarModel::new();
        m.pointer_down(KeyId::Bar, 1, 0.9);
        for _ in 0..10 {
            let _ = m.step(1. / 60., false);
        }
        assert!(m.press[KeyId::Bar as usize].value >= 0.36);
        assert!(m.tactile_fired[KeyId::Bar as usize]);
        m.tap(KeyId::Bar, 0.9);
        assert!(
            m.tactile_fired[KeyId::Bar as usize],
            "re-tap while past 0.36 must not re-arm tactile bump"
        );
        m.preview_pull(KeyId::Bar, 0.3);
        assert_eq!(m.bar_tilt.target, 0.0);
    }
}
