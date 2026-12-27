// NativeView Polarizing Platform Lens + Vertical Signal Pulse shader.
//
// Mapped 1:1 to Blender's exact ORTHO camera in `site/artwork/covers.py` (`native()`):
//   eye = (5.3, -8.9, 7.8), focus = (0, 0, 0.03), ortho_scale = 6.46
//
// Rendered in two strictly Z-ordered passes controlled by `uMode.x`:
//   - Pass 0 (strictly BETWEEN `nv-bottom` and `nv-top-deck`, mounted only while a pulse runs):
//     vertical cobalt-cyan fiber-optic beam descending along -Z onto ONLY the tapped block's
//     indigo circuit pad + routed micro-trace & glowing edge prism on the visible bottom rim.
//   - Pass 1 (strictly ON TOP of `nv-top-deck` & `nv-blk-0..5`, mounted only while engaged/active):
//     bare-porcelain active indicator + floating crystal cast shadow + beveled refractive
//     polarizing glass plate splitting any straddled control live into iOS Cupertino (NW),
//     Material 3 + Ink-Ripple (NE), Windows Fluent + Reveal border (SW), or Taffy Wireframe (SE).

struct Uniforms {
    iResolution: vec2<f32>,
    // .x = pass (0.0 = bottom pulse, 1.0 = top lens), .y = lens_alpha (0..1),
    // .z = lens_lift (0..1), .w = hover_glint (0..1)
    uMode: vec4<f32>,
    // .xy = lens center in Blender world XY, .zw = pointer in Blender world XY (top deck)
    uLens: vec4<f32>,
    // Normalized optical polarization weights: (iOS NW, Material3 NE, Fluent SW, Taffy SE)
    uWeights: vec4<f32>,
    // Smooth toggle states (0..1) for blocks 0..3
    uToggle0: vec4<f32>,
    // .xy = smooth toggle states for blocks 4..5, .z = ripple block (0..5, <0 none), .w = ripple age (0..1)
    uToggle1: vec4<f32>,
    // Press travel (0..1) for blocks 0..3
    uPress0: vec4<f32>,
    // .xy = press travel for blocks 4..5, .zw = ripple local origin inside block in [-1..1]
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
fn render_bottom_pulse(uv: vec2<f32>, px_uv: f32, px_w: f32) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    let p_bot = uv_to_world(uv, -0.856);
    let d_plate = sd_round_box(p_bot, vec2<f32>(1.96, 1.96), 0.72);
    let in_plate = 1.0 - ramp(-px_w, px_w, d_plate);

    for (var k = 0; k < 6; k = k + 1) {
        let age = blk_pulse(k);
        if (age <= 0.001 || age >= 0.999) {
            continue;
        }
        let bc = blk_center(k);
        let bh = blk_half(k);

        // 1. Vertical optical beam shooting straight down -Z from top deck (0.93) to indigo (-0.856).
        let top_uv = world_to_uv(bc, 0.93);
        let bot_uv = world_to_uv(bc, -0.856);
        let beam_fade = ramp(0.0, 0.06, age) * (1.0 - ramp(0.32, 0.72, age));
        if (beam_fade > 0.002) {
            let head_t = ramp(0.0, 0.24, age);
            let tail_t = ramp(0.14, 0.62, age);
            let seg_a = mix(top_uv, bot_uv, tail_t);
            let seg_b = mix(top_uv, bot_uv, head_t);
            let d_beam = sd_segment(uv, seg_a, seg_b);
            let core = exp(-(d_beam * d_beam) / max(px_uv * px_uv * 9.0, 0.000001));
            let halo = exp(-d_beam / max(px_uv * 11.0, 0.001));
            out = over(out, vec3<f32>(0.24, 0.54, 1.0), halo * beam_fade * 0.45);
            out = over(out, vec3<f32>(0.68, 0.96, 1.0), core * beam_fade * 0.95);
        }

        // 2. Indigo node pad illumination + routed edge-prism trace on the bottom plate.
        if (in_plate > 0.002) {
            let hit = ramp(0.10, 0.24, age) * pow(1.0 - age, 1.25);
            if (hit > 0.002) {
                let d_pad = sd_round_box(p_bot - bc, bh * 0.96, 0.18);
                let pad_fill = 1.0 - ramp(-px_w, px_w, d_pad);
                let pad_rim = 1.0 - ramp(0.0, px_w * 3.2, abs(d_pad));
                let ring_r = age * 0.78;
                let ring = (1.0 - ramp(0.0, px_w * 4.5, abs(d_pad - ring_r))) * (1.0 - age);
                out = over(out, vec3<f32>(0.20, 0.62, 1.0), pad_fill * hit * 0.52 * in_plate);
                out = over(out, vec3<f32>(0.55, 0.95, 1.0), (pad_rim * 0.92 + ring * 0.65) * hit * in_plate);

                // Dedicated micro-trace routing this specific node cleanly out to the exposed
                // front/right rim of the indigo plate so even back-row blocks visibly pulse!
                var rim_pt = vec2<f32>(bc.x, -1.86);
                var elbow = vec2<f32>(bc.x, -1.35);
                if (k == 0) {
                    rim_pt = vec2<f32>(1.86, 0.45);
                    elbow = vec2<f32>(1.45, 0.88);
                } else if (k == 1) {
                    rim_pt = vec2<f32>(-1.35, -1.86);
                    elbow = vec2<f32>(-1.35, -0.35);
                } else if (k == 2) {
                    rim_pt = vec2<f32>(1.86, -0.45);
                    elbow = vec2<f32>(1.42, 0.0);
                }
                let d_tr = min(sd_segment(p_bot, bc, elbow), sd_segment(p_bot, elbow, rim_pt));
                let trace_glow = (1.0 - ramp(0.0, px_w * 2.4, d_tr)) * hit * 0.78;
                let d_node = length(p_bot - rim_pt);
                let rim_flare = exp(-d_node * d_node / 0.032) * hit * 0.95;
                let rim_core = (1.0 - ramp(0.04, 0.11, d_node)) * hit;
                out = over(out, vec3<f32>(0.30, 0.84, 1.0), (trace_glow + rim_flare * 0.7) * in_plate);
                out = over(out, vec3<f32>(0.84, 0.99, 1.0), rim_core * in_plate);
            }
        }
    }
    return out;
}

// ============================================================================
// Platform-specific native block renderers (all in local block coordinates `lp`
// where `bh` is half-size, `tog` in [0..1] is toggle state, `px` is 1px world).
// ============================================================================

fn render_ios_block(k: i32, lp: vec2<f32>, bh: vec2<f32>, tog: f32, px: f32) -> vec4<f32> {
    // iOS Cupertino / Liquid Glass: frosted pill geometry, emerald #34C759 capsule switches,
    // crisp Apple Blue #007AFF active squircles with pure SDF checkmark.
    var col = vec3<f32>(0.93, 0.96, 1.0);
    let rad = select(0.21, 0.30, k == 0 || k == 1 || k == 2);
    let d_box = sd_round_box(lp, bh * 0.96, rad);
    let mask = 1.0 - ramp(-px, px, d_box);
    if (mask <= 0.001) {
        return vec4<f32>(0.0);
    }

    // Subtle Liquid Glass top-to-bottom specular gradient
    let sheen = ramp(-bh.y, bh.y, lp.y);
    if (k == 0) {
        // Wide Liquid Glass toolbar + right-aligned Cupertino emerald capsule switch
        col = mix(vec3<f32>(0.87, 0.92, 0.99), vec3<f32>(0.97, 0.99, 1.0), sheen);
        // Left frosted pill groove
        let d_bar = sd_round_box(lp - vec2<f32>(-0.34, 0.0), vec2<f32>(0.76, 0.12), 0.12);
        let in_bar = 1.0 - ramp(-px, px, d_bar);
        let bar_col = mix(vec3<f32>(0.77, 0.84, 0.96), vec3<f32>(0.18, 0.56, 1.0), tog * 0.72);
        col = mix(col, bar_col, in_bar);
        // Right Cupertino capsule switch
        let sw_p = lp - vec2<f32>(0.86, 0.0);
        let d_sw = sd_round_box(sw_p, vec2<f32>(0.31, 0.18), 0.18);
        let in_sw = 1.0 - ramp(-px, px, d_sw);
        let sw_bg = mix(vec3<f32>(0.75, 0.79, 0.87), vec3<f32>(0.20, 0.78, 0.35), tog);
        col = mix(col, sw_bg, in_sw);
        let knob_x = mix(-0.13, 0.13, tog);
        let d_knob = length(sw_p - vec2<f32>(knob_x, 0.0)) - 0.145;
        let d_ksh = length(sw_p - vec2<f32>(knob_x + 0.02, -0.025)) - 0.145;
        col = mix(col, col * 0.76, (1.0 - ramp(-px * 2.0, px * 2.5, d_ksh)) * in_sw * 0.45);
        col = mix(col, vec3<f32>(1.0), 1.0 - ramp(-px, px, d_knob));
    } else if (k == 1) {
        // Full iconic Cupertino green capsule switch
        let sw_bg = mix(vec3<f32>(0.79, 0.84, 0.92), vec3<f32>(0.20, 0.78, 0.35), tog);
        col = sw_bg * (0.94 + 0.08 * sheen);
        let knob_x = mix(-0.27, 0.27, tog);
        let d_ksh = length(lp - vec2<f32>(knob_x + 0.025, -0.03)) - 0.245;
        col = mix(col, col * 0.72, (1.0 - ramp(-px * 2.0, px * 3.0, d_ksh)) * 0.45);
        let d_knob = length(lp - vec2<f32>(knob_x, 0.0)) - 0.245;
        let k_mask = 1.0 - ramp(-px, px, d_knob);
        let k_col = mix(vec3<f32>(0.93, 0.96, 1.0), vec3<f32>(1.0), ramp(-0.24, 0.24, lp.y));
        col = mix(col, k_col, k_mask);
    } else if (k == 2) {
        // iOS Frosted Segmented Control with sliding white pill thumb
        col = mix(vec3<f32>(0.78, 0.85, 0.96), vec3<f32>(0.85, 0.90, 0.99), sheen);
        let thumb_x = mix(-0.275, 0.275, tog);
        let d_tsh = sd_round_box(lp - vec2<f32>(thumb_x + 0.015, -0.02), vec2<f32>(0.27, 0.24), 0.22);
        col = mix(col, col * 0.80, (1.0 - ramp(-px * 2.0, px * 2.5, d_tsh)) * 0.42);
        let d_th = sd_round_box(lp - vec2<f32>(thumb_x, 0.0), vec2<f32>(0.27, 0.24), 0.22);
        col = mix(col, vec3<f32>(0.99, 0.995, 1.0), 1.0 - ramp(-px, px, d_th));
        // Clean left & right segment indicator dots (zero text)
        let d_l = length(lp - vec2<f32>(-0.275, 0.0)) - 0.062;
        let d_r = length(lp - vec2<f32>(0.275, 0.0)) - 0.062;
        let c_l = mix(vec3<f32>(0.0, 0.48, 1.0), vec3<f32>(0.44, 0.54, 0.74), tog);
        let c_r = mix(vec3<f32>(0.44, 0.54, 0.74), vec3<f32>(0.0, 0.48, 1.0), tog);
        col = mix(col, c_l, 1.0 - ramp(-px, px, d_l));
        col = mix(col, c_r, 1.0 - ramp(-px, px, d_r));
    } else {
        // iOS Liquid Glass Squircle action buttons (vibrant #007AFF / #34C759 when on + SDF check)
        let on_bg = select(vec3<f32>(0.0, 0.48, 1.0), vec3<f32>(0.20, 0.78, 0.35), k == 4);
        let off_bg = mix(vec3<f32>(0.88, 0.93, 0.99), vec3<f32>(0.97, 0.99, 1.0), sheen);
        col = mix(off_bg, on_bg * (0.92 + 0.12 * sheen), tog);
        let d_ring = abs(length(lp) - 0.125) - 0.024;
        let d_chk = sd_check(lp, 0.30) - 0.032;
        col = mix(col, vec3<f32>(0.50, 0.62, 0.85), (1.0 - ramp(-px, px, d_ring)) * (1.0 - tog));
        col = mix(col, vec3<f32>(1.0), (1.0 - ramp(-px, px, d_chk)) * tog);
    }

    // Crisp Liquid Glass inner top rim highlight
    let rim = (1.0 - ramp(0.0, px * 2.2, abs(d_box + px * 1.1))) * (0.35 + 0.55 * sheen);
    col = mix(col, vec3<f32>(1.0), rim * 0.65);
    return vec4<f32>(col * mask, mask);
}

fn render_m3_block(k: i32, lp: vec2<f32>, bh: vec2<f32>, tog: f32, px: f32) -> vec4<f32> {
    // Android Material 3 Expressive: tonal lavender-indigo containers, morphing-size thumb switch,
    // squircle-to-circle expressive FAB morph, and radial Material ink ripple!
    var rad = 0.24;
    if (k >= 3) {
        // M3 Expressive signature shape morph: squircle (0.14) -> circle (0.31) on toggle!
        rad = mix(0.14, 0.31, tog);
    } else if (k == 0 || k == 1) {
        rad = 0.31;
    }
    let d_box = sd_round_box(lp, bh * 0.95, rad);
    let mask = 1.0 - ramp(-px, px, d_box);
    if (mask <= 0.001) {
        return vec4<f32>(0.0);
    }

    var col = vec3<f32>(0.86, 0.89, 1.0);
    if (k == 0) {
        // M3 Tonal search/action bar + right morphing M3 switch
        col = mix(vec3<f32>(0.86, 0.89, 1.0), vec3<f32>(0.80, 0.85, 1.0), tog);
        let d_pill = sd_round_box(lp - vec2<f32>(-0.42, 0.0), vec2<f32>(0.68, 0.10), 0.10);
        col = mix(col, mix(vec3<f32>(0.65, 0.72, 0.93), vec3<f32>(0.24, 0.38, 0.90), tog), 1.0 - ramp(-px, px, d_pill));
        let sw_p = lp - vec2<f32>(0.84, 0.0);
        let d_sw = sd_round_box(sw_p, vec2<f32>(0.32, 0.185), 0.185);
        let in_sw = 1.0 - ramp(-px, px, d_sw);
        let sw_bg = mix(vec3<f32>(0.89, 0.91, 0.97), vec3<f32>(0.26, 0.39, 0.92), tog);
        col = mix(col, sw_bg, in_sw);
        let sw_out = (1.0 - ramp(0.0, px * 2.2, abs(d_sw + 0.015))) * (1.0 - tog);
        col = mix(col, vec3<f32>(0.42, 0.48, 0.68), sw_out);
        let kx = mix(-0.13, 0.13, tog);
        let kr = mix(0.095, 0.145, tog);
        let d_k = length(sw_p - vec2<f32>(kx, 0.0)) - kr;
        let kcol = mix(vec3<f32>(0.42, 0.48, 0.68), vec3<f32>(1.0), tog);
        col = mix(col, kcol, 1.0 - ramp(-px, px, d_k));
    } else if (k == 1) {
        // Signature Material 3 Morphing Switch: outlined off + small grey thumb -> filled indigo + big white thumb w/ check
        col = mix(vec3<f32>(0.88, 0.90, 0.98), vec3<f32>(0.26, 0.39, 0.92), tog);
        let outline = (1.0 - ramp(0.0, px * 2.8, abs(d_box + 0.025))) * (1.0 - tog);
        col = mix(col, vec3<f32>(0.42, 0.48, 0.68), outline);
        let kx = mix(-0.26, 0.26, tog);
        let kr = mix(0.145, 0.235, tog);
        let d_k = length(lp - vec2<f32>(kx, 0.0)) - kr;
        let kcol = mix(vec3<f32>(0.42, 0.48, 0.68), vec3<f32>(1.0), tog);
        col = mix(col, kcol, 1.0 - ramp(-px, px, d_k));
        let d_chk = sd_check(lp - vec2<f32>(kx, 0.0), 0.25) - 0.026;
        col = mix(col, vec3<f32>(0.20, 0.33, 0.85), (1.0 - ramp(-px, px, d_chk)) * tog);
    } else if (k == 2) {
        // Material 3 Tonal Segmented Pill
        col = vec3<f32>(0.85, 0.89, 1.0);
        let outline = 1.0 - ramp(0.0, px * 2.0, abs(d_box + 0.015));
        col = mix(col, vec3<f32>(0.50, 0.59, 0.84), outline * 0.8);
        let tx = mix(-0.27, 0.27, tog);
        let d_seg = sd_round_box(lp - vec2<f32>(tx, 0.0), vec2<f32>(0.29, 0.26), 0.22);
        col = mix(col, vec3<f32>(0.26, 0.39, 0.92), 1.0 - ramp(-px, px, d_seg));
        let d_chk = sd_check(lp - vec2<f32>(tx, 0.0), 0.24) - 0.025;
        col = mix(col, vec3<f32>(1.0), 1.0 - ramp(-px, px, d_chk));
    } else {
        // Material 3 Expressive FAB tile (squircle -> circle morph + deep tonal/filled contrast)
        let off_c = vec3<f32>(0.85, 0.89, 1.0);
        let on_c = select(vec3<f32>(0.26, 0.39, 0.92), vec3<f32>(0.42, 0.28, 0.92), k == 4);
        col = mix(off_c, on_c, tog);
        let d_plus_h = sd_round_box(lp, vec2<f32>(0.12, 0.026), 0.02);
        let d_plus_v = sd_round_box(lp, vec2<f32>(0.026, 0.12), 0.02);
        let d_plus = min(d_plus_h, d_plus_v);
        let d_chk = sd_check(lp, 0.28) - 0.030;
        col = mix(col, vec3<f32>(0.22, 0.33, 0.78), (1.0 - ramp(-px, px, d_plus)) * (1.0 - tog));
        col = mix(col, vec3<f32>(1.0), (1.0 - ramp(-px, px, d_chk)) * tog);
    }

    // Live radial Material 3 ink-ripple shockwave clipped strictly inside this block!
    let rip_k = i32(round(u.uToggle1.z));
    let rip_age = u.uToggle1.w;
    if (rip_k == k && rip_age > 0.001 && rip_age < 0.999) {
        let orig = u.uPress1.zw * bh;
        let r_cur = rip_age * (length(bh) * 1.65);
        let d_rip = length(lp - orig) - r_cur;
        let fill_rip = (1.0 - ramp(-px * 2.0, px * 2.0, d_rip)) * (1.0 - rip_age) * 0.42;
        let edge_rip = (1.0 - ramp(0.0, px * 5.0, abs(d_rip))) * (1.0 - rip_age) * 0.55;
        let rip_col = mix(vec3<f32>(0.25, 0.42, 0.98), vec3<f32>(1.0), tog * 0.75);
        col = mix(col, rip_col, clamp(fill_rip + edge_rip, 0.0, 0.72));
    }
    return vec4<f32>(col * mask, mask);
}

fn render_fluent_block(
    k: i32,
    lp: vec2<f32>,
    world_p: vec2<f32>,
    bh: vec2<f32>,
    tog: f32,
    px: f32,
) -> vec4<f32> {
    // Windows 11 Fluent Design: crisp 4px-equivalent corner radius (0.065), frosted light/accent
    // Acrylic surface, bottom elevation rule, and 1px cursor-tracking Reveal Highlight border!
    let d_box = sd_round_box(lp, bh * 0.96, 0.065);
    let mask = 1.0 - ramp(-px, px, d_box);
    if (mask <= 0.001) {
        return vec4<f32>(0.0);
    }

    let acrylic_off = vec3<f32>(0.93, 0.95, 0.99);
    let fluent_blue = vec3<f32>(0.0, 0.47, 0.83);
    var col = acrylic_off;

    if (k == 0) {
        // Fluent Command Bar with sharp bottom accent strip when active
        col = mix(acrylic_off, vec3<f32>(0.88, 0.93, 1.0), tog * 0.6);
        let d_acc = sd_round_box(lp - vec2<f32>(0.0, -bh.y + 0.055), vec2<f32>(mix(0.35, 1.15, tog), 0.032), 0.02);
        col = mix(col, fluent_blue, 1.0 - ramp(-px, px, d_acc));
        // Right Fluent toggle pill
        let sp = lp - vec2<f32>(0.88, 0.03);
        let d_sw = sd_round_box(sp, vec2<f32>(0.28, 0.14), 0.14);
        let in_sw = 1.0 - ramp(-px, px, d_sw);
        col = mix(col, mix(vec3<f32>(0.96, 0.97, 1.0), fluent_blue, tog), in_sw);
        col = mix(col, vec3<f32>(0.36, 0.42, 0.54), (1.0 - ramp(0.0, px * 2.0, abs(d_sw + 0.01))) * (1.0 - tog));
        let kx = mix(-0.12, 0.12, tog);
        let d_k = length(sp - vec2<f32>(kx, 0.0)) - 0.088;
        col = mix(col, mix(vec3<f32>(0.34, 0.40, 0.52), vec3<f32>(1.0), tog), 1.0 - ramp(-px, px, d_k));
    } else if (k == 1) {
        // Fluent Toggle Control card with crisp horizontal pill switch centered inside 4px tile
        col = mix(acrylic_off, vec3<f32>(0.89, 0.94, 1.0), tog * 0.5);
        let d_sw = sd_round_box(lp, vec2<f32>(0.38, 0.175), 0.175);
        col = mix(col, mix(vec3<f32>(0.96, 0.98, 1.0), fluent_blue, tog), 1.0 - ramp(-px, px, d_sw));
        col = mix(col, vec3<f32>(0.35, 0.42, 0.55), (1.0 - ramp(0.0, px * 2.0, abs(d_sw + 0.012))) * (1.0 - tog));
        let kx = mix(-0.18, 0.18, tog);
        let d_k = length(lp - vec2<f32>(kx, 0.0)) - 0.115;
        col = mix(col, mix(vec3<f32>(0.32, 0.39, 0.52), vec3<f32>(1.0), tog), 1.0 - ramp(-px, px, d_k));
    } else if (k == 2) {
        // Fluent Pivot / Accent Slider bar (4px sharp frame + thin track + Fluent circular knob)
        col = acrylic_off;
        let d_tr = sd_round_box(lp, vec2<f32>(0.42, 0.036), 0.03);
        let kx = mix(-0.32, 0.32, tog);
        let fill_x = step(lp.x, kx);
        col = mix(col, mix(vec3<f32>(0.68, 0.75, 0.86), fluent_blue, fill_x), 1.0 - ramp(-px, px, d_tr));
        let d_ko = length(lp - vec2<f32>(kx, 0.0)) - 0.135;
        let d_ki = length(lp - vec2<f32>(kx, 0.0)) - 0.075;
        col = mix(col, vec3<f32>(1.0), 1.0 - ramp(-px, px, d_ko));
        col = mix(col, fluent_blue, 1.0 - ramp(-px, px, d_ki));
    } else {
        // Fluent 4px Acrylic Button with sharp Windows Accent Blue fill & check / bottom indicator
        col = mix(acrylic_off, fluent_blue, tog);
        let d_chk = sd_check(lp, 0.28) - 0.028;
        let d_bar = sd_round_box(lp - vec2<f32>(0.0, -0.17), vec2<f32>(0.16, 0.03), 0.02);
        col = mix(col, vec3<f32>(0.55, 0.64, 0.80), (1.0 - ramp(-px, px, d_bar)) * (1.0 - tog));
        col = mix(col, vec3<f32>(1.0), (1.0 - ramp(-px, px, d_chk)) * tog);
    }

    // Crisp 1px base stroke + Windows Fluent bottom elevation shadow line
    let border = 1.0 - ramp(0.0, px * 1.9, abs(d_box + px * 0.9));
    let bot_edge = ramp(-bh.y + 0.12, -bh.y, lp.y);
    col = mix(col, vec3<f32>(0.42, 0.52, 0.72), border * (0.45 + 0.35 * bot_edge));

    // Signature Windows Fluent 1px cursor-tracking Reveal Highlight border!
    let d_ptr = length(world_p - u.uLens.zw);
    let reveal = exp(-(d_ptr * d_ptr) / 0.85) * (0.35 + 0.65 * u.uPulse1.z);
    let reveal_rim = 1.0 - ramp(0.0, px * 2.4, abs(d_box + px * 1.0));
    col = mix(col, vec3<f32>(0.78, 0.96, 1.0), reveal_rim * reveal * 0.95);
    // Subtle surface hover wash under cursor
    col = mix(col, vec3<f32>(1.0), exp(-(d_ptr * d_ptr) / 0.55) * reveal * 0.14);

    return vec4<f32>(col * mask, mask);
}

fn render_taffy_block(
    k: i32,
    lp: vec2<f32>,
    bh: vec2<f32>,
    tog: f32,
    pulse_age: f32,
    px: f32,
) -> vec4<f32> {
    // Taffy Constraint Layout Wireframe: razor-sharp cyan bounding box, dashed padding inset,
    // corner crosshairs, flex-fill indicator bar, and electric cyan dirty-rect flash on toggle!
    let d_box = sd_round_box(lp, bh * 0.98, 0.03);
    let mask = 1.0 - ramp(-px, px, d_box);
    let dirty_halo = select(
        0.0,
        (1.0 - ramp(0.0, px * 5.0, abs(d_box - 0.05))) * pow(1.0 - pulse_age, 1.35),
        pulse_age > 0.001 && pulse_age < 0.999
    );
    if (mask <= 0.001 && dirty_halo <= 0.002) {
        return vec4<f32>(0.0);
    }

    let cyan = vec3<f32>(0.24, 0.91, 1.0);
    let bright = vec3<f32>(0.80, 0.99, 1.0);
    // Translucent dark-blueprint box interior (toggles brighten with crisp diagonal hatch / fill)
    var col = mix(vec3<f32>(0.07, 0.16, 0.45), vec3<f32>(0.10, 0.34, 0.72), tog);
    let hatch = step(0.5, fract((lp.x + lp.y) * 5.5)) * tog * 0.14;
    col = mix(col, cyan, hatch);

    // Dashed inner padding box (`inset 0.08`)
    let d_pad = sd_round_box(lp, max(bh - vec2<f32>(0.09, 0.09), vec2<f32>(0.05, 0.05)), 0.015);
    let dash = step(0.45, fract((lp.x + lp.y) * 4.2));
    let pad_line = (1.0 - ramp(0.0, px * 1.5, abs(d_pad))) * dash;
    col = mix(col, cyan, pad_line * 0.55);

    // Center flex-node anchor crosshair + active state bar
    let d_ch = min(
        sd_segment(lp, vec2<f32>(-0.10, 0.0), vec2<f32>(0.10, 0.0)),
        sd_segment(lp, vec2<f32>(0.0, -0.10), vec2<f32>(0.0, 0.10))
    );
    col = mix(col, bright, (1.0 - ramp(0.0, px * 1.6, d_ch)) * 0.75);
    if (tog > 0.02) {
        let d_bar = sd_round_box(lp - vec2<f32>(0.0, -bh.y + 0.06), vec2<f32>((bh.x - 0.10) * tog, 0.022), 0.01);
        col = mix(col, bright, 1.0 - ramp(-px, px, d_bar));
    }

    // Crisp outer bounding-box hairline stroke
    let border = 1.0 - ramp(0.0, px * 2.1, abs(d_box + px * 0.9));
    col = mix(col, mix(cyan, bright, tog * 0.5), border * 0.96);

    // Dirty-rect flash inside & just outside box when mutated
    let dirty_fill = select(
        0.0,
        pow(1.0 - pulse_age, 1.6) * 0.48,
        pulse_age > 0.001 && pulse_age < 0.999
    );
    col = mix(col, bright, dirty_fill);

    var out = vec4<f32>(col * mask, mask * 0.94);
    if (dirty_halo > 0.002) {
        out = over(out, bright, dirty_halo * 0.90);
    }
    return out;
}

// ============================================================================
// PASS 1: Bare porcelain active glaze + floating crystal cast shadow +
//         refractive Polarizing Platform Lens splitting any straddled control.
// ============================================================================
fn render_top_lens(uv: vec2<f32>, px_w: f32) -> vec4<f32> {
    let lens_alpha = u.uMode.y;
    let lens_lift = u.uMode.z;
    let lens_c = u.uLens.xy;

    // 1. Floating crystal plate geometry on plane `z = 1.18` (elevated cleanly above blocks at 1.007).
    let p_lens_plane = uv_to_world(uv, 1.18);
    let lp_lens = p_lens_plane - lens_c;
    let d_lens = sd_round_box(lp_lens, LENS_HALF, LENS_RAD);
    let in_lens = (1.0 - ramp(-px_w * 1.1, px_w * 1.1, d_lens)) * lens_alpha;

    var out = vec4<f32>(0.0);

    // 2. Soft directional shadow cast by the lifted crystal lens onto the cobalt deck & porcelain blocks.
    let p_deck_flat = uv_to_world(uv, 0.98);
    let d_deck = sd_round_box(p_deck_flat, vec2<f32>(1.99, 1.99), 0.74);
    let on_deck = 1.0 - ramp(-px_w * 1.5, px_w * 1.5, d_deck);
    if (on_deck > 0.002 && lens_alpha > 0.004 && in_lens < 0.999) {
        let sh_shift = vec2<f32>(0.17, 0.14) * (0.4 + 0.6 * lens_lift);
        let d_sh = sd_round_box(p_deck_flat - (lens_c + sh_shift), LENS_HALF * 0.99, LENS_RAD);
        let sh_a = (1.0 - ramp(-0.08, 0.24, d_sh)) * on_deck * lens_alpha * 0.34 * (1.0 - in_lens);
        if (sh_a > 0.002) {
            out = over(out, vec3<f32>(0.03, 0.09, 0.36), sh_a);
        }
    }

    // 3. Subtle bare-porcelain active indicator on UN-POLARIZED blocks so straddled controls show
    //    their shared toggled state on BOTH sides of the crystal border!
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
            let in_b = (1.0 - ramp(-px_w, px_w, d_b)) * (1.0 - in_lens);
            if (in_b > 0.002) {
                // Refined recessed sapphire LED bar along the bare porcelain block when active
                let d_ind = sd_round_box(p_k, vec2<f32>(bh.x * 0.56, 0.068), 0.065);
                let in_ind = 1.0 - ramp(-px_w, px_w, d_ind);
                let glow = (1.0 - ramp(0.0, 0.16, d_ind)) * 0.24;
                out = over(out, vec3<f32>(0.10, 0.34, 0.98), (in_ind * 0.72 + glow) * tog * in_b);
                if (pul > 0.002 && pul < 0.75) {
                    let pf = pow(1.0 - pul / 0.75, 1.5);
                    let d_rim = 1.0 - ramp(0.0, px_w * 3.0, abs(d_b));
                    out = over(out, vec3<f32>(0.42, 0.88, 1.0), d_rim * pf * 0.85 * in_b);
                }
            }
        }
    }

    // 4. Inside the Polarizing Crystal Lens aperture (`in_lens > 0`):
    //    Replaces raw porcelain seamlessly with the active native platform's isometric controls!
    if (in_lens > 0.002) {
        let w = u.uWeights;
        // Subtle optical bevel refraction shift near the chamfered crystal perimeter
        let bevel_t = 1.0 - ramp(-0.18, -0.01, d_lens);
        let grad_dir = normalize(lp_lens + vec2<f32>(0.0001, 0.0001));
        let refr_shift = grad_dir * (1.0 - bevel_t) * 0.045;

        // Polarized optical substrate (replaces bare porcelain cleanly with platform-tuned cobalt glass)
        let bg_ios   = vec3<f32>(0.10, 0.30, 0.90);
        let bg_m3    = vec3<f32>(0.11, 0.21, 0.68);
        let bg_win   = vec3<f32>(0.09, 0.17, 0.44);
        let bg_taffy = vec3<f32>(0.04, 0.10, 0.34);
        var glass_col = bg_ios * w.x + bg_m3 * w.y + bg_win * w.z + bg_taffy * w.w;

        // Subtle deck-edge clip tint inside lens so lens overhanging the cobalt edge stays sheer crystal
        let p_sub = uv_to_world(uv, 0.93) + refr_shift;
        let in_sub_deck = 1.0 - ramp(-px_w * 2.0, px_w * 2.0, sd_round_box(p_sub, vec2<f32>(1.96, 1.96), 0.72));
        glass_col = mix(vec3<f32>(0.58, 0.74, 1.0), glass_col, in_sub_deck);
        let sub_alpha = mix(0.46, 0.97, in_sub_deck);

        // Taffy CAD blueprint sub-grid across the deck when Taffy weight is active
        if (w.w > 0.01 && in_sub_deck > 0.01) {
            let g = abs(fract(p_sub * 2.2 + 0.5) - 0.5) / 2.2;
            let grid_l = 1.0 - ramp(0.0, px_w * 1.4, min(g.x, g.y));
            glass_col = mix(glass_col, vec3<f32>(0.24, 0.91, 1.0), grid_l * 0.22 * w.w);
            // Subtle flexbox row gap guides at y = +-0.444
            let d_row = min(abs(p_sub.y - 0.444), abs(p_sub.y + 0.444));
            let row_dash = step(0.5, fract(p_sub.x * 4.5));
            let row_l = (1.0 - ramp(0.0, px_w * 1.4, d_row)) * row_dash * step(abs(p_sub.x), 1.38);
            glass_col = mix(glass_col, vec3<f32>(0.24, 0.91, 1.0), row_l * 0.38 * w.w);
        }

        var lens_col = vec4<f32>(glass_col * sub_alpha, sub_alpha);

        // Composite all 6 controls at their EXACT depressed 3D planes so straddled blocks align pixel-for-pixel!
        for (var k = 0; k < 6; k = k + 1) {
            let z_k = 1.007 - blk_press(k) * 0.14;
            let wp = uv_to_world(uv, z_k) + refr_shift;
            let bc = blk_center(k);
            let bh = blk_half(k);
            let lp = wp - bc;
            // Quick AABB reject before SDF evaluation
            if (abs(lp.x) > bh.x + 0.18 || abs(lp.y) > bh.y + 0.18) {
                continue;
            }
            let tog = blk_toggle(k);
            let pul = blk_pulse(k);

            // Subtle block contact shadow onto the polarized deck
            let d_bsh = sd_round_box(lp - vec2<f32>(0.04, -0.05), bh * 0.97, 0.18);
            let bsh_a = (1.0 - ramp(-0.04, 0.08, d_bsh)) * 0.32 * (1.0 - w.w * 0.7);
            if (bsh_a > 0.002) {
                lens_col = over(lens_col, vec3<f32>(0.02, 0.06, 0.24), bsh_a);
            }

            var b_out = vec4<f32>(0.0);
            if (w.x > 0.005) {
                b_out = b_out + render_ios_block(k, lp, bh, tog, px_w) * w.x;
            }
            if (w.y > 0.005) {
                b_out = b_out + render_m3_block(k, lp, bh, tog, px_w) * w.y;
            }
            if (w.z > 0.005) {
                b_out = b_out + render_fluent_block(k, lp, wp, bh, tog, px_w) * w.z;
            }
            if (w.w > 0.005) {
                b_out = b_out + render_taffy_block(k, lp, bh, tog, pul, px_w) * w.w;
            }
            if (b_out.a > 0.001) {
                lens_col = b_out + lens_col * (1.0 - clamp(b_out.a, 0.0, 1.0));
            }
        }

        // Crystal glass optics: diagonal studio glare + cursor-tracking specular + dichroic bevel!
        let diag = dot(lp_lens, vec2<f32>(0.72, 0.69));
        let glare = exp(-pow((diag + 0.52) * 1.45, 2.0)) * 0.14;
        let d_ptr_l = length(p_lens_plane - u.uLens.zw);
        let ptr_spec = exp(-(d_ptr_l * d_ptr_l) / 0.75) * 0.12 * u.uPulse1.z;
        lens_col = over(lens_col, vec3<f32>(0.90, 0.96, 1.0), glare + ptr_spec);

        // Dichroic polarizing rim tint shifts smoothly per platform (mint-ice / violet-ice / frost / cyan)
        let rim_tint =
            vec3<f32>(0.64, 0.96, 0.88) * w.x +
            vec3<f32>(0.78, 0.80, 1.00) * w.y +
            vec3<f32>(0.84, 0.95, 1.00) * w.z +
            vec3<f32>(0.36, 0.95, 1.00) * w.w;

        // Subtle chromatic prism dispersion along the crystal edge chamfer
        let prism_c = (1.0 - ramp(0.0, px_w * 3.0, abs(d_lens + 0.032)));
        let prism_w = (1.0 - ramp(0.0, px_w * 3.0, abs(d_lens + 0.058)));
        lens_col = over(lens_col, vec3<f32>(0.42, 0.92, 1.0), prism_c * 0.45);
        lens_col = over(lens_col, vec3<f32>(0.96, 0.76, 1.0), prism_w * 0.28);

        // Double beveled crystal edge matching `nv-mid.webp` (crisp outer glass lip + frosted inner ring)
        let outer_lip = 1.0 - ramp(0.0, px_w * 2.6, abs(d_lens + 0.014));
        let inner_ring = 1.0 - ramp(0.0, px_w * 2.0, abs(d_lens + 0.095));
        let top_bias = ramp(-LENS_HALF.y, LENS_HALF.y, lp_lens.y);
        lens_col = over(lens_col, rim_tint, inner_ring * (0.42 + 0.32 * top_bias));
        lens_col = over(lens_col, vec3<f32>(0.94, 0.98, 1.0), outer_lip * (0.72 + 0.28 * top_bias));

        // 4 subtle Leica/Zeiss-style etched corner optical fiducial hairlines (zero text)
        let ca = abs(lp_lens) - (LENS_HALF - vec2<f32>(0.24, 0.22));
        let tick_h = sd_segment(ca, vec2<f32>(-0.10, 0.0), vec2<f32>(0.02, 0.0));
        let tick_v = sd_segment(ca, vec2<f32>(0.0, -0.10), vec2<f32>(0.0, 0.02));
        let fid = 1.0 - ramp(0.0, px_w * 1.4, min(tick_h, tick_v));
        lens_col = over(lens_col, vec3<f32>(0.92, 0.98, 1.0), fid * 0.42);

        // Composite polarized lens cleanly over bare layer using `in_lens` AA mask
        let premul = lens_col * in_lens;
        out = premul + out * (1.0 - clamp(premul.a, 0.0, 1.0));
    }

    return out;
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let res = max(u.iResolution, vec2<f32>(1.0));
    let uv = pos.xy / res;
    let px_uv = 1.0 / res.x;
    let px_w = 7.2 / res.x;

    if (u.uMode.x < 0.5) {
        return render_bottom_pulse(uv, px_uv, px_w);
    }
    return render_top_lens(uv, px_w);
}
