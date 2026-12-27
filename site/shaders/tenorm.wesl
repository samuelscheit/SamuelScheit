// Tenorm dry-stack masonry effects (expanded 1.4x studio viewport, inset -20% on all sides so
// rubble shadows and dust never clip at the [0..1] studio edge).
//
// Rendered in two strictly Z-ordered passes controlled by `uParams.z`:
//   - Pass 0 (behind dynamic pieces): floor contact AO shadows + base-bed overhang cast shadow.
//   - Pass 1 (in front of dynamic pieces, mounted only while puffs fly): terracotta stone dust.

struct Uniforms {
    iResolution: vec2<f32>,
    // .xy = slide axis unit vector, .z = pass mode (0.0 = back shadows, 1.0 = front dust), .w = unused.
    uParams: vec4<f32>,
    // Base-to-drum-1 cast shadow: .xy = lower base joint center, .zw = upper drum-1 joint center.
    uJoint0: vec4<f32>,
    // Base-to-drum-1 radii (.xy = rx, ry), shadow strength (.z), unused (.w).
    uJointR0: vec4<f32>,
    // 4 floor contact shadows: .xy = contact center in studio [0..1], .z = half-width, .w = intensity.
    uFloor0: vec4<f32>,
    uFloor1: vec4<f32>,
    uFloor2: vec4<f32>,
    uFloor3: vec4<f32>,
    // 8 terracotta stone-dust puffs: .xy = emitter in studio [0..1], .z = age (0..1), .w = radius.
    uDust0: vec4<f32>,
    uDust1: vec4<f32>,
    uDust2: vec4<f32>,
    uDust3: vec4<f32>,
    uDust4: vec4<f32>,
    uDust5: vec4<f32>,
    uDust6: vec4<f32>,
    uDust7: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: Uniforms;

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

fn over(below: vec4<f32>, color: vec3<f32>, alpha: f32) -> vec4<f32> {
    let a = clamp(alpha, 0.0, 1.0);
    return vec4<f32>(color * a, a) + below * (1.0 - a);
}

fn blend_premul(below: vec4<f32>, above: vec4<f32>) -> vec4<f32> {
    return above + below * (1.0 - above.a);
}

fn to_joint_frame(d: vec2<f32>, ax: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(d.x * ax.x + d.y * ax.y, -d.x * ax.y + d.y * ax.x);
}

// Soft directional shadow cast by drum-1 onto the stationary base's exposed stone bed.
// Drawn strictly behind drum-1 so drum-1's real Cycles alpha naturally occludes its own front wall.
fn base_joint_shadow(uv: vec2<f32>, joint: vec4<f32>, radii: vec4<f32>, ax: vec2<f32>) -> f32 {
    if (radii.z <= 0.002) {
        return 0.0;
    }
    let rx = max(radii.x, 0.01);
    let ry = max(radii.y, 0.01);
    let lo_l = to_joint_frame(uv - joint.xy, ax);
    let d_lo = length(vec2<f32>(lo_l.x / rx, lo_l.y / ry));
    let in_lower = 1.0 - ramp(0.84, 0.99, d_lo);
    if (in_lower <= 0.001) {
        return 0.0;
    }
    let cast_l = to_joint_frame(uv - (joint.zw + vec2<f32>(0.022, 0.018)), ax);
    let d_cast = length(vec2<f32>(cast_l.x / (rx * 1.04), cast_l.y / (ry * 1.12)));
    let penumbra = 1.0 - ramp(0.70, 1.24, d_cast);
    return in_lower * penumbra * radii.z * 0.42;
}

// Ambient occlusion shadow grounding a tumbled drum or capital against the card floor.
fn floor_shadow(uv: vec2<f32>, fl: vec4<f32>) -> f32 {
    if (fl.w <= 0.002 || fl.z <= 0.002) {
        return 0.0;
    }
    let d = uv - fl.xy;
    let rx = fl.z * 1.08;
    let ry = mix(0.012, 0.026, step(0.0, d.y));
    let r2 = (d.x * d.x) / (rx * rx) + (d.y * d.y) / (ry * ry);
    return exp(-r2 * 2.1) * fl.w * 0.34;
}

// Sunlit terracotta masonry dust puff plus 4 tiny ballistic grit flecks.
fn dust_puff(uv: vec2<f32>, puff: vec4<f32>, seed: f32) -> vec4<f32> {
    let age = puff.z;
    if (age <= 0.001 || age >= 0.999 || puff.w <= 0.001) {
        return vec4<f32>(0.0);
    }
    let spread = puff.w * (0.42 + 1.25 * sqrt(age));
    let drift = vec2<f32>(
        (hash(vec2<f32>(seed, 1.3)) - 0.5) * 0.03 * age,
        0.024 * age * age - 0.012 * age
    );
    let d = uv - (puff.xy + drift);
    let dist = length(d) / max(spread, 0.001);
    let fade = ramp(0.0, 0.11, age) * pow(1.0 - age, 1.55);

    var out = vec4<f32>(0.0);
    if (dist < 1.6) {
        let q = d / max(spread, 0.001) * 2.4 + vec2<f32>(seed * 3.1, -age * 1.6);
        let cloud = noise(q) * 0.65 + noise(q * 2.3 + 5.7) * 0.35;
        let soft = exp(-dist * dist * 1.65) * ramp(0.24, 0.88, cloud);
        let col = mix(vec3<f32>(0.97, 0.56, 0.38), vec3<f32>(1.0, 0.84, 0.74), cloud);
        out = over(out, col, soft * fade * 0.62);
    }

    if (age < 0.72) {
        let grit_fade = 1.0 - ramp(0.32, 0.72, age);
        for (var i = 0; i < 4; i = i + 1) {
            let fi = f32(i) + seed * 11.0;
            let ang = 6.28318 * hash(vec2<f32>(fi, 2.9));
            let spd = puff.w * (1.1 + 1.4 * hash(vec2<f32>(fi, 6.1)));
            let gpos = puff.xy + vec2<f32>(
                cos(ang) * spd * age,
                sin(ang) * spd * age * 0.55 + 0.16 * age * age
            );
            let gr = 0.0042 + 0.0030 * hash(vec2<f32>(fi, 9.4));
            let gd = length(uv - gpos);
            let cov = 1.0 - ramp(gr * 0.55, gr * 1.25, gd);
            if (cov > 0.001) {
                let gcol = mix(
                    vec3<f32>(0.88, 0.24, 0.07),
                    vec3<f32>(0.99, 0.54, 0.32),
                    hash(vec2<f32>(fi, 4.2))
                );
                out = over(out, gcol, cov * grit_fade * 0.88);
            }
        }
    }
    return out;
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    // Remap expanded canvas (-20%..120%) back into canonical studio [0..1] coordinates.
    let uv = (pos.xy / max(u.iResolution, vec2<f32>(1.0))) * 1.4 - vec2<f32>(0.2, 0.2);
    let ax = u.uParams.xy;
    var out = vec4<f32>(0.0);

    if (u.uParams.z < 0.5) {
        // Back pass: floor AO shadows + base-bed cast overhang shadow (both strictly behind drums).
        let fl_a = max(
            max(floor_shadow(uv, u.uFloor0), floor_shadow(uv, u.uFloor1)),
            max(floor_shadow(uv, u.uFloor2), floor_shadow(uv, u.uFloor3))
        );
        if (fl_a > 0.001) {
            out = over(out, vec3<f32>(0.34, 0.11, 0.04), fl_a);
        }
        let sh_a = base_joint_shadow(uv, u.uJoint0, u.uJointR0, ax);
        if (sh_a > 0.001) {
            out = over(out, vec3<f32>(0.36, 0.07, 0.02), sh_a);
        }
        return out;
    }

    // Front pass: terracotta dust puffs and stone grit flecks.
    out = blend_premul(out, dust_puff(uv, u.uDust0, 1.1));
    out = blend_premul(out, dust_puff(uv, u.uDust1, 2.3));
    out = blend_premul(out, dust_puff(uv, u.uDust2, 3.7));
    out = blend_premul(out, dust_puff(uv, u.uDust3, 5.1));
    out = blend_premul(out, dust_puff(uv, u.uDust4, 6.9));
    out = blend_premul(out, dust_puff(uv, u.uDust5, 8.3));
    out = blend_premul(out, dust_puff(uv, u.uDust6, 9.7));
    out = blend_premul(out, dust_puff(uv, u.uDust7, 11.3));
    return out;
}
