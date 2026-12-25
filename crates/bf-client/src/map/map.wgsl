// Political map: one draw call over the map rectangle.
//
// `ids` holds the province id of every texel (0 = water). `palette` and `owners` are indexed by
// province id, laid out in rows of 256; `owners` also carries the state of each province. `fields` is a quarter-resolution distance field:
// r = distance from water to the nearest land, g = distance from land to the nearest border.

struct Uniforms {
    view_origin: vec2<f32>,  // texel at the top-left corner of the rectangle
    view_size: vec2<f32>,    // texels covered by the rectangle
    map_size: vec2<f32>,
    texel_per_px: f32,
    time: f32,
    hovered: u32,
    selected: u32,
    dim: f32,
    relief: f32,
    pastel: f32,
    vector: u32,  // 1: provinces and borders come from group 1
    ground: f32,  // how much of the ground shows up close, 0 to 1
    tilt: f32,    // radians the sheet leans away from the viewer
    // The table's wood; its grain, how strong; the felt; its thread.
    wood: vec4<f32>,
    grain: vec4<f32>,
    felt: vec4<f32>,
    thread: vec4<f32>,
    table: f32,   // 1: the table lies around the map
    fold: f32,    // how much the folds of the sheet show
    _pad: vec2<f32>,
};

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var ids: texture_2d<u32>;
@group(0) @binding(2) var palette: texture_2d<f32>;
@group(0) @binding(3) var owners: texture_2d<u32>;
@group(0) @binding(4) var fields: texture_2d<f32>;
@group(0) @binding(5) var field_sampler: sampler;
@group(0) @binding(6) var relief_tex: texture_2d<f32>;
// The ground (`ground.rs`): rgb = its colour, a = share under crops; then r = forest, g = pasture.
@group(0) @binding(7) var ground_tex: texture_2d<f32>;
@group(0) @binding(8) var cover_tex: texture_2d<f32>;
// Where the woods stand (`forest.rs`): over 0.5 is inside them. A single texel when not known.
@group(0) @binding(9) var forest_tex: texture_2d<f32>;
// Up close (`vector.wgsl`), one texel per pixel of the map on screen: the province, and how much
// of each border covers it.
@group(1) @binding(0) var near_ids: texture_2d<u32>;
@group(1) @binding(1) var near_borders: texture_2d<f32>;
@group(1) @binding(2) var near_rivers: texture_2d<f32>;

// Texels a pixel takes here: with the sheet leaning, more far away than close by.
var<private> texel_per_px: f32;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VsOut {
    // Full-rectangle triangle; egui sets the viewport to the callback rectangle.
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    var out: VsOut;
    out.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    out.uv = vec2<f32>(x, y);
    return out;
}

fn id_at(t: vec2<f32>) -> u32 {
    let size = vec2<i32>(u.map_size);
    let p = clamp(vec2<i32>(floor(t)), vec2<i32>(0, 0), size - vec2<i32>(1, 1));
    if (t.x < 0.0 || t.y < 0.0 || t.x >= u.map_size.x || t.y >= u.map_size.y) {
        return 0u;
    }
    return textureLoad(ids, p, 0).r;
}

fn table_coord(id: u32) -> vec2<i32> {
    return vec2<i32>(i32(id % 256u), i32(id / 256u));
}

// The owner table holds the owner index in bits 0-14, the colony flag in bit 15 and the state id
// in bits 16-31.
fn owner_of(id: u32) -> u32 {
    if (id == 0u) { return 0u; }
    return textureLoad(owners, table_coord(id), 0).r & 0x7FFFu;
}

fn state_of(id: u32) -> u32 {
    if (id == 0u) { return 0u; }
    return textureLoad(owners, table_coord(id), 0).r >> 16u;
}

// Whether the neighbour `n` is land of another state (water is a coast, not a state border).
fn other_state(n: u32, state: u32) -> bool {
    return n != 0u && state_of(n) != state;
}

fn is_colony(id: u32) -> bool {
    if (id == 0u) { return false; }
    return (textureLoad(owners, table_coord(id), 0).r & 0x8000u) != 0u;
}

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash(i);
    let b = hash(i + vec2<f32>(1.0, 0.0));
    let c = hash(i + vec2<f32>(0.0, 1.0));
    let d = hash(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

const INK: vec3<f32> = vec3<f32>(0.075, 0.063, 0.051);
const GOLD: vec3<f32> = vec3<f32>(0.902, 0.757, 0.392);
const SEA_DEEP: vec3<f32> = vec3<f32>(0.106, 0.180, 0.231);
const SEA_SHALLOW: vec3<f32> = vec3<f32>(0.255, 0.384, 0.427);
const RIVER: vec3<f32> = vec3<f32>(0.150, 0.290, 0.385);
const BEYOND: vec3<f32> = vec3<f32>(0.043, 0.059, 0.078);
// Country colours are softened toward this paper tone, so the relief reads through them.
const PAPER: vec3<f32> = vec3<f32>(0.93, 0.89, 0.80);
const SUNLIT: vec3<f32> = vec3<f32>(1.0, 0.97, 0.90);
const SHADOW_TINT: vec3<f32> = vec3<f32>(0.80, 0.84, 0.95);

// Tilled land: a skewed patchwork, each plot with its own crop. rgb, and how much a plot's edge
// shows in a.
fn plots(t: vec2<f32>, ground: vec3<f32>) -> vec4<f32> {
    // Bent a little, and turned from one stretch of country to the next.
    let bent = t + vec2<f32>(value_noise(t * 0.16), value_noise(t * 0.16 + 9.0)) * 3.5;
    let sway = vec2<f32>(value_noise(t * 0.11 + 3.0), value_noise(t * 0.11 + 17.0)) * 22.0;
    let turn = floor(value_noise(floor((t + sway) / 34.0) * 3.7) * 4.0) * 0.7;
    let c = cos(turn);
    let s = sin(turn);
    var w = vec2<f32>(c * bent.x + s * bent.y, c * bent.y - s * bent.x) * vec2<f32>(0.42, 0.62);
    w.x += floor(w.y) * 0.37;
    let q = fract(w);
    let h = hash(floor(w) + 0.5);
    var crop = vec3<f32>(0.66, 0.54, 0.37);
    if (h < 0.34) {
        crop = vec3<f32>(0.83, 0.72, 0.42);
    } else if (h < 0.58) {
        crop = vec3<f32>(0.70, 0.68, 0.38);
    } else if (h < 0.80) {
        crop = vec3<f32>(0.55, 0.60, 0.32);
    }
    let px = texel_per_px * 0.62;
    let edge = min(min(q.x, 1.0 - q.x), min(q.y, 1.0 - q.y));
    var line = 1.0 - smoothstep(px * 0.4, px * 1.4, edge);
    // Closer still each plot falls into strips.
    let close = smoothstep(0.085, 0.040, texel_per_px);
    if (close > 0.0) {
        let v = w * vec2<f32>(4.0, 3.0);
        let g = hash(floor(v) + 7.5);
        crop = mix(crop, crop * (0.84 + 0.30 * g), close);
        crop = mix(crop, vec3<f32>(0.50, 0.58, 0.31), close * step(0.82, g) * 0.6);
        let f = fract(v);
        let strip = min(min(f.x, 1.0 - f.x) / 4.0, min(f.y, 1.0 - f.y) / 3.0);
        line = max(line, 0.45 * close * (1.0 - smoothstep(px * 0.3, px * 1.1, strip)));
    }
    return vec4<f32>(mix(ground, crop, 0.62), line);
}

// How far inside the woods a place is, below zero outside; the edge frays a little.
fn woods_at(t: vec2<f32>) -> f32 {
    let v = textureSampleLevel(forest_tex, field_sampler, t / u.map_size, 0.0).r;
    // Where no fraying reaches the edge, spare the noise.
    if (abs(v - 0.502) > 0.09) { return v - 0.502; }
    return v - 0.502 + (value_noise(t * 0.9 + 3.0) - 0.5) * 0.10 + (value_noise(t * 2.6) - 0.5) * 0.07;
}

const FIR: vec3<f32> = vec3<f32>(0.15, 0.31, 0.20);

// The woods laid on the ground `c`: a dark floor, and up close the crowns of the trees, lit from
// the south-west as the cities are.
fn woods(t: vec2<f32>, inside: f32, c: vec3<f32>, leaf: vec3<f32>) -> vec3<f32> {
    // Further out than any crown reaches.
    if (inside < -0.2) { return c; }
    let here = smoothstep(-0.03, 0.03, inside);
    let close = smoothstep(0.30, 0.13, texel_per_px);
    let mottled = leaf * (0.82 + 0.30 * value_noise(t * 1.7 + 11.0));
    var out = mix(c, mix(mottled, leaf * 0.66, close * 0.7), here * 0.88);
    if (close <= 0.0) { return out; }
    let apart = 0.27;  // texels from tree to tree
    let q = t / apart;
    let first = floor(q - 0.5);
    // Stands of one kind and of another.
    let kind = smoothstep(0.35, 0.65, value_noise(t * 0.8 + 41.0));
    let hue = mix(vec3<f32>(0.86, 0.92, 0.94), vec3<f32>(1.10, 1.04, 0.86), kind);
    var top = -1.0;
    var crown = vec3<f32>(0.0);
    for (var i = 0; i < 4; i++) {
        let cell = first + vec2<f32>(f32(i & 1), f32(i >> 1u));
        let luck = hash(cell + 0.5);
        let at = cell + 0.5 + (vec2<f32>(luck, hash(cell + 19.5)) - 0.5) * 0.72;
        let size = 0.38 + 0.25 * fract(luck * 7.0);
        let d = (q - at) / size;
        let r = dot(d, d);
        // The shade falls to the north-east, under the crowns.
        let s = (q - at - vec2<f32>(0.20, -0.20)) / size;
        let shade = dot(s, s);
        if (r >= 1.0 && shade >= 1.0) { continue; }
        // A gap here and there, and the wood thins out at its edge. Well inside, the tree is too:
        // no need to look where it stands, which costs more than all the rest.
        var deep = inside;
        if (inside < 0.2) { deep = woods_at(at * apart); }
        if (deep < 0.0 || fract(luck * 31.0) < 0.05 + 0.25 * smoothstep(0.06, 0.0, deep)) { continue; }
        out *= 1.0 - 0.35 * close * (1.0 - smoothstep(0.6, 1.0, shade));
        // The southernmost stands in front.
        if (r < 1.0 && at.y > top) {
            top = at.y;
            let n = vec3<f32>(d, sqrt(1.0 - r));
            let lit = max(dot(n, vec3<f32>(-0.50, 0.45, 0.74)), 0.0);
            // One tree in a few lighter than the rest.
            let tone = 0.52 + 0.22 * fract(luck * 13.0) + 0.16 * step(0.85, fract(luck * 53.0));
            crown = leaf * hue * (tone + 0.62 * lit * lit);
        }
    }
    if (top > -1.0) { out = mix(out, crown, close); }
    return out;
}

// How much of the pixel is farms along a river (`banks.rs`); `bank` is how deep it lies in them,
// 0.5 at their edge, which frays a little.
fn banks_at(t: vec2<f32>, bank: f32) -> f32 {
    if (bank < 0.3) { return 0.0; }
    // Long waves: from afar short ones make a string of beads of the edge, so they come only close.
    let close = 1.0 - smoothstep(0.08, 0.25, texel_per_px);
    let fray = (value_noise(t * 0.15 + 7.0) - 0.5) * 0.40
        + (value_noise(t * 1.1) - 0.5) * 0.18 * close;
    let deep = (bank - 0.5) * 2.0 + fray;
    let soft = max(texel_per_px * 0.9, 0.04);
    return smoothstep(-soft, soft, deep);
}

// The land itself, before the light: `hill` is the slope from the relief, -1 to 1, and `inside`
// what `woods_at` says of the place; `farmed` is what `banks_at` says.
fn ground_at(t: vec2<f32>, hill: f32, inside: f32, farmed: f32) -> vec3<f32> {
    let uv = t / u.map_size;
    let base = textureSampleLevel(ground_tex, field_sampler, uv, 0.0);
    let cover = textureSampleLevel(cover_tex, field_sampler, uv, 0.0);
    let broad = value_noise(t * 0.045);
    let fine = value_noise(t * 0.55);
    var c = base.rgb * (0.90 + broad * 0.12 + fine * 0.08);
    c = mix(c, vec3<f32>(0.60, 0.65, 0.38), cover.g * 0.25 * broad);
    let wooded = textureDimensions(forest_tex).x > 1u;
    if (!wooded) { c = mix(c, vec3<f32>(0.33, 0.44, 0.28), cover.r * 0.45); }
    let steep = abs(hill);
    // Plots gather in patches that take about the share of the land under crops, off the slopes.
    // The woods take their part of the land: the plots gather on the rest.
    let tilth = select(base.a, min(base.a / max(1.0 - cover.r, 0.2), 1.0), wooded);
    let arable = smoothstep(0.02, 0.10, base.a) * (1.0 - smoothstep(0.10, 0.28, steep));
    var tilled = farmed;
    let open = !(wooded && inside > 0.03);
    if (arable > 0.0 && open) {
        let patchy = value_noise(t * 0.075 + 31.0) * 0.6 + value_noise(t * 0.21 + 5.0) * 0.4;
        tilled = max(tilled, arable * smoothstep(-0.05, 0.05, tilth * 0.72 + 0.14 - patchy));
    }
    if (tilled > 0.0 && open) {
        let p = plots(t, c);
        // Watered land is greener than the rest.
        let crop = mix(p.rgb, vec3<f32>(0.33, 0.50, 0.20), farmed * 0.6);
        c = mix(c, crop * (1.0 - 0.20 * p.a), tilled * 0.85);
    }
    c = mix(c, vec3<f32>(0.62, 0.56, 0.47), smoothstep(0.30, 0.75, steep) * 0.6);
    if (wooded) {
        // The greener the open ground, the brighter the leaves; cold land bears dark firs.
        let leaf = base.rgb * vec3<f32>(0.46, 0.66, 0.50);
        c = woods(t, inside, c, mix(FIR, leaf, clamp((leaf.g - leaf.r) * 6.0, 0.25, 1.0)));
    }
    return c;
}

// The distance from the sea to the land, blended here and not by the sampler: a renderer without a
// graphics card blends in steps of 1/255, that is 0.63 texel, and draws a thin line as a stair.
fn off_coast(t: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(fields));
    let p = t / u.map_size * size - 0.5;
    let i = vec2<i32>(floor(p));
    let f = p - floor(p);
    let last = vec2<i32>(size) - 1;
    let a = clamp(i, vec2<i32>(0), last);
    let b = clamp(i + 1, vec2<i32>(0), last);
    let top = mix(textureLoad(fields, a, 0).r, textureLoad(fields, vec2<i32>(b.x, a.y), 0).r, f.x);
    let low = mix(textureLoad(fields, vec2<i32>(a.x, b.y), 0).r, textureLoad(fields, b, 0).r, f.x);
    return mix(top, low, f.y);
}

// Up close the two bands along the coast give way to ripples: thin lines, further apart and
// fainter as they leave the shore, broken here and there. `off` is the distance in texels.
fn ripples(t: vec2<f32>, off: f32) -> f32 {
    let bent = max(off + (value_noise(t * 0.11) - 0.5) * 2.4, 0.01);
    let k = sqrt(bent) * 0.95;
    // How much of `k` a pixel takes, so that the line keeps its width at every zoom.
    let px = texel_per_px * 0.475 / sqrt(bent);
    let line = 1.0 - smoothstep(px * 0.5, px * 1.5, abs(fract(k) - 0.5));
    let broken = smoothstep(0.30, 0.55, value_noise(t * 0.19 + 17.0));
    return line * broken * 0.55 * smoothstep(1.5, 3.5, off) * (1.0 - smoothstep(9.0, 30.0, off));
}

// Wood, felt and the margin of the sheet, off the map. Measures in units of the table
// (`table.rs`), in which the map is 1188 wide.
fn desk(t: vec2<f32>) -> vec3<f32> {
    let unit = u.map_size.x / 1188.0;
    let p = t / unit;
    let size = u.map_size / unit;
    let px = texel_per_px / unit;
    // How far outside the map, and outside the felt.
    let off = max(max(-p.x, p.x - size.x), max(-p.y, p.y - size.y));
    if (off < 14.0) {
        let line = 1.0 - smoothstep(0.6, 0.6 + px, off);
        let paper = vec3<f32>(0.910, 0.878, 0.796) * (0.95 + 0.05 * value_noise(p * 0.9) + 0.03 * value_noise(p * 0.05));
        return folded(mix(paper, vec3<f32>(0.290, 0.247, 0.169), line), t);
    }
    let cloth = max(max(-30.0 - p.x, p.x - size.x - 30.0), max(-79.0 - p.y, p.y - size.y - 78.0));
    var col: vec3<f32>;
    if (cloth < 0.0) {
        col = u.felt.rgb * (0.80 + 0.28 * hash(floor(p * 1.3)) * smoothstep(1.6, 0.6, px) + 0.10 * value_noise(p * 0.12));
        col = mix(col, u.thread.rgb, 1.0 - smoothstep(0.8, 0.8 + px, abs(cloth + 10.0)));
    } else {
        // The grain runs along the table.
        var q = p * vec2<f32>(0.0045, 0.12) + 40.0;
        var n = 0.0;
        var k = 0.5;
        for (var i = 0; i < 5; i++) {
            n += value_noise(q) * k;
            q *= 2.03;
            k *= 0.5;
        }
        let vein = clamp(2.6 * n - 0.85, 0.0, 1.0) * u.grain.a;
        col = mix(u.wood.rgb, u.grain.rgb, vein);
        col *= 1.0 - 0.45 * (1.0 - smoothstep(0.0, 9.0, cloth));
    }
    // The sheet's shadow.
    let low = p - vec2<f32>(0.0, 7.0);
    let under = max(max(-low.x, low.x - size.x), max(-low.y, low.y - size.y)) - 14.0;
    col *= 1.0 - 0.55 * (1.0 - smoothstep(-2.0, 14.0, under));
    // A lamp at the upper left.
    let lamp = distance(p * vec2<f32>(1.0 / 1600.0, 1.0 / 900.0) + vec2<f32>(0.129, 0.19), vec2<f32>(0.12, 0.0));
    col = mix(col, vec3<f32>(1.0, 0.85, 0.60), 0.26 * (1.0 - smoothstep(0.0, 0.60, lamp)));
    return col * (1.0 - 0.5 * smoothstep(0.45, 1.25, lamp));
}

// The folds of the sheet: a lit edge and a dark one, three down and one across.
fn folded(c: vec3<f32>, t: vec2<f32>) -> vec3<f32> {
    if (u.fold <= 0.0) { return c; }
    let unit = u.map_size.x / 1188.0;
    let px = texel_per_px / unit;
    let step_x = u.map_size.x / 4.0;
    let k = clamp(round(t.x / step_x), 1.0, 3.0);
    let d = vec2<f32>(t.x - k * step_x, t.y - u.map_size.y * 0.5) / unit;
    let lit = 1.0 - smoothstep(vec2<f32>(0.7), vec2<f32>(0.7 + px), abs(d));
    let dark = 1.0 - smoothstep(vec2<f32>(0.6), vec2<f32>(0.6 + px), abs(d - 1.8));
    let out = mix(c, vec3<f32>(1.0), 0.15 * u.fold * max(lit.x, lit.y));
    return out * (1.0 - 0.24 * u.fold * max(dark.x, dark.y));
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    // Where this pixel looks on the sheet, from an eye two heights of the view away
    // (`Camera::flat`).
    let lean = vec2<f32>(sin(u.tilt), cos(u.tilt));
    let up = in.uv.y - 0.5;
    let deep = 2.0 * lean.y + up * lean.x;
    let y = 2.0 * up / deep;
    let wide = 1.0 - y * lean.x * 0.5;
    texel_per_px = u.texel_per_px * sqrt(wide * 4.0 * lean.y) / deep;
    let t = u.view_origin + (vec2<f32>((in.uv.x - 0.5) * wide, y) + 0.5) * u.view_size;
    if (t.y < 0.0 || t.y >= u.map_size.y || t.x < 0.0 || t.x >= u.map_size.x) {
        let c = select(BEYOND, desk(t), u.table > 0.0);
        return vec4<f32>(c * (1.0 - u.dim), 1.0);
    }
    var id: u32;
    var near = vec2<i32>(0, 0);
    if (u.vector == 1u) {
        let size = vec2<f32>(textureDimensions(near_ids));
        near = vec2<i32>(clamp(in.uv * size, vec2<f32>(0.0), size - 1.0));
        id = textureLoad(near_ids, near, 0).r;
    } else {
        id = id_at(t);
    }
    let field = textureSampleLevel(fields, field_sampler, t / u.map_size, 0.0);
    let grain = value_noise(t * 0.35) * 0.5 + value_noise(t * 0.06) * 0.5;

    var col: vec3<f32>;
    if (id == 0u) {
        // Sea: lighter near the coast, with two thin contour lines like an old atlas.
        let d = field.r;
        col = mix(SEA_SHALLOW, SEA_DEEP, smoothstep(0.0, 0.55, d));
        let ring1 = 1.0 - smoothstep(0.0, 0.012, abs(d - 0.06));
        let ring2 = 1.0 - smoothstep(0.0, 0.010, abs(d - 0.14));
        col = mix(col, SEA_SHALLOW * 1.25, (ring1 * 0.35 + ring2 * 0.2) * (1.0 - u.ground));
        if (u.ground > 0.0 && d < 0.2) {
            col = mix(col, SEA_SHALLOW * 1.45, ripples(t, off_coast(t) * 160.0) * u.ground);
        }
        col *= 0.94 + grain * 0.08;
    } else {
        let owner = owner_of(id);
        col = mix(textureLoad(palette, table_coord(id), 0).rgb, PAPER, u.pastel);
        // Terrain: the hillshade is centred on 0.5 (flat). Light faces get warmer and brighter,
        // shadows darker and slightly cooler.
        let hill = (textureSampleLevel(relief_tex, field_sampler, t / u.map_size, 0.0).r - 0.5) * 2.0 * u.relief;
        if (u.ground > 0.0) {
            // The country's colour gathers along its border and coast and lets the ground through
            // inland, never all of it: with no border in sight, the land still says whose it is.
            let inland = field.g * 160.0;
            // Woods keep more of their green: under a red country they would turn to steppe.
            var river = vec2<f32>(0.0);
            if (u.vector == 1u) { river = textureLoad(near_rivers, near, 0).rg; }
            let inside = woods_at(t);
            let trees = smoothstep(-0.03, 0.03, inside);
            // So do the farms of a desert.
            let farmed = banks_at(t, river.g);
            let wash = 0.46 - 0.24 * max(trees, farmed) + (0.46 + 0.10 * trees) * exp(-inland / 11.0);
            col = mix(col, mix(ground_at(t, hill, inside, farmed), col, wash), u.ground);
        }
        // Small departures are scanning noise on plains: fade them out, keep slopes and ridges.
        let lit = clamp(hill * 1.5, -1.0, 1.0) * smoothstep(0.04, 0.22, abs(hill));
        col = col * (1.0 + lit * 0.55);
        col = mix(col, SUNLIT, max(lit, 0.0) * 0.20);
        col = col * mix(vec3<f32>(1.0), SHADOW_TINT, max(-lit, 0.0) * 0.5);
        // Darker rim just inside every border, like ink soaked into paper.
        let rim = 1.0 - smoothstep(0.0, 0.10, field.g);
        col = mix(col, col * 0.72, rim * 0.55);
        col *= 0.95 + grain * 0.07;
        if (textureLoad(palette, table_coord(id), 0).a < 0.75) {
            // A lens asks for hatching (customs ties in the blocs lens): stripes the other way
            // from the colonies', so both read where they meet.
            let stripe = fract((in.pos.x - in.pos.y) / 7.0);
            let ink = smoothstep(0.30, 0.38, stripe) * (1.0 - smoothstep(0.62, 0.70, stripe));
            col = mix(col, col * 0.62, ink * 0.85);
        }
        if (is_colony(id)) {
            // Colonies: same colour as the owner, with diagonal hatching in screen space.
            let stripe = fract((in.pos.x + in.pos.y) / 9.0);
            let ink = smoothstep(0.30, 0.38, stripe) * (1.0 - smoothstep(0.62, 0.70, stripe));
            col = mix(col, col * 0.74, ink * 0.75);
        }
        if (owner != 0u && owner == u.hovered && owner != u.selected) {
            col = mix(col, vec3<f32>(1.0), 0.14);
        }
        if (u.selected != 0u) {
            if (owner == u.selected) {
                col = mix(col, vec3<f32>(1.0), 0.18);
            } else {
                col = mix(col, vec3<f32>(dot(col, vec3<f32>(0.3, 0.59, 0.11))), 0.35) * 0.8;
            }
        }
    }

    // State borders: a hint at world scale; from mid zoom on, darker and twice as wide as
    // province borders, so the two read apart. Province borders fade in as the camera zooms in.
    let state_k = 1.0 - smoothstep(1.5, 6.0, texel_per_px);
    let province_k = 1.0 - smoothstep(0.6, 2.2, texel_per_px);
    if (u.vector == 1u) {
        if (id != 0u && u.ground > 0.0) {
            // Under the borders: many of them run along a river.
            col = mix(col, RIVER, textureLoad(near_rivers, near, 0).r * u.ground * 0.92);
        }
        let edge = textureLoad(near_borders, near, 0);
        col = mix(col, col * 0.62, province_k * 0.5 * edge.b);
        col = mix(col, col * 0.42, (0.12 + state_k * 0.63) * edge.g);
        col = mix(col, INK, edge.r);
        col = mix(col, GOLD, edge.a);
        return vec4<f32>(folded(col, t) * (1.0 - u.dim), 1.0);
    }

    // Borders, kept about 1.3 screen pixels wide at every zoom.
    let w = max(texel_per_px * 1.3, 0.02);
    let n0 = id_at(t + vec2<f32>(w, 0.0));
    let n1 = id_at(t - vec2<f32>(w, 0.0));
    let n2 = id_at(t + vec2<f32>(0.0, w));
    let n3 = id_at(t - vec2<f32>(0.0, w));
    let me = owner_of(id);
    let o0 = owner_of(n0);
    let o1 = owner_of(n1);
    let o2 = owner_of(n2);
    let o3 = owner_of(n3);
    let country_edge = id != 0u && (o0 != me || o1 != me || o2 != me || o3 != me);
    let province_edge = id != 0u && (n0 != id || n1 != id || n2 != id || n3 != id);
    let coast = id != 0u && (n0 == 0u || n1 == 0u || n2 == 0u || n3 == 0u);
    let st = state_of(id);
    let w2 = w * (1.0 + state_k);
    let state_edge = id != 0u && (other_state(n0, st) || other_state(n1, st)
        || other_state(n2, st) || other_state(n3, st)
        || other_state(id_at(t + vec2<f32>(w2, 0.0)), st)
        || other_state(id_at(t - vec2<f32>(w2, 0.0)), st)
        || other_state(id_at(t + vec2<f32>(0.0, w2)), st)
        || other_state(id_at(t - vec2<f32>(0.0, w2)), st));

    if (state_edge && !country_edge) {
        col = mix(col, col * 0.42, 0.12 + state_k * 0.63);
    } else if (province_edge && !country_edge) {
        col = mix(col, col * 0.62, province_k * 0.5);
    }
    if (country_edge) {
        col = mix(col, INK, select(0.85, 0.7, coast));
    }
    if (u.selected != 0u && id != 0u) {
        let sel_edge = (me == u.selected) != (o0 == u.selected)
            || (me == u.selected) != (o1 == u.selected)
            || (me == u.selected) != (o2 == u.selected)
            || (me == u.selected) != (o3 == u.selected);
        if (sel_edge && me == u.selected) {
            col = GOLD;
        }
    }

    return vec4<f32>(folded(col, t) * (1.0 - u.dim), 1.0);
}
