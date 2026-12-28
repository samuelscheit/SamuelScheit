// Respond MagSafe Convergence Field + Liquid-Glass Metaballs shader.
//
// Mapped 1:1 to Blender's exact ORTHO camera in `site/artwork/covers.py` (`respond()`):
//   eye = (1.1, -5.7, 9.0), focus = (0, 0, 0), ortho_scale = 6.55, tilt = (14, -11, -7) deg
//
// Mounted on an expanded `-20%..120%` FX canvas (`fx_fill`, strictly outside `drop_shadow`)
// ONLY while active (pill peeled, orbiting droplets, or convergence wave in flight):
//   - Exposed MagSafe cradle warm amber halo + gossamer magnetic dipole flux arcs between the
//     3 gold pogo pins and the detached coral `•••` pill.
//   - Exact analytical SDF of Respond's porcelain teardrop (`respond.json` path[1]) smoothly
//     liquefying via polynomial smooth-min (`smin`) into 5 refractive liquid-glass droplets that
//     orbit the graphite face & golden card rings, herd toward the dragged pill, and fuse back
//     when the golden convergence ring wave fires on magnetic dock snap-back.
//
// All outputs satisfy strict premultiplied alpha (`0 <= rgb <= a <= 1`) with DPR-independent
// stroke widths via built-in `iScale: f32`.

struct Uniforms {
    iResolution: vec2<f32>,
    // Built-in DPR scale factor (`1.0` on Skia logical canvas, `dpr` on WebGL2 physical backing).
    iScale: f32,
    // .x = peel amount (0..1), .y = liquify (0..1), .z = convergence wave age (0..1, 0 = off),
    // .w = dock snap flash (0..1)
    uState: vec4<f32>,
    // .xy = detached coral pill center in Blender world XY (relative to face plane z = 0.435),
    // .z = pill lift height (0..1), .w = master alpha (0..1)
    uPill: vec4<f32>,
    // Bead 0 (.xy = world XY, .z = radius in world units, .w = visibility 0..1)
    uBead0: vec4<f32>,
    // Bead 1
    uBead1: vec4<f32>,
    // Bead 2
    uBead2: vec4<f32>,
    // Bead 3
    uBead3: vec4<f32>,
    // Bead 4
    uBead4: vec4<f32>,
    // .x = teardrop residual scale (0..1), .y = smin bridge softness (world units),
    // .z = dipole field intensity (0..1), .w = unused
    uField: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: Uniforms;

// Exact Blender ORTHO projection basis exported from `covers.py` (`respond()`),
// on the top-face relief plane `z = 0.435`.
const ORIGIN0: vec2<f32> = vec2<f32>(0.48336, 0.47538);
const X_UNIT: vec2<f32>  = vec2<f32>(0.14259, 0.02297);
const Y_UNIT: vec2<f32>  = vec2<f32>(0.03888, -0.13992);

// Exact world centers on the face plane `z = 0.435`.
const DOCK_CENTER: vec2<f32> = vec2<f32>(1.4800, 1.4400);
const DROP_CENTER: vec2<f32> = vec2<f32>(0.74645, -0.74395);
const DROP_RADIUS: f32 = 0.548;

fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / max(b - a, 0.00001), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn over(below: vec4<f32>, col: vec3<f32>, alpha: f32) -> vec4<f32> {
    let a = clamp(alpha, 0.0, 1.0);
    let c = clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(c * a, a) + below * (1.0 - a);
}

// Convert expanded canvas UV (`-0.20..1.20` in studio coordinates) to Blender world XY at z = 0.435.
fn uv_to_world(studio_uv: vec2<f32>) -> vec2<f32> {
    let d = studio_uv - ORIGIN0;
    let det = X_UNIT.x * Y_UNIT.y - X_UNIT.y * Y_UNIT.x;
    return vec2<f32>(
        (d.x * Y_UNIT.y - d.y * Y_UNIT.x) / det,
        (X_UNIT.x * d.y - X_UNIT.y * d.x) / det,
    );
}

// Rounded rectangle SDF with per-corner radii:
// r = (top-right, bottom-right, top-left, bottom-left) in world (+X right, +Y up).
fn sd_rbox_4(p: vec2<f32>, b: vec2<f32>, r: vec4<f32>) -> f32 {
    let rx = select(r.zw, r.xy, p.x > 0.0);
    let rad = select(rx.y, rx.x, p.y > 0.0);
    let q = abs(p) - b + vec2<f32>(rad);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - rad;
}

fn sd_rbox(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

// Exact Respond porcelain teardrop (`respond.json` path[1]):
// circle of radius R with a beveled right-angle point at bottom-right (+X, -Y).
fn sd_teardrop(wp: vec2<f32>, scale: f32) -> f32 {
    if scale <= 0.01 {
        return 10.0;
    }
    let s = max(scale, 0.01);
    let p = (wp - DROP_CENTER) / s;
    let r = DROP_RADIUS;
    // Corners: (+X,+Y)=r, (+X,-Y)=0.055 (beveled point), (-X,+Y)=r, (-X,-Y)=r
    return sd_rbox_4(p, vec2<f32>(r, r), vec4<f32>(r, 0.055, r, r)) * s;
}

// Polynomial smooth minimum returning (blended distance, blend factor h in 0..1).
fn smin_blend(a: f32, b: f32, k: f32) -> vec2<f32> {
    if k <= 0.0005 {
        return vec2<f32>(min(a, b), select(0.0, 1.0, b < a));
    }
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    let d = mix(b, a, h) - k * h * (1.0 - h);
    return vec2<f32>(d, 1.0 - h);
}

// Distance to quadratic Bezier curve (approximated cleanly by 10 segments) for magnetic flux arcs.
fn sd_quad_arc(p: vec2<f32>, a: vec2<f32>, ctrl: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
    var best_d = 1e6;
    var best_t = 0.0;
    var prev = a;
    for (var i = 1; i <= 10; i = i + 1) {
        let t = f32(i) * 0.1;
        let mt = 1.0 - t;
        let cur = mt * mt * a + 2.0 * mt * t * ctrl + t * t * b;
        let pa = p - prev;
        let ba = cur - prev;
        let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.00001), 0.0, 1.0);
        let d = length(pa - ba * h);
        if d < best_d {
            best_d = d;
            best_t = (f32(i - 1) + h) * 0.1;
        }
        prev = cur;
    }
    return vec2<f32>(best_d, best_t);
}

fn bead_tint(idx: i32) -> vec3<f32> {
    // Delicate translucent glass-rim channel tints (warm amber, sky cyan, mint jade, coral rose, violet).
    if idx == 0 { return vec3<f32>(1.00, 0.70, 0.24); }
    if idx == 1 { return vec3<f32>(0.24, 0.72, 0.98); }
    if idx == 2 { return vec3<f32>(0.24, 0.84, 0.56); }
    if idx == 3 { return vec3<f32>(1.00, 0.42, 0.30); }
    return vec3<f32>(0.56, 0.48, 0.98);
}

struct MetaSample {
    d: f32,
    tint: vec3<f32>,
    tint_w: f32,
};

fn eval_metaballs(wp: vec2<f32>) -> MetaSample {
    let k = max(u.uField.y, 0.001);
    let drop_scale = u.uField.x;

    var d = sd_teardrop(wp, drop_scale);
    var tint = vec3<f32>(1.0, 0.98, 0.94);
    var tint_w = 0.0;

    let beads = array<vec4<f32>, 5>(u.uBead0, u.uBead1, u.uBead2, u.uBead3, u.uBead4);
    for (var i = 0; i < 5; i = i + 1) {
        let b = beads[i];
        if b.w <= 0.01 || b.z <= 0.005 {
            continue;
        }
        let rad = b.z * b.w;
        let db = length(wp - b.xy) - rad;
        let sm = smin_blend(d, db, k);
        let w_new = sm.y * b.w;
        // Weight each bead's delicate spectral edge tint near its own core
        let proximity = exp(-max(db, 0.0) * 3.4) * b.w;
        let bt = bead_tint(i);
        tint = mix(tint, bt, clamp(w_new * 0.82 + proximity * 0.35, 0.0, 0.92));
        tint_w = max(tint_w, clamp(w_new + proximity * 0.45, 0.0, 1.0));
        d = sm.x;
    }

    return MetaSample(d, tint, tint_w);
}

@fragment
fn main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let res = max(u.iResolution, vec2<f32>(1.0));
    let master = clamp(u.uPill.w, 0.0, 1.0);
    if master <= 0.002 {
        return vec4<f32>(0.0);
    }

    // Expanded `-20%..120%` FX canvas maps back to studio UV `[-0.20..1.20]`.
    let canvas_uv = pos.xy / res;
    let studio_uv = canvas_uv * 1.40 - vec2<f32>(0.20);
    let wp = uv_to_world(studio_uv);

    // Physical AA width vs DPR-independent logical stroke scale.
    let px_aa = 9.5 / max(res.x, 1.0);
    let dpr = max(u.iScale, 1.0);
    let px_s = px_aa * dpr;

    let peel = clamp(u.uState.x, 0.0, 1.0);
    let liquify = clamp(u.uState.y, 0.0, 1.0);
    let wave = clamp(u.uState.z, 0.0, 1.0);
    let snap = clamp(u.uState.w, 0.0, 1.0);
    let field_k = clamp(u.uField.z, 0.0, 1.0);
    let pill_pos = u.uPill.xy;

    var out = vec4<f32>(0.0);

    // ── 1. Exposed MagSafe Cradle Warm Amber Halo & Pogo Contact Shimmer ────────────
    let dock_vis = max(peel, snap);
    if dock_vis > 0.01 {
        let dp = wp - DOCK_CENTER;
        let d_ring = abs(sd_rbox(dp, vec2<f32>(0.38, 0.29), 0.24));
        let ring_core = (1.0 - ramp(0.0, px_s * 1.8 + 0.022, d_ring)) * (0.55 * peel + 0.95 * snap);
        let ring_glow = exp(-d_ring * 8.5) * (0.28 * peel + 0.55 * snap);
        let amber = mix(vec3<f32>(0.98, 0.64, 0.16), vec3<f32>(1.0, 0.88, 0.54), clamp(snap * 0.7 + ring_core * 0.4, 0.0, 1.0));
        out = over(out, amber, clamp(ring_glow + ring_core * 0.65, 0.0, 0.88) * dock_vis);

        // Subtle warm charge sparkle on each of the 3 gold pogo pins when pill peels or snaps home
        let pins = array<f32, 3>(-0.19, 0.0, 0.19);
        for (var i = 0; i < 3; i = i + 1) {
            let pd = length(dp - vec2<f32>(pins[i], 0.0));
            let p_halo = exp(-pd * 16.0) * (0.26 * peel + 0.62 * snap);
            out = over(out, vec3<f32>(1.0, 0.84, 0.44), p_halo * dock_vis);
        }
    }

    // ── 2. Gossamer Magnetic Dipole Flux Arcs (Dock Pogo Pins <-> Floating Coral Pill) ─
    let span = length(pill_pos - DOCK_CENTER);
    if field_k > 0.01 && span > 0.14 {
        let dir = (pill_pos - DOCK_CENTER) / span;
        let perp = vec2<f32>(-dir.y, dir.x);
        let mid = 0.5 * (DOCK_CENTER + pill_pos);
        let bow = min(span * 0.34, 0.72);
        let pin_xs = array<f32, 3>(-0.18, 0.0, 0.18);
        let bows = array<f32, 3>(-bow, 0.06 * bow, bow);

        for (var i = 0; i < 3; i = i + 1) {
            let a = DOCK_CENTER + vec2<f32>(pin_xs[i], 0.0);
            let b = pill_pos + vec2<f32>(pin_xs[i] * 0.45, 0.0);
            let ctrl = mid + perp * bows[i];
            let arc = sd_quad_arc(wp, a, ctrl, b);
            let line_a = (1.0 - ramp(0.0, px_s * 1.45 + 0.014, arc.x)) * 0.48;
            let glow_a = exp(-arc.x * 11.5) * 0.16;
            // Taper gracefully into both endpoints so arcs never clip abruptly
            let end_fade = ramp(0.02, 0.22, arc.y) * (1.0 - ramp(0.78, 0.98, arc.y));
            let col = mix(vec3<f32>(0.98, 0.68, 0.22), vec3<f32>(1.0, 0.44, 0.24), arc.y);
            out = over(out, col, (line_a + glow_a) * end_fade * field_k);
        }
    }

    // ── 3. Expanding Golden Convergence Ring Wave (fires on magnetic dock snap-back) ──
    if wave > 0.005 && wave < 0.995 {
        let fade = ramp(0.0, 0.10, wave) * (1.0 - ramp(0.45, 1.0, wave));
        // Primary golden wave expanding from MagSafe dock across the face & concentric card rings
        let r_wave = 0.22 + wave * 3.85;
        let d_wave = abs(length(wp - DOCK_CENTER) - r_wave);
        let w_core = (1.0 - ramp(0.0, px_s * 2.2 + 0.038, d_wave)) * 0.72 * fade;
        let w_soft = exp(-d_wave * 4.8) * 0.30 * fade;

        // Secondary convergence pulse centered on the porcelain teardrop socket as droplets fuse
        let r_fuse = max(0.08, (1.0 - wave) * 2.10);
        let d_fuse = abs(length(wp - DROP_CENTER) - r_fuse);
        let f_ring = (1.0 - ramp(0.0, px_s * 1.8 + 0.026, d_fuse)) * 0.46 * fade;

        let gold_hot = vec3<f32>(1.0, 0.86, 0.46);
        let gold_warm = vec3<f32>(0.96, 0.60, 0.14);
        out = over(out, mix(gold_warm, gold_hot, clamp(w_core + f_ring, 0.0, 1.0)), clamp(w_soft + w_core + f_ring, 0.0, 0.88));
    }

    // ── 4. Smooth-Min Liquid-Glass Metaballs (Porcelain Teardrop <-> 5 Orbiting Beads) ─
    if liquify > 0.005 {
        // Soft ambient contact shadow slightly down-right on the graphite face / golden card
        let sh_sample = eval_metaballs(wp - vec2<f32>(0.045, -0.085));
        let sh_alpha = (1.0 - ramp(-0.04, 0.24, sh_sample.d)) * 0.26 * liquify;
        out = over(out, vec3<f32>(0.09, 0.06, 0.04), sh_alpha);

        let ms = eval_metaballs(wp);
        if ms.d < px_aa * 3.0 + 0.04 {
            // Finite-difference analytical surface normal for realistic liquid-glass refraction
            let eps = max(px_aa * 1.2, 0.012);
            let gx = eval_metaballs(wp + vec2<f32>(eps, 0.0)).d - eval_metaballs(wp - vec2<f32>(eps, 0.0)).d;
            let gy = eval_metaballs(wp + vec2<f32>(0.0, eps)).d - eval_metaballs(wp - vec2<f32>(0.0, eps)).d;
            let grad = vec2<f32>(gx, gy);
            let glen = max(length(grad), 0.0001);
            let n2 = grad / glen;

            // Dome profile: flat ceramic plateau inside the teardrop, fuller glass dome on beads
            let depth = clamp(-ms.d / 0.22, 0.0, 1.0);
            let slope = sqrt(max(0.0, 1.0 - depth * depth));
            let normal = normalize(vec3<f32>(n2.x * slope, n2.y * slope, max(0.28, depth * 0.92 + 0.22)));

            // Exact Respond Cycles studio lighting: warm cream key (-3, 0, 6), cool rim (3, 4.1, 3), amber kicker (3, -5, 2)
            let key_dir = normalize(vec3<f32>(-0.44, 0.16, 0.88));
            let rim_dir = normalize(vec3<f32>(0.48, 0.65, 0.58));
            let kick_dir = normalize(vec3<f32>(0.46, -0.78, 0.42));
            let view_dir = vec3<f32>(0.0, 0.0, 1.0);

            let ndl_key = max(dot(normal, key_dir), 0.0);
            let ndl_rim = max(dot(normal, rim_dir), 0.0);
            let ndl_kick = max(dot(normal, kick_dir), 0.0);
            let fresnel = pow(1.0 - max(dot(normal, view_dir), 0.0), 2.6);

            // Specular glossy glass highlight from key & cool top-right studio softbox
            let half_key = normalize(key_dir + view_dir);
            let spec_key = pow(max(dot(normal, half_key), 0.0), 42.0);
            let half_rim = normalize(rim_dir + view_dir);
            let spec_rim = pow(max(dot(normal, half_rim), 0.0), 22.0);

            // Porcelain-white core transitioning smoothly into refractive pearl glass with subtle
            // channel-colored Fresnel rim & warm subsurface bounce as droplets separate!
            let tint_amt = clamp(ms.tint_w * liquify, 0.0, 1.0);
            let porcelain = vec3<f32>(0.97, 0.96, 0.95);
            let pearl_body = mix(porcelain, mix(vec3<f32>(0.96, 0.95, 0.96), ms.tint, 0.24), tint_amt);
            var col = pearl_body * (0.64 + 0.34 * ndl_key)
                + vec3<f32>(0.92, 0.95, 1.0) * (0.14 * ndl_rim)
                + vec3<f32>(1.0, 0.78, 0.48) * (0.12 * ndl_kick);

            // Refractive colored caustic edge + crisp studio glass specular
            col = mix(col, mix(vec3<f32>(1.0, 0.98, 0.94), ms.tint, 0.68), fresnel * (0.28 + 0.58 * tint_amt));
            col = col + vec3<f32>(1.0, 0.99, 0.96) * (spec_key * 0.68 + spec_rim * 0.26);

            // Subtle dark obsidian meniscus edge at silhouette for razor contrast against golden card
            let edge_rim = (1.0 - depth) * 0.14 * tint_amt;
            col = mix(col, ms.tint * 0.55 + vec3<f32>(0.18, 0.14, 0.12), edge_rim);

            let body_alpha = (1.0 - ramp(-px_aa * 0.7, px_aa * 0.9, ms.d)) * liquify;
            out = over(out, col, body_alpha);
        }
    }

    // Strictly enforce premultiplied alpha invariant (`0 <= rgb <= a <= 1`).
    let a = clamp(out.a * master, 0.0, 1.0);
    let rgb = clamp(out.rgb * master, vec3<f32>(0.0), vec3<f32>(a));
    return vec4<f32>(rgb, a);
}
