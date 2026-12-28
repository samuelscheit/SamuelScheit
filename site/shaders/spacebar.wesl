// Spacebar Hot-Swap Mechanical Soul + Lightweight Gateway Optical Pulse shader.
//
// Mapped 1:1 to Blender's exact ORTHO camera in `site/artwork/covers.py` (`space()`):
//   eye = (3.4, -7.7, 7.3), focus = (0, 0, 0.2), ortho_scale = 7.15, tilt = (8, 1, 4) deg
//
// Rendered in three strictly Z-ordered passes controlled by `uMode.x` (strictly outside
// `drop_shadow`, mounted ONLY while active — zero GPU frames at museum rest!):
//   - Pass 0 (Top PCB plane, strictly BETWEEN `space-top-pcb` and lifted top-row keycaps):
//     north-facing SMD LED flares for exposed `esc`, `•••`, and `→` MX switches.
//   - Pass 1 (Bar PCB plane, strictly BETWEEN `space-bar-pcb` and `KEY_BAR`): live sliding
//     ivory-gold actuator nub inside the recessed `SND` DIP switch track (`uMode.y`: 0 = left ..
//     1 = right) + glowing warm-amber SMD indicator LED with soft PCB spill + exact 45° copper
//     trace electrical signal pulses + Spacebar north-LED flare.
//   - Pass 2 (Keycap surface, strictly ON TOP of keycaps, mounted only while keys press or optical
//     pulses run): crisp subsurface-scattered PBT legend glow on `esc`, `•••`, `→`, and the
//     Spacebar cat (biased laterally by `uPulse.w` stabilizer tilt) + lightweight optical
//     `•••` -> `→` -> Cat gateway solenoid pulse.
//
// All small fixed-count loops are unrolled to literal calls (zero non-constant array indexing for
// strict Skia SkSL ES2 & Android AGSL compatibility), strokes scale via built-in `iScale: f32`,
// and outputs satisfy strict premultiplied alpha (`0 <= rgb <= a <= 1`).

struct Uniforms {
    iResolution: vec2<f32>,
    // Built-in DPR scale factor (`1.0` on Skia logical canvas, `dpr` on WebGL2 physical backing).
    iScale: f32,
    // .x = pass (0.0 = Top PCB LEDs, 1.0 = Bar PCB DIP/LED/traces, 2.0 = Keycap SSS + pulse),
    // .y = sound_slide (0.0 = muted/left .. 1.0 = enabled/right),
    // .z = bar_unseated (0..1, reveals SND DIP switch & amber SMD LED cleanly),
    // .w = master alpha (0..1)
    uMode: vec4<f32>,
    // Per-key press travel (0..1) for [Esc, Dots, Arrow, Bar]
    uPress: vec4<f32>,
    // Per-key unseated lift (0..1) for [Esc, Dots, Arrow, Bar]
    uLift: vec4<f32>,
    // .x = typing_wave (0..1 on `•••`), .y = gateway_pulse (0..1 along `•••` -> `→` -> Cat),
    // .z = trace_pulse (0..1 copper PCB pulse when switch fires), .w = bar_tilt_x (-1..1)
    uPulse: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: Uniforms;

// Exact Blender ORTHO projection basis exported from `covers.py` (`space()`), on PCB plane z = -0.155.
const ORIGIN_PCB: vec2<f32> = vec2<f32>(0.50067, 0.53588);
const X_UNIT: vec2<f32>     = vec2<f32>(0.13155, 0.03244);
const Y_UNIT: vec2<f32>     = vec2<f32>(0.04729, -0.09881);
const Z_UNIT: vec2<f32>     = vec2<f32>(-0.00433, -0.09352);

// Press displacement vector along -Z axis in studio UV (matches `PRESS_DX`, `PRESS_DY` in Rust).
const PRESS_UV: vec2<f32> = vec2<f32>(0.00203, 0.04378);

// Exact world positions on the Spacebar PCB plane (z = -0.155).
const DIP_WORLD: vec2<f32> = vec2<f32>(0.96, -0.49);
const LED_WORLD: vec2<f32> = vec2<f32>(1.32, -0.35);

// Exact projected studio UV centers of the 4 keycap legends at rest (`parts.json`).
const ESC_UV: vec2<f32>   = vec2<f32>(0.32786, 0.30224);
const DOTS_UV: vec2<f32>  = vec2<f32>(0.56139, 0.34624);
const ARROW_UV: vec2<f32> = vec2<f32>(0.79492, 0.39043);
const CAT_UV: vec2<f32>   = vec2<f32>(0.47368, 0.53536);

// Exact projected studio UV centers of the 3 dots on `•••` (`parts.json`).
const DOT0_UV: vec2<f32> = vec2<f32>(0.53705, 0.34024);
const DOT1_UV: vec2<f32> = vec2<f32>(0.56139, 0.34624);
const DOT2_UV: vec2<f32> = vec2<f32>(0.58573, 0.35224);

fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / max(b - a, 0.00001), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn over(below: vec4<f32>, col: vec3<f32>, alpha: f32) -> vec4<f32> {
    let a = clamp(alpha, 0.0, 1.0);
    let c = clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(c * a, a) + below * (1.0 - a);
}

// Project studio UV into Blender world XY on the PCB plane at `z_offset` above `z = -0.155`.
fn uv_to_pcb_world(uv: vec2<f32>, z_offset: f32) -> vec2<f32> {
    let origin = ORIGIN_PCB + Z_UNIT * z_offset;
    let d = uv - origin;
    let det = X_UNIT.x * Y_UNIT.y - X_UNIT.y * Y_UNIT.x;
    return vec2<f32>(
        (d.x * Y_UNIT.y - d.y * Y_UNIT.x) / det,
        (X_UNIT.x * d.y - X_UNIT.y * d.x) / det,
    );
}

fn sd_rbox(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

fn sd_seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.00001), 0.0, 1.0);
    return vec2<f32>(length(pa - ba * h), h);
}

fn add_switch_led(
    out: vec4<f32>,
    uv: vec2<f32>,
    sw_pos: vec2<f32>,
    sw_z: f32,
    p_val: f32,
    l_val: f32,
    col: vec3<f32>,
) -> vec4<f32> {
    let vis = l_val * (0.28 + 0.72 * p_val);
    if vis <= 0.01 {
        return out;
    }
    let wp = uv_to_pcb_world(uv, sw_z);
    let d = length(wp - sw_pos);
    let glow = exp(-d * 4.8) * 0.45 * vis + exp(-d * 14.0) * 0.60 * p_val * l_val;
    return over(out, col, glow);
}

fn render_top_pcb_pass(uv: vec2<f32>) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    // North-facing SMD LED flare on exposed top-row MX switches (strictly BELOW lifted top caps)
    out = add_switch_led(out, uv, vec2<f32>(-1.78, 1.57), 0.035, u.uPress.x, u.uLift.x, vec3<f32>(0.42, 0.52, 1.00));
    out = add_switch_led(out, uv, vec2<f32>(0.00, 1.57), 0.180, u.uPress.y, u.uLift.y, vec3<f32>(0.24, 0.80, 1.00));
    out = add_switch_led(out, uv, vec2<f32>(1.78, 1.57), 0.325, u.uPress.z, u.uLift.z, vec3<f32>(0.58, 0.44, 1.00));
    return out;
}

fn render_bar_pcb_pass(uv: vec2<f32>, px_aa: f32, px_s: f32) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    let sound = clamp(u.uMode.y, 0.0, 1.0);
    let bar_open = clamp(u.uMode.z, 0.0, 1.0);
    let trace_p = clamp(u.uPulse.z, 0.0, 1.0);

    // 1. Live sliding ivory-gold DIP actuator nub + warm amber SMD LED on the exposed Spacebar PCB
    // (`ORIGIN_PCB` is at `bar_z_pcb + 0.02`, so Z offsets are relative to `ORIGIN_PCB`.)
    if bar_open > 0.01 {
        let wp_dip = uv_to_pcb_world(uv, 0.11);
        let nub_x = mix(-0.105, 0.105, sound);
        let p_nub = wp_dip - (DIP_WORLD + vec2<f32>(nub_x, 0.0));
        let d_nub = sd_rbox(p_nub, vec2<f32>(0.075, 0.068), 0.020);
        let d_sh = sd_rbox(p_nub - vec2<f32>(0.014, -0.020), vec2<f32>(0.078, 0.070), 0.022);
        out = over(out, vec3<f32>(0.04, 0.05, 0.12), (1.0 - ramp(-0.01, 0.045, d_sh)) * 0.55 * bar_open);

        if d_nub < px_aa * 2.0 + 0.02 {
            let bevel = clamp(-d_nub / 0.045, 0.0, 1.0);
            let top_grad = clamp(0.65 + 0.35 * (p_nub.y / 0.07 - p_nub.x / 0.14), 0.0, 1.0);
            let off_col = vec3<f32>(0.86, 0.90, 0.98) * (0.76 + 0.24 * top_grad);
            let on_col = vec3<f32>(1.00, 0.84, 0.44) * (0.82 + 0.18 * top_grad);
            var nub_col = mix(off_col, on_col, sound);
            let ridge = 1.0 - ramp(0.0, px_s * 0.8 + 0.012, abs(p_nub.x));
            nub_col = mix(nub_col, nub_col * 0.78, ridge * 0.45 * bevel);
            let a_nub = (1.0 - ramp(-px_aa * 0.7, px_aa * 0.9, d_nub)) * bar_open;
            out = over(out, nub_col, a_nub);
        }

        if sound > 0.01 {
            let wp_led = uv_to_pcb_world(uv, 0.055);
            let dp_led = wp_led - LED_WORLD;
            let d_led = sd_rbox(dp_led, vec2<f32>(0.048, 0.036), 0.014);
            let core = (1.0 - ramp(-px_aa * 0.6, px_aa * 1.2 + 0.012, d_led)) * sound;
            let halo = exp(-length(dp_led) * 6.2) * 0.52 * sound;
            let spill = exp(-length(dp_led) * 2.5) * 0.18 * sound;
            out = over(out, vec3<f32>(1.00, 0.62, 0.12), (halo + spill) * bar_open);
            out = over(out, vec3<f32>(1.00, 0.92, 0.68), core * 0.96 * bar_open);
        }

        if trace_p > 0.01 {
            let wp_pcb = uv_to_pcb_world(uv, 0.00);
            let bar_y = -0.55;
            // Exact 45-degree routed copper trace segments matching `covers.py` (`bar-pcb`).
            let s1 = sd_seg(wp_pcb, vec2<f32>(-2.15, bar_y + 0.52), vec2<f32>(-1.20, bar_y + 0.52));
            let s2 = sd_seg(wp_pcb, vec2<f32>(-1.20, bar_y + 0.52), vec2<f32>(-0.85, bar_y + 0.28));
            let s3 = sd_seg(wp_pcb, vec2<f32>(-0.85, bar_y + 0.28), vec2<f32>(-0.38, bar_y + 0.28));
            let s4 = sd_seg(wp_pcb, vec2<f32>(2.15, bar_y + 0.52), vec2<f32>(1.35, bar_y + 0.52));
            let s5 = sd_seg(wp_pcb, vec2<f32>(1.35, bar_y + 0.52), vec2<f32>(1.05, bar_y + 0.22));
            let s6 = sd_seg(wp_pcb, vec2<f32>(1.05, bar_y + 0.22), vec2<f32>(0.38, bar_y + 0.22));
            let s7 = sd_seg(wp_pcb, vec2<f32>(-1.75, bar_y - 0.56), vec2<f32>(-0.80, bar_y - 0.56));
            let s8 = sd_seg(wp_pcb, vec2<f32>(-0.80, bar_y - 0.56), vec2<f32>(-0.52, bar_y - 0.34));
            let d_tr = min(
                min(min(s1.x, s2.x), min(s3.x, s4.x)),
                min(min(s5.x, s6.x), min(s7.x, s8.x)),
            );
            let tr_a = (1.0 - ramp(0.0, px_s * 1.5 + 0.025, d_tr)) * trace_p * 0.65 * bar_open;
            let tr_g = exp(-d_tr * 10.0) * trace_p * 0.24 * bar_open;
            out = over(out, vec3<f32>(0.54, 0.86, 1.0), tr_a + tr_g);
        }
    }

    // 2. North-facing SMD LED flare on exposed Spacebar center MX switch
    out = add_switch_led(out, uv, vec2<f32>(0.00, -0.32), 0.121, u.uPress.w, u.uLift.w, vec3<f32>(0.22, 0.58, 1.00));
    return out;
}

fn add_key_sss(
    out: vec4<f32>,
    uv: vec2<f32>,
    center: vec2<f32>,
    radius: f32,
    p_val: f32,
    l_val: f32,
    col: vec3<f32>,
) -> vec4<f32> {
    let seated = 1.0 - ramp(0.05, 0.35, l_val);
    let p = p_val * seated;
    if p <= 0.01 {
        return out;
    }
    let c = center + PRESS_UV * p_val;
    let d = length((uv - c) * vec2<f32>(1.0, 1.18)) / radius;
    let sss = exp(-d * d * 2.4) * 0.44 * p;
    let core = exp(-d * d * 8.5) * 0.24 * p;
    let mid = over(out, col, sss);
    return over(mid, vec3<f32>(0.92, 0.97, 1.0), core);
}

fn add_typing_dot(
    out: vec4<f32>,
    uv: vec2<f32>,
    dot_uv: vec2<f32>,
    wave: f32,
    delay: f32,
    dots_seated: f32,
    px_aa: f32,
) -> vec4<f32> {
    let phase = clamp((wave - delay) * 1.45, 0.0, 1.0);
    let pulse = sin(phase * 3.14159265);
    if pulse <= 0.01 {
        return out;
    }
    let d = length(uv - dot_uv);
    let halo = exp(-d * 48.0) * 0.62 * pulse * dots_seated;
    let dot_core = (1.0 - ramp(0.006, 0.011 + px_aa * 0.25, d)) * 0.85 * pulse * dots_seated;
    let mid = over(out, vec3<f32>(0.28, 0.62, 1.00), halo);
    return over(mid, vec3<f32>(0.88, 0.96, 1.00), dot_core);
}

fn render_keycap_pass(uv: vec2<f32>, px_aa: f32, px_s: f32) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    let wave = clamp(u.uPulse.x, 0.0, 1.0);
    let gw = clamp(u.uPulse.y, 0.0, 1.0);

    // 1. Subsurface-scattered PBT legend glow on seated pressed keycaps (unrolled); Spacebar
    // glow shifts laterally along the tilted bar axis with `uPulse.w` off-center stabilizer tilt.
    let bar_tilt = clamp(u.uPulse.w, -1.0, 1.0);
    let bar_sss_c = CAT_UV + vec2<f32>(bar_tilt * 0.042, bar_tilt * 0.010);
    out = add_key_sss(out, uv, ESC_UV, 0.068, u.uPress.x, u.uLift.x, vec3<f32>(0.46, 0.56, 1.00));
    out = add_key_sss(out, uv, DOTS_UV, 0.068, u.uPress.y, u.uLift.y, vec3<f32>(0.26, 0.78, 1.00));
    out = add_key_sss(out, uv, ARROW_UV, 0.068, u.uPress.z, u.uLift.z, vec3<f32>(0.56, 0.44, 1.00));
    out = add_key_sss(out, uv, bar_sss_c, 0.115, u.uPress.w, u.uLift.w, vec3<f32>(0.44, 0.76, 1.00));

    // 2. Crisp optical typing ripple across the 3 dots on `•••` (replaces v1 flat CSS circles!)
    let dots_seated = 1.0 - ramp(0.05, 0.35, u.uLift.y);
    if wave > 0.005 && dots_seated > 0.01 {
        let p_off = PRESS_UV * u.uPress.y;
        out = add_typing_dot(out, uv, DOT0_UV + p_off, wave, 0.00, dots_seated, px_aa);
        out = add_typing_dot(out, uv, DOT1_UV + p_off, wave, 0.14, dots_seated, px_aa);
        out = add_typing_dot(out, uv, DOT2_UV + p_off, wave, 0.28, dots_seated, px_aa);
    }

    // 3. Lightweight `•••` -> `→` -> Cat optical gateway solenoid pulse
    let gw_seated = (1.0 - ramp(0.05, 0.35, u.uLift.y))
        * (1.0 - ramp(0.05, 0.35, u.uLift.z))
        * (1.0 - ramp(0.05, 0.35, u.uLift.w));
    if gw > 0.005 && gw < 0.995 && gw_seated > 0.01 {
        let p_dots = DOTS_UV + PRESS_UV * u.uPress.y;
        let p_arrow = ARROW_UV + PRESS_UV * u.uPress.z;
        let p_cat = CAT_UV + PRESS_UV * u.uPress.w;
        let env = ramp(0.0, 0.12, gw) * (1.0 - ramp(0.80, 1.0, gw));

        let t_a = clamp(gw / 0.46, 0.0, 1.0);
        let t_b = clamp((gw - 0.46) / 0.54, 0.0, 1.0);
        let head = select(mix(p_arrow, p_cat, t_b), mix(p_dots, p_arrow, t_a), gw < 0.46);

        let sa = sd_seg(uv, p_dots, p_arrow);
        let sb = sd_seg(uv, p_arrow, p_cat);
        let trail_a = (1.0 - ramp(0.0, px_s * 0.35 + 0.0045, sa.x))
            * ramp(max(t_a - 0.55, 0.0), t_a + 0.001, sa.y)
            * (1.0 - ramp(t_a, t_a + 0.04, sa.y))
            * select(0.0, 1.0, gw < 0.65);
        let trail_b = (1.0 - ramp(0.0, px_s * 0.35 + 0.0045, sb.x))
            * ramp(max(t_b - 0.55, 0.0), t_b + 0.001, sb.y)
            * (1.0 - ramp(t_b, t_b + 0.04, sb.y))
            * select(0.0, 1.0, gw >= 0.44);
        let d_head = length(uv - head);
        let head_glow = exp(-d_head * 34.0) * 0.68 + exp(-d_head * 78.0) * 0.72;

        let arrive = ramp(0.72, 0.90, gw) * (1.0 - ramp(0.90, 1.0, gw));
        let cat_bloom = exp(-length((uv - p_cat) * vec2<f32>(1.0, 1.2)) * 18.0) * 0.55 * arrive;

        let cyan = vec3<f32>(0.42, 0.80, 1.00);
        let ice = vec3<f32>(0.90, 0.97, 1.00);
        out = over(out, cyan, clamp((trail_a + trail_b) * 0.42 + cat_bloom, 0.0, 0.82) * env * gw_seated);
        out = over(out, mix(cyan, ice, 0.55), clamp(head_glow * 0.68, 0.0, 0.90) * env * gw_seated);
    }

    return out;
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let res = max(u.iResolution, vec2<f32>(1.0));
    let master = clamp(u.uMode.w, 0.0, 1.0);
    if master <= 0.002 {
        return vec4<f32>(0.0);
    }

    let uv = pos.xy / res;
    let px_aa = 1.0 / max(res.x, 1.0);
    let px_s = px_aa * max(u.iScale, 1.0);

    var out = vec4<f32>(0.0);
    if u.uMode.x < 0.5 {
        out = render_top_pcb_pass(uv);
    } else if u.uMode.x < 1.5 {
        out = render_bar_pcb_pass(uv, px_aa * 8.0, px_s * 8.0);
    } else {
        out = render_keycap_pass(uv, px_aa, px_s);
    }

    let a = clamp(out.a * master, 0.0, 1.0);
    let rgb = clamp(out.rgb * master, vec3<f32>(0.0), vec3<f32>(a));
    return vec4<f32>(rgb, a);
}
