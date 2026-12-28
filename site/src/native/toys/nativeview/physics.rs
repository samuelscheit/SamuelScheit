//! Pure isometric projection, magnetic quadrant detent physics, and 6-control state machine for
//! the redesigned NativeView Polarizing Platform Lens card.

use ::nativeview::physics::{RubberBandSpec, SpringSpec, SpringState};

/// Exact Blender ORTHO projection basis exported from `site/artwork/covers.py` (`native()`).
pub const ORIGIN0: (f32, f32) = (0.50000, 0.50372);
pub const X_UNIT: (f32, f32) = (0.13300, 0.04752);
pub const Y_UNIT: (f32, f32) = (0.07920, -0.07981);
pub const Z_UNIT: (f32, f32) = (0.00000, -0.12384);

/// Top surface plane of the 6 `nvmark` porcelain blocks in Blender world Z.
pub const BLOCK_Z: f32 = 1.007;

/// Vertical `-Z` travel (world units) when a porcelain control is depressed — matched 1:1 in
/// `site/shaders/nativeview.wesl` so straddled blocks stay subpixel-locked across the lens edge.
pub const PRESS_TRAVEL_Z: f32 = 0.14;

/// World-space `(x, y, width, height)` of NativeView's 6 `1–2–3` porcelain controls.
pub const BLOCK_WORLD: [(f32, f32, f32, f32); 6] = [
    (0.00000, 0.88830, 2.69325, 0.64733), // 0: Row 1 wide master bar
    (-0.72647, 0.00000, 1.24031, 0.64733), // 1: Row 2 left switch
    (0.72647, 0.00000, 1.24031, 0.64733), // 2: Row 2 right segmented / slider
    (-0.96862, -0.88830, 0.75600, 0.64733), // 3: Row 3 left tile
    (0.00000, -0.88830, 0.75600, 0.64733), // 4: Row 3 center tile
    (0.96862, -0.88830, 0.75600, 0.64733), // 5: Row 3 right tile
];

/// Max rubber-band start bounds in world XY keeping the `2.52 × 2.20` crystal lens strictly
/// inside the `4.08 × 4.08` cobalt deck silhouette (zero overlap with card copy at any width).
const LIMIT_X: f32 = 0.76;
const LIMIT_Y: f32 = 0.64;

/// Duration (seconds) of the vertical fiber-optic pulse on the bottom indigo plate.
const PULSE_DURATION_S: f32 = 0.72;

/// Duration (seconds) of the Material 3 radial ink-ripple shockwave.
const RIPPLE_DURATION_S: f32 = 0.56;

/// Short tactile key-depression hold on click/tap.
const TAP_HOLD_S: f32 = 0.11;

/// Four magnetic quadrant detents of the polarizing crystal plate (zero HTML labels).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformDetent {
    /// NW quadrant: iOS Cupertino / Liquid Glass.
    Ios,
    /// NE quadrant: Android Material 3 Expressive + radial ink ripple.
    Material3,
    /// SW quadrant: Windows Fluent 4px Acrylic + cursor-tracking 1px Reveal border.
    Fluent,
    /// SE quadrant: Taffy layout constraint wireframe + dirty-rect flash.
    Taffy,
}

impl PlatformDetent {
    pub const fn target(self) -> (f32, f32) {
        match self {
            Self::Ios => (-0.60, 0.48),
            Self::Material3 => (0.60, 0.48),
            Self::Fluent => (-0.60, -0.48),
            Self::Taffy => (0.60, -0.48),
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Ios => "iOS Cupertino",
            Self::Material3 => "Android Material 3",
            Self::Fluent => "Windows Fluent",
            Self::Taffy => "Taffy layout wireframe",
        }
    }

    pub const fn for_block(idx: usize) -> Self {
        match idx {
            0 | 1 => Self::Ios,
            2 => Self::Material3,
            3 | 4 => Self::Fluent,
            _ => Self::Taffy,
        }
    }

    pub const fn from_quadrant(x: f32, y: f32) -> Self {
        match (x >= 0., y >= 0.) {
            (false, true) => Self::Ios,
            (true, true) => Self::Material3,
            (false, false) => Self::Fluent,
            (true, false) => Self::Taffy,
        }
    }

    pub const fn cycle(current: Option<Self>) -> Option<Self> {
        match current {
            None => Some(Self::Ios),
            Some(Self::Ios) => Some(Self::Material3),
            Some(Self::Material3) => Some(Self::Fluent),
            Some(Self::Fluent) => Some(Self::Taffy),
            Some(Self::Taffy) => None,
        }
    }
}

/// Forward Blender `ORTHO` projection: world `(x, y, z)` -> studio `[0..1]` `(u, v)`.
pub fn world_to_uv(x: f32, y: f32, z: f32) -> (f32, f32) {
    (
        ORIGIN0.0 + x * X_UNIT.0 + y * Y_UNIT.0 + z * Z_UNIT.0,
        ORIGIN0.1 + x * X_UNIT.1 + y * Y_UNIT.1 + z * Z_UNIT.1,
    )
}

/// Exact inverse Blender `ORTHO` projection on horizontal plane `z`: studio `(u, v)` -> world `(x, y)`.
pub fn uv_to_world(u: f32, v: f32, z: f32) -> (f32, f32) {
    let dx = u - (ORIGIN0.0 + z * Z_UNIT.0);
    let dy = v - (ORIGIN0.1 + z * Z_UNIT.1);
    screen_delta_to_world_xy(dx, dy)
}

/// Exact inverse linear map of `[X_UNIT, Y_UNIT]`: studio `(du, dv)` -> world `(dx, dy)`.
pub fn screen_delta_to_world_xy(du: f32, dv: f32) -> (f32, f32) {
    (5.55072 * du + 5.50830 * dv, 3.30498 * du - 9.25004 * dv)
}

/// Exact isometric hit-test on `BLOCK_Z`: returns `(block_idx, local_hit)` in Blender's true
/// world frame (`[-1..1]` per block axis) with zero overlap between rotated sibling blocks.
pub fn hit_block_at_world(wx: f32, wy: f32) -> Option<(usize, (f32, f32))> {
    for (idx, &(bx, by, bw, bh)) in BLOCK_WORLD.iter().enumerate() {
        let hx = bw * 0.5 + 0.04;
        let hy = bh * 0.5 + 0.04;
        let lx = wx - bx;
        let ly = wy - by;
        if lx.abs() <= hx && ly.abs() <= hy {
            return Some((
                idx,
                (
                    (lx / (bw * 0.5)).clamp(-1., 1.),
                    (ly / (bh * 0.5)).clamp(-1., 1.),
                ),
            ));
        }
    }
    None
}

/// Local hit coordinates in Blender world XY (`[-1..1]`) inside block `idx` for Material 3 ripple.
pub fn block_local_hit(idx: usize, wx: f32, wy: f32) -> (f32, f32) {
    let Some(&(bx, by, bw, bh)) = BLOCK_WORLD.get(idx) else {
        return (0., 0.);
    };
    (
        ((wx - bx) / (bw * 0.5)).clamp(-1., 1.),
        ((wy - by) / (bh * 0.5)).clamp(-1., 1.),
    )
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Bilinear optical polarization weights `(iOS NW, Material3 NE, Fluent SW, Taffy SE)` summing to `1.0`.
pub fn polarization_weights(x: f32, y: f32) -> [f32; 4] {
    let tx = smoothstep(-0.26, 0.26, x);
    let ty = smoothstep(-0.22, 0.22, y);
    [
        (1. - tx) * ty,
        tx * ty,
        (1. - tx) * (1. - ty),
        tx * (1. - ty),
    ]
}

fn lens_spring() -> SpringSpec {
    SpringSpec::new(280., 24., 1.).with_rest_thresholds(0.002, 0.01)
}

fn lift_spring() -> SpringSpec {
    SpringSpec::new(240., 24., 1.).with_rest_thresholds(0.002, 0.01)
}

fn toggle_spring() -> SpringSpec {
    SpringSpec::new(420., 28., 1.).with_rest_thresholds(0.002, 0.01)
}

fn press_spring() -> SpringSpec {
    SpringSpec::new(680., 32., 1.).with_rest_thresholds(0.002, 0.01)
}

fn rubber_clamp(val: f32, limit: f32) -> f32 {
    if val > limit {
        limit + RubberBandSpec::APPLE.forward(val - limit, 0.65)
    } else if val < -limit {
        -limit - RubberBandSpec::APPLE.forward(-val - limit, 0.65)
    } else {
        val
    }
}

/// Immutable frame snapshot consumed by NativeView's UI and WESL shaders.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeViewPose {
    /// False at exact museum rest so the card shows `nativeview.webp` monolith with zero shader cost.
    pub active_layers: bool,
    /// Smooth `0..1` crossfade from `nativeview.webp` monolith to split Cycles layers (eliminates
    /// abrupt reflection/luminance pops on hover peek).
    pub layer_swap: f32,
    /// True only while at least one vertical fiber-optic pulse is illuminating the indigo base plate.
    pub pulse_fx_active: bool,
    /// True only while the polarizing crystal lens or any toggled bare-porcelain indicator needs Pass 1.
    pub lens_fx_active: bool,
    pub engaged: bool,
    pub dragging: bool,
    pub settled: bool,
    pub detent: Option<PlatformDetent>,
    pub lens_xy: (f32, f32),
    /// Projected studio-frame `(u, v)` center of the floating crystal lens at `z = 1.18`.
    pub lens_center_uv: (f32, f32),
    pub lens_alpha: f32,
    pub lens_lift: f32,
    pub hover_glint: f32,
    pub pointer_xy: (f32, f32),
    pub pointer_hovering: bool,
    pub weights: [f32; 4],
    pub toggles: [f32; 6],
    pub toggles_on: [bool; 6],
    pub press: [f32; 6],
    pub pulses: [f32; 6],
    pub ripple_block: i32,
    pub ripple_age: f32,
    pub ripple_local: (f32, f32),
    /// Translation (normalized studio coords) & opacity of the middle Cycles crystal plate `nv-mid`.
    pub mid_offset_uv: (f32, f32),
    pub mid_opacity: f32,
    /// Screen-space vertical depression (normalized studio height) for `nv-blk-0..5.webp`.
    pub block_dy_uv: [f32; 6],
}

/// Pure physics & state machine for the NativeView Polarizing Platform Lens.
#[derive(Clone, Copy, Debug)]
pub struct NativeViewModel {
    engaged: bool,
    detent: Option<PlatformDetent>,
    lens_x: SpringState,
    lens_y: SpringState,
    lens_alpha: SpringState,
    peek: SpringState,
    toggles_on: [bool; 6],
    toggles: [SpringState; 6],
    press: [SpringState; 6],
    press_timers: [f32; 6],
    pulses: [f32; 6],
    ripple_block: i32,
    ripple_age: f32,
    ripple_local: (f32, f32),
    pointer_xy: (f32, f32),
    pointer_hovering: bool,
    dragging: bool,
    drag_start_lens: (f32, f32),
}

impl Default for NativeViewModel {
    fn default() -> Self {
        Self::new()
    }
}

impl NativeViewModel {
    pub fn new() -> Self {
        Self {
            engaged: false,
            detent: None,
            lens_x: SpringState::settled(0.),
            lens_y: SpringState::settled(0.),
            lens_alpha: SpringState::settled(0.),
            peek: SpringState::settled(0.),
            toggles_on: [false; 6],
            toggles: [SpringState::settled(0.); 6],
            press: [SpringState::settled(0.); 6],
            press_timers: [0.; 6],
            pulses: [0.; 6],
            ripple_block: -1,
            ripple_age: 0.,
            ripple_local: (0., 0.),
            pointer_xy: (0., 0.),
            pointer_hovering: false,
            dragging: false,
            drag_start_lens: (0., 0.),
        }
    }

    pub fn is_engaged(&self) -> bool {
        self.engaged
    }

    pub fn is_displaced(&self) -> bool {
        self.engaged || self.toggles_on.iter().any(|&on| on)
    }

    /// Subtle optical invitation on desktop pointer hover over the stack (`allow_peek = false`
    /// under `ReducedMotion` or on touch so mobile/reduced-motion never teleports `nv-mid`).
    pub fn set_hover(&mut self, hovering: bool, world_xy: Option<(f32, f32)>, allow_peek: bool) {
        self.pointer_hovering = hovering;
        if let Some(xy) = world_xy {
            self.pointer_xy = (xy.0.clamp(-2.2, 2.2), xy.1.clamp(-2.2, 2.2));
        }
        self.peek
            .retarget(if hovering && allow_peek && !self.engaged {
                1.
            } else {
                0.
            });
    }

    pub fn clear_peek(&mut self) {
        self.pointer_hovering = false;
        self.peek.retarget(0.);
    }

    pub fn update_pointer_world(&mut self, world_xy: (f32, f32), hovering: bool) {
        if hovering {
            self.pointer_hovering = true;
        }
        self.pointer_xy = (world_xy.0.clamp(-2.2, 2.2), world_xy.1.clamp(-2.2, 2.2));
    }

    /// Start dragging the polarizing crystal plate across the isometric deck plane.
    pub fn begin_drag(&mut self, start_world_hint: Option<(f32, f32)>) {
        self.dragging = true;
        if !self.engaged {
            self.engaged = true;
            // Seed initial lens center gently toward the grab point so lifting feels immediate.
            let seed = start_world_hint
                .map(|(x, y)| ((x * 0.28).clamp(-0.35, 0.35), (y * 0.28).clamp(-0.30, 0.30)))
                .unwrap_or((0., 0.));
            self.lens_x = SpringState::settled(seed.0);
            self.lens_y = SpringState::settled(seed.1);
            self.detent = Some(PlatformDetent::from_quadrant(seed.0, seed.1));
        }
        self.drag_start_lens = (self.lens_x.value, self.lens_y.value);
        self.lens_alpha.retarget(1.);
        self.peek.retarget(0.);
    }

    /// Drag the crystal plate by studio-space pixel delta `(dx, dy)` relative to square `side`.
    pub fn drag(&mut self, dx: f32, dy: f32, side: f32) {
        if !self.dragging {
            return;
        }
        let s = side.max(80.);
        let (wx, wy) = screen_delta_to_world_xy(dx / s, dy / s);
        let nx = rubber_clamp(self.drag_start_lens.0 + wx, LIMIT_X);
        let ny = rubber_clamp(self.drag_start_lens.1 + wy, LIMIT_Y);
        let vx = ((nx - self.lens_x.value) * 24.).clamp(-6., 6.);
        let vy = ((ny - self.lens_y.value) * 24.).clamp(-6., 6.);
        self.lens_x.value = nx;
        self.lens_x.target = nx;
        self.lens_x.velocity = self.lens_x.velocity * 0.45 + vx * 0.55;
        self.lens_y.value = ny;
        self.lens_y.target = ny;
        self.lens_y.velocity = self.lens_y.velocity * 0.45 + vy * 0.55;
        self.detent = Some(PlatformDetent::from_quadrant(nx, ny));
    }

    /// Release drag: dock seamlessly if brought to center, else snap to nearest magnetic quadrant.
    pub fn end_drag(&mut self) {
        if !self.dragging {
            return;
        }
        self.dragging = false;
        let dist = self.lens_x.value.hypot(self.lens_y.value);
        let speed = self.lens_x.velocity.hypot(self.lens_y.velocity);
        if dist < 0.20 && speed < 5.5 {
            self.dock();
            return;
        }
        let pred_x = self.lens_x.value + self.lens_x.velocity * 0.06;
        let pred_y = self.lens_y.value + self.lens_y.velocity * 0.06;
        let det = PlatformDetent::from_quadrant(pred_x, pred_y);
        self.snap_to_detent(det);
    }

    pub fn snap_to_detent(&mut self, det: PlatformDetent) {
        self.dragging = false;
        self.engaged = true;
        self.detent = Some(det);
        let (tx, ty) = det.target();
        self.lens_x.retarget(tx);
        self.lens_y.retarget(ty);
        self.lens_alpha.retarget(1.);
        self.peek.retarget(0.);
    }

    /// Cycle `Rest -> iOS (NW) -> Material 3 (NE) -> Fluent (SW) -> Taffy (SE) -> Rest`.
    pub fn cycle_lens(&mut self) {
        match PlatformDetent::cycle(if self.engaged { self.detent } else { None }) {
            Some(next) => self.snap_to_detent(next),
            None => self.dock(),
        }
    }

    /// Glide the polarizing crystal plate smoothly back to rest in the middle glass layer.
    pub fn dock(&mut self) {
        self.dragging = false;
        self.engaged = false;
        self.detent = None;
        self.lens_x.retarget(0.);
        self.lens_y.retarget(0.);
        self.lens_alpha.retarget(0.);
        self.peek.retarget(0.);
    }

    /// Calm inactivity reset: docks lens and gently returns all 6 toggles to museum repose.
    pub fn reset_calm(&mut self) {
        self.dock();
        self.peek.retarget(0.);
        for i in 0..6 {
            self.toggles_on[i] = false;
            self.toggles[i].retarget(0.);
        }
    }

    /// Tap one of the 6 porcelain controls (through the lens or directly on bare porcelain).
    ///
    /// If the polarizing lens is still docked at rest, tapping a block automatically glides the
    /// crystal plate to that block's quadrant so a single tap immediately reveals both the native
    /// split-refraction and the vertical cobalt signal pulse on the bottom indigo plate.
    pub fn tap_block(&mut self, idx: usize, local_hit: (f32, f32)) {
        if idx >= 6 {
            return;
        }
        if !self.engaged {
            self.snap_to_detent(PlatformDetent::for_block(idx));
        }
        self.toggles_on[idx] = !self.toggles_on[idx];
        self.toggles[idx].retarget(if self.toggles_on[idx] { 1. } else { 0. });
        self.press[idx].velocity = self.press[idx].velocity.max(8.5);
        self.press[idx].retarget(1.);
        self.press_timers[idx] = TAP_HOLD_S;
        self.pulses[idx] = 0.002;
        self.ripple_block = idx as i32;
        self.ripple_age = 0.002;
        self.ripple_local = (local_hit.0.clamp(-1., 1.), local_hit.1.clamp(-1., 1.));
    }

    pub fn step(&mut self, dt: f32, instant: bool) -> bool {
        let dt = dt.clamp(0.001, 0.05);
        let ls = lens_spring();
        let lfs = lift_spring();
        let ts = toggle_spring();
        let ps = press_spring();
        let mut active = false;

        if !self.dragging {
            if !self.lens_x.step_or_snap(&ls, dt, instant) {
                active = true;
            }
            if !self.lens_y.step_or_snap(&ls, dt, instant) {
                active = true;
            }
        }
        if !self.lens_alpha.step_or_snap(&lfs, dt, instant) {
            active = true;
        }
        if !self.peek.step_or_snap(&lfs, dt, instant) {
            active = true;
        }

        for i in 0..6 {
            if !self.toggles[i].step_or_snap(&ts, dt, instant) {
                active = true;
            }
            if self.press_timers[i] > 0. {
                if instant {
                    self.press_timers[i] = 0.;
                    self.press[i].retarget(0.);
                } else {
                    self.press_timers[i] = (self.press_timers[i] - dt).max(0.);
                    if self.press_timers[i] == 0. {
                        self.press[i].retarget(0.);
                    } else {
                        active = true;
                    }
                }
            }
            if !self.press[i].step_or_snap(&ps, dt, instant) {
                active = true;
            }
            if self.pulses[i] > 0. {
                if instant {
                    self.pulses[i] = 0.;
                } else {
                    self.pulses[i] += dt / PULSE_DURATION_S;
                    if self.pulses[i] >= 1. {
                        self.pulses[i] = 0.;
                    } else {
                        active = true;
                    }
                }
            }
        }

        if self.ripple_age > 0. {
            if instant {
                self.ripple_age = 0.;
                self.ripple_block = -1;
            } else {
                self.ripple_age += dt / RIPPLE_DURATION_S;
                if self.ripple_age >= 1. {
                    self.ripple_age = 0.;
                    self.ripple_block = -1;
                } else {
                    active = true;
                }
            }
        }

        active
    }

    pub fn pose(&self) -> NativeViewPose {
        let la = self.lens_alpha.value.clamp(0., 1.);
        let pk = self.peek.value.clamp(0., 1.);
        let toggles = std::array::from_fn(|i| self.toggles[i].value.clamp(0., 1.));
        let press = std::array::from_fn(|i| self.press[i].value.clamp(0., 1.15));
        let any_toggle_vis =
            toggles.iter().any(|&v| v > 0.004) || self.toggles_on.iter().any(|&b| b);
        let any_press = press.iter().any(|&v| v > 0.004);
        let pulse_fx_active = self.pulses.iter().any(|&p| p > 0.001);
        let lens_fx_active = self.engaged || la > 0.004 || any_toggle_vis || pulse_fx_active;
        let active_layers = lens_fx_active || pk > 0.004 || any_press;
        let layer_swap = if self.engaged || any_toggle_vis || pulse_fx_active || any_press {
            1.
        } else {
            smoothstep(0.0, 0.45, la.max(pk))
        };

        // Smooth physical emergence of `nv-mid.webp` out from between the plates as hover peeks
        // or as the crystal lens lifts above `z = 0.87`.
        let lift_slide = smoothstep(0., 0.55, la);
        let mid_world_x = pk * 0.16 + self.lens_x.value * 0.42 * lift_slide;
        let mid_world_y = -pk * 0.12 + self.lens_y.value * 0.42 * lift_slide;
        let mid_world_z = lift_slide * 0.58;
        let mid_offset_uv = (
            mid_world_x * X_UNIT.0 + mid_world_y * Y_UNIT.0 + mid_world_z * Z_UNIT.0,
            mid_world_x * X_UNIT.1 + mid_world_y * Y_UNIT.1 + mid_world_z * Z_UNIT.1,
        );
        // Crossfade physical middle glass sprite out as the elevated refractive crystal shader takes over.
        let mid_opacity = 1. - smoothstep(0.18, 0.62, la);

        // Exact downward screen-space travel for each Cycles porcelain block sprite (`Z_UNIT.1 < 0`
        // points UP, so pressing `-Z` moves `+Y` downward on screen).
        let block_dy_uv = std::array::from_fn(|i| press[i] * PRESS_TRAVEL_Z * (-Z_UNIT.1));

        let settled = !self.dragging
            && !pulse_fx_active
            && self.ripple_age == 0.
            && !any_press
            && self.lens_x.velocity.abs() < 0.02
            && self.lens_y.velocity.abs() < 0.02
            && self.lens_alpha.velocity.abs() < 0.02
            && self.peek.velocity.abs() < 0.02;

        NativeViewPose {
            active_layers,
            layer_swap,
            pulse_fx_active,
            lens_fx_active,
            engaged: self.engaged,
            dragging: self.dragging,
            settled,
            detent: self.detent,
            lens_xy: (self.lens_x.value, self.lens_y.value),
            lens_center_uv: world_to_uv(self.lens_x.value, self.lens_y.value, 1.18),
            lens_alpha: la,
            lens_lift: smoothstep(0.05, 0.95, la),
            hover_glint: pk,
            pointer_xy: self.pointer_xy,
            pointer_hovering: self.pointer_hovering,
            weights: polarization_weights(self.lens_x.value, self.lens_y.value),
            toggles,
            toggles_on: self.toggles_on,
            press,
            pulses: self.pulses,
            ripple_block: self.ripple_block,
            ripple_age: self.ripple_age,
            ripple_local: self.ripple_local,
            mid_offset_uv,
            mid_opacity,
            block_dy_uv,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(m: &mut NativeViewModel, instant: bool) -> u32 {
        for step in 0..900 {
            if !m.step(1. / 60., instant) {
                return step;
            }
        }
        panic!("nativeview model failed to settle: {:?}", m.pose());
    }

    #[test]
    fn ortho_projection_round_trips_to_five_decimals() {
        for &(x, y, _, _) in &BLOCK_WORLD {
            let (u, v) = world_to_uv(x, y, BLOCK_Z);
            let (rx, ry) = uv_to_world(u, v, BLOCK_Z);
            assert!((rx - x).abs() < 1e-4, "x mismatch: {rx} vs {x}");
            assert!((ry - y).abs() < 1e-4, "y mismatch: {ry} vs {y}");
        }
    }

    #[test]
    fn polarization_weights_are_pure_at_detents_and_partition_unity() {
        for det in [
            PlatformDetent::Ios,
            PlatformDetent::Material3,
            PlatformDetent::Fluent,
            PlatformDetent::Taffy,
        ] {
            let (x, y) = det.target();
            let w = polarization_weights(x, y);
            let sum: f32 = w.iter().sum();
            assert!((sum - 1.).abs() < 1e-5);
            let idx = match det {
                PlatformDetent::Ios => 0,
                PlatformDetent::Material3 => 1,
                PlatformDetent::Fluent => 2,
                PlatformDetent::Taffy => 3,
            };
            assert!((w[idx] - 1.).abs() < 1e-5, "{det:?} weights={w:?}");
        }
        // Origin smoothly blends all 4 evenly.
        let center = polarization_weights(0., 0.);
        for w in center {
            assert!((w - 0.25).abs() < 1e-5);
        }
    }

    #[test]
    fn drag_slides_across_quadrants_snaps_to_magnetic_detent_and_docks_at_center() {
        let mut m = NativeViewModel::new();
        assert!(!m.pose().active_layers);
        assert!(!m.pose().lens_fx_active);
        assert!(!m.pose().pulse_fx_active);

        // Drag toward NE (Material 3): positive world X & positive world Y -> (+u, -v).
        m.begin_drag(Some((0.2, 0.2)));
        m.drag(42., -28., 280.);
        assert!(m.pose().engaged);
        assert!(m.pose().lens_xy.0 > 0.2 && m.pose().lens_xy.1 > 0.2);
        m.end_drag();
        settle(&mut m, false);
        assert_eq!(m.pose().detent, Some(PlatformDetent::Material3));
        assert!((m.pose().weights[1] - 1.).abs() < 1e-4);

        // Drag back to center docks cleanly back to calm museum rest.
        let (cx, cy) = m.pose().lens_xy;
        let (du, dv) = (
            -cx * X_UNIT.0 - cy * Y_UNIT.0,
            -cx * X_UNIT.1 - cy * Y_UNIT.1,
        );
        m.begin_drag(None);
        m.drag(du * 280., dv * 280., 280.);
        m.end_drag();
        settle(&mut m, false);
        assert!(!m.pose().engaged);
        assert!(!m.pose().active_layers);
    }

    #[test]
    fn tapping_any_block_engages_lens_toggles_control_and_fires_isolated_vertical_pulse() {
        let mut m = NativeViewModel::new();
        m.tap_block(2, (0.3, -0.2));
        let mid = m.pose();
        assert!(mid.engaged);
        assert_eq!(mid.detent, Some(PlatformDetent::Material3));
        assert!(mid.toggles_on[2]);
        assert!(mid.pulse_fx_active);
        assert!(mid.pulses[2] > 0.);
        for other in [0, 1, 3, 4, 5] {
            assert_eq!(mid.pulses[other], 0., "only block 2 should pulse");
        }
        assert_eq!(mid.ripple_block, 2);

        assert!(settle(&mut m, false) > 15);
        let after = m.pose();
        assert!(!after.pulse_fx_active);
        assert!(after.toggles[2] > 0.99);
        assert!(after.press[2].abs() < 0.01);
        assert!(after.engaged);

        // Calm reset returns cleanly to zero-FX museum rest.
        m.reset_calm();
        settle(&mut m, false);
        assert!(!m.pose().active_layers);
        assert!(!m.pose().lens_fx_active);
    }

    #[test]
    fn cycle_and_reduced_motion_step_through_all_four_platforms_and_rest() {
        let mut m = NativeViewModel::new();
        for expected in [
            Some(PlatformDetent::Ios),
            Some(PlatformDetent::Material3),
            Some(PlatformDetent::Fluent),
            Some(PlatformDetent::Taffy),
            None,
        ] {
            m.cycle_lens();
            assert!(!m.step(1. / 60., true));
            assert_eq!(m.pose().detent, expected);
            assert_eq!(m.pose().engaged, expected.is_some());
        }
        assert!(!m.pose().active_layers);

        // Reduced-motion block tap snaps state immediately without lingering frames.
        m.tap_block(1, (0., 0.));
        assert!(!m.step(1. / 60., true));
        assert!(m.pose().toggles_on[1]);
        assert_eq!(m.pose().toggles[1], 1.);
        assert!(!m.pose().pulse_fx_active);
    }

    #[test]
    fn isometric_block_hit_test_separates_all_six_blocks_without_overlap() {
        for (idx, &(bx, by, _, _)) in BLOCK_WORLD.iter().enumerate() {
            let (hit_idx, local) = hit_block_at_world(bx, by).expect("block center must hit");
            assert_eq!(hit_idx, idx);
            assert!(local.0.abs() < 1e-4 && local.1.abs() < 1e-4);
        }
        assert!(hit_block_at_world(-1.85, 1.85).is_none());
        let top_right = block_local_hit(0, 1.34662, 0.88830 + 0.32366);
        assert!((top_right.0 - 1.).abs() < 1e-4 && (top_right.1 - 1.).abs() < 1e-4);
    }

    #[test]
    fn touch_pointer_update_and_dock_never_leave_mid_plate_peeking() {
        let mut m = NativeViewModel::new();
        m.update_pointer_world((0.4, 0.2), false);
        assert!(!m.pose().pointer_hovering);
        m.snap_to_detent(PlatformDetent::Ios);
        settle(&mut m, false);
        m.dock();
        settle(&mut m, false);
        assert!(!m.pose().active_layers);
        assert_eq!(m.pose().layer_swap, 0.);

        // Under ReducedMotion, docking while mouse-hovered never snaps peek > 0.
        m.set_hover(true, Some((0.2, 0.2)), false);
        m.snap_to_detent(PlatformDetent::Fluent);
        assert!(!m.step(1. / 60., true));
        m.dock();
        assert!(!m.step(1. / 60., true));
        assert!(!m.pose().active_layers);
        assert_eq!(m.pose().hover_glint, 0.);
    }
}
