// Lead pouring on New Year's Day. The dot melts, falls into cold water and sets as a figure.
//
// Everything liquid is one field: strokes with round ends that flow into each other. The field and
// its slope are known in closed form, so a pixel is shaded from a single pass over the strokes.

struct Uniforms {
    iResolution: vec2<f32>,
    iTime: f32,
    // Size of the picture in points, and where things are in it.
    uSize: vec2<f32>,
    uDot: vec3<f32>,
    // Center of the figure and the side of its square.
    uPool: vec3<f32>,
    uSeed: f32,
    // The dent of an eye: center and radius.
    uEye: vec3<f32>,
    // Strokes of the figure, from .xy to .zw, on a square of 24 around its center.
    uS0: vec4<f32>, uS1: vec4<f32>, uS2: vec4<f32>, uS3: vec4<f32>,
    uS4: vec4<f32>, uS5: vec4<f32>, uS6: vec4<f32>, uS7: vec4<f32>,
    uS8: vec4<f32>, uS9: vec4<f32>, uS10: vec4<f32>, uS11: vec4<f32>,
    uS12: vec4<f32>, uS13: vec4<f32>, uS14: vec4<f32>, uS15: vec4<f32>,
    // Radii at both ends, two strokes each. Unused strokes have none.
    uR0: vec4<f32>, uR1: vec4<f32>, uR2: vec4<f32>, uR3: vec4<f32>,
    uR4: vec4<f32>, uR5: vec4<f32>, uR6: vec4<f32>, uR7: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: Uniforms;

// Seconds at which the drop lets go, hits the water, and has its shape.
const PINCH: f32 = 0.75;
const SPLASH: f32 = 1.25;
const SET: f32 = 1.3;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x * 7.13);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let w = f * f * (3.0 - 2.0 * f);
    let top = mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), w.x);
    let bottom = mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), w.x);
    return mix(top, bottom, w.y);
}

fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / (b - a), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

// One stroke: .xy its slope and .z its strength, both weighted, and .w the weight.
fn stroke(p: vec2<f32>, s: vec4<f32>, r: vec2<f32>, soft: f32) -> vec4<f32> {
    if (r.x + r.y <= 0.001) {
        return vec4<f32>(0.0);
    }
    let along = s.zw - s.xy;
    let t = clamp(dot(p - s.xy, along) / max(dot(along, along), 0.0001), 0.0, 1.0);
    let radius = max(mix(r.x, r.y, t), 0.001);
    let away = p - s.xy - along * t;
    // Zero on the edge, half the radius in the middle, and smooth everywhere.
    let inside = (radius * radius - dot(away, away)) / (2.0 * radius);
    // Half as much at the ends, or the joint of two strokes is thicker than the rest.
    let from_end = min(t, 1.0 - t) * length(along) / radius;
    let weight = exp(clamp(inside * soft, -40.0, 40.0)) * (0.5 + 0.5 * ramp(0.0, 1.0, from_end));
    return vec4<f32>(away / radius * weight, inside * weight, weight);
}

// Slope, and how far inside the liquid a point is.
fn join(sum: vec4<f32>, soft: f32) -> vec3<f32> {
    if (sum.w <= 0.0) {
        return vec3<f32>(0.0, 0.0, -99.0);
    }
    return vec3<f32>(sum.xy / sum.w, log(sum.w) / soft);
}

// The figure, `grown` from a round blob at 0 to its shape at 1.
fn figure(p: vec2<f32>, grown: f32, wobble: f32) -> vec3<f32> {
    let reach = mix(0.22, 1.0, grown);
    let q = p / reach;
    let fat = mix(0.6, 1.0, grown);
    let soft = mix(0.5, 4.6, grown);
    var sum = stroke(q, u.uS0, u.uR0.xy * fat, soft) + stroke(q, u.uS1, u.uR0.zw * fat, soft);
    sum = sum + stroke(q, u.uS2, u.uR1.xy * fat, soft) + stroke(q, u.uS3, u.uR1.zw * fat, soft);
    sum = sum + stroke(q, u.uS4, u.uR2.xy * fat, soft) + stroke(q, u.uS5, u.uR2.zw * fat, soft);
    sum = sum + stroke(q, u.uS6, u.uR3.xy * fat, soft) + stroke(q, u.uS7, u.uR3.zw * fat, soft);
    sum = sum + stroke(q, u.uS8, u.uR4.xy * fat, soft) + stroke(q, u.uS9, u.uR4.zw * fat, soft);
    sum = sum + stroke(q, u.uS10, u.uR5.xy * fat, soft) + stroke(q, u.uS11, u.uR5.zw * fat, soft);
    sum = sum + stroke(q, u.uS12, u.uR6.xy * fat, soft) + stroke(q, u.uS13, u.uR6.zw * fat, soft);
    sum = sum + stroke(q, u.uS14, u.uR7.xy * fat, soft) + stroke(q, u.uS15, u.uR7.zw * fat, soft);
    let shape = join(sum, soft);
    // The blob the drop became: it quivers, and runs out into the strokes.
    let round = 5.2 * (1.0 - grown) + 0.001;
    let angle = atan2(p.y, p.x + 0.0001);
    let edge = round * (1.0 + wobble * (0.05 * sin(angle * 5.0 + u.iTime * 9.0) + 0.07 * sin(angle * 3.0 - u.iTime * 7.0)));
    let blob = vec3<f32>(p / edge, (edge * edge - dot(p, p)) / (2.0 * edge));
    let k = 1.1;
    let a = exp(clamp(shape.z * reach * k, -40.0, 40.0));
    let b = exp(clamp(blob.z * k, -40.0, 40.0)) * (1.0 - ramp(0.75, 1.0, grown));
    return vec3<f32>((shape.xy * a + blob.xy * b) / (a + b), log(a + b) / k);
}

// A room as dull metal sees it: a wide window above, a paler wall at the side, the site's blue below.
fn room(ray: vec3<f32>) -> vec3<f32> {
    let up = -ray.y;
    let wall = mix(vec3<f32>(0.13, 0.135, 0.16), vec3<f32>(0.56, 0.58, 0.64), ramp(-0.85, 0.8, up));
    let window = ramp(0.0, 0.62, up) * (1.0 - ramp(0.72, 1.0, up)) * ramp(-1.05, -0.45, ray.x) * (1.0 - ramp(0.0, 0.7, ray.x));
    let side = ramp(0.45, 0.85, ray.x) * ramp(-0.7, 0.1, up);
    let below = ramp(0.35, 1.0, -up);
    return wall
        + vec3<f32>(0.52, 0.51, 0.49) * window
        + vec3<f32>(0.20, 0.23, 0.30) * side
        + vec3<f32>(0.05, 0.10, 0.30) * below;
}

// Glowing metal from dull red to nearly white.
fn ember(heat: f32) -> vec3<f32> {
    let h = clamp(heat, 0.0, 1.0);
    return vec3<f32>(ramp(0.0, 0.42, h), 0.88 * ramp(0.22, 1.05, h), 0.62 * ramp(0.62, 1.15, h));
}

// The surface of the metal for a field in units of `scale` points.
fn metal(field: vec3<f32>, p: vec2<f32>, heat: f32, cast_: f32, turn: f32) -> vec4<f32> {
    let depth = max(field.z, 0.0);
    // Lead that sets in water is never quite smooth.
    let g = p * 0.62 + u.uSeed;
    let e = 0.22;
    let n0 = noise(g);
    let rough = vec2<f32>(noise(g + vec2<f32>(e, 0.0)) - n0, noise(g + vec2<f32>(0.0, e)) - n0) / e;
    let h = p * 2.3 + u.uSeed * 3.0;
    let n1 = noise(h);
    let fine = vec2<f32>(noise(h + vec2<f32>(e, 0.0)) - n1, noise(h + vec2<f32>(0.0, e)) - n1) / e;
    var slope = field.xy * 1.15 - (rough * 0.42 + fine * 0.10) * cast_ * ramp(0.0, 0.7, depth);
    let toward = (p - u.uEye.xy) / max(u.uEye.z, 0.001);
    let eye = (1.0 - ramp(0.55, 1.0, length(toward))) * step(0.001, u.uEye.z) * cast_;
    slope = slope - toward * eye * 1.5;
    let normal = normalize(vec3<f32>(slope, sqrt(depth * 1.9) + 0.05));
    let ray = vec3<f32>(2.0 * normal.z * normal.xy, 2.0 * normal.z * normal.z - 1.0);
    let turned = vec3<f32>(ray.x * cos(turn) + ray.z * sin(turn), ray.y, ray.z * cos(turn) - ray.x * sin(turn));
    let rim = pow(1.0 - normal.z, 3.0);
    let grain = 1.0 + (noise(p * 9.0) - 0.5) * 0.10 * cast_;
    var color = room(turned) * mix(vec3<f32>(0.93, 0.95, 1.0), vec3<f32>(1.0), rim) * grain;
    // A small sharp glint on top of the satin.
    let glint = pow(max(dot(turned, vec3<f32>(-0.42, -0.66, 0.62)), 0.0), 38.0);
    color = (color + glint * 0.55) * (1.0 - eye * 0.72);
    // Thin places cool first, and a dark skin forms on them.
    let skin = noise(p * 0.9 + vec2<f32>(u.uSeed * 2.0, u.iTime * 0.35));
    let local = heat * (0.62 + 0.30 * min(depth, 2.0)) * mix(1.0, 0.55 + 0.9 * skin, ramp(0.0, 0.5, 1.0 - heat));
    let glow = clamp(local * 1.15, 0.0, 1.0);
    color = mix(color, ember(local) * (0.72 + 0.28 * normal.z) + color * 0.22, ramp(0.04, 0.66, glow));
    return vec4<f32>(min(color, vec3<f32>(1.0)), 1.0);
}

fn over(below: vec4<f32>, color: vec3<f32>, alpha: f32) -> vec4<f32> {
    let a = clamp(alpha, 0.0, 1.0);
    return vec4<f32>(color * a, a) + below * (1.0 - a);
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = pos.xy / max(u.iResolution, vec2<f32>(1.0)) * u.uSize;
    let sharp = max(u.iResolution.x, 1.0) / max(u.uSize.x, 1.0);
    let t = u.iTime;
    let start = u.uDot.xy;
    let r = u.uDot.z;
    let pool = u.uPool.xy;
    let side = u.uPool.z;
    let unit = side / 33.0;
    var out = vec4<f32>(0.0);

    if (t < SPLASH) {
        let heat = ramp(0.0, 0.55, t);
        let falling = clamp((t - PINCH) / (SPLASH - PINCH), 0.0, 1.0);
        let sag = ramp(0.25, PINCH, t);
        let at = vec2<f32>(mix(start.x, pool.x, ramp(PINCH, SPLASH, t)), mix(start.y + sag * r * 3.2, pool.y, falling * falling));
        let size = r * (1.0 + sag * 0.45 + falling * 1.5);
        let d = p - at;
        let halo = exp(-dot(d, d) / (size * size * 11.0));
        out = over(out, vec3<f32>(1.0, 0.45, 0.13), halo * 0.42 * heat);

        let soft = 2.2 / r;
        let lift = vec2<f32>((start.x - at.x) * 0.02, -size * (0.4 + sag * 0.9 + falling * 1.2));
        var sum = stroke(p, vec4<f32>(at + lift, at), vec2<f32>(size * mix(0.9, 0.18, sag), size), soft);
        // What hangs on the letter, and the thread that breaks.
        let left = 1.0 - ramp(PINCH - 0.1, PINCH + 0.2, t);
        if (left > 0.01) {
            let neck = r * mix(1.0, 0.16, ramp(0.2, PINCH, t)) * left;
            let hang = r * mix(1.0, 0.5, sag) * left;
            sum = sum + stroke(p, vec4<f32>(start, start), vec2<f32>(hang, hang), soft);
            sum = sum + stroke(p, vec4<f32>(start, mix(at, start, ramp(PINCH, PINCH + 0.2, t) * 0.7)), vec2<f32>(neck, neck), soft);
        }
        let field = join(sum, soft);
        let cover = clamp(field.z * sharp + 0.5, 0.0, 1.0);
        if (cover > 0.0) {
            let scaled = vec3<f32>(field.xy, field.z / (r * 0.55));
            let hot = metal(scaled, d / unit, 0.95, 0.0, 0.0).rgb;
            out = over(out, mix(vec3<f32>(0.384, 0.518, 1.0), hot, heat), cover);
        }
        return out;
    }

    let s = t - SPLASH;
    let heat = pow(1.0 - ramp(0.1, 1.7, s), 1.3);
    let afloat = ramp(1.0, 2.2, s);
    let tilt = sin(s * 1.1) * 0.035 * afloat;
    let rise = pool + vec2<f32>(0.0, sin(s * 1.7) * 4.0 * afloat);
    let away = p - rise;
    let local = vec2<f32>(away.x * cos(tilt) + away.y * sin(tilt), away.y * cos(tilt) - away.x * sin(tilt)) / unit;

    // Rings on the water.
    let water = pool + vec2<f32>(0.0, side * 0.15);
    let flat_ = (p - water) * vec2<f32>(1.0, 3.1);
    let far = length(flat_);
    if (s < 2.4) {
        var ring = 0.0;
        for (var i = 0; i < 4; i = i + 1) {
            let q = (s - f32(i) * 0.17) / 1.7;
            if (q > 0.0 && q < 1.0) {
                let radius = side * (0.08 + 0.92 * sqrt(q));
                let wide = 1.6 + 5.0 * q;
                let off = (far - radius) / wide;
                ring = ring + exp(-off * off) * (1.0 - q) * (1.0 - q) * (0.65 + 0.35 * flat_.y / max(far, 1.0));
            }
        }
        out = over(out, vec3<f32>(0.62, 0.74, 1.0), ring * 0.5);
    }

    // The room around the glow, then the shadow under the figure.
    let warm = exp(-dot(away, away) / (side * side * 0.16)) * heat;
    out = over(out, vec3<f32>(1.0, 0.43, 0.12), warm * 0.40);

    // Drops thrown up by the splash.
    if (s < 1.0) {
        for (var i = 0; i < 14; i = i + 1) {
            let n = f32(i) + u.uSeed;
            let angle = 3.14159 * (0.10 + 0.80 * hash(vec2<f32>(n, 1.7)));
            let speed = side * (0.55 + 0.80 * hash(vec2<f32>(n, 5.3)));
            let spot = pool + vec2<f32>(cos(angle) * speed * s, side * 0.1 - sin(angle) * speed * s + side * 1.7 * s * s);
            let big = (1.2 + 2.8 * hash(vec2<f32>(n, 9.1))) * (1.0 - s * 0.7);
            let d = p - spot;
            let cover = clamp((big - length(d)) * sharp + 0.5, 0.0, 1.0);
            if (cover > 0.0) {
                let lit = 0.55 + 0.45 * ramp(-0.2, 0.9, dot(d, vec2<f32>(-0.45, -0.9)) / big);
                out = over(out, vec3<f32>(0.70, 0.82, 1.0) * lit, cover * (1.0 - ramp(0.55, 1.0, s)));
            }
        }
    }

    let grown = ramp(0.0, SET - 0.1, s);
    let swell = 1.0 - pow(1.0 - min(s / 0.55, 1.0), 3.0);
    let size = mix(0.42, 1.0, swell);
    if (abs(local.x) < 18.0 && abs(local.y) < 18.0) {
        let bent = local + (vec2<f32>(noise(local * 0.45 + u.uSeed), noise(local * 0.45 + u.uSeed + 31.0)) - 0.5) * 0.9 * grown;
        let shade = figure((bent - vec2<f32>(0.0, 1.7)) / size, grown, 0.0);
        out = over(out, vec3<f32>(0.0, 0.0, 0.01), ramp(-2.6, 1.6, shade.z) * 0.6 * (1.0 - heat));
        let field = figure(bent / size, grown, 1.0 - grown);
        let cover = clamp(field.z * size * unit * sharp + 0.5, 0.0, 1.0);
        if (cover > 0.0) {
            let turn = sin(s * 0.9) * 0.16 * afloat;
            out = over(out, metal(field, bent, heat, grown, turn).rgb, cover);
        }
    }

    // Steam.
    if (s > 0.1 && s < 3.2) {
        let high = (pool.y - p.y) / side;
        let sway = (p.x - pool.x) / side + 0.07 * sin(high * 6.0 - s * 2.2);
        let column = exp(-sway * sway * mix(26.0, 9.0, clamp(high, 0.0, 1.0)));
        let q = vec2<f32>(sway * 7.0 + u.uSeed, high * 5.0 - s * 2.6);
        let cloud = noise(q * 0.7) * 0.72 + noise(q * 1.6 + 7.0) * 0.28;
        let body = ramp(0.25, 0.95, cloud) * column * ramp(-0.15, 0.15, high) * (1.0 - ramp(0.35, 0.95, high - s * 0.05));
        out = over(out, vec3<f32>(0.86, 0.90, 1.0), body * 0.30 * ramp(0.1, 0.5, s) * (1.0 - ramp(1.5, 3.2, s)));
    }
    return out;
}
