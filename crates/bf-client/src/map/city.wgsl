// The cities up close (`cities.rs`), drawn into a texture of the size of the map on screen: the
// ground of each, then the shadows, then the buildings. `fs_over` lays the texture on the map.
// The map is seen from above; what stands on it leans north, so its south side shows.

struct Uniforms {
    zoom: f32,  // pixels per texel
    shown: f32, // 0 to 1
    size: vec2<f32>,
    tilt: f32,
    _pad0: f32,
    _pad1: vec2<f32>,
};

@group(0) @binding(0) var<uniform> u: Uniforms;
// What the map's shader reads up close: the water and the rivers stay clear of the ground.
@group(1) @binding(0) var near_ids: texture_2d<u32>;
@group(1) @binding(2) var near_rivers: texture_2d<f32>;

// Towards the sun, from the south-west as the map lies (y down).
const SUN: vec3<f32> = vec3<f32>(-0.50, 0.45, 0.74);
// How much of its height a building shows.
const LEAN: f32 = 0.72;
// Taller than anything, in texels.
const CEILING: f32 = 4.0;

// The flat sheet leaning away by `u.tilt`, as `Camera::to_screen` has it.
fn lay(p: vec4<f32>) -> vec4<f32> {
    let w = 1.0 + p.y * sin(u.tilt) * 0.25;
    return vec4<f32>(p.x, p.y * cos(u.tilt), p.z * w, w);
}

fn clip(at: vec3<f32>, city: vec2<f32>) -> vec4<f32> {
    let px = (at.xy + city) * u.zoom - vec2<f32>(0.0, at.z * LEAN * u.zoom);
    let p = px / u.size * 2.0 - 1.0;
    // Along one line of sight, what is higher is nearer.
    return lay(vec4<f32>(p.x, -p.y, 1.0 - at.z / CEILING, 1.0));
}

fn hash(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(0.1031, 0.1030));
    q += dot(q, q.yx + 33.33);
    return fract((q.x + q.y) * q.x);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let k = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), k.x),
        mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), k.x),
        k.y,
    );
}

struct Ground {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) at: vec2<f32>,
};

@vertex
fn vs_ground(
    @location(0) at: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) city: vec2<f32>,
) -> Ground {
    return Ground(clip(vec3<f32>(at, 0.0), city), color, at);
}

@fragment
fn fs_ground(in: Ground) -> @location(0) vec4<f32> {
    let px = vec2<i32>(in.pos.xy);
    // Off the water, and off the line of the coast.
    let last = vec2<i32>(textureDimensions(near_ids)) - 1;
    var dry = textureLoad(near_ids, px, 0).r != 0u;
    dry = dry && textureLoad(near_ids, clamp(px + vec2<i32>(2, 0), vec2<i32>(0), last), 0).r != 0u;
    dry = dry && textureLoad(near_ids, clamp(px - vec2<i32>(2, 0), vec2<i32>(0), last), 0).r != 0u;
    dry = dry && textureLoad(near_ids, clamp(px + vec2<i32>(0, 2), vec2<i32>(0), last), 0).r != 0u;
    dry = dry && textureLoad(near_ids, clamp(px - vec2<i32>(0, 2), vec2<i32>(0), last), 0).r != 0u;
    if (!dry) { discard; }
    // The broad water under a bridge, the only blue here, goes over the line of its river.
    let river = select(textureLoad(near_rivers, px, 0).r, 0.0, in.color.b > in.color.r + 0.15);
    let a = in.color.a * (1.0 - smoothstep(0.0, 0.5, river));
    return vec4<f32>(in.color.rgb * (0.97 + 0.06 * noise(in.at * 12.0)) * a, a);
}

struct Solid {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) z: f32,
    @location(4) @interpolate(flat) skin: u32,
};

@vertex
fn vs_solid(
    @location(0) at: vec3<f32>,
    @location(1) normal: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) city: vec2<f32>,
) -> Solid {
    let skin = u32(round(normal.w * 127.0));
    return Solid(clip(at, city), color.rgb, normal.xyz, uv, at.z, skin);
}

@vertex
fn vs_shadow(@location(0) at: vec3<f32>, @location(4) city: vec2<f32>) -> @builtin(position) vec4<f32> {
    return clip(vec3<f32>(at.xy - SUN.xy / SUN.z * at.z, 0.0), city);
}

@fragment
fn fs_shadow() -> @location(0) vec4<f32> {
    return vec4<f32>(vec3<f32>(0.07, 0.07, 0.13) * 0.40, 0.40);
}

@fragment
fn fs_solid(in: Solid) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    var c = in.color;
    // Windows and tiles only where they are wider than the pixels.
    let sharp = smoothstep(0.030, 0.008, 1.0 / (u.zoom * 1.5));
    if (in.skin == 1u) {
        let q = in.uv / vec2<f32>(0.046, 0.052);
        let f = fract(q);
        let pane = step(0.30, f.x) * step(f.x, 0.68) * step(0.26, f.y) * step(f.y, 0.76);
        let lamp = step(0.90, hash(floor(q) + floor(in.color.xy * 90.0)));
        c = mix(c, mix(vec3<f32>(0.20, 0.21, 0.25), vec3<f32>(0.98, 0.80, 0.42), lamp), pane * sharp * 0.82);
        c *= 1.0 - 0.10 * step(0.93, f.y) * sharp;
    } else if (in.skin == 2u) {
        c *= 1.0 - 0.13 * sharp * step(0.5, fract(in.uv.y / 0.018));
        c *= 0.93 + 0.14 * noise(in.uv * 30.0);
    } else if (in.skin == 3u) {
        let q = in.uv / vec2<f32>(0.040, 0.045);
        let f = fract(q);
        let pane = step(0.12, f.x) * step(0.16, f.y) * (0.35 + 0.65 * hash(floor(q)));
        c = mix(c, c * 1.35 + 0.05, pane * sharp);
    }
    c *= mix(0.72, 1.0, smoothstep(0.0, 0.10, in.z));
    let light = vec3<f32>(0.56, 0.58, 0.66)
        + vec3<f32>(0.62, 0.55, 0.42) * max(0.0, dot(n, SUN))
        + 0.05 * n.z;
    return vec4<f32>(c * light, 1.0);
}

@group(0) @binding(1) var drawn: texture_2d<f32>;

struct Over {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_over(@builtin(vertex_index) i: u32) -> Over {
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    return Over(vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0), vec2<f32>(x, y));
}

@fragment
fn fs_over(in: Over) -> @location(0) vec4<f32> {
    return textureLoad(drawn, vec2<i32>(in.uv * u.size), 0) * u.shown;
}
