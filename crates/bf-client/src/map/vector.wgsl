// The provinces and their borders up close, drawn into two textures the map's shader reads:
// the province under each pixel (`fs_fill`) and how much of each kind of border covers it
// (`fs_line`: r = country or coast, g = state, b = province, a = the selected country's outline).
// The rivers go into a third one (`fs_river`: r = how much of the pixel is river, g = how deep it
// lies in the farms along it: 0.5 is their edge, 1 a texel inside).

struct Uniforms {
    origin: vec2<f32>,  // texel at the top-left corner
    zoom: f32,          // pixels per texel
    selected: u32,
    size: vec2<f32>,    // of the textures
    rivers: u32,
    tilt: f32,
};

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var owners: texture_2d<u32>;

const STEP: f32 = 1.0 / 64.0;

fn to_px(steps: vec2<u32>) -> vec2<f32> {
    return (vec2<f32>(steps) * STEP - u.origin) * u.zoom;
}

// The flat sheet leaning away by `u.tilt`, as `Camera::to_screen` has it.
fn lay(p: vec4<f32>) -> vec4<f32> {
    let w = 1.0 + p.y * sin(u.tilt) * 0.25;
    return vec4<f32>(p.x, p.y * cos(u.tilt), p.z * w, w);
}

fn to_clip(px: vec2<f32>) -> vec4<f32> {
    let p = px / u.size * 2.0 - 1.0;
    return lay(vec4<f32>(p.x, -p.y, 0.0, 1.0));
}

struct Fill {
    @builtin(position) pos: vec4<f32>,
    @location(0) @interpolate(flat) id: u32,
};

@vertex
fn vs_fill(@location(0) c: vec2<u32>) -> Fill {
    let steps = vec2<u32>(c.x & 0xFFFFFu, (c.x >> 20u) | ((c.y & 0x7Fu) << 12u));
    return Fill(to_clip(to_px(steps)), c.y >> 7u);
}

@fragment
fn fs_fill(in: Fill) -> @location(0) u32 {
    return in.id;
}

struct Line {
    @builtin(position) pos: vec4<f32>,
    // Pixels along the stretch and across it.
    @location(0) at: vec2<f32>,
    @location(1) @interpolate(flat) len: f32,
    @location(2) @interpolate(flat) half_width: f32,
    @location(3) @interpolate(flat) kind: vec4<f32>,
};

// Owner index in bits 0-14, state in bits 16-31; 0 for water.
fn entry(id: u32) -> u32 {
    if (id == 0u) { return 0u; }
    return textureLoad(owners, vec2<i32>(i32(id % 256u), i32(id / 256u)), 0).r;
}

@vertex
fn vs_line(
    @builtin(vertex_index) i: u32,
    @location(0) head: vec3<u32>,
    @location(1) next: vec3<u32>,
) -> Line {
    var out: Line;
    out.pos = vec4<f32>(0.0, 0.0, 2.0, 1.0);
    if (head.z == 0u) { return out; }
    let left = head.z & 0xFFFFu;
    let right = head.z >> 16u;
    let l = entry(left);
    let r = entry(right);
    let coast = left == 0u || right == 0u;
    // How far in the camera is, as in the map's shader: states stand out from provinces.
    let near = 1.0 - smoothstep(1.5, 6.0, 1.0 / u.zoom);
    let lo = l & 0x7FFFu;
    let ro = r & 0x7FFFu;
    if (lo != ro) {
        out.kind = vec4<f32>(select(0.85, 0.7, coast), 0.0, 0.0, 0.0);
        out.half_width = select(1.3, 0.9, coast);
        if (u.selected != 0u && (lo == u.selected || ro == u.selected)) {
            out.kind.a = 1.0;
        }
    } else if (!coast && (l >> 16u) != (r >> 16u)) {
        out.kind = vec4<f32>(0.0, 1.0, 0.0, 0.0);
        out.half_width = 1.3 * (1.0 + near) * 0.75;
    } else {
        out.kind = vec4<f32>(0.0, 0.0, 1.0, 0.0);
        out.half_width = 0.9;
    }
    place(&out, i, head.xy, next.xy);
    return out;
}

const BANK_STEPS: f32 = 1024.0;
// Room for the ragged edge of the farms, in texels (`ground_at` in the map's shader).
const FRAY: f32 = 0.3;

struct River {
    @builtin(position) pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) @interpolate(flat) len: f32,
    @location(2) @interpolate(flat) half_width: f32,
    @location(3) @interpolate(flat) shown: f32,
    // Width of the farms on the left and on the right, in pixels.
    @location(4) @interpolate(flat) banks: vec2<f32>,
};

// Rivers: `head.z` is the rank from 1 in 8 bits, then the width of the farms on the left and on
// the right (`BANK_STEPS` a texel), in 12 bits each. The great ones show
// first and wider, the small ones only closer.
@vertex
fn vs_river(
    @builtin(vertex_index) i: u32,
    @location(0) head: vec3<u32>,
    @location(1) next: vec3<u32>,
) -> River {
    var out: Line;
    out.pos = vec4<f32>(0.0, 0.0, 2.0, 1.0);
    if (head.z == 0u) { return River(out.pos, out.at, 0.0, 0.0, 0.0, vec2<f32>(0.0)); }
    let banks = vec2<f32>(f32((head.z >> 8u) & 0xFFFu), f32(head.z >> 20u)) / BANK_STEPS * u.zoom;
    let farmed = max(banks.x, banks.y);
    let rank = f32((head.z & 0xFFu) - 1u);
    let first = 0.5 + rank * 0.28;
    let shown = smoothstep(first, first * 1.6, u.zoom);
    if (shown <= 0.0 && farmed <= 0.0) { return River(out.pos, out.at, 0.0, 0.0, 0.0, vec2<f32>(0.0)); }
    let small = min(rank / 9.0, 1.0);
    // The great ones stay wide: they must not get lost among the borders of the states.
    out.half_width = mix(2.0, 0.35, smoothstep(0.0, 1.0, small)) * mix(0.8, 1.5, smoothstep(1.0, 6.0, u.zoom));
    // At the closest a river has a width of its own on the map.
    out.half_width = max(out.half_width, mix(0.11, 0.016, small) * u.zoom);
    let river = out.half_width * step(0.0001, shown);
    // The farms lie beyond the water as drawn, which is wider than the real one: under it they
    // would be lost.
    out.half_width = select(river, river + farmed + FRAY * u.zoom, farmed > 0.0);
    place(&out, i, head.xy, next.xy);
    return River(out.pos, out.at, out.len, river, shown * mix(1.0, 0.7, small), banks);
}

// The rectangle around a stretch, with room for its round ends.
fn place(line: ptr<function, Line>, i: u32, head: vec2<u32>, next: vec2<u32>) {
    var out = *line;
    let a = to_px(head);
    let b = to_px(next);
    let d = b - a;
    out.len = length(d);
    let along = select(vec2<f32>(1.0, 0.0), d / out.len, out.len > 0.0001);
    let across = vec2<f32>(-along.y, along.x);
    let reach = out.half_width + 1.0;
    let x = array<f32, 6>(0.0, 1.0, 0.0, 0.0, 1.0, 1.0)[i];
    let y = array<f32, 6>(-1.0, -1.0, 1.0, 1.0, -1.0, 1.0)[i];
    out.at = vec2<f32>(mix(-reach, out.len + reach, x), y * reach);
    out.pos = to_clip(a + along * out.at.x + across * out.at.y);
    *line = out;
}

@fragment
fn fs_line(in: Line) -> @location(0) vec4<f32> {
    // Round ends, so that two stretches join without a notch.
    let past = in.at.x - clamp(in.at.x, 0.0, in.len);
    let d = length(vec2<f32>(past, in.at.y));
    return in.kind * clamp(in.half_width + 0.5 - d, 0.0, 1.0);
}

@fragment
fn fs_river(in: River) -> @location(0) vec4<f32> {
    let past = in.at.x - clamp(in.at.x, 0.0, in.len);
    let d = length(vec2<f32>(past, in.at.y));
    let water = in.shown * clamp(in.half_width + 0.5 - d, 0.0, 1.0);
    // `at.y` grows to the right hand of who walks down the stretch.
    let bank = select(in.banks.x, in.banks.y, in.at.y > 0.0);
    let deep = select(0.0, 0.5 + 0.5 * (in.half_width + bank - d) / u.zoom, bank > 0.0);
    return vec4<f32>(water, clamp(deep, 0.0, 1.0), 0.0, 0.0);
}
