//! Pure physics & state machine for the redesigned Respond MagSafe Convergence Field card.
//!
//! Peeling the coral `•••` pill off its recessed obsidian + brushed-gold MagSafe cradle exposes
//! three gold pogo pins and liquefies the porcelain teardrop via GPU smooth-min (`smin`) metaballs
//! into five refractive liquid-glass droplets gliding across the golden card rings. Dragging the
//! pill herds the droplets magnetically; releasing snaps the pill back onto the cradle and fires
//! a golden convergence wave that fuses every droplet back into the unified porcelain teardrop.

use ::nativeview::physics::{SpringSpec, SpringState};

/// Exact Blender `ORTHO` basis exported from `site/artwork/covers.py` (`respond()`),
/// on the top-face relief plane `z = 0.435`.
#[cfg(test)]
pub const ORIGIN0: (f32, f32) = (0.48336, 0.47538);
pub const X_UNIT: (f32, f32) = (0.14259, 0.02297);
pub const Y_UNIT: (f32, f32) = (0.03888, -0.13992);
pub const Z_UNIT: (f32, f32) = (-0.03826, -0.05660);

/// Exact world centers on the top-face plane `z = 0.435`.
#[cfg(test)]
pub const DOCK_WORLD: (f32, f32) = (1.4800, 1.4400);
pub const BADGE_WORLD: (f32, f32) = (1.6600, 1.5900);
pub const DROP_WORLD: (f32, f32) = (0.74645, -0.74395);

pub const BEAD_COUNT: usize = 5;

/// Natural resting orbit slots in Blender world XY when the MagSafe field is open.
/// Chosen mathematically so every bead sits along the lower/right golden rings, well inside the
/// card's rounded bounds and clear of the top-left copy at 1280px, 700px, and 390px.
const ORBIT_SLOTS: [(f32, f32); BEAD_COUNT] = [
    (-0.35, -2.05), // Warm amber — bottom-left golden ring
    (0.85, -2.18),  // Sky cyan — bottom golden ring
    (1.72, -1.55),  // Mint jade — lower-right golden ring (100% inside card edge)
    (1.82, -0.42),  // Coral rose — right golden ring (100% inside card edge)
    (-1.58, -1.12), // Indigo violet — lower-left golden ring
];

/// Inward down-left peel offset for one-tap pulse & ReducedMotion static pose so the coral pill,
/// exposed MagSafe cradle, and all 3 magnetic flux arcs remain 100% unclipped on every card width.
const PULSE_OFFSET: (f32, f32) = (-0.95, -1.08);

/// Relative herding offsets around the dragged coral pill so droplets swirl in a natural cluster.
const HERD_OFFSETS: [(f32, f32); BEAD_COUNT] = [
    (-0.88, -0.78),
    (0.05, -1.12),
    (0.92, -0.72),
    (0.96, 0.18),
    (-0.98, 0.08),
];

/// Base world radii of the 5 refractive liquid-glass droplets.
const BEAD_RADII: [f32; BEAD_COUNT] = [0.235, 0.215, 0.245, 0.205, 0.225];

/// Auto-pulse duration (seconds) that the pill hovers off the dock before snapping magnetically home.
const AUTO_HOLD_S: f32 = 1.25;
/// Duration (seconds) of the golden convergence ring wave after magnetic dock snap-back.
const WAVE_DURATION_S: f32 = 0.88;

/// Projects Blender world `(wx, wy)` on face plane `z = 0.435` into studio UV `[0..1]`.
#[cfg(test)]
pub fn world_to_uv(wx: f32, wy: f32) -> (f32, f32) {
    (
        ORIGIN0.0 + wx * X_UNIT.0 + wy * Y_UNIT.0,
        ORIGIN0.1 + wx * X_UNIT.1 + wy * Y_UNIT.1,
    )
}

/// Projects studio UV `(u, v)` back into Blender world `(wx, wy)` on face plane `z = 0.435`.
#[cfg(test)]
pub fn uv_to_world(u: f32, v: f32) -> (f32, f32) {
    let du = u - ORIGIN0.0;
    let dv = v - ORIGIN0.1;
    let det = X_UNIT.0 * Y_UNIT.1 - X_UNIT.1 * Y_UNIT.0;
    (
        (du * Y_UNIT.1 - dv * Y_UNIT.0) / det,
        (X_UNIT.0 * dv - X_UNIT.1 * du) / det,
    )
}

/// Converts a screen-space pixel delta `(dx_px, dy_px)` inside a square studio of `side` px into
/// a Blender world `(dwx, dwy)` delta on the face plane `z = 0.435`.
pub fn screen_delta_to_world(dx_px: f32, dy_px: f32, side: f32) -> (f32, f32) {
    let s = side.max(1.);
    let du = dx_px / s;
    let dv = dy_px / s;
    let det = X_UNIT.0 * Y_UNIT.1 - X_UNIT.1 * Y_UNIT.0;
    (
        (du * Y_UNIT.1 - dv * Y_UNIT.0) / det,
        (X_UNIT.0 * dv - X_UNIT.1 * du) / det,
    )
}

/// Tactile MagSafe breakaway + soft card-safe clamp for raw drag offset `(raw_x, raw_y)` relative
/// to `BADGE_WORLD`.
fn shape_pill_drag(raw_x: f32, raw_y: f32) -> (f32, f32) {
    let r = raw_x.hypot(raw_y);
    if r <= 1e-5 {
        return (0., 0.);
    }
    // Initial magnetic tug before smooth breakaway, then elastic tether capping at 3.25 world units.
    let shaped_r = if r < 0.35 {
        r * 0.68
    } else {
        let excess = r - 0.35;
        0.238 + 3.05 * (1. - (-excess / 2.2).exp())
    };
    let scale = shaped_r / r;
    let ox = raw_x * scale;
    let oy = raw_y * scale;

    // Keep the dragged pill inside visible artwork bounds with a continuous diagonal chamfer
    // away from the top-left card copy (`(-0.55, 1.15)` rising smoothly to `y = 2.30`).
    let abs_x = (BADGE_WORLD.0 + ox).clamp(-1.85, 2.55);
    let y_cap = (1.15 + (abs_x + 0.55).max(0.) * 1.15).min(2.30);
    let abs_y = (BADGE_WORLD.1 + oy).clamp(-2.15, y_cap);
    (abs_x - BADGE_WORLD.0, abs_y - BADGE_WORLD.1)
}

/// Shared continuous bead orbit/herding target used by both animated and `ReducedMotion` modes.
fn bead_target(i: usize, pill_world: (f32, f32), herd_weight: f32, orbit_clock: f32) -> (f32, f32) {
    let slot = ORBIT_SLOTS[i];
    let ang = orbit_clock * (1.25 + 0.14 * i as f32) + i as f32 * 1.256;
    let ox = slot.0 + 0.11 * ang.cos();
    let oy = slot.1 + 0.09 * ang.sin();
    let hx = pill_world.0 + HERD_OFFSETS[i].0 + 0.09 * ang.sin();
    let hy = pill_world.1 + HERD_OFFSETS[i].1 + 0.09 * ang.cos();
    let tx = (ox * (1. - herd_weight) + hx * herd_weight).clamp(-2.05, 2.75);
    let y_cap = (0.75 + (tx + 0.55).max(0.) * 1.15).min(2.10);
    let ty = (oy * (1. - herd_weight) + hy * herd_weight).clamp(-2.45, y_cap);
    (tx, ty)
}

#[derive(Clone, Copy, Debug)]
struct BeadState {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

impl BeadState {
    fn at_drop() -> Self {
        Self {
            x: DROP_WORLD.0,
            y: DROP_WORLD.1,
            vx: 0.,
            vy: 0.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RespondPose {
    /// True once the coral pill has peeled or a pulse/convergence wave is running.
    pub engaged: bool,
    /// True while the user is actively dragging the coral MagSafe pill (for `Grabbing` cursor).
    pub dragging: bool,
    /// True while the coral pill is physically detached from the MagSafe cradle.
    pub pill_detached: bool,
    /// True while the WESL shader canvas should be mounted (false at museum rest!).
    pub fx_active: bool,
    /// Smooth crossfade `0 = respond.webp monolith`, `1 = split body-well + teardrop + pill`.
    pub layer_swap: f32,
    /// Opacity of the solid Cycles `respond-teardrop.webp` (`1 -> 0` as metaballs liquefy).
    pub teardrop_opacity: f32,
    /// Pill offset in studio UV units relative to resting `BADGE` position.
    pub pill_duv: (f32, f32),
    /// Pill center in Blender world XY (for shader flux arcs & magnetic field).
    pub pill_world: (f32, f32),
    /// Pill elevation lift (`0..1`) driving subtle scale + drop shadow depth.
    pub pill_lift: f32,
    /// Pill dynamic tilt in degrees following peel velocity.
    pub pill_rotate_deg: f32,
    /// Subtle graphite body scale recoil on magnetic dock snap-back.
    pub body_scale: f32,
    /// Peel intensity (`0..1`) driving MagSafe cradle amber halo.
    pub peel: f32,
    /// Liquify amount (`0..1`) driving liquid-glass metaball shader opacity.
    pub liquify: f32,
    /// Expanding golden convergence ring wave (`0..1`, `0` when inactive).
    pub wave_age: f32,
    /// Warm gold pogo snap flash (`0..1`).
    pub snap_flash: f32,
    /// Residual teardrop scale in the SDF (`1.0` full teardrop -> `0.16` tiny core meniscus).
    pub drop_scale: f32,
    /// Smooth-min (`smin`) liquid meniscus bridge softness in world units.
    pub smin_k: f32,
    /// Gossamer dipole flux arc intensity (`0..1`).
    pub field_intensity: f32,
    /// Master FX shader opacity (`0..1`).
    pub fx_alpha: f32,
    /// 5 beads packed as `[world_x, world_y, radius, visibility]`.
    pub beads: [[f32; 4]; BEAD_COUNT],
    /// Completed convergence merges (useful for diagnostics/tests).
    #[cfg(test)]
    pub merges: u32,
}

fn pill_drag_spring() -> SpringSpec {
    SpringSpec::new(420., 28., 1.).with_rest_thresholds(0.002, 0.01)
}

fn pill_snap_spring() -> SpringSpec {
    SpringSpec::new(520., 24., 1.).with_rest_thresholds(0.002, 0.01)
}

fn scalar_spring() -> SpringSpec {
    SpringSpec::new(260., 22., 1.).with_rest_thresholds(0.002, 0.01)
}

fn body_spring() -> SpringSpec {
    SpringSpec::new(460., 20., 1.).with_rest_thresholds(0.001, 0.008)
}

/// Pure physics & animation state machine for Respond's MagSafe Convergence Field.
#[derive(Clone, Copy, Debug)]
pub struct RespondModel {
    dragging: bool,
    drag_start_offset: (f32, f32),
    pill_x: SpringState,
    pill_y: SpringState,
    pill_lift: SpringState,
    body_scale: SpringState,
    liquify: SpringState,
    peel_peak: f32,
    /// Auto-pulse timer (`> 0` during one-tap peel & hold before magnetic snap-back).
    auto_timer: Option<f32>,
    /// Expanding golden convergence wave (`Some(age)` in `0..1`).
    wave_age: Option<f32>,
    snap_flash: f32,
    orbit_clock: f32,
    beads: [BeadState; BEAD_COUNT],
    calm_open: bool,
    #[cfg(test)]
    merges: u32,
}

impl Default for RespondModel {
    fn default() -> Self {
        Self::new()
    }
}

impl RespondModel {
    pub fn new() -> Self {
        Self {
            dragging: false,
            drag_start_offset: (0., 0.),
            pill_x: SpringState::settled(0.),
            pill_y: SpringState::settled(0.),
            pill_lift: SpringState::settled(0.),
            body_scale: SpringState::settled(1.),
            liquify: SpringState::settled(0.),
            peel_peak: 0.,
            auto_timer: None,
            wave_age: None,
            snap_flash: 0.,
            orbit_clock: 0.,
            beads: [BeadState::at_drop(); BEAD_COUNT],
            calm_open: false,
            #[cfg(test)]
            merges: 0,
        }
    }

    pub fn is_engaged(&self) -> bool {
        self.dragging
            || self.auto_timer.is_some()
            || self.calm_open
            || self.pill_x.value.hypot(self.pill_y.value) > 0.04
            || self.liquify.value > 0.03
            || self.wave_age.is_some()
            || self.snap_flash > 0.01
    }

    /// True if left in a displaced static state (e.g. `ReducedMotion` open) that `IdleTimer` should
    /// return to museum repose.
    pub fn needs_idle_reset(&self) -> bool {
        !self.dragging && self.calm_open
    }

    pub fn begin_drag(&mut self) {
        self.dragging = true;
        self.auto_timer = None;
        self.calm_open = false;
        self.drag_start_offset = (self.pill_x.value, self.pill_y.value);
        self.pill_lift.retarget(1.);
        self.liquify.retarget(1.);
        // Give beads a subtle lively outward impulse when breaking off the teardrop
        if self.liquify.value < 0.15 {
            for (i, b) in self.beads.iter_mut().enumerate() {
                let slot = ORBIT_SLOTS[i];
                let dx = slot.0 - DROP_WORLD.0;
                let dy = slot.1 - DROP_WORLD.1;
                b.vx = dx * 1.4;
                b.vy = dy * 1.4;
            }
        }
    }

    pub fn drag(&mut self, dx_px: f32, dy_px: f32, side: f32) {
        if !self.dragging {
            return;
        }
        let (dwx, dwy) = screen_delta_to_world(dx_px, dy_px, side);
        let raw_x = self.drag_start_offset.0 + dwx;
        let raw_y = self.drag_start_offset.1 + dwy;
        let (tx, ty) = shape_pill_drag(raw_x, raw_y);
        self.pill_x.retarget(tx);
        self.pill_y.retarget(ty);
        self.pill_lift.retarget(1.);
        let dist = tx.hypot(ty);
        self.peel_peak = self.peel_peak.max((dist / 0.85).clamp(0., 1.));
        self.liquify.retarget(if dist > 0.12 { 1. } else { 0.45 });
    }

    pub fn end_drag(&mut self) {
        if !self.dragging {
            return;
        }
        self.dragging = false;
        self.pill_x.retarget(0.);
        self.pill_y.retarget(0.);
        self.pill_lift.retarget(0.);
        self.liquify.retarget(0.);
        if self.peel_peak < 0.22 {
            // Very tiny nudge — settle gently without firing a full convergence burst
            self.peel_peak = 0.;
        }
    }

    /// One-tap / keyboard trigger: pops the coral pill off the MagSafe cradle, fans 5 liquid-glass
    /// droplets onto the golden rings, and snaps magnetically home with a golden convergence wave.
    pub fn pulse(&mut self, instant: bool) {
        self.dragging = false;
        if instant {
            self.calm_open = !self.calm_open;
            self.auto_timer = None;
            self.wave_age = None;
            self.snap_flash = 0.;
            if self.calm_open {
                self.pill_x = SpringState::settled(PULSE_OFFSET.0);
                self.pill_y = SpringState::settled(PULSE_OFFSET.1);
                self.pill_lift = SpringState::settled(1.);
                self.liquify = SpringState::settled(1.);
                for (i, b) in self.beads.iter_mut().enumerate() {
                    b.x = ORBIT_SLOTS[i].0;
                    b.y = ORBIT_SLOTS[i].1;
                    b.vx = 0.;
                    b.vy = 0.;
                }
            } else {
                #[cfg(test)]
                {
                    self.merges = self.merges.wrapping_add(1);
                }
                self.reset_immediate();
            }
            return;
        }

        // Tapping mid-pulse triggers immediate magnetic snap-back & fusion!
        if self.auto_timer.is_some() {
            self.auto_timer = None;
            self.pill_x.retarget(0.);
            self.pill_y.retarget(0.);
            self.pill_lift.retarget(0.);
            self.liquify.retarget(0.);
            return;
        }

        // Launch a graceful peel away from the MagSafe cradle inward over the graphite face
        // (keeping the recessed gold cradle, 3 pogo pins, and full coral pill 100% unclipped!).
        // `peel_peak` is tracked dynamically from actual `pill_dist` inside `step()` so a rapid
        // double-tap before breakaway never fires a phantom convergence wave.
        self.calm_open = false;
        self.auto_timer = Some(0.0);
        self.pill_x.retarget(PULSE_OFFSET.0);
        self.pill_y.retarget(PULSE_OFFSET.1);
        self.pill_x.velocity -= 2.4;
        self.pill_y.velocity -= 2.6;
        self.pill_lift.retarget(1.0);
        self.liquify.retarget(1.0);
        self.body_scale.velocity -= 0.45;
        for (i, b) in self.beads.iter_mut().enumerate() {
            let slot = ORBIT_SLOTS[i];
            b.vx = (slot.0 - DROP_WORLD.0) * 2.1;
            b.vy = (slot.1 - DROP_WORLD.1) * 2.1;
        }
    }

    pub fn calm_reset(&mut self) {
        self.dragging = false;
        self.auto_timer = None;
        self.calm_open = false;
        self.pill_x.retarget(0.);
        self.pill_y.retarget(0.);
        self.pill_lift.retarget(0.);
        self.liquify.retarget(0.);
        self.peel_peak = 0.;
    }

    fn reset_immediate(&mut self) {
        self.pill_x = SpringState::settled(0.);
        self.pill_y = SpringState::settled(0.);
        self.pill_lift = SpringState::settled(0.);
        self.body_scale = SpringState::settled(1.);
        self.liquify = SpringState::settled(0.);
        self.peel_peak = 0.;
        self.wave_age = None;
        self.snap_flash = 0.;
        self.beads = [BeadState::at_drop(); BEAD_COUNT];
    }

    fn fire_convergence_wave(&mut self) {
        self.peel_peak = 0.;
        self.wave_age = Some(0.001);
        self.snap_flash = 1.0;
        self.body_scale.velocity -= 1.15;
        #[cfg(test)]
        {
            self.merges = self.merges.wrapping_add(1);
        }
    }

    pub fn step(&mut self, dt: f32, instant: bool) -> bool {
        let dt = dt.clamp(0.001, 0.05);
        if instant {
            let mut active = false;
            let ps = pill_snap_spring();
            let ss = scalar_spring();
            let bs = body_spring();
            if !self.pill_x.step_or_snap(&ps, dt, true) {
                active = true;
            }
            if !self.pill_y.step_or_snap(&ps, dt, true) {
                active = true;
            }
            if !self.pill_lift.step_or_snap(&ss, dt, true) {
                active = true;
            }
            if !self.liquify.step_or_snap(&ss, dt, true) {
                active = true;
            }
            if !self.body_scale.step_or_snap(&bs, dt, true) {
                active = true;
            }
            if self.dragging {
                let pill_dist = self.pill_x.value.hypot(self.pill_y.value);
                let pill_world = (
                    BADGE_WORLD.0 + self.pill_x.value,
                    BADGE_WORLD.1 + self.pill_y.value,
                );
                let herd_w = (pill_dist / 1.1).clamp(0.18, 0.72);
                for (i, b) in self.beads.iter_mut().enumerate() {
                    let (tx, ty) = bead_target(i, pill_world, herd_w, 0.);
                    b.x = tx;
                    b.y = ty;
                    b.vx = 0.;
                    b.vy = 0.;
                }
            } else if !self.calm_open {
                self.beads = [BeadState::at_drop(); BEAD_COUNT];
                self.peel_peak = 0.;
            }
            self.wave_age = None;
            self.snap_flash = 0.;
            self.auto_timer = None;
            return active;
        }

        let mut active = false;

        // 1. Auto-pulse timeline: hold peeled briefly, then snap magnetically back home
        if let Some(t) = self.auto_timer {
            let next_t = t + dt;
            if next_t >= AUTO_HOLD_S {
                self.auto_timer = None;
                self.pill_x.retarget(0.);
                self.pill_y.retarget(0.);
                self.pill_lift.retarget(0.);
                self.liquify.retarget(0.);
            } else {
                self.auto_timer = Some(next_t);
                // Gentle living hover drift while peeled
                let phase = next_t * 3.1;
                self.pill_x.retarget(PULSE_OFFSET.0 + 0.08 * phase.sin());
                self.pill_y.retarget(PULSE_OFFSET.1 + 0.07 * phase.cos());
                active = true;
            }
        }

        // 2. Step coral pill springs (snappy elastic when dragged, crisp magnetic snap on release)
        let ps = if self.dragging {
            pill_drag_spring()
        } else {
            pill_snap_spring()
        };
        let ss = scalar_spring();
        let bs = body_spring();
        if !self.pill_x.step(&ps, dt) {
            active = true;
        }
        if !self.pill_y.step(&ps, dt) {
            active = true;
        }
        if !self.pill_lift.step(&ss, dt) {
            active = true;
        }
        if !self.liquify.step(&ss, dt) {
            active = true;
        }
        if !self.body_scale.step(&bs, dt) {
            active = true;
        }

        // Track actual peel peak dynamically while open, and trigger the golden convergence wave
        // the instant a peeled pill magnetically hits home.
        let pill_dist = self.pill_x.value.hypot(self.pill_y.value);
        if self.dragging || self.auto_timer.is_some() {
            self.peel_peak = self.peel_peak.max((pill_dist / 0.85).clamp(0., 1.));
        }
        if !self.dragging && self.auto_timer.is_none() && self.peel_peak >= 0.22 && pill_dist < 0.20
        {
            self.fire_convergence_wave();
            active = true;
        }

        // 3. Advance expanding golden convergence wave & warm dock pogo flash
        if let Some(w) = self.wave_age {
            let next_w = w + dt / WAVE_DURATION_S;
            if next_w >= 1.0 {
                self.wave_age = None;
            } else {
                self.wave_age = Some(next_w);
                active = true;
            }
        }
        if self.snap_flash > 0.005 {
            self.snap_flash = (self.snap_flash - dt * 2.3).max(0.);
            active = true;
        } else {
            self.snap_flash = 0.;
        }

        // 4. Advance the 5 liquid-glass beads (magnetic dipole herding + gentle orbital dance + repulsion)
        let open = self.dragging || self.auto_timer.is_some();
        if open || self.liquify.value > 0.01 {
            self.orbit_clock += dt;
        }
        let pill_world = (
            BADGE_WORLD.0 + self.pill_x.value,
            BADGE_WORLD.1 + self.pill_y.value,
        );
        let herd_weight = if self.dragging {
            (pill_dist / 1.1).clamp(0.18, 0.72)
        } else if self.auto_timer.is_some() {
            0.22
        } else {
            0.0
        };

        // Snapshot positions for clean symmetric pairwise bead repulsion
        let prev = self.beads;
        let mut beads_moving = false;

        for (i, (b, &p)) in self.beads.iter_mut().zip(prev.iter()).enumerate() {
            let target = if open {
                bead_target(i, pill_world, herd_weight, self.orbit_clock)
            } else {
                DROP_WORLD
            };

            let (k_pull, damp) = if open { (42.0, 7.6) } else { (115.0, 13.5) };
            let mut ax = (target.0 - p.x) * k_pull - p.vx * damp;
            let mut ay = (target.1 - p.y) * k_pull - p.vy * damp;

            // Gentle bead-bead soft repulsion while open so beads kiss cleanly without collapsing
            if open {
                for (j, other) in prev.iter().enumerate() {
                    if i == j {
                        continue;
                    }
                    let rx = p.x - other.x;
                    let ry = p.y - other.y;
                    let d = rx.hypot(ry);
                    let min_d = 0.64;
                    if d > 1e-4 && d < min_d {
                        let push = (min_d - d) * 34.0 / d;
                        ax += rx * push;
                        ay += ry * push;
                    }
                }
            }

            b.vx += ax * dt;
            b.vy += ay * dt;
            b.x += b.vx * dt;
            b.y += b.vy * dt;

            let err = (b.x - target.0).hypot(b.y - target.1);
            let spd = b.vx.hypot(b.vy);
            if open || err > 0.015 || spd > 0.03 {
                beads_moving = true;
            } else if !open {
                b.x = DROP_WORLD.0;
                b.y = DROP_WORLD.1;
                b.vx = 0.;
                b.vy = 0.;
            }
        }

        if open || beads_moving {
            active = true;
        }
        active
    }

    pub fn pose(&self) -> RespondPose {
        let px = self.pill_x.value;
        let py = self.pill_y.value;
        let lift = self.pill_lift.value.clamp(0., 1.);
        let pill_dist = px.hypot(py);
        let peel = (pill_dist / 0.72).clamp(0., 1.);
        let liquify = self.liquify.value.clamp(0., 1.);
        let wave_age = self.wave_age.unwrap_or(0.);

        // Screen-space UV delta of the coral pill (incorporating slight +Z lift along Z_UNIT)
        let lift_z = lift * 0.24;
        let pill_duv = (
            px * X_UNIT.0 + py * Y_UNIT.0 + lift_z * Z_UNIT.0,
            px * X_UNIT.1 + py * Y_UNIT.1 + lift_z * Z_UNIT.1,
        );
        let pill_world = (BADGE_WORLD.0 + px, BADGE_WORLD.1 + py);
        let pill_rotate_deg = (self.pill_x.velocity * 1.4 - self.pill_y.velocity * 0.6)
            .clamp(-14., 14.)
            + (px * 2.6).clamp(-9., 9.);

        // Max bead excursion away from the teardrop socket
        let mut max_excursion = 0_f32;
        let mut beads_out = [[0.; 4]; BEAD_COUNT];
        for (i, (b, out)) in self.beads.iter().zip(beads_out.iter_mut()).enumerate() {
            let exc = (b.x - DROP_WORLD.0).hypot(b.y - DROP_WORLD.1);
            max_excursion = max_excursion.max(exc);
            // Smoothly emerge from the teardrop core as liquify rises
            let vis = (liquify * 1.35).clamp(0., 1.);
            *out = [b.x, b.y, BEAD_RADII[i], vis];
        }

        // Cross-dissolve the Cycles solid teardrop into the GPU SDF liquid-glass metaball at exact match!
        let sep = (max_excursion / 1.15).clamp(0., 1.);
        let fx_need = peel
            .max(liquify)
            .max(self.snap_flash)
            .max(if self.wave_age.is_some() { 1. } else { 0. })
            .max(sep);
        let fx_active = self.dragging || fx_need > 0.008;
        let layer_swap = (fx_need * 4.5).clamp(0., 1.);
        // Solid Cycles teardrop stays 100% crisp until `liquify > 0.12`, then fades smoothly into GPU SDF
        let teardrop_opacity = (1.0 - ((liquify - 0.08) / 0.32).clamp(0., 1.)).clamp(0., 1.);
        // Teardrop SDF shrinks smoothly as droplets pull away, and re-inflates as they fuse back!
        let drop_scale = (1.0 - sep * 0.78).clamp(0.18, 1.0);
        // Stronger `smin` surface-tension bridge while emerging & fusing, crisper separation at full orbit
        let smin_k = 0.20 + 0.24 * (1.0 - sep);
        let field_intensity = (peel * (1.0 - (wave_age * 2.0).clamp(0., 1.))).clamp(0., 1.);

        RespondPose {
            engaged: self.is_engaged(),
            dragging: self.dragging,
            pill_detached: self.dragging || peel > 0.04 || lift > 0.04,
            fx_active,
            layer_swap,
            teardrop_opacity,
            pill_duv,
            pill_world,
            pill_lift: lift,
            pill_rotate_deg,
            body_scale: self.body_scale.value.clamp(0.92, 1.06),
            peel,
            liquify: if fx_active {
                liquify.max(sep * 0.85)
            } else {
                0.
            },
            wave_age,
            snap_flash: self.snap_flash,
            drop_scale,
            smin_k,
            field_intensity,
            fx_alpha: (fx_need * 5.0).clamp(0., 1.),
            beads: beads_out,
            #[cfg(test)]
            merges: self.merges,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(m: &mut RespondModel, instant: bool) -> u32 {
        for step in 0..900 {
            if !m.step(1. / 60., instant) {
                return step;
            }
        }
        panic!("respond model failed to settle: {:?}", m.pose());
    }

    #[test]
    fn ortho_projection_round_trips_to_five_decimals() {
        for (wx, wy) in [DOCK_WORLD, BADGE_WORLD, DROP_WORLD, (0., 0.), (-1.5, 1.2)] {
            let (u, v) = world_to_uv(wx, wy);
            let (rx, ry) = uv_to_world(u, v);
            assert!((rx - wx).abs() < 1e-4 && (ry - wy).abs() < 1e-4);
        }
    }

    #[test]
    fn all_orbit_beads_stay_within_safe_artwork_bounds_clear_of_card_copy() {
        for (i, &(wx, wy)) in ORBIT_SLOTS.iter().enumerate() {
            let (u, v) = world_to_uv(wx, wy);
            assert!(
                (0.05..=0.95).contains(&u) && (0.35..=0.95).contains(&v),
                "bead {i} ({wx}, {wy}) -> uv=({u:.3}, {v:.3}) drifted outside safe card zone"
            );
        }
    }

    #[test]
    fn peeling_pill_separates_five_beads_herds_them_and_fuses_on_snap_back() {
        let mut m = RespondModel::new();
        assert!(!m.pose().fx_active);
        assert_eq!(m.pose().layer_swap, 0.);

        m.begin_drag();
        m.drag(-110., 80., 280.);
        for _ in 0..45 {
            assert!(m.step(1. / 60., false));
        }
        let open = m.pose();
        assert!(open.fx_active);
        assert!(open.peel > 0.65);
        assert!(open.liquify > 0.85);
        assert!(open.field_intensity > 0.6);
        assert!(open.teardrop_opacity < 0.15);
        for (i, b) in open.beads.iter().enumerate() {
            let d = (b[0] - DROP_WORLD.0).hypot(b[1] - DROP_WORLD.1);
            assert!(d > 0.45, "bead {i} should separate from teardrop, d={d}");
        }

        // Release pill -> magnetically snaps back, fires golden convergence wave, fuses to rest
        m.end_drag();
        let mut saw_wave = false;
        for _ in 0..900 {
            let running = m.step(1. / 60., false);
            if m.pose().wave_age > 0.05 {
                saw_wave = true;
            }
            if !running {
                break;
            }
        }
        assert!(
            saw_wave,
            "expected golden convergence ring wave on snap-back"
        );
        let rest = m.pose();
        assert_eq!(rest.merges, 1);
        assert!(!rest.fx_active);
        assert_eq!(rest.layer_swap, 0.);
        assert_eq!(rest.teardrop_opacity, 1.0);
    }

    #[test]
    fn one_tap_pulse_pops_pill_fans_beads_fires_convergence_wave_and_settles_to_rest() {
        let mut m = RespondModel::new();
        m.pulse(false);
        for _ in 0..35 {
            assert!(m.step(1. / 60., false));
        }
        let peak = m.pose();
        assert!(peak.engaged && peak.fx_active && peak.peel > 0.7);
        assert!(peak.liquify > 0.8);

        let steps = settle(&mut m, false);
        assert!(
            steps > 60 && steps < 420,
            "unexpected settle duration {steps}"
        );
        let end = m.pose();
        assert_eq!(end.merges, 1);
        assert!(!end.fx_active);
        assert!(!end.engaged);
    }

    #[test]
    fn reduced_motion_toggles_clean_static_pose_and_settles_immediately() {
        let mut m = RespondModel::new();
        m.pulse(true);
        assert!(!m.step(1. / 60., true));
        assert!(m.pose().engaged && m.pose().fx_active);
        assert!(m.needs_idle_reset());

        m.pulse(true);
        assert!(!m.step(1. / 60., true));
        assert!(!m.pose().engaged && !m.pose().fx_active);
        assert_eq!(m.pose().merges, 1);

        // Dragging under ReducedMotion places beads at herded targets and clears `peel_peak`.
        m.begin_drag();
        m.drag(-110., 80., 280.);
        assert!(!m.step(1. / 60., true));
        for (i, b) in m.pose().beads.iter().enumerate() {
            let d = (b[0] - DROP_WORLD.0).hypot(b[1] - DROP_WORLD.1);
            assert!(d > 0.45, "ReducedMotion drag bead {i} stuck at DROP_WORLD");
        }
        m.end_drag();
        assert!(!m.step(1. / 60., true));
        assert!(!m.pose().fx_active);
        assert_eq!(m.peel_peak, 0.);
    }

    #[test]
    fn rapid_double_tap_before_breakaway_does_not_fire_phantom_convergence_wave() {
        let mut m = RespondModel::new();
        m.pulse(false);
        assert!(m.step(1. / 60., false));
        // Second tap within 16ms before pill has peeled off dock
        m.pulse(false);
        let mut saw_wave = false;
        for _ in 0..180 {
            let running = m.step(1. / 60., false);
            if m.pose().wave_age > 0.0 {
                saw_wave = true;
            }
            if !running {
                break;
            }
        }
        assert!(
            !saw_wave,
            "rapid double-tap before peel breakaway must not fire phantom convergence wave"
        );
    }
}
