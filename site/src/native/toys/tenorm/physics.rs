//! Pure deterministic 2D dry-stack masonry equilibrium & rigid-body physics for the Tenorm column.
//!
//! Coordinates are normalized `[0..1]` fractions of the square `1:1` studio frame, calibrated
//! directly to the orthographic Blender projection in `site/artwork/parts.json`.

use ::nativeview::physics::{RubberBandSpec, SpringSpec, SpringState};

/// Unit screen-space direction lying strictly inside the flat stone joint plane (`z_local = const`)
/// and perpendicular to the orthographic camera ray (`covers.py`: `slide_axis`).
pub const SLIDE_AXIS: (f32, f32) = (0.97963, 0.20080);

/// Resting inclination of the leaned column's horizontal joints in radians (`atan2(sy, sx)`).
pub const BASE_TILT_RAD: f32 = 0.20221;

/// Exact Blender-projected centers of the 4 joints (`base↔d1`, `d1↔d2`, `d2↔d3`, `d3↔capital`).
pub const JOINT_CENTERS: [(f32, f32); 4] = [
    (0.47352, 0.77474),
    (0.49962, 0.64740),
    (0.52572, 0.52005),
    (0.55182, 0.39271),
];

/// Exact projected fluted outer radii along `SLIDE_AXIS` at each of the 4 joints.
pub const JOINT_RADII: [f32; 4] = [0.20229, 0.19746, 0.19000, 0.18255];

/// Exact projected minor (vertical) semi-axes of the 4 joint ellipses (for overhang shadows).
pub const JOINT_RY: [f32; 4] = [0.08904, 0.08692, 0.08364, 0.08035];

/// Exact projected centers of mass of the 4 dynamic bodies (`drum-1`, `drum-2`, `drum-3`, `capital`).
pub const BODY_CENTERS: [(f32, f32); 4] = [
    (0.48657, 0.71107),
    (0.51267, 0.58372),
    (0.53877, 0.45638),
    (0.57442, 0.28243),
];

/// Stationary plinth (`base`) collider center & half-extents.
/// Vertical half-extent (`0.064`) sums with `HALF_EXTENTS[0].1` (`0.063`) to `0.127 < 0.1300`
/// center-to-center shaft spacing, preventing any frame-1 interpenetration pop on collapse.
const BASE_CENTER: (f32, f32) = (0.46047, 0.83841);
const BASE_HALF: (f32, f32) = (0.174, 0.064);

/// Physical stone masses (top-heavy `§` abacus makes brink teetering feel weighty).
const MASS: [f32; 4] = [1.15, 1.05, 0.95, 1.65];

/// Physical collision half-extents `(half_width, half_height)` in studio fractions.
/// Adjacent vertical radii sum to `<= 0.126 < 0.1300` shaft spacing (and `0.154 < 0.1775` below
/// the capital) so stacked drums touch cleanly with zero initial overlap.
const HALF_EXTENTS: [(f32, f32); 4] = [
    (0.172, 0.063),
    (0.168, 0.063),
    (0.162, 0.062),
    (0.210, 0.092),
];

/// Load-bearing *anathyrosis* effective support fraction of the outer fluted radius.
const SUPPORT_SCALE: f32 = 0.85;

/// Visible card/hero bottom floor shelf and gentle lateral containment walls.
const FLOOR_Y: f32 = 0.952;
const WALL_LEFT: f32 = 0.04;
const WALL_RIGHT: f32 = 1.10;

/// Gravity in studio-square units per second squared (`+y` downward).
const GRAVITY: f32 = 2.75;
/// Heavy ceramic/terracotta restitution (one crisp heavy bounce, never rubbery).
const RESTITUTION: f32 = 0.20;
/// Stone-on-stone / floor Coulomb friction coefficient.
const FRICTION: f32 = 0.62;
/// Physics sub-steps per animation frame for rock-solid collision stability.
const SUBSTEPS: usize = 4;

/// Maximum lateral slide when dragging a drum before rubber-band resistance caps it.
const MAX_SLIDE: f32 = 0.42;
/// Small exploratory nudges smaller than this seat neatly back to rest on release.
const SEAT_SNAP: f32 = 0.026;
/// Subtle hover telegraph shift along `SLIDE_AXIS` (~1.8px on a 280px card).
const HOVER_PEEK: f32 = 0.0068;
/// Alternating natural slide sign per drum (`-1, +1, -1`) for taps and hover peeks.
const DRUM_SIGN: [f32; 3] = [-1.0, 1.0, -1.0];

/// Number of GPU terracotta dust puff slots synced to `shaders/tenorm.wesl`.
pub const DUST_SLOTS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PiecePose {
    /// Offset from resting `BODY_CENTERS[i]` in studio-square fractions.
    pub dx: f32,
    pub dy: f32,
    /// Rotation around `BODY_CENTERS[i]` in degrees.
    pub rot_deg: f32,
    /// Whether this body is currently detached/fallen from the standing stack.
    pub free: bool,
}

impl PiecePose {
    pub const REST: Self = Self {
        dx: 0.,
        dy: 0.,
        rot_deg: 0.,
        free: false,
    };
}

/// GPU cast overhang shadow data for the stationary `base ↔ drum-1` joint (`back_fx` pass).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JointShadow {
    pub lower_center: [f32; 2],
    pub upper_center: [f32; 2],
    pub rx: f32,
    pub ry: f32,
    pub strength: f32,
}

impl JointShadow {
    pub const NONE: Self = Self {
        lower_center: [0., 0.],
        upper_center: [0., 0.],
        rx: 0.1,
        ry: 0.05,
        strength: 0.,
    };
}

/// Interleaved cast shadow painted inside a standing drum's own top stone bed (automatically
/// occluded by the upper drum/capital's real Blender Cycles alpha).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedShadow {
    /// Shadow offset relative to the bed ellipse center along the bed's `(major, minor)` axes,
    /// normalized by the bed's `(rx, ry)` semi-axes.
    pub offset_u: f32,
    pub offset_v: f32,
    pub strength: f32,
}

impl BedShadow {
    pub const NONE: Self = Self {
        offset_u: 0.,
        offset_v: 0.,
        strength: 0.,
    };
}

/// GPU floor contact ambient occlusion shadow for one fallen body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloorShadow {
    pub center: [f32; 2],
    pub half_w: f32,
    pub strength: f32,
}

impl FloorShadow {
    pub const NONE: Self = Self {
        center: [0., 0.],
        half_w: 0.,
        strength: 0.,
    };
}

/// One procedural terracotta dust puff (`age == 0` means inactive).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DustPuff {
    pub x: f32,
    pub y: f32,
    pub age: f32,
    pub radius: f32,
    duration: f32,
}

impl DustPuff {
    pub const EMPTY: Self = Self {
        x: 0.,
        y: 0.,
        age: 0.,
        radius: 0.,
        duration: 0.7,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TenormPose {
    /// Poses for `drum-1`, `drum-2`, `drum-3`.
    pub drums: [PiecePose; 3],
    /// Pose for the `§` capital.
    pub capital: PiecePose,
    /// Dynamic overhang shadow for `base ↔ drum-1` rendered strictly behind `drum-1`.
    pub base_shadow: JointShadow,
    /// Interleaved cast overhang shadows painted inside `drum-1`, `drum-2`, `drum-3`'s top beds.
    pub bed_shadows: [BedShadow; 3],
    /// Floor contact shadows for fallen/falling pieces rendered strictly behind all drums.
    pub floor_shadows: [FloorShadow; 4],
    /// Active terracotta stone-dust puffs rendered in front of all drums.
    pub dust: [DustPuff; DUST_SLOTS],
    /// True if any piece has collapsed off the column.
    pub collapsed: bool,
    /// True if any piece is displaced from exact rest (cantilevered, collapsed, or reassembling).
    pub displaced: bool,
    /// True whenever separated carved masonry layers should show instead of the calm `tenorm.webp`
    /// monolith (including subtle hover-peek micro-shifts).
    pub active_pieces: bool,
    /// True while the back-layer shadow shader should be mounted (`base_shadow` or `floor_shadows`).
    pub back_fx_active: bool,
    /// True while the front-layer dust shader should be mounted (only during active dust puffs).
    pub dust_active: bool,
    /// Which standing drum is currently grabbed (`0..3`).
    pub dragging: Option<usize>,
    /// True when all motion has settled (no active springs, falling bodies, or dust).
    pub settled: bool,
}

#[derive(Clone, Copy, Debug)]
struct Body {
    /// Current COM offset from `BODY_CENTERS[i]`.
    dx: f32,
    dy: f32,
    vx: f32,
    vy: f32,
    /// Rotation in radians around `BODY_CENTERS[i]`.
    angle: f32,
    ang_vel: f32,
    /// Detached into 2D rigid-body simulation.
    free: bool,
    /// Consecutive seconds of near-zero velocity while free (for sleep detection).
    still_s: f32,
    /// Elapsed seconds since becoming free (caps long slow rolls cleanly; resets on hard wake).
    free_s: f32,
    /// Stagger delay remaining while reverse-stack reassembling.
    reassemble_delay: f32,
    /// Starting offset & angle when reassembly begins (for clean arched lift).
    reassemble_from: (f32, f32, f32),
    /// Reassembly progress `0..1` driven by a crisp spring.
    reassemble_spring: SpringState,
    /// Whether this body already emitted its seating dust kiss during reassembly.
    seated_dust: bool,
}

impl Body {
    fn resting() -> Self {
        Self {
            dx: 0.,
            dy: 0.,
            vx: 0.,
            vy: 0.,
            angle: 0.,
            ang_vel: 0.,
            free: false,
            still_s: 0.,
            free_s: 0.,
            reassemble_delay: 0.,
            reassemble_from: (0., 0., 0.),
            reassemble_spring: SpringState::settled(1.),
            seated_dust: true,
        }
    }

    fn wake(&mut self) {
        self.still_s = 0.;
        self.free_s = 0.;
    }
}

/// Evaluation of static equilibrium at one horizontal joint.
#[derive(Clone, Copy, Debug)]
struct JointEval {
    /// Positive when inside support; negative when outside (unstable!).
    margin: f32,
    /// `0.0` centered, `1.0` at exact tipping corner, `> 1.0` past tipping edge.
    stress: f32,
    /// `-1.0` leaning left, `+1.0` leaning right.
    tip_dir: f32,
    /// Pivot corner along `SLIDE_AXIS`.
    fulcrum_s: f32,
}

/// Snapshot of standing body poses together with exact fulcrum-transformed joint centers.
struct StandingSnapshot {
    bodies: [(f32, f32, f32); 4],
    /// Transformed top-face joint center of the lower supporter (`base`, `d1`, `d2`, `d3`).
    joint_lo: [(f32, f32); 4],
    /// Transformed bottom-face joint center of the upper body (`d1`, `d2`, `d3`, `capital`).
    joint_up: [(f32, f32); 4],
}

fn stone_spring() -> SpringSpec {
    SpringSpec::new(320., 26., 1.).with_rest_thresholds(0.0008, 0.006)
}

fn hover_spring() -> SpringSpec {
    SpringSpec::new(260., 24., 1.).with_rest_thresholds(0.0004, 0.004)
}

fn rock_spring() -> SpringSpec {
    SpringSpec::new(190., 16., 1.).with_rest_thresholds(0.001, 0.01)
}

fn reassemble_spring_spec() -> SpringSpec {
    SpringSpec::new(280., 24., 1.).with_rest_thresholds(0.002, 0.01)
}

fn inertia_of(i: usize) -> f32 {
    let (hw, hh) = HALF_EXTENTS[i];
    MASS[i] * (hw * hw + hh * hh) / 3.0
}

fn rotate_around(pt: (f32, f32), pivot: (f32, f32), rad: f32) -> (f32, f32) {
    let (s, c) = rad.sin_cos();
    let rx = pt.0 - pivot.0;
    let ry = pt.1 - pivot.1;
    (pivot.0 + rx * c - ry * s, pivot.1 + rx * s + ry * c)
}

#[derive(Clone, Debug)]
pub struct TenormModel {
    /// Lateral slide springs along `SLIDE_AXIS` for the 3 removable drums while standing.
    slide: [SpringState; 3],
    /// Subtle hover peek offset per drum (`0..3`).
    hover_peek: [SpringState; 3],
    /// Rocking tilt spring (radians) per joint when near the brink of equilibrium.
    rock: [SpringState; 4],
    /// The 4 dynamic bodies (`0..3` drums, `3` capital).
    bodies: [Body; 4],
    /// Which standing drum is actively dragged.
    dragging: Option<usize>,
    /// Slide value when the active drag started.
    drag_origin_slide: f32,
    /// Filtered drag slide velocity for physically releasing a tossed/pulled drum.
    drag_vel: f32,
    /// Pending tap-triggered slide drum (`0..3`) checked as its spring crosses equilibrium.
    tap_pushing: Option<usize>,
    /// Which drum currently has pointer hover (`0..3`).
    hovered: Option<usize>,
    /// True while reverse-stack reassembly is running.
    reassembling: bool,
    /// Elapsed phase clock for subtle brink tremor & seam dust emission cadence.
    clock: f32,
    /// Cooldown preventing dust spam while sliding or teetering.
    dust_cooldown: f32,
    /// Ring cursor for allocating GPU dust slots.
    dust_cursor: usize,
    /// Active terracotta dust puffs.
    dust: [DustPuff; DUST_SLOTS],
}

impl Default for TenormModel {
    fn default() -> Self {
        Self::new()
    }
}

impl TenormModel {
    pub fn new() -> Self {
        Self {
            slide: [SpringState::settled(0.); 3],
            hover_peek: [SpringState::settled(0.); 3],
            rock: [SpringState::settled(0.); 4],
            bodies: [Body::resting(); 4],
            dragging: None,
            drag_origin_slide: 0.,
            drag_vel: 0.,
            tap_pushing: None,
            hovered: None,
            reassembling: false,
            clock: 0.,
            dust_cooldown: 0.,
            dust_cursor: 0,
            dust: [DustPuff::EMPTY; DUST_SLOTS],
        }
    }

    /// Hovering a standing drum whispers a ~1.8px stone micro-shift along the joint plane.
    pub fn enter_hover(&mut self, idx: usize) {
        if idx >= 3 {
            return;
        }
        self.hovered = Some(idx);
        self.sync_hover_targets();
    }

    /// Leaving drum `idx` clears hover only if `idx` is still the active hovered drum.
    pub fn leave_hover(&mut self, idx: usize) {
        if self.hovered == Some(idx) {
            self.hovered = None;
            self.sync_hover_targets();
        }
    }

    /// Clears any active drum hover (e.g. when pointer leaves the card).
    pub fn clear_hover(&mut self) {
        if self.hovered.take().is_some() {
            self.sync_hover_targets();
        }
    }

    fn sync_hover_targets(&mut self) {
        for i in 0..3 {
            let target = if self.dragging.is_none()
                && !self.reassembling
                && !self.bodies[i].free
                && self.hovered == Some(i)
                && self.slide[i].value.abs() < 0.02
            {
                DRUM_SIGN[i] * HOVER_PEEK
            } else {
                0.
            };
            self.hover_peek[i].retarget(target);
        }
    }

    pub fn is_collapsed(&self) -> bool {
        self.bodies.iter().any(|b| b.free)
    }

    pub fn is_displaced(&self) -> bool {
        self.is_collapsed()
            || self.reassembling
            || self
                .slide
                .iter()
                .any(|s| s.value.abs() > 0.008 || s.target.abs() > 0.008)
    }

    pub fn is_drum_free(&self, idx: usize) -> bool {
        self.bodies.get(idx).is_some_and(|b| b.free)
    }

    pub fn begin_drag(&mut self, idx: usize) {
        if idx >= 3 || self.reassembling || self.bodies[idx].free {
            return;
        }
        self.dragging = Some(idx);
        self.tap_pushing = None;
        self.drag_origin_slide = self.slide[idx].value;
        self.drag_vel = 0.;
        self.slide[idx].velocity = 0.;
        for hp in &mut self.hover_peek {
            hp.retarget(0.);
        }
    }

    /// Drag standing drum `idx` by pointer delta `(dx, dy)` in pixels relative to studio `side`.
    pub fn drag(&mut self, dx: f32, dy: f32, side: f32) {
        let Some(idx) = self.dragging else { return };
        if self.bodies[idx].free {
            self.dragging = None;
            return;
        }
        let scale = side.max(80.);
        let raw_delta = (dx * SLIDE_AXIS.0 + dy * SLIDE_AXIS.1) / scale;
        // Static-friction breakaway resistance on the very first ~3.5px of stone motion.
        let mag = raw_delta.abs();
        let friction_delta = if mag < 0.014 {
            raw_delta * 0.48
        } else {
            raw_delta.signum() * (0.014 * 0.48 + (mag - 0.014))
        };
        let desired = self.drag_origin_slide + friction_delta;
        let clamped = if desired.abs() <= MAX_SLIDE {
            desired
        } else {
            let over_px = (desired.abs() - MAX_SLIDE) * scale;
            let damped = RubberBandSpec::APPLE.forward(over_px, scale * 0.25) / scale;
            desired.signum() * (MAX_SLIDE + damped)
        };
        let prev = self.slide[idx].value;
        self.drag_vel = self.drag_vel * 0.6 + ((clamped - prev) / 0.016).clamp(-2.0, 2.0) * 0.4;
        self.slide[idx].value = clamped;
        self.slide[idx].target = clamped;

        // Subtle dry-masonry dust puff when sliding fast under load.
        if (clamped - prev).abs() > 0.014 && self.dust_cooldown <= 0. {
            let jc = JOINT_CENTERS[idx];
            let side_dir = clamped.signum();
            let ex = jc.0 + SLIDE_AXIS.0 * (clamped - side_dir * JOINT_RADII[idx] * 0.6);
            let ey = jc.1 + SLIDE_AXIS.1 * (clamped - side_dir * JOINT_RADII[idx] * 0.6);
            self.emit_dust(ex, ey, 0.042, 0.55);
            self.dust_cooldown = 0.14;
        }

        // Evaluate real equilibrium: if pulled well past the physical support edge right in the
        // user's hand, the unsupported sub-stack breaks free immediately!
        self.sync_standing_rocking();
        if let Some((joint, eval)) = self.find_failing_joint(0.022) {
            self.trigger_collapse_from(joint, eval, Some(idx));
        }
    }

    pub fn end_drag(&mut self) {
        let Some(idx) = self.dragging.take() else {
            return;
        };
        if self.bodies[idx].free {
            return;
        }
        if let Some((joint, eval)) = self.find_failing_joint(0.0) {
            self.trigger_collapse_from(joint, eval, Some(idx));
            return;
        }
        // Gentle accidental nudge snaps neatly back to 0; deliberate offset stays balanced!
        let any_other_slid = (0..3).any(|i| i != idx && self.slide[i].value.abs() >= SEAT_SNAP);
        if self.slide[idx].value.abs() < SEAT_SNAP && !any_other_slid {
            self.slide[idx].retarget(0.);
        } else {
            self.slide[idx].target = self.slide[idx].value;
        }
        self.sync_standing_rocking();
    }

    /// Tap/click drum `idx` (`0..3`) without dragging:
    /// - If this drum itself has fallen (`free`): staggered reverse-stack reassembly.
    /// - If standing aligned: smoothly slides into a poised cantilever revealing the bronze pin + `§`.
    /// - If already cantilevered: drives the slide spring smoothly past the support edge so the
    ///   unsupported sub-stack topples naturally when the stone crosses its fulcrum (zero teleport!).
    pub fn tap_drum(&mut self, idx: usize) {
        if idx >= 3 || self.reassembling {
            return;
        }
        if self.bodies[idx].free {
            self.start_reassemble();
            return;
        }
        let dir = if self.slide[idx].value.abs() > 0.02 {
            self.slide[idx].value.signum()
        } else {
            DRUM_SIGN[idx]
        };
        let jc = JOINT_CENTERS[idx];
        self.tap_pushing = Some(idx);
        if self.slide[idx].value.abs() < 0.04 {
            // Poised cantilever near the brink — reveals carved `§` bed & bronze pin cleanly!
            let target = dir * 0.132;
            self.slide[idx].retarget(target);
            self.slide[idx].velocity += dir * 0.65;
            self.drag_vel = dir * 0.45;
            self.emit_dust(
                jc.0 + SLIDE_AXIS.0 * dir * 0.08,
                jc.1 + SLIDE_AXIS.1 * dir * 0.08,
                0.046,
                0.65,
            );
        } else {
            // Smooth spring push past the fulcrum edge (collapse triggers in `step()` right as
            // equilibrium breaks — zero 1-frame sideways pop!).
            let push = dir * (self.slide[idx].value.abs() + 0.11).max(0.245);
            self.slide[idx].retarget(push);
            self.slide[idx].velocity += dir * 1.45;
            self.drag_vel = dir * 0.72;
        }
        self.sync_standing_rocking();
    }

    /// Tapping the `§` capital (or any fallen piece, or 6s idle recovery) initiates staggered
    /// architectural re-stacking bottom-to-top. Ignored if already reassembling or at rest.
    pub fn start_reassemble(&mut self) {
        if self.reassembling || !self.is_displaced() {
            return;
        }
        let cur = self.pose();
        self.dragging = None;
        self.tap_pushing = None;
        self.reassembling = true;
        let mut order = 0usize;
        for i in 0..4 {
            let p = if i < 3 { cur.drums[i] } else { cur.capital };
            let moved = p.dx.hypot(p.dy) > 0.003 || p.rot_deg.abs() > 0.3;
            let b = &mut self.bodies[i];
            b.free = false;
            b.vx = 0.;
            b.vy = 0.;
            b.ang_vel = 0.;
            b.still_s = 0.;
            b.free_s = 0.;
            if moved {
                b.reassemble_from = (p.dx, p.dy, p.rot_deg.to_radians());
                b.reassemble_delay = order as f32 * 0.105;
                b.reassemble_spring = SpringState::settled(0.);
                b.reassemble_spring.retarget(1.);
                b.seated_dust = false;
                order += 1;
            } else {
                b.reassemble_from = (0., 0., 0.);
                b.reassemble_delay = 0.;
                b.reassemble_spring = SpringState::settled(1.);
                b.seated_dust = true;
            }
        }
        for s in &mut self.slide {
            *s = SpringState::settled(0.);
        }
        for r in &mut self.rock {
            *r = SpringState::settled(0.);
        }
        for hp in &mut self.hover_peek {
            hp.retarget(0.);
        }
    }

    /// Instant snap helper for ReducedMotion or deterministic collapse tests.
    pub fn settle_reduced_motion_collapse(&mut self) {
        if !self.is_collapsed() {
            return;
        }
        for _ in 0..240 {
            if !self.step_free_bodies(1. / 60.) {
                break;
            }
        }
        for b in &mut self.bodies {
            b.vx = 0.;
            b.vy = 0.;
            b.ang_vel = 0.;
            b.still_s = 1.;
        }
        self.dust = [DustPuff::EMPTY; DUST_SLOTS];
    }

    fn effective_slide(&self, body_idx: usize) -> f32 {
        match body_idx {
            0..=2 => self.slide[body_idx].value + self.hover_peek[body_idx].value,
            _ => 0.,
        }
    }

    /// Evaluates real static equilibrium across joint `j ∈ 0..4` for all still-standing bodies `>= j`.
    fn eval_joint(&self, j: usize) -> JointEval {
        let mut mass_sum = 0.0_f32;
        let mut weighted_s = 0.0_f32;
        for k in j..4 {
            if !self.bodies[k].free {
                let s = if k < 3 { self.slide[k].value } else { 0. };
                mass_sum += MASS[k];
                weighted_s += MASS[k] * s;
            }
        }
        let s_lo = if j == 0 { 0. } else { self.slide[j - 1].value };
        let s_up = if j < 3 { self.slide[j].value } else { 0. };
        let r_eff = JOINT_RADII[j] * SUPPORT_SCALE;
        let left = (s_lo - r_eff).max(s_up - r_eff);
        let right = (s_lo + r_eff).min(s_up + r_eff);

        if mass_sum <= 0.0001 {
            return JointEval {
                margin: 1.,
                stress: 0.,
                tip_dir: 1.,
                fulcrum_s: s_lo,
            };
        }

        let com = weighted_s / mass_sum;
        if left >= right {
            let tip_dir = if com >= s_lo { 1. } else { -1. };
            return JointEval {
                margin: -0.1,
                stress: 1.5,
                tip_dir,
                fulcrum_s: s_lo + tip_dir * r_eff,
            };
        }

        let mid = 0.5 * (left + right);
        let half = (0.5 * (right - left)).max(0.005);
        let dist_right = right - com;
        let dist_left = com - left;
        let (margin, tip_dir, fulcrum_s) = if dist_right <= dist_left {
            (dist_right, 1.0, right)
        } else {
            (dist_left, -1.0, left)
        };
        let com_stress = ((com - mid).abs() / half).max(0.);
        let shear_stress = (s_up - s_lo).abs() / (1.85 * r_eff);
        let stress = com_stress.max(shear_stress);

        JointEval {
            margin,
            stress,
            tip_dir,
            fulcrum_s,
        }
    }

    /// Finds the lowest standing joint whose equilibrium margin is below `-extra_slack`.
    fn find_failing_joint(&self, extra_slack: f32) -> Option<(usize, JointEval)> {
        for j in 0..4 {
            if self.bodies[j].free {
                continue;
            }
            if j > 0 && self.bodies[j - 1].free {
                continue;
            }
            let eval = self.eval_joint(j);
            let s_lo = if j == 0 { 0. } else { self.slide[j - 1].value };
            let s_up = if j < 3 { self.slide[j].value } else { 0. };
            let r_eff = JOINT_RADII[j] * SUPPORT_SCALE;
            let pulled_off = (s_up - s_lo).abs() > r_eff * (1.28 + extra_slack * 4.0);
            if eval.margin < -extra_slack || pulled_off {
                return Some((j, eval));
            }
        }
        None
    }

    fn sync_standing_rocking(&mut self) {
        for j in 0..4 {
            if self.bodies[j].free || (j > 0 && self.bodies[j - 1].free) {
                self.rock[j].retarget(0.);
                continue;
            }
            let ev = self.eval_joint(j);
            let target_rad = if ev.stress > 0.50 {
                let t = ((ev.stress - 0.50) / 0.52).clamp(0., 1.15);
                ev.tip_dir * t * t * 0.175
            } else {
                0.
            };
            self.rock[j].retarget(target_rad);
        }
    }

    fn trigger_collapse_from(
        &mut self,
        fail_joint: usize,
        eval: JointEval,
        pulled_drum: Option<usize>,
    ) {
        let snap = self.compute_standing_snapshot();
        let fulcrum = (
            JOINT_CENTERS[fail_joint].0 + SLIDE_AXIS.0 * eval.fulcrum_s,
            JOINT_CENTERS[fail_joint].1 + SLIDE_AXIS.1 * eval.fulcrum_s,
        );
        self.dragging = None;
        self.tap_pushing = None;

        let release_from = match pulled_drum {
            Some(p) if p + 1 == fail_joint && self.slide[p].value.abs() > JOINT_RADII[p] * 0.72 => {
                p
            }
            _ => fail_joint,
        };

        for k in release_from..4 {
            if self.bodies[k].free {
                continue;
            }
            let (dx, dy, angle) = snap.bodies[k];
            let com = (BODY_CENTERS[k].0 + dx, BODY_CENTERS[k].1 + dy);
            let rx = com.0 - fulcrum.0;
            let ry = com.1 - fulcrum.1;
            let b = &mut self.bodies[k];
            b.free = true;
            b.dx = dx;
            b.dy = dy;
            b.angle = angle;
            b.still_s = 0.;
            b.free_s = 0.;

            if pulled_drum == Some(k) && k < fail_joint {
                let dir = self.slide[k].value.signum();
                let spd = self.drag_vel.abs().clamp(0.28, 0.95);
                b.vx = SLIDE_AXIS.0 * dir * spd;
                b.vy = SLIDE_AXIS.1 * dir * spd + 0.08;
                b.ang_vel = dir * 1.65;
            } else {
                let rank = k.saturating_sub(fail_joint) as f32;
                let omega = eval.tip_dir * (1.85 + 0.45 * rank);
                b.vx = -omega * ry + eval.tip_dir * (0.10 + 0.04 * rank);
                b.vy = (omega * rx).max(0.05);
                b.ang_vel = omega;
            }
        }

        self.emit_dust(fulcrum.0, fulcrum.1, 0.062, 0.85);
        self.emit_dust(
            fulcrum.0 - eval.tip_dir * 0.05,
            fulcrum.1 + 0.015,
            0.048,
            0.70,
        );
        self.sync_hover_targets();
        self.sync_standing_rocking();
    }

    fn emit_dust(&mut self, x: f32, y: f32, radius: f32, duration: f32) {
        let slot = self.dust_cursor % DUST_SLOTS;
        self.dust_cursor = self.dust_cursor.wrapping_add(1);
        self.dust[slot] = DustPuff {
            x,
            y,
            age: 0.002,
            radius,
            duration: duration.max(0.25),
        };
    }

    /// Computes standing body `(dx, dy, angle_rad)` AND exact fulcrum-transformed joint centers so
    /// cast shadows track fulcrum rocking to the exact pixel.
    fn compute_standing_snapshot(&self) -> StandingSnapshot {
        let mut bodies = [(0.0_f32, 0.0_f32, 0.0_f32); 4];
        let mut joint_lo = JOINT_CENTERS;
        let mut joint_up = JOINT_CENTERS;

        for (i, slot) in bodies.iter_mut().enumerate().take(3) {
            let s = self.effective_slide(i);
            let dx = SLIDE_AXIS.0 * s;
            let dy = SLIDE_AXIS.1 * s;
            *slot = (dx, dy, 0.);
            joint_up[i].0 += dx;
            joint_up[i].1 += dy;
            joint_lo[i + 1].0 += dx;
            joint_lo[i + 1].1 += dy;
        }

        for j in 0..4 {
            let base_theta = self.rock[j].value;
            if base_theta.abs() < 0.0005 {
                continue;
            }
            let ev = self.eval_joint(j);
            let tremor = if ev.stress > 0.78 {
                let amp = ((ev.stress - 0.78) / 0.22).clamp(0., 1.) * 0.012;
                amp * (self.clock * 29.0 + j as f32 * 1.9).sin()
            } else {
                0.
            };
            let theta = base_theta + tremor;
            let fulcrum = (
                JOINT_CENTERS[j].0 + SLIDE_AXIS.0 * ev.fulcrum_s,
                JOINT_CENTERS[j].1 + SLIDE_AXIS.1 * ev.fulcrum_s,
            );
            for k in j..4 {
                if self.bodies[k].free {
                    continue;
                }
                let pt = (
                    BODY_CENTERS[k].0 + bodies[k].0,
                    BODY_CENTERS[k].1 + bodies[k].1,
                );
                let rot = rotate_around(pt, fulcrum, theta);
                bodies[k] = (
                    rot.0 - BODY_CENTERS[k].0,
                    rot.1 - BODY_CENTERS[k].1,
                    bodies[k].2 + theta,
                );
                joint_up[k] = rotate_around(joint_up[k], fulcrum, theta);
                if k + 1 < 4 {
                    joint_lo[k + 1] = rotate_around(joint_lo[k + 1], fulcrum, theta);
                }
            }
        }

        StandingSnapshot {
            bodies,
            joint_lo,
            joint_up,
        }
    }

    /// Advances all free rigid bodies by `dt` using sub-stepped impulse collision resolution.
    /// Returns `true` if any free body is still moving.
    fn step_free_bodies(&mut self, dt: f32) -> bool {
        let sub_dt = dt / SUBSTEPS as f32;
        let standing_snap = self.compute_standing_snapshot();

        // Collect static obstacles: always the plinth `base`, plus any still-standing drums.
        let mut statics: Vec<(f32, f32, f32, f32, f32)> = Vec::with_capacity(5);
        statics.push((
            BASE_CENTER.0,
            BASE_CENTER.1,
            BASE_HALF.0,
            BASE_HALF.1,
            BASE_TILT_RAD,
        ));
        for k in 0..4 {
            if !self.bodies[k].free {
                let (dx, dy, ang) = standing_snap.bodies[k];
                statics.push((
                    BODY_CENTERS[k].0 + dx,
                    BODY_CENTERS[k].1 + dy,
                    HALF_EXTENTS[k].0,
                    HALF_EXTENTS[k].1,
                    ang + BASE_TILT_RAD,
                ));
            }
        }

        let mut dust_events: Vec<(f32, f32, f32)> = Vec::new();
        const PEN_SLOP: f32 = 0.0018;

        for _ in 0..SUBSTEPS {
            // 1. Integrate gravity & mild air drag.
            for b in &mut self.bodies {
                if !b.free || b.still_s > 0.24 {
                    continue;
                }
                b.free_s += sub_dt;
                b.vy += GRAVITY * sub_dt;
                let extra_damp = if b.free_s > 1.3 { 1.8 } else { 0.14 };
                b.vx *= (1. - extra_damp * sub_dt).max(0.);
                b.ang_vel *= (1. - (0.38 + extra_damp) * sub_dt).max(0.);
                b.dx += b.vx * sub_dt;
                b.dy += b.vy * sub_dt;
                b.angle += b.ang_vel * sub_dt;
            }

            // 2. Two sequential-impulse solver passes for rock-solid stacked resting contacts.
            for _iter in 0..2 {
                // 2a. Deepest-corner plane resolution against floor shelf & lateral walls (zero
                // flat-contact double-correction, with full angular impulses on walls too).
                for i in 0..4 {
                    if !self.bodies[i].free || self.bodies[i].still_s > 0.24 {
                        continue;
                    }
                    let inv_m = 1. / MASS[i];
                    let inv_i = 1. / inertia_of(i);
                    let (hw, hh) = HALF_EXTENTS[i];
                    let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];

                    // Floor (`y <= FLOOR_Y`, normal `(0, -1)`): resolve deepest corner.
                    {
                        let b = &mut self.bodies[i];
                        let cx = BODY_CENTERS[i].0 + b.dx;
                        let cy = BODY_CENTERS[i].1 + b.dy;
                        let (s, c) = (b.angle + BASE_TILT_RAD).sin_cos();
                        let mut deepest: Option<(f32, f32, f32)> = None;
                        for &(lx, ly) in &corners {
                            let rx = lx * c - ly * s;
                            let ry = lx * s + ly * c;
                            let pen = (cy + ry) - FLOOR_Y;
                            if pen > 0. && deepest.is_none_or(|d| pen > d.0) {
                                deepest = Some((pen, rx, ry));
                            }
                        }
                        if let Some((pen, rx, ry)) = deepest {
                            let v_cx = b.vx - b.ang_vel * ry;
                            let v_cy = b.vy + b.ang_vel * rx;
                            let vn = -v_cy;
                            if vn < 0. {
                                let r_cross_n = -rx;
                                let denom = inv_m + r_cross_n * r_cross_n * inv_i;
                                let e = if -vn > 0.24 { RESTITUTION } else { 0. };
                                let jn = -(1. + e) * vn / denom;
                                b.vy -= jn * inv_m;
                                b.ang_vel += r_cross_n * jn * inv_i;

                                let vt = v_cx;
                                let r_cross_t = -ry;
                                let denom_t = inv_m + r_cross_t * r_cross_t * inv_i;
                                let jt = (-vt / denom_t).clamp(-FRICTION * jn, FRICTION * jn);
                                b.vx += jt * inv_m;
                                b.ang_vel += r_cross_t * jt * inv_i;

                                if -vn > 0.42 {
                                    dust_events.push((
                                        cx + rx,
                                        FLOOR_Y,
                                        ((-vn) * 0.045).clamp(0.032, 0.072),
                                    ));
                                }
                            }
                            b.dy -= (pen - PEN_SLOP).max(0.) * 0.80;
                            if vn.abs() < 0.16 {
                                b.ang_vel *= 0.86;
                                b.vx *= 0.88;
                            }
                        }
                    }

                    // Left wall (`x >= WALL_LEFT`, normal `(1, 0)`) & right wall (`x <= WALL_RIGHT`, normal `(-1, 0)`).
                    for &(wall_x, nx) in &[(WALL_LEFT, 1.0_f32), (WALL_RIGHT, -1.0_f32)] {
                        let b = &mut self.bodies[i];
                        let cx = BODY_CENTERS[i].0 + b.dx;
                        let (s, c) = (b.angle + BASE_TILT_RAD).sin_cos();
                        let mut deepest: Option<(f32, f32, f32)> = None;
                        for &(lx, ly) in &corners {
                            let rx = lx * c - ly * s;
                            let ry = lx * s + ly * c;
                            let pen = (wall_x - (cx + rx)) * nx;
                            if pen > 0. && deepest.is_none_or(|d| pen > d.0) {
                                deepest = Some((pen, rx, ry));
                            }
                        }
                        if let Some((pen, rx, ry)) = deepest {
                            let v_cx = b.vx - b.ang_vel * ry;
                            let v_cy = b.vy + b.ang_vel * rx;
                            let vn = v_cx * nx;
                            if vn < 0. {
                                let r_cross_n = -ry * nx;
                                let denom = inv_m + r_cross_n * r_cross_n * inv_i;
                                let e = if -vn > 0.25 { 0.22 } else { 0. };
                                let jn = -(1. + e) * vn / denom;
                                b.vx += nx * jn * inv_m;
                                b.ang_vel += r_cross_n * jn * inv_i;

                                let vt = v_cy;
                                let r_cross_t = rx;
                                let denom_t = inv_m + r_cross_t * r_cross_t * inv_i;
                                let jt = (-vt / denom_t)
                                    .clamp(-FRICTION * 0.5 * jn, FRICTION * 0.5 * jn);
                                b.vy += jt * inv_m;
                                b.ang_vel += r_cross_t * jt * inv_i;
                            }
                            b.dx += nx * (pen - PEN_SLOP).max(0.) * 0.80;
                        }
                    }
                }

                // 2b. Convex capsule collisions between free bodies and static standing drums/base.
                for i in 0..4 {
                    if !self.bodies[i].free || self.bodies[i].still_s > 0.24 {
                        continue;
                    }
                    let inv_m = 1. / MASS[i];
                    let inv_i = 1. / inertia_of(i);
                    for &(sx, sy, shw, shh, sang) in &statics {
                        let b = &mut self.bodies[i];
                        let cx = BODY_CENTERS[i].0 + b.dx;
                        let cy = BODY_CENTERS[i].1 + b.dy;
                        if let Some((nx, ny, pen, cpx, cpy)) = capsule_overlap(
                            cx,
                            cy,
                            HALF_EXTENTS[i].0,
                            HALF_EXTENTS[i].1,
                            b.angle + BASE_TILT_RAD,
                            sx,
                            sy,
                            shw,
                            shh,
                            sang,
                        ) {
                            let rx = cpx - cx;
                            let ry = cpy - cy;
                            let v_cx = b.vx - b.ang_vel * ry;
                            let v_cy = b.vy + b.ang_vel * rx;
                            let vn = v_cx * nx + v_cy * ny;
                            if vn < 0. {
                                let r_cross_n = rx * ny - ry * nx;
                                let denom = inv_m + r_cross_n * r_cross_n * inv_i;
                                let e = if -vn > 0.26 { RESTITUTION } else { 0. };
                                let jn = -(1. + e) * vn / denom;
                                b.vx += nx * jn * inv_m;
                                b.vy += ny * jn * inv_m;
                                b.ang_vel += r_cross_n * jn * inv_i;

                                let tx = -ny;
                                let ty = nx;
                                let vt = v_cx * tx + v_cy * ty;
                                let r_cross_t = rx * ty - ry * tx;
                                let denom_t = inv_m + r_cross_t * r_cross_t * inv_i;
                                let jt = (-vt / denom_t).clamp(-FRICTION * jn, FRICTION * jn);
                                b.vx += tx * jt * inv_m;
                                b.vy += ty * jt * inv_m;
                                b.ang_vel += r_cross_t * jt * inv_i;

                                if -vn > 0.45 {
                                    dust_events.push((cpx, cpy, 0.044));
                                }
                            }
                            let corr = (pen - PEN_SLOP).max(0.) * 0.70;
                            b.dx += nx * corr;
                            b.dy += ny * corr;
                            if vn.abs() < 0.14 {
                                b.vx *= 0.90;
                                b.vy *= 0.90;
                                b.ang_vel *= 0.85;
                            }
                        }
                    }
                }

                // 2c. Convex capsule-capsule collisions between pairs of free falling/resting bodies.
                for i in 0..4 {
                    if !self.bodies[i].free {
                        continue;
                    }
                    for j in (i + 1)..4 {
                        if !self.bodies[j].free {
                            continue;
                        }
                        let (mut bi, mut bj) = (self.bodies[i], self.bodies[j]);
                        if bi.still_s > 0.24 && bj.still_s > 0.24 {
                            continue;
                        }
                        let cix = BODY_CENTERS[i].0 + bi.dx;
                        let ciy = BODY_CENTERS[i].1 + bi.dy;
                        let cjx = BODY_CENTERS[j].0 + bj.dx;
                        let cjy = BODY_CENTERS[j].1 + bj.dy;
                        let Some((nx, ny, pen, cpx, cpy)) = capsule_overlap(
                            cix,
                            ciy,
                            HALF_EXTENTS[i].0,
                            HALF_EXTENTS[i].1,
                            bi.angle + BASE_TILT_RAD,
                            cjx,
                            cjy,
                            HALF_EXTENTS[j].0,
                            HALF_EXTENTS[j].1,
                            bj.angle + BASE_TILT_RAD,
                        ) else {
                            continue;
                        };
                        let rix = cpx - cix;
                        let riy = cpy - ciy;
                        let rjx = cpx - cjx;
                        let rjy = cpy - cjy;
                        let rvx = (bi.vx - bi.ang_vel * riy) - (bj.vx - bj.ang_vel * rjy);
                        let rvy = (bi.vy + bi.ang_vel * rix) - (bj.vy + bj.ang_vel * rjx);
                        let vn = rvx * nx + rvy * ny;

                        // Wake sleeping rubble BEFORE computing inverse mass on genuine impacts!
                        if vn < -0.18 {
                            if bi.still_s > 0.24 {
                                self.bodies[i].wake();
                                bi.wake();
                            }
                            if bj.still_s > 0.24 {
                                self.bodies[j].wake();
                                bj.wake();
                            }
                        }

                        let inv_mi = if bi.still_s > 0.24 { 0. } else { 1. / MASS[i] };
                        let inv_mj = if bj.still_s > 0.24 { 0. } else { 1. / MASS[j] };
                        let inv_ii = if bi.still_s > 0.24 {
                            0.
                        } else {
                            1. / inertia_of(i)
                        };
                        let inv_ij = if bj.still_s > 0.24 {
                            0.
                        } else {
                            1. / inertia_of(j)
                        };
                        let w_sum = inv_mi + inv_mj;
                        if w_sum <= 1e-6 {
                            continue;
                        }
                        if vn < 0. {
                            let rci = rix * ny - riy * nx;
                            let rcj = rjx * ny - rjy * nx;
                            let denom = inv_mi + inv_mj + rci * rci * inv_ii + rcj * rcj * inv_ij;
                            let e = if -vn > 0.28 { RESTITUTION } else { 0. };
                            let jn = -(1. + e) * vn / denom;

                            self.bodies[i].vx += nx * jn * inv_mi;
                            self.bodies[i].vy += ny * jn * inv_mi;
                            self.bodies[i].ang_vel += rci * jn * inv_ii;
                            self.bodies[j].vx -= nx * jn * inv_mj;
                            self.bodies[j].vy -= ny * jn * inv_mj;
                            self.bodies[j].ang_vel -= rcj * jn * inv_ij;

                            let tx = -ny;
                            let ty = nx;
                            let vt = rvx * tx + rvy * ty;
                            let rti = rix * ty - riy * tx;
                            let rtj = rjx * ty - rjy * tx;
                            let denom_t = inv_mi + inv_mj + rti * rti * inv_ii + rtj * rtj * inv_ij;
                            let jt = (-vt / denom_t).clamp(-FRICTION * jn, FRICTION * jn);

                            self.bodies[i].vx += tx * jt * inv_mi;
                            self.bodies[i].vy += ty * jt * inv_mi;
                            self.bodies[i].ang_vel += rti * jt * inv_ii;
                            self.bodies[j].vx -= tx * jt * inv_mj;
                            self.bodies[j].vy -= ty * jt * inv_mj;
                            self.bodies[j].ang_vel -= rtj * jt * inv_ij;

                            if -vn > 0.45 {
                                dust_events.push((cpx, cpy, 0.046));
                            }
                        }
                        let corr = (pen - PEN_SLOP).max(0.) * 0.65 / w_sum;
                        self.bodies[i].dx += nx * corr * inv_mi;
                        self.bodies[i].dy += ny * corr * inv_mi;
                        self.bodies[j].dx -= nx * corr * inv_mj;
                        self.bodies[j].dy -= ny * corr * inv_mj;
                        if vn.abs() < 0.14 {
                            if inv_mi > 0. {
                                self.bodies[i].vx *= 0.88;
                                self.bodies[i].vy *= 0.88;
                                self.bodies[i].ang_vel *= 0.84;
                            }
                            if inv_mj > 0. {
                                self.bodies[j].vx *= 0.88;
                                self.bodies[j].vy *= 0.88;
                                self.bodies[j].ang_vel *= 0.84;
                            }
                        }
                    }
                }
            }
        }

        for (ex, ey, rad) in dust_events {
            if self.dust_cooldown <= 0. {
                self.emit_dust(ex, ey, rad, 0.72);
                self.dust_cooldown = 0.08;
            }
        }

        let mut any_moving = false;
        for b in &mut self.bodies {
            if !b.free {
                continue;
            }
            let speed = b.vx.hypot(b.vy);
            let calm_enough = (speed < 0.055 && b.ang_vel.abs() < 0.24)
                || (b.free_s > 2.4 && speed < 0.16 && b.ang_vel.abs() < 0.55)
                || b.free_s > 3.8;
            if calm_enough {
                b.still_s += dt;
                if b.still_s > 0.24 {
                    b.vx = 0.;
                    b.vy = 0.;
                    b.ang_vel = 0.;
                } else {
                    any_moving = true;
                }
            } else {
                b.still_s = 0.;
                any_moving = true;
            }
        }
        any_moving
    }

    /// Advances the entire physics & dust simulation by `dt`. Returns `true` if another frame is needed.
    pub fn step(&mut self, dt: f32, instant: bool) -> bool {
        let dt = dt.clamp(0.001, 0.05);
        self.clock += dt;
        self.dust_cooldown = (self.dust_cooldown - dt).max(0.);

        if instant {
            for s in &mut self.slide {
                s.value = s.target;
                s.velocity = 0.;
            }
            for hp in &mut self.hover_peek {
                hp.value = 0.;
                hp.velocity = 0.;
            }
            let tap_src = self.tap_pushing.take();
            if self.reassembling {
                self.reassembling = false;
                for b in &mut self.bodies {
                    *b = Body::resting();
                }
            } else {
                if let Some((joint, eval)) = self.find_failing_joint(0.0) {
                    self.trigger_collapse_from(joint, eval, tap_src);
                } else if let Some(idx) = tap_src
                    && self.slide[idx].value.abs() > 0.22
                {
                    let joint = (idx + 1).min(3);
                    let eval = self.eval_joint(joint);
                    self.trigger_collapse_from(joint, eval, Some(idx));
                }
                if self.is_collapsed() {
                    self.settle_reduced_motion_collapse();
                }
            }
            self.sync_standing_rocking();
            for r in &mut self.rock {
                r.value = r.target;
                r.velocity = 0.;
            }
            self.dust = [DustPuff::EMPTY; DUST_SLOTS];
            return false;
        }

        let mut active = false;

        if self.reassembling {
            let rs = reassemble_spring_spec();
            let mut still_going = false;
            for i in 0..4 {
                let b = &mut self.bodies[i];
                if b.reassemble_delay > 0. {
                    b.reassemble_delay = (b.reassemble_delay - dt).max(0.);
                    still_going = true;
                    continue;
                }
                if !b.reassemble_spring.step_or_snap(&rs, dt, false) {
                    still_going = true;
                } else if !b.seated_dust {
                    b.seated_dust = true;
                    let jc = JOINT_CENTERS[i];
                    self.emit_dust(jc.0, jc.1, 0.044, 0.50);
                }
            }
            if !still_going {
                self.reassembling = false;
                for b in &mut self.bodies {
                    *b = Body::resting();
                }
                self.sync_hover_targets();
            } else {
                active = true;
            }
        } else {
            let ss = stone_spring();
            let hs = hover_spring();
            let rks = rock_spring();

            for i in 0..3 {
                if self.dragging != Some(i)
                    && !self.bodies[i].free
                    && !self.slide[i].step_or_snap(&ss, dt, false)
                {
                    active = true;
                }
                if !self.hover_peek[i].step_or_snap(&hs, dt, false) {
                    active = true;
                }
            }

            // If a tap-driven slide crosses the physical fulcrum mid-flight, trigger collapse
            // right at the exact edge — zero sideways teleport!
            if let Some(tap_idx) = self.tap_pushing {
                if let Some((joint, eval)) = self.find_failing_joint(0.0) {
                    self.trigger_collapse_from(joint, eval, Some(tap_idx));
                    active = true;
                } else if (self.slide[tap_idx].value - self.slide[tap_idx].target).abs() < 0.004 {
                    if self.slide[tap_idx].value.abs() > 0.22 {
                        let joint = (tap_idx + 1).min(3);
                        let eval = self.eval_joint(joint);
                        self.trigger_collapse_from(joint, eval, Some(tap_idx));
                        active = true;
                    } else {
                        self.tap_pushing = None;
                    }
                }
            }

            self.sync_standing_rocking();
            let mut high_stress_joint = None;
            for j in 0..4 {
                if !self.rock[j].step_or_snap(&rks, dt, false) {
                    active = true;
                }
                if !self.bodies[j].free && (j == 0 || !self.bodies[j - 1].free) {
                    let ev = self.eval_joint(j);
                    if ev.stress > 0.78 {
                        high_stress_joint = Some((j, ev));
                        if self.dragging.is_some() {
                            active = true;
                        }
                    }
                }
            }
            if let Some((j, ev)) = high_stress_joint
                && self.dragging.is_some()
                && self.dust_cooldown <= 0.
            {
                let fx = JOINT_CENTERS[j].0 + SLIDE_AXIS.0 * ev.fulcrum_s;
                let fy = JOINT_CENTERS[j].1 + SLIDE_AXIS.1 * ev.fulcrum_s;
                self.emit_dust(fx, fy, 0.036, 0.62);
                self.dust_cooldown = 0.24;
            }

            if self.is_collapsed() && self.step_free_bodies(dt) {
                active = true;
            }
        }

        for puff in &mut self.dust {
            if puff.age > 0. {
                puff.age += dt / puff.duration;
                if puff.age >= 1. {
                    *puff = DustPuff::EMPTY;
                } else {
                    active = true;
                }
            }
        }

        active
    }

    pub fn pose(&self) -> TenormPose {
        let standing = self.compute_standing_snapshot();
        let mut pieces = [PiecePose::REST; 4];

        for i in 0..4 {
            let b = &self.bodies[i];
            if self.reassembling {
                let t = b.reassemble_spring.value.clamp(0., 1.08);
                let inv = (1. - t).clamp(0., 1.);
                let (fdx, fdy, fang) = b.reassemble_from;
                let arc = (t.clamp(0., 1.) * core::f32::consts::PI).sin() * -0.045;
                pieces[i] = PiecePose {
                    dx: fdx * inv,
                    dy: fdy * inv + arc * (fdx.hypot(fdy) * 2.5).clamp(0., 1.),
                    rot_deg: (fang * inv).to_degrees(),
                    free: false,
                };
            } else if b.free {
                pieces[i] = PiecePose {
                    dx: b.dx,
                    dy: b.dy,
                    rot_deg: b.angle.to_degrees(),
                    free: true,
                };
            } else {
                let (dx, dy, ang) = standing.bodies[i];
                pieces[i] = PiecePose {
                    dx,
                    dy,
                    rot_deg: ang.to_degrees(),
                    free: false,
                };
            }
        }

        // Base-to-drum-1 overhang shadow (rendered strictly behind drum-1 in `back_fx`).
        let base_shadow = if !self.bodies[0].free && !self.reassembling {
            let lo = standing.joint_lo[0];
            let up = standing.joint_up[0];
            let offset = (up.0 - lo.0).hypot(up.1 - lo.1);
            if offset > 0.008 {
                JointShadow {
                    lower_center: [lo.0, lo.1],
                    upper_center: [up.0, up.1],
                    rx: JOINT_RADII[0],
                    ry: JOINT_RY[0],
                    strength: ((offset - 0.008) / 0.075).clamp(0., 1.),
                }
            } else {
                JointShadow::NONE
            }
        } else {
            JointShadow::NONE
        };

        // Interleaved cast overhang shadows painted inside drum-1, drum-2, drum-3's own top beds.
        let mut bed_shadows = [BedShadow::NONE; 3];
        for (drum_i, out_sh) in bed_shadows.iter_mut().enumerate() {
            let j = drum_i + 1;
            if self.bodies[j].free || self.bodies[drum_i].free || self.reassembling {
                continue;
            }
            let lo = standing.joint_lo[j];
            let up = standing.joint_up[j];
            let offset = (up.0 - lo.0).hypot(up.1 - lo.1);
            if offset > 0.008 {
                let strength = ((offset - 0.008) / 0.075).clamp(0., 1.);
                // Studio-space shadow delta (upper joint center + warm upper-left key-light cast).
                let dx = (up.0 - lo.0) + 0.020;
                let dy = (up.1 - lo.1) + 0.016;
                // Rotate into lower drum's own tilted top-bed coordinate frame.
                let bed_ang = BASE_TILT_RAD + standing.bodies[drum_i].2;
                let (s, c) = bed_ang.sin_cos();
                let u = dx * c + dy * s;
                let v = -dx * s + dy * c;
                *out_sh = BedShadow {
                    offset_u: u / JOINT_RADII[j],
                    offset_v: v / JOINT_RY[j],
                    strength,
                };
            }
        }

        // Floor contact shadows grounding free-falling & resting rubble blocks.
        let mut floor_shadows = [FloorShadow::NONE; 4];
        for (i, fl_slot) in floor_shadows.iter_mut().enumerate() {
            if !self.bodies[i].free {
                continue;
            }
            let cx = BODY_CENTERS[i].0 + pieces[i].dx;
            let cy = BODY_CENTERS[i].1 + pieces[i].dy;
            let (hw, hh) = HALF_EXTENTS[i];
            let (s, c) = (self.bodies[i].angle + BASE_TILT_RAD).sin_cos();
            let lowest_y = cy + hw * s.abs() + hh * c.abs();
            let height_above = (FLOOR_Y - lowest_y).max(0.);
            let prox = (1. - height_above / 0.24).clamp(0., 1.);
            if prox > 0.02 {
                let spread_w = hw * c.abs() + hh * s.abs();
                *fl_slot = FloorShadow {
                    center: [cx, FLOOR_Y + 0.008],
                    half_w: spread_w.max(0.08),
                    strength: prox * prox,
                };
            }
        }

        let dust_active = self.dust.iter().any(|d| d.age > 0.);
        let back_fx_active =
            base_shadow.strength > 0.002 || floor_shadows.iter().any(|f| f.strength > 0.002);

        let collapsed = self.is_collapsed();
        let displaced = self.is_displaced();
        let hover_active = self.hover_peek.iter().any(|h| h.value.abs() > 0.0004);
        let active_pieces = displaced || hover_active || self.dragging.is_some();

        let settled = self.dragging.is_none()
            && self.tap_pushing.is_none()
            && !self.reassembling
            && !dust_active
            && self
                .slide
                .iter()
                .all(|s| (s.value - s.target).abs() < 0.002 && s.velocity.abs() < 0.01)
            && self
                .hover_peek
                .iter()
                .all(|s| (s.value - s.target).abs() < 0.0006 && s.velocity.abs() < 0.01)
            && self
                .rock
                .iter()
                .all(|s| (s.value - s.target).abs() < 0.002 && s.velocity.abs() < 0.01)
            && self.bodies.iter().all(|b| !b.free || b.still_s > 0.24);

        TenormPose {
            drums: [pieces[0], pieces[1], pieces[2]],
            capital: pieces[3],
            base_shadow,
            bed_shadows,
            floor_shadows,
            dust: self.dust,
            collapsed,
            displaced,
            active_pieces,
            back_fx_active,
            dust_active,
            dragging: self.dragging,
            settled,
        }
    }
}

/// Closest points `(pa, pb)` between two 2D line segments `a0..a1` and `b0..b1` (Ericson, *Real-Time
/// Collision Detection*, §5.1.9). Guarantees a true convex capsule collider with zero waist gap.
fn closest_points_segments(
    a0: (f32, f32),
    a1: (f32, f32),
    b0: (f32, f32),
    b1: (f32, f32),
) -> ((f32, f32), (f32, f32)) {
    let d1x = a1.0 - a0.0;
    let d1y = a1.1 - a0.1;
    let d2x = b1.0 - b0.0;
    let d2y = b1.1 - b0.1;
    let rx = a0.0 - b0.0;
    let ry = a0.1 - b0.1;
    let a = d1x * d1x + d1y * d1y;
    let e = d2x * d2x + d2y * d2y;
    let f = d2x * rx + d2y * ry;

    let (s, t) = if a <= 1e-8 && e <= 1e-8 {
        (0., 0.)
    } else if a <= 1e-8 {
        (0., (f / e).clamp(0., 1.))
    } else {
        let c = d1x * rx + d1y * ry;
        if e <= 1e-8 {
            ((-c / a).clamp(0., 1.), 0.)
        } else {
            let b = d1x * d2x + d1y * d2y;
            let denom = a * e - b * b;
            let mut s = if denom.abs() > 1e-8 {
                ((b * f - c * e) / denom).clamp(0., 1.)
            } else {
                0.
            };
            let mut t = (b * s + f) / e;
            if t < 0. {
                t = 0.;
                s = (-c / a).clamp(0., 1.);
            } else if t > 1. {
                t = 1.;
                s = ((b - c) / a).clamp(0., 1.);
            }
            (s, t)
        }
    };
    (
        (a0.0 + d1x * s, a0.1 + d1y * s),
        (b0.0 + d2x * t, b0.1 + d2y * t),
    )
}

/// Computes the overlap between two genuine convex 2D capsules (line segment + radius `hh`).
/// Returns `(nx, ny, penetration, contact_x, contact_y)` pointing from B toward A.
#[allow(clippy::too_many_arguments)]
fn capsule_overlap(
    ax: f32,
    ay: f32,
    ahw: f32,
    ahh: f32,
    a_ang: f32,
    bx: f32,
    by: f32,
    bhw: f32,
    bhh: f32,
    b_ang: f32,
) -> Option<(f32, f32, f32, f32, f32)> {
    let span_a = (ahw - ahh).max(0.);
    let span_b = (bhw - bhh).max(0.);
    let (sa, ca) = a_ang.sin_cos();
    let (sb, cb) = b_ang.sin_cos();

    let a0 = (ax - ca * span_a, ay - sa * span_a);
    let a1 = (ax + ca * span_a, ay + sa * span_a);
    let b0 = (bx - cb * span_b, by - sb * span_b);
    let b1 = (bx + cb * span_b, by + sb * span_b);

    let (pa, pb) = closest_points_segments(a0, a1, b0, b1);
    let dx = pa.0 - pb.0;
    let dy = pa.1 - pb.1;
    let r_sum = ahh + bhh;
    let d2 = dx * dx + dy * dy;
    if d2 >= r_sum * r_sum {
        return None;
    }
    let d = d2.sqrt();
    let (nx, ny) = if d > 1e-5 {
        (dx / d, dy / d)
    } else {
        (0., -1.)
    };
    let pen = r_sum - d;
    let cpx = pb.0 + nx * bhh;
    let cpy = pb.1 + ny * bhh;
    Some((nx, ny, pen, cpx, cpy))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(m: &mut TenormModel, instant: bool) -> u32 {
        for step in 0..900 {
            if !m.step(1. / 60., instant) {
                return step;
            }
        }
        panic!("tenorm model failed to settle: {:?}", m.pose());
    }

    #[test]
    fn resting_bodies_have_zero_initial_interpenetration() {
        let centers = [
            (BASE_CENTER, BASE_HALF),
            (BODY_CENTERS[0], HALF_EXTENTS[0]),
            (BODY_CENTERS[1], HALF_EXTENTS[1]),
            (BODY_CENTERS[2], HALF_EXTENTS[2]),
            (BODY_CENTERS[3], HALF_EXTENTS[3]),
        ];
        for i in 0..centers.len() {
            for j in (i + 1)..centers.len() {
                let ((ax, ay), (ahw, ahh)) = centers[i];
                let ((bx, by), (bhw, bhh)) = centers[j];
                assert!(
                    capsule_overlap(
                        ax,
                        ay,
                        ahw,
                        ahh,
                        BASE_TILT_RAD,
                        bx,
                        by,
                        bhw,
                        bhh,
                        BASE_TILT_RAD
                    )
                    .is_none(),
                    "resting bodies {i} and {j} must not interpenetrate"
                );
            }
        }
    }

    #[test]
    fn convex_capsule_detects_perpendicular_center_waist_impact() {
        // Horizontal capsule centered at (0.5, 0.5) struck perpendicularly right in its center.
        let hit = capsule_overlap(0.5, 0.42, 0.17, 0.06, 1.57, 0.5, 0.5, 0.17, 0.06, 0.0);
        assert!(hit.is_some(), "convex capsule must not have a waist gap");
    }

    #[test]
    fn small_exploratory_nudge_seats_cleanly_back_to_rest() {
        let mut m = TenormModel::new();
        m.begin_drag(1);
        m.drag(6., 1., 280.);
        m.step(1. / 60., false);
        assert!(!m.pose().collapsed);
        m.end_drag();
        settle(&mut m, false);
        let p = m.pose();
        assert!(!p.collapsed);
        assert!(!p.displaced);
        assert!(!p.active_pieces);
        assert!(p.drums[1].dx.abs() < 0.002);
        assert!(p.capital.rot_deg.abs() < 0.2);
    }

    #[test]
    fn balanced_cantilever_holds_equilibrium_and_can_be_counterbalanced() {
        let mut m = TenormModel::new();
        m.begin_drag(0);
        m.drag(37., 8., 280.);
        m.step(1. / 60., false);
        m.end_drag();
        settle(&mut m, false);
        let p = m.pose();
        assert!(
            !p.collapsed,
            "should hold dry-stack equilibrium without falling"
        );
        assert!(p.displaced && p.active_pieces);
        assert!(p.drums[0].dx > 0.08);
        assert!(p.base_shadow.strength > 0.3, "cast shadow across base bed");
        assert!(
            p.bed_shadows[0].strength > 0.3,
            "cast shadow inside drum-1 bed"
        );

        // Counterbalance by sliding drum-2 in the same direction to pull upper COM over drum-1.
        m.begin_drag(1);
        m.drag(22., 4., 280.);
        m.end_drag();
        settle(&mut m, false);
        assert!(
            !m.pose().collapsed,
            "counterbalanced column must remain standing"
        );
        assert!(m.pose().drums[1].dx > 0.04);
    }

    #[test]
    fn partial_collapse_keeps_lower_drums_playable_and_wakes_sleeping_rubble() {
        let mut m = TenormModel::new();
        m.begin_drag(2);
        m.drag(95., 20., 280.);
        m.end_drag();
        settle(&mut m, false);
        let p = m.pose();
        assert!(p.collapsed);
        assert!(!p.drums[0].free && !p.drums[1].free);
        assert!(p.capital.free && p.capital.dy > 0.25);
        assert!(p.floor_shadows[3].strength > 0.3);

        // Now pull standing drum-1 after drum-3/capital have gone to sleep — it still plays!
        m.begin_drag(0);
        m.drag(110., 22., 280.);
        m.end_drag();
        settle(&mut m, false);
        let p2 = m.pose();
        assert!(p2.drums[1].free && p2.drums[2].free && p2.capital.free);
        assert!(p2.settled);
    }

    #[test]
    fn pulling_bottom_drum_collapses_entire_stack_onto_floor_and_reassembles_cleanly() {
        let mut m = TenormModel::new();
        m.begin_drag(0);
        m.drag(110., 22., 280.);
        m.end_drag();
        let frames = settle(&mut m, false);
        assert!(frames > 15, "real gravity + bounce takes multiple frames");
        let p = m.pose();
        assert!(p.collapsed && p.settled);
        assert!(p.drums[1].free && p.drums[2].free && p.capital.free);
        for (i, piece) in [p.drums[0], p.drums[1], p.drums[2], p.capital]
            .iter()
            .enumerate()
        {
            if piece.free {
                let cy = BODY_CENTERS[i].1 + piece.dy;
                assert!(cy <= FLOOR_Y + 0.05, "body {i} fell through floor: {cy}");
                let cx = BODY_CENTERS[i].0 + piece.dx;
                assert!(
                    (WALL_LEFT - 0.15..=WALL_RIGHT + 0.15).contains(&cx),
                    "body {i} escaped walls: {cx}"
                );
            }
        }

        // Calling start_reassemble twice mid-flight must be idempotent (no mid-air reset).
        m.start_reassemble();
        m.step(0.15, false);
        let mid_pose = m.pose();
        m.start_reassemble();
        assert_eq!(m.pose(), mid_pose);

        let re_frames = settle(&mut m, false);
        assert!(re_frames > 10);
        let rest = m.pose();
        assert!(!rest.collapsed && !rest.displaced && !rest.active_pieces);
        assert!(!rest.back_fx_active && !rest.dust_active && rest.settled);
        assert!(
            rest.drums
                .iter()
                .all(|d| !d.free && d.dx.abs() < 0.002 && d.dy.abs() < 0.002)
        );
        assert!(
            !rest.capital.free && rest.capital.dx.abs() < 0.002 && rest.capital.rot_deg.abs() < 0.2
        );
    }

    #[test]
    fn tap_progression_animates_without_teleport_and_supports_reduced_motion() {
        // Animated path: tap 2 must not teleport sideways on frame 0 before spring moves.
        let mut anim = TenormModel::new();
        anim.tap_drum(1);
        settle(&mut anim, false);
        let before_x = anim.pose().drums[1].dx;
        anim.tap_drum(1);
        assert!(
            (anim.pose().drums[1].dx - before_x).abs() < 0.001,
            "tap 2 must animate smoothly into collapse, not teleport"
        );
        settle(&mut anim, false);
        assert!(anim.pose().collapsed && anim.pose().capital.free);

        // ReducedMotion path: instant snap across cantilever -> collapse -> reassemble.
        let mut m = TenormModel::new();
        m.tap_drum(1);
        assert!(!m.step(1. / 60., true));
        assert!(m.pose().displaced && !m.pose().collapsed);

        m.tap_drum(1);
        assert!(!m.step(1. / 60., true));
        assert!(m.pose().collapsed && m.pose().capital.free);

        m.start_reassemble();
        assert!(!m.step(1. / 60., true));
        assert!(!m.pose().collapsed && !m.pose().displaced);
        assert_eq!(m.pose().capital.rot_deg, 0.);
    }

    #[test]
    fn hover_leave_only_clears_matching_drum() {
        let mut m = TenormModel::new();
        m.enter_hover(0);
        m.enter_hover(1);
        // Stale leave from drum 0 must not cancel drum 1's active hover.
        m.leave_hover(0);
        settle(&mut m, false);
        assert!(m.pose().drums[1].dx.abs() > 0.003);
        m.leave_hover(1);
        settle(&mut m, false);
        assert!(!m.pose().active_pieces);
    }
}
