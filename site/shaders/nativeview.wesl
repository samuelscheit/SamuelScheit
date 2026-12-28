// NativeView Polarizing Platform Lens + Vertical Signal Pulse shader.
//
// Mapped 1:1 to Blender's exact ORTHO camera in `site/artwork/covers.py` (`native()`):
//   eye = (5.3, -8.9, 7.8), focus = (0, 0, 0.03), ortho_scale = 6.46
//
// Rendered in two strictly Z-ordered passes controlled by `uMode.x`:
//   - Pass 0 (strictly BETWEEN `nv-mid` and `nv-top-deck`, mounted only while a pulse runs):
//     vertical cobalt-cyan fiber-optic beam descending along -Z onto ONLY the tapped block's
//     indigo circuit pad + routed micro-trace & glowing edge prism on the visible bottom rim.
//   - Pass 1 (strictly ON TOP of `nv-top-deck` & `nv-blk-0..5`, mounted only while engaged/active):
//     bare-porcelain active indicator + top-deck transmission flash + floating crystal cast shadow
//     + beveled refractive polarizing glass plate splitting any straddled control live into iOS
//     Cupertino (NW), Material 3 + Ink-Ripple (NE), Windows Fluent + 1px Reveal border (SW), or
//     Taffy Constraint Wireframe (SE).

struct Uniforms {
    iResolution: vec2<f32>,
    // Built-in DPR scale factor (`1.0` on Skia logical canvas, `dpr` on WebGL2 physical backing).
    iScale: f32,
    // .x = pass (0.0 = bottom pulse, 1.0 = top lens), .y = lens_alpha (0..1),
    // .z = lens_lift (0..1), .w = hover_glint (0..1)
    uMode: vec4<f32>,
    // .xy = lens center in Blender world XY, .zw = pointer in Blender world XY (plane z = 1.007)
    uLens: vec4<f32>,
    // Normalized optical polarization weights: (iOS NW, Material3 NE, Fluent SW, Taffy SE)
    uWeights: vec4<f32>,
    // Smooth toggle states (0..1) for blocks 0..3
    uToggle0: vec4<f32>,
    // .xy = smooth toggle states for blocks 4..5, .z = ripple block (0..5, <0 none), .w = ripple age (0..1)
    uToggle1: vec4<f32>,
    // Press travel (0..1) for blocks 0..3
    uPress0: vec4<f32>,
    // .xy = press travel for blocks 4..5, .zw = ripple local origin inside block in [-1..1] (world XY)
    uPress1: vec4<f32>,
    // Vertical signal pulse age (0..1, 0 = idle) for blocks 0..3
    uPulse0: vec4<f32>,
    // .xy = pulse age for blocks 4..5, .z = hover_active (0/1), .w = unused
    uPulse1: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: Uniforms;

// Exact Blender ORTHO projection basis exported from `covers.py` (`native()`).
const ORIGIN0: vec2<f32> = vec2<f32>(0.50000, 0.50372);
const X_UNIT: vec2<f32>  = vec2<f32>(0.13300, 0.04752);
const Y_UNIT: vec2<f32>  = vec2<f32>(0.07920, -0.07981);
const Z_UNIT: vec2<f32>  = vec2<f32>(0.00000, -0.12384);

// Exact half-dimensions of the floating polarizing crystal plate in world XY.
const LENS_HALF: vec2<f32> = vec2<f32>(1.26, 1.10);
const LENS_RAD: f32 = 0.42;

fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / max(b - a, 0.00001), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn over(below: vec4<f32>, col: vec3<f32>, alpha: f32) -> vec4<f32> {
    let a = clamp(alpha, 0.0, 1.0);
    return vec4<f32>(col * a, a) + below * (1.0 - a);
}

fn world_to_uv(p: vec2<f32>, z: f32) -> vec2<f32> {
    return ORIGIN0 + p.x * X_UNIT + p.y * Y_UNIT + z * Z_UNIT;
}

// Exact inverse of the 2x2 [X_UNIT, Y_UNIT] orthographic projection matrix on plane `z`.
fn uv_to_world(uv: vec2<f32>, z: f32) -> vec2<f32> {
    let d = uv - (ORIGIN0 + z * Z_UNIT);
    return vec2<f32>(
        5.55072 * d.x + 5.50830 * d.y,
        3.30498 * d.x - 9.25004 * d.y
    );
}

fn sd_round_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let rr = min(r, min(b.x, b.y) - 0.001);
    let q = abs(p) - b + vec2<f32>(rr, rr);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - rr;
}

fn sd_segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.00001), 0.0, 1.0);
    return length(pa - ba * h);
}

fn sd_check(p: vec2<f32>, s: f32) -> f32 {
    let a = vec2<f32>(-0.42 * s, 0.02 * s);
    let b = vec2<f32>(-0.08 * s, -0.34 * s);
    let c = vec2<f32>(0.48 * s, 0.34 * s);
    return min(sd_segment(p, a, b), sd_segment(p, b, c));
}

// World-space center `(x, y)` and half-size `(hx, hy)` of each of the 6 `nvmark` blocks.
fn blk_center(k: i32) -> vec2<f32> {
    if (k == 0) { return vec2<f32>(0.0, 0.88830); }
    if (k == 1) { return vec2<f32>(-0.72647, 0.0); }
    if (k == 2) { return vec2<f32>(0.72647, 0.0); }
    if (k == 3) { return vec2<f32>(-0.96862, -0.88830); }
    if (k == 4) { return vec2<f32>(0.0, -0.88830); }
    return vec2<f32>(0.96862, -0.88830);
}

fn blk_half(k: i32) -> vec2<f32> {
    if (k == 0) { return vec2<f32>(1.34662, 0.32366); }
    if (k == 1 || k == 2) { return vec2<f32>(0.62015, 0.32366); }
    return vec2<f32>(0.37800, 0.32366);
}

fn blk_toggle(k: i32) -> f32 {
    if (k == 0) { return u.uToggle0.x; }
    if (k == 1) { return u.uToggle0.y; }
    if (k == 2) { return u.uToggle0.z; }
    if (k == 3) { return u.uToggle0.w; }
    if (k == 4) { return u.uToggle1.x; }
    return u.uToggle1.y;
}

fn blk_press(k: i32) -> f32 {
    if (k == 0) { return u.uPress0.x; }
    if (k == 1) { return u.uPress0.y; }
    if (k == 2) { return u.uPress0.z; }
    if (k == 3) { return u.uPress0.w; }
    if (k == 4) { return u.uPress1.x; }
    return u.uPress1.y;
}

fn blk_pulse(k: i32) -> f32 {
    if (k == 0) { return u.uPulse0.x; }
    if (k == 1) { return u.uPulse0.y; }
    if (k == 2) { return u.uPulse0.z; }
    if (k == 3) { return u.uPulse0.w; }
    if (k == 4) { return u.uPulse1.x; }
    return u.uPulse1.y;
}

// ============================================================================
// PASS 0: Vertical cobalt-cyan fiber-optic signal pulse onto the bottom indigo
//         plate (`z = -0.856`) + routed PCB trace out to its visible front rim.
// ============================================================================
fn render_bottom_pulse(uv: vec2<f32>, px_uv: f32, px_aa: f32, px_s: f32) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    let p_bot = uv_to_world(uv, -0.856);
    let d_plate = sd_round_box(p_bot, vec2<f32>(1.96, 1.96), 0.72);
    let in_plate = 1.0 - ramp(-px_aa, px_aa, d_plate);

    for (var k = 0; k < 6; k = k + 1) {
        let age = blk_pulse(k);
        if (age <= 0.001 || age >= 0.999) {
            continue;
        }
        let bc = blk_center(k);
        let bh = blk_half(k);

        // 1. Vertical optical beam shooting straight down -Z from top deck (0.93) to indigo (-0.856).
        //    For back-row blocks (0..2) whose straight footprint sits behind `nv-top-deck`, we
        //    also project a synchronized vertical optical drop at the visible rim exit point so
        //    all 6 nodes visibly drop a luminous shaft into the bottom indigo layer!
        var rim_pt = vec2<f32>(bc.x, -1.86);
        var elbow = vec2<f32>(bc.x, -1.35);
        if (k == 0) {
            rim_pt = vec2<f32>(1.84, -0.25);
            elbow = vec2<f32>(1.48, 0.88);
        } else if (k == 1) {
            rim_pt = vec2<f32>(-1.38, -1.84);
            elbow = vec2<f32>(-1.38, -0.15);
        } else if (k == 2) {
            rim_pt = vec2<f32>(1.82, -0.95);
            elbow = vec2<f32>(1.46, -0.10);
        }

        let beam_world = select(bc, rim_pt, k < 3);
        let top_uv = world_to_uv(beam_world, 0.78);
        let bot_uv = world_to_uv(beam_world, -0.856);
        let beam_fade = ramp(0.0, 0.06, age) * (1.0 - ramp(0.32, 0.74, age));
        if (beam_fade > 0.002) {
            let head_t = ramp(0.0, 0.24, age);
            let tail_t = ramp(0.14, 0.62, age);
            let seg_a = mix(top_uv, bot_uv, tail_t);
            let seg_b = mix(top_uv, bot_uv, head_t);
            let d_beam = sd_segment(uv, seg_a, seg_b);
            let bw = px_uv * max(u.iScale, 1.0);
            let core = exp(-(d_beam * d_beam) / max(bw * bw * 7.5, 0.000001));
            let halo = exp(-d_beam / max(bw * 9.5, 0.001));
            out = over(out, vec3<f32>(0.24, 0.56, 1.0), halo * beam_fade * 0.48);
            out = over(out, vec3<f32>(0.72, 0.97, 1.0), core * beam_fade * 0.96);
        }

        // 2. Indigo node pad illumination + routed edge-prism trace on the bottom plate.
        if (in_plate > 0.002) {
            let hit = ramp(0.10, 0.24, age) * pow(1.0 - age, 1.22);
            if (hit > 0.002) {
                let d_pad = sd_round_box(p_bot - bc, bh * 0.96, 0.18);
                let pad_fill = 1.0 - ramp(-px_aa, px_aa, d_pad);
                let pad_rim = 1.0 - ramp(0.0, px_s * 2.6, abs(d_pad));
                let ring_r = age * 0.78;
                let ring = (1.0 - ramp(0.0, px_s * 3.8, abs(d_pad - ring_r))) * (1.0 - age);
                out = over(out, vec3<f32>(0.20, 0.62, 1.0), pad_fill * hit * 0.52 * in_plate);
                out = over(out, vec3<f32>(0.55, 0.95, 1.0), (pad_rim * 0.92 + ring * 0.65) * hit * in_plate);

                let d_tr = min(sd_segment(p_bot, bc, elbow), sd_segment(p_bot, elbow, rim_pt));
                let trace_glow = (1.0 - ramp(0.0, px_s * 2.2, d_tr)) * hit * 0.82;
                let d_node = length(p_bot - rim_pt);
                let rim_flare = exp(-d_node * d_node / 0.048) * hit * 0.96;
                let rim_ring = (1.0 - ramp(0.0, px_s * 3.4, abs(d_node - (0.06 + age * 0.45)))) * (1.0 - age) * hit;
                let rim_core = (1.0 - ramp(0.04, 0.12, d_node)) * hit;
                out = over(out, vec3<f32>(0.28, 0.84, 1.0), (trace_glow + rim_flare * 0.75 + rim_ring * 0.62) * in_plate);
                out = over(out, vec3<f32>(0.86, 0.99, 1.0), rim_core * in_plate);
            }
        }
    }
    return out;
}

// ============================================================================
// Platform-specific native block renderers (all in local block coordinates `lp`
// where `bh` is half-size, `tog` in [0..1] is toggle state, `px_aa` is 1px AA,
// `px_s` is 1 logical CSS px in world units).
// ============================================================================

fn render_ios_block(k: i32, lp: vec2<f32>, bh: vec2<f32>, tog: f32, px_aa: f32, px_s: f32) -> vec4<f32> {
    var col = vec3<f32>(0.93, 0.96, 1.0);
    let rad = select(0.21, 0.30, k == 0 || k == 1 || k == 2);
    let d_box = sd_round_box(lp, bh * 0.96, rad);
    let mask = 1.0 - ramp(-px_aa, px_aa, d_box);
    if (mask <= 0.001) {
        return vec4<f32>(0.0);
    }

    let sheen = ramp(-bh.y, bh.y, lp.y);
    if (k == 0) {
        col = mix(vec3<f32>(0.87, 0.92, 0.99), vec3<f32>(0.97, 0.99, 1.0), sheen);
        let d_bar = sd_round_box(lp - vec2<f32>(-0.34, 0.0), vec2<f32>(0.76, 0.12), 0.12);
        let in_bar = 1.0 - ramp(-px_aa, px_aa, d_bar);
        let bar_col = mix(vec3<f32>(0.77, 0.84, 0.96), vec3<f32>(0.18, 0.56, 1.0), tog * 0.72);
        col = mix(col, bar_col, in_bar);
        let sw_p = lp - vec2<f32>(0.86, 0.0);
        let d_sw = sd_round_box(sw_p, vec2<f32>(0.31, 0.18), 0.18);
        let in_sw = 1.0 - ramp(-px_aa, px_aa, d_sw);
        let sw_bg = mix(vec3<f32>(0.75, 0.79, 0.87), vec3<f32>(0.20, 0.78, 0.35), tog);
        col = mix(col, sw_bg, in_sw);
        let knob_x = mix(-0.13, 0.13, tog);
        let d_knob = length(sw_p - vec2<f32>(knob_x, 0.0)) - 0.145;
        let d_ksh = length(sw_p - vec2<f32>(knob_x + 0.02, -0.025)) - 0.145;
        col = mix(col, col * 0.76, (1.0 - ramp(-px_s * 1.5, px_s * 2.0, d_ksh)) * in_sw * 0.45);
        col = mix(col, vec3<f32>(1.0), 1.0 - ramp(-px_aa, px_aa, d_knob));
    } else if (k == 1) {
        let sw_bg = mix(vec3<f32>(0.79, 0.84, 0.92), vec3<f32>(0.20, 0.78, 0.35), tog);
        col = sw_bg * (0.94 + 0.08 * sheen);
        let knob_x = mix(-0.27, 0.27, tog);
        let d_ksh = length(lp - vec2<f32>(knob_x + 0.025, -0.03)) - 0.245;
        col = mix(col, col * 0.72, (1.0 - ramp(-px_s * 1.5, px_s * 2.4, d_ksh)) * 0.45);
        let d_knob = length(lp - vec2<f32>(knob_x, 0.0)) - 0.245;
        let k_mask = 1.0 - ramp(-px_aa, px_aa, d_knob);
        let k_col = mix(vec3<f32>(0.93, 0.96, 1.0), vec3<f32>(1.0), ramp(-0.24, 0.24, lp.y));
        col = mix(col, k_col, k_mask);
    } else if (k == 2) {
        col = mix(vec3<f32>(0.78, 0.85, 0.96), vec3<f32>(0.85, 0.90, 0.99), sheen);
        let thumb_x = mix(-0.275, 0.275, tog);
        let d_tsh = sd_round_box(lp - vec2<f32>(thumb_x + 0.015, -0.02), vec2<f32>(0.27, 0.24), 0.22);
        col = mix(col, col * 0.80, (1.0 - ramp(-px_s * 1.5, px_s * 2.0, d_tsh)) * 0.42);
        let d_th = sd_round_box(lp - vec2<f32>(thumb_x, 0.0), vec2<f32>(0.27, 0.24), 0.22);
        col = mix(col, vec3<f32>(0.99, 0.995, 1.0), 1.0 - ramp(-px_aa, px_aa, d_th));
        let d_l = length(lp - vec2<f32>(-0.275, 0.0)) - 0.062;
        let d_r = length(lp - vec2<f32>(0.275, 0.0)) - 0.062;
        let c_l = mix(vec3<f32>(0.0, 0.48, 1.0), vec3<f32>(0.44, 0.54, 0.74), tog);
        let c_r = mix(vec3<f32>(0.44, 0.54, 0.74), vec3<f32>(0.0, 0.48, 1.0), tog);
        col = mix(col, c_l, 1.0 - ramp(-px_aa, px_aa, d_l));
        col = mix(col, c_r, 1.0 - ramp(-px_aa, px_aa, d_r));
    } else {
        let on_bg = select(vec3<f32>(0.0, 0.48, 1.0), vec3<f32>(0.20, 0.78, 0.35), k == 4);
        let off_bg = mix(vec3<f32>(0.88, 0.93, 0.99), vec3<f32>(0.97, 0.99, 1.0), sheen);
        col = mix(off_bg, on_bg * (0.92 + 0.12 * sheen), tog);
        let d_ring = abs(length(lp) - 0.125) - 0.024;
        let d_chk = sd_check(lp, 0.30) - 0.032;
        col = mix(col, vec3<f32>(0.50, 0.62, 0.85), (1.0 - ramp(-px_aa, px_aa, d_ring)) * (1.0 - tog));
        col = mix(col, vec3<f32>(1.0), (1.0 - ramp(-px_aa, px_aa, d_chk)) * tog);
    }

    let rim = (1.0 - ramp(0.0, px_s * 1.8, abs(d_box + px_s * 0.8))) * (0.35 + 0.55 * sheen);
    col = mix(col, vec3<f32>(1.0), rim * 0.65);
    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)) * mask, mask);
}

fn render_m3_block(k: i32, lp: vec2<f32>, bh: vec2<f32>, tog: f32, px_aa: f32, px_s: f32) -> vec4<f32> {
    var rad = 0.24;
    if (k >= 3) {
        rad = mix(0.14, 0.31, tog);
    } else if (k == 0 || k == 1) {
        rad = 0.31;
    }
    let d_box = sd_round_box(lp, bh * 0.95, rad);
    let mask = 1.0 - ramp(-px_aa, px_aa, d_box);
    if (mask <= 0.001) {
        return vec4<f32>(0.0);
    }

    var col = vec3<f32>(0.86, 0.89, 1.0);
    if (k == 0) {
        col = mix(vec3<f32>(0.86, 0.89, 1.0), vec3<f32>(0.80, 0.85, 1.0), tog);
        let d_pill = sd_round_box(lp - vec2<f32>(-0.42, 0.0), vec2<f32>(0.68, 0.10), 0.10);
        col = mix(col, mix(vec3<f32>(0.65, 0.72, 0.93), vec3<f32>(0.24, 0.38, 0.90), tog), 1.0 - ramp(-px_aa, px_aa, d_pill));
        let sw_p = lp - vec2<f32>(0.84, 0.0);
        let d_sw = sd_round_box(sw_p, vec2<f32>(0.32, 0.185), 0.185);
        let in_sw = 1.0 - ramp(-px_aa, px_aa, d_sw);
        let sw_bg = mix(vec3<f32>(0.89, 0.91, 0.97), vec3<f32>(0.26, 0.39, 0.92), tog);
        col = mix(col, sw_bg, in_sw);
        let sw_out = (1.0 - ramp(0.0, px_s * 1.9, abs(d_sw + 0.015))) * (1.0 - tog);
        col = mix(col, vec3<f32>(0.42, 0.48, 0.68), sw_out);
        let kx = mix(-0.13, 0.13, tog);
        let kr = mix(0.095, 0.145, tog);
        let d_k = length(sw_p - vec2<f32>(kx, 0.0)) - kr;
        let kcol = mix(vec3<f32>(0.42, 0.48, 0.68), vec3<f32>(1.0), tog);
        col = mix(col, kcol, 1.0 - ramp(-px_aa, px_aa, d_k));
    } else if (k == 1) {
        col = mix(vec3<f32>(0.88, 0.90, 0.98), vec3<f32>(0.26, 0.39, 0.92), tog);
        let outline = (1.0 - ramp(0.0, px_s * 2.2, abs(d_box + 0.024))) * (1.0 - tog);
        col = mix(col, vec3<f32>(0.42, 0.48, 0.68), outline);
        let kx = mix(-0.26, 0.26, tog);
        let kr = mix(0.145, 0.235, tog);
        let d_k = length(lp - vec2<f32>(kx, 0.0)) - kr;
        let kcol = mix(vec3<f32>(0.42, 0.48, 0.68), vec3<f32>(1.0), tog);
        col = mix(col, kcol, 1.0 - ramp(-px_aa, px_aa, d_k));
        let d_chk = sd_check(lp - vec2<f32>(kx, 0.0), 0.25) - 0.026;
        col = mix(col, vec3<f32>(0.20, 0.33, 0.85), (1.0 - ramp(-px_aa, px_aa, d_chk)) * tog);
    } else if (k == 2) {
        col = vec3<f32>(0.85, 0.89, 1.0);
        let outline = 1.0 - ramp(0.0, px_s * 1.7, abs(d_box + 0.015));
        col = mix(col, vec3<f32>(0.50, 0.59, 0.84), outline * 0.8);
        let tx = mix(-0.27, 0.27, tog);
        let d_seg = sd_round_box(lp - vec2<f32>(tx, 0.0), vec2<f32>(0.29, 0.26), 0.22);
        col = mix(col, vec3<f32>(0.26, 0.39, 0.92), 1.0 - ramp(-px_aa, px_aa, d_seg));
        let d_chk = sd_check(lp - vec2<f32>(tx, 0.0), 0.24) - 0.025;
        col = mix(col, vec3<f32>(1.0), 1.0 - ramp(-px_aa, px_aa, d_chk));
    } else {
        let off_c = vec3<f32>(0.85, 0.89, 1.0);
        let on_c = select(vec3<f32>(0.26, 0.39, 0.92), vec3<f32>(0.42, 0.28, 0.92), k == 4);
        col = mix(off_c, on_c, tog);
        let d_plus_h = sd_round_box(lp, vec2<f32>(0.12, 0.026), 0.02);
        let d_plus_v = sd_round_box(lp, vec2<f32>(0.026, 0.12), 0.02);
        let d_plus = min(d_plus_h, d_plus_v);
        let d_chk = sd_check(lp, 0.28) - 0.030;
        col = mix(col, vec3<f32>(0.22, 0.33, 0.78), (1.0 - ramp(-px_aa, px_aa, d_plus)) * (1.0 - tog));
        col = mix(col, vec3<f32>(1.0), (1.0 - ramp(-px_aa, px_aa, d_chk)) * tog);
    }

    // Live radial Material 3 ink-ripple shockwave in true Blender world XY clipped to this block.
    let rip_k = i32(round(u.uToggle1.z));
    let rip_age = u.uToggle1.w;
    if (rip_k == k && rip_age > 0.001 && rip_age < 0.999) {
        let orig = u.uPress1.zw * bh;
        let r_cur = rip_age * (length(bh) * 1.65);
        let d_rip = length(lp - orig) - r_cur;
        let fill_rip = (1.0 - ramp(-px_s * 1.5, px_s * 1.5, d_rip)) * (1.0 - rip_age) * 0.42;
        let edge_rip = (1.0 - ramp(0.0, px_s * 4.0, abs(d_rip))) * (1.0 - rip_age) * 0.55;
        let rip_col = mix(vec3<f32>(0.25, 0.42, 0.98), vec3<f32>(1.0), tog * 0.75);
        col = mix(col, rip_col, clamp(fill_rip + edge_rip, 0.0, 0.72));
    }
    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)) * mask, mask);
}

fn render_fluent_block(
    k: i32,
    lp: vec2<f32>,
    world_p: vec2<f32>,
    bh: vec2<f32>,
    tog: f32,
    px_aa: f32,
    px_s: f32,
) -> vec4<f32> {
    let d_box = sd_round_box(lp, bh * 0.96, 0.065);
    let mask = 1.0 - ramp(-px_aa, px_aa, d_box);
    if (mask <= 0.001) {
        return vec4<f32>(0.0);
    }

    let acrylic_off = vec3<f32>(0.93, 0.95, 0.99);
    let fluent_blue = vec3<f32>(0.0, 0.47, 0.83);
    var col = acrylic_off;

    if (k == 0) {
        col = mix(acrylic_off, vec3<f32>(0.88, 0.93, 1.0), tog * 0.6);
        let d_acc = sd_round_box(lp - vec2<f32>(0.0, -bh.y + 0.055), vec2<f32>(mix(0.35, 1.15, tog), 0.032), 0.02);
        col = mix(col, fluent_blue, 1.0 - ramp(-px_aa, px_aa, d_acc));
        let sp = lp - vec2<f32>(0.88, 0.03);
        let d_sw = sd_round_box(sp, vec2<f32>(0.28, 0.14), 0.14);
        let in_sw = 1.0 - ramp(-px_aa, px_aa, d_sw);
        col = mix(col, mix(vec3<f32>(0.96, 0.97, 1.0), fluent_blue, tog), in_sw);
        col = mix(col, vec3<f32>(0.36, 0.42, 0.54), (1.0 - ramp(0.0, px_s * 1.7, abs(d_sw + 0.01))) * (1.0 - tog));
        let kx = mix(-0.12, 0.12, tog);
        let d_k = length(sp - vec2<f32>(kx, 0.0)) - 0.088;
        col = mix(col, mix(vec3<f32>(0.34, 0.40, 0.52), vec3<f32>(1.0), tog), 1.0 - ramp(-px_aa, px_aa, d_k));
    } else if (k == 1) {
        col = mix(acrylic_off, vec3<f32>(0.89, 0.94, 1.0), tog * 0.5);
        let d_sw = sd_round_box(lp, vec2<f32>(0.38, 0.175), 0.175);
        col = mix(col, mix(vec3<f32>(0.96, 0.98, 1.0), fluent_blue, tog), 1.0 - ramp(-px_aa, px_aa, d_sw));
        col = mix(col, vec3<f32>(0.35, 0.42, 0.55), (1.0 - ramp(0.0, px_s * 1.7, abs(d_sw + 0.012))) * (1.0 - tog));
        let kx = mix(-0.18, 0.18, tog);
        let d_k = length(lp - vec2<f32>(kx, 0.0)) - 0.115;
        col = mix(col, mix(vec3<f32>(0.32, 0.39, 0.52), vec3<f32>(1.0), tog), 1.0 - ramp(-px_aa, px_aa, d_k));
    } else if (k == 2) {
        col = acrylic_off;
        let d_tr = sd_round_box(lp, vec2<f32>(0.42, 0.036), 0.03);
        let kx = mix(-0.32, 0.32, tog);
        let fill_x = step(lp.x, kx);
        col = mix(col, mix(vec3<f32>(0.68, 0.75, 0.86), fluent_blue, fill_x), 1.0 - ramp(-px_aa, px_aa, d_tr));
        let d_ko = length(lp - vec2<f32>(kx, 0.0)) - 0.135;
        let d_ki = length(lp - vec2<f32>(kx, 0.0)) - 0.075;
        col = mix(col, vec3<f32>(1.0), 1.0 - ramp(-px_aa, px_aa, d_ko));
        col = mix(col, fluent_blue, 1.0 - ramp(-px_aa, px_aa, d_ki));
    } else {
        col = mix(acrylic_off, fluent_blue, tog);
        let d_chk = sd_check(lp, 0.28) - 0.028;
        let d_bar = sd_round_box(lp - vec2<f32>(0.0, -0.17), vec2<f32>(0.16, 0.03), 0.02);
        col = mix(col, vec3<f32>(0.55, 0.64, 0.80), (1.0 - ramp(-px_aa, px_aa, d_bar)) * (1.0 - tog));
        col = mix(col, vec3<f32>(1.0), (1.0 - ramp(-px_aa, px_aa, d_chk)) * tog);
    }

    let border = 1.0 - ramp(0.0, px_s * 1.5, abs(d_box + px_s * 0.7));
    let bot_edge = ramp(-bh.y + 0.12, -bh.y, lp.y);
    col = mix(col, vec3<f32>(0.42, 0.52, 0.72), border * (0.45 + 0.35 * bot_edge));

    // Signature Windows Fluent 1px cursor-tracking Reveal Highlight border!
    let d_ptr = length(world_p - u.uLens.zw);
    let reveal = exp(-(d_ptr * d_ptr) / 0.90) * (0.35 + 0.65 * u.uPulse1.z);
    let reveal_rim = 1.0 - ramp(0.0, px_s * 2.0, abs(d_box + px_s * 0.8));
    col = mix(col, vec3<f32>(0.78, 0.96, 1.0), reveal_rim * reveal * 0.95);
    col = mix(col, vec3<f32>(1.0), exp(-(d_ptr * d_ptr) / 0.55) * reveal * 0.15);

    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)) * mask, mask);
}

fn render_taffy_block(
    k: i32,
    lp: vec2<f32>,
    bh: vec2<f32>,
    tog: f32,
    pulse_age: f32,
    px_aa: f32,
    px_s: f32,
) -> vec4<f32> {
    let d_box = sd_round_box(lp, bh * 0.98, 0.03);
    let mask = 1.0 - ramp(-px_aa, px_aa, d_box);
    let dirty_halo = select(
        0.0,
        (1.0 - ramp(0.0, px_s * 4.0, abs(d_box - 0.05))) * pow(1.0 - pulse_age, 1.35),
        pulse_age > 0.001 && pulse_age < 0.999
    );
    if (mask <= 0.001 && dirty_halo <= 0.002) {
        return vec4<f32>(0.0);
    }

    let cyan = vec3<f32>(0.24, 0.91, 1.0);
    let bright = vec3<f32>(0.80, 0.99, 1.0);
    var col = mix(vec3<f32>(0.07, 0.16, 0.45), vec3<f32>(0.10, 0.34, 0.72), tog);
    let hatch = step(0.5, fract((lp.x + lp.y) * 5.5)) * tog * 0.14;
    col = mix(col, cyan, hatch);

    let d_pad = sd_round_box(lp, max(bh - vec2<f32>(0.09, 0.09), vec2<f32>(0.05, 0.05)), 0.015);
    let dash = step(0.45, fract((lp.x + lp.y) * 4.2));
    let pad_line = (1.0 - ramp(0.0, px_s * 1.25, abs(d_pad))) * dash;
    col = mix(col, cyan, pad_line * 0.55);

    let d_ch = min(
        sd_segment(lp, vec2<f32>(-0.10, 0.0), vec2<f32>(0.10, 0.0)),
        sd_segment(lp, vec2<f32>(0.0, -0.10), vec2<f32>(0.0, 0.10))
    );
    col = mix(col, bright, (1.0 - ramp(0.0, px_s * 1.3, d_ch)) * 0.75);
    if (tog > 0.02) {
        let d_bar = sd_round_box(lp - vec2<f32>(0.0, -bh.y + 0.06), vec2<f32>((bh.x - 0.10) * tog, 0.022), 0.01);
        col = mix(col, bright, 1.0 - ramp(-px_aa, px_aa, d_bar));
    }

    let border = 1.0 - ramp(0.0, px_s * 1.7, abs(d_box + px_s * 0.7));
    col = mix(col, mix(cyan, bright, tog * 0.5), border * 0.96);

    let dirty_fill = select(
        0.0,
        pow(1.0 - pulse_age, 1.6) * 0.48,
        pulse_age > 0.001 && pulse_age < 0.999
    );
    col = mix(col, bright, dirty_fill);

    // Strictly valid premultiplied RGBA (`rgb <= a`) across Skia and WebGL2 SrcOver compositing.
    let a = mask * 0.94;
    var out = vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)) * a, a);
    if (dirty_halo > 0.002) {
        out = over(out, bright, dirty_halo * 0.90);
    }
    return out;
}

// ============================================================================
// PASS 1: Bare porcelain active glaze + top-deck signal launch ring + floating
//         crystal cast shadow + refractive Polarizing Platform Lens.
// ============================================================================
fn render_top_lens(uv: vec2<f32>, px_aa: f32, px_s: f32) -> vec4<f32> {
    let lens_alpha = u.uMode.y;
    let lens_lift = u.uMode.z;
    let hover_glint = u.uMode.w;
    let lens_c = u.uLens.xy;

    let p_lens_plane = uv_to_world(uv, 1.18);
    let lp_lens = p_lens_plane - lens_c;
    let d_lens = sd_round_box(lp_lens, LENS_HALF, LENS_RAD);
    let in_lens = (1.0 - ramp(-px_aa * 1.1, px_aa * 1.1, d_lens)) * lens_alpha;

    var out = vec4<f32>(0.0);

    // 1. Soft directional shadow cast by the lifted crystal lens onto the cobalt deck & porcelain blocks.
    let p_deck_flat = uv_to_world(uv, 0.98);
    let d_deck = sd_round_box(p_deck_flat, vec2<f32>(1.99, 1.99), 0.74);
    let on_deck = 1.0 - ramp(-px_aa * 1.5, px_aa * 1.5, d_deck);
    if (on_deck > 0.002 && lens_alpha > 0.004 && in_lens < 0.999) {
        let sh_shift = vec2<f32>(0.17, 0.14) * (0.4 + 0.6 * lens_lift);
        let d_sh = sd_round_box(p_deck_flat - (lens_c + sh_shift), LENS_HALF * 0.99, LENS_RAD);
        let sh_a = (1.0 - ramp(-0.08, 0.24, d_sh)) * on_deck * lens_alpha * 0.34 * (1.0 - in_lens);
        if (sh_a > 0.002) {
            out = over(out, vec3<f32>(0.03, 0.09, 0.36), sh_a);
        }
    }

    // 2. Subtle bare-porcelain active indicator + top-deck socket launch pulse on un-polarized blocks.
    if (in_lens < 0.999) {
        for (var k = 0; k < 6; k = k + 1) {
            let tog = blk_toggle(k);
            let pul = blk_pulse(k);
            if (tog <= 0.005 && pul <= 0.005) {
                continue;
            }
            let z_k = 1.007 - blk_press(k) * 0.14;
            let p_k = uv_to_world(uv, z_k) - blk_center(k);
            let bh = blk_half(k);
            let d_b = sd_round_box(p_k, bh * 0.90, 0.16);
            let in_b = (1.0 - ramp(-px_aa, px_aa, d_b)) * (1.0 - in_lens);
            if (in_b > 0.002 && tog > 0.005) {
                let d_ind = sd_round_box(p_k, vec2<f32>(bh.x * 0.56, 0.068), 0.065);
                let in_ind = 1.0 - ramp(-px_aa, px_aa, d_ind);
                let glow = (1.0 - ramp(0.0, 0.16, d_ind)) * 0.24;
                out = over(out, vec3<f32>(0.10, 0.34, 0.98), (in_ind * 0.72 + glow) * tog * in_b);
            }
            if (pul > 0.002 && pul < 0.65) {
                let pf = pow(1.0 - pul / 0.65, 1.5);
                let d_rim = 1.0 - ramp(0.0, px_s * 2.8, abs(d_b - 0.04));
                out = over(out, vec3<f32>(0.48, 0.92, 1.0), d_rim * pf * 0.88 * (1.0 - in_lens));
            }
        }
    }

    // 3. Inside the Polarizing Crystal Lens aperture (`in_lens > 0`).
    if (in_lens > 0.002) {
        let w = u.uWeights;
        let bevel_t = 1.0 - ramp(-0.18, -0.01, d_lens);
        let grad_dir = normalize(lp_lens + vec2<f32>(0.0001, 0.0001));
        let refr_shift = grad_dir * (1.0 - bevel_t) * 0.045;

        let bg_ios   = vec3<f32>(0.10, 0.30, 0.90);
        let bg_m3    = vec3<f32>(0.11, 0.21, 0.68);
        let bg_win   = vec3<f32>(0.09, 0.17, 0.44);
        let bg_taffy = vec3<f32>(0.04, 0.10, 0.34);
        var glass_col = bg_ios * w.x + bg_m3 * w.y + bg_win * w.z + bg_taffy * w.w;

        let p_sub = uv_to_world(uv, 0.93) + refr_shift;
        let in_sub_deck = 1.0 - ramp(-px_aa * 2.0, px_aa * 2.0, sd_round_box(p_sub, vec2<f32>(1.96, 1.96), 0.72));
        glass_col = mix(vec3<f32>(0.58, 0.74, 1.0), glass_col, in_sub_deck);
        let sub_alpha = mix(0.46, 0.97, in_sub_deck);

        if (w.w > 0.01 && in_sub_deck > 0.01) {
            let g = abs(fract(p_sub * 2.2 + 0.5) - 0.5) / 2.2;
            let grid_l = 1.0 - ramp(0.0, px_s * 1.15, min(g.x, g.y));
            glass_col = mix(glass_col, vec3<f32>(0.24, 0.91, 1.0), grid_l * 0.22 * w.w);
            let d_row = min(abs(p_sub.y - 0.444), abs(p_sub.y + 0.444));
            let row_dash = step(0.5, fract(p_sub.x * 4.5));
            let row_l = (1.0 - ramp(0.0, px_s * 1.2, d_row)) * row_dash * step(abs(p_sub.x), 1.38);
            glass_col = mix(glass_col, vec3<f32>(0.24, 0.91, 1.0), row_l * 0.38 * w.w);
        }

        var lens_col = vec4<f32>(glass_col * sub_alpha, sub_alpha);

        for (var k = 0; k < 6; k = k + 1) {
            let z_k = 1.007 - blk_press(k) * 0.14;
            let wp = uv_to_world(uv, z_k) + refr_shift;
            let bc = blk_center(k);
            let bh = blk_half(k);
            let lp = wp - bc;
            if (abs(lp.x) > bh.x + 0.18 || abs(lp.y) > bh.y + 0.18) {
                continue;
            }
            let tog = blk_toggle(k);
            let pul = blk_pulse(k);

            let d_bsh = sd_round_box(lp - vec2<f32>(0.04, -0.05), bh * 0.97, 0.18);
            let bsh_a = (1.0 - ramp(-0.04, 0.08, d_bsh)) * 0.32 * (1.0 - w.w * 0.7);
            if (bsh_a > 0.002) {
                lens_col = over(lens_col, vec3<f32>(0.02, 0.06, 0.24), bsh_a);
            }

            var b_out = vec4<f32>(0.0);
            if (w.x > 0.005) {
                b_out = b_out + render_ios_block(k, lp, bh, tog, px_aa, px_s) * w.x;
            }
            if (w.y > 0.005) {
                b_out = b_out + render_m3_block(k, lp, bh, tog, px_aa, px_s) * w.y;
            }
            if (w.z > 0.005) {
                b_out = b_out + render_fluent_block(k, lp, wp, bh, tog, px_aa, px_s) * w.z;
            }
            if (w.w > 0.005) {
                b_out = b_out + render_taffy_block(k, lp, bh, tog, pul, px_aa, px_s) * w.w;
            }
            if (b_out.a > 0.001) {
                let clamped_a = clamp(b_out.a, 0.0, 1.0);
                let clamped_rgb = min(b_out.rgb, vec3<f32>(clamped_a));
                lens_col = vec4<f32>(clamped_rgb, clamped_a) + lens_col * (1.0 - clamped_a);
            }
        }

        // Crystal glass optics: diagonal studio glare + Z-aligned cursor specular + hover shimmer.
        let diag = dot(lp_lens, vec2<f32>(0.72, 0.69));
        let glare = exp(-pow((diag + 0.52) * 1.45, 2.0)) * (0.14 + 0.06 * hover_glint);
        let p_block_plane = uv_to_world(uv, 1.007);
        let d_ptr_l = length(p_block_plane - u.uLens.zw);
        let ptr_spec = exp(-(d_ptr_l * d_ptr_l) / 0.72) * 0.14 * u.uPulse1.z;
        lens_col = over(lens_col, vec3<f32>(0.90, 0.96, 1.0), glare + ptr_spec);

        let rim_tint =
            vec3<f32>(0.64, 0.96, 0.88) * w.x +
            vec3<f32>(0.78, 0.80, 1.00) * w.y +
            vec3<f32>(0.84, 0.95, 1.00) * w.z +
            vec3<f32>(0.36, 0.95, 1.00) * w.w;

        let prism_c = 1.0 - ramp(0.0, px_s * 2.4, abs(d_lens + 0.032));
        let prism_w = 1.0 - ramp(0.0, px_s * 2.4, abs(d_lens + 0.058));
        lens_col = over(lens_col, vec3<f32>(0.42, 0.92, 1.0), prism_c * 0.45);
        lens_col = over(lens_col, vec3<f32>(0.96, 0.76, 1.0), prism_w * 0.28);

        let outer_lip = 1.0 - ramp(0.0, px_s * 2.1, abs(d_lens + 0.014));
        let inner_ring = 1.0 - ramp(0.0, px_s * 1.7, abs(d_lens + 0.095));
        let top_bias = ramp(-LENS_HALF.y, LENS_HALF.y, lp_lens.y);
        lens_col = over(lens_col, rim_tint, inner_ring * (0.42 + 0.32 * top_bias));
        lens_col = over(lens_col, vec3<f32>(0.94, 0.98, 1.0), outer_lip * (0.72 + 0.28 * top_bias));

        let ca = abs(lp_lens) - (LENS_HALF - vec2<f32>(0.24, 0.22));
        let tick_h = sd_segment(ca, vec2<f32>(-0.10, 0.0), vec2<f32>(0.02, 0.0));
        let tick_v = sd_segment(ca, vec2<f32>(0.0, -0.10), vec2<f32>(0.0, 0.02));
        let fid = 1.0 - ramp(0.0, px_s * 1.2, min(tick_h, tick_v));
        lens_col = over(lens_col, vec3<f32>(0.92, 0.98, 1.0), fid * 0.42);

        let premul = lens_col * in_lens;
        let pa = clamp(premul.a, 0.0, 1.0);
        out = vec4<f32>(min(premul.rgb, vec3<f32>(pa)), pa) + out * (1.0 - pa);
    }

    return out;
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let res = max(u.iResolution, vec2<f32>(1.0));
    let uv = pos.xy / res;
    let px_uv = 1.0 / res.x;
    let px_aa = 7.2 / res.x;
    let px_s = px_aa * max(u.iScale, 1.0);

    if (u.uMode.x < 0.5) {
        return render_bottom_pulse(uv, px_uv, px_aa, px_s);
    }
    return render_top_lens(uv, px_aa, px_s);
}
