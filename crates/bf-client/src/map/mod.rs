//! The political map: data prepared on the CPU, drawn by one shader, plus camera, picking and
//! country labels painted by egui on top.

pub mod banks;
pub mod cities;
pub mod city;
pub mod forest;
pub mod gpu;
pub mod ground;
pub mod landmark;
pub mod lens;
pub mod sea;
pub mod ship;
pub mod table;
pub mod trade_routes;
pub mod vector;
pub mod water;
pub mod zones;

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use egui::{Align2, Color32, Pos2, Rect, Sense, Ui, Vec2};

use crate::world::World;

/// Quarter-resolution distance fields for coast and border shading.
const FIELD_DIVISOR: u32 = 4;
/// Distance, in field cells, that maps to the field's full value.
const FIELD_RANGE: f32 = 40.0;
/// Texels per pixel below which the provinces and the borders are drawn as vectors: from there on
/// a texel covers more than a pixel and its steps would show.
const VECTOR_BELOW: f32 = 1.0;
/// Texels per screen pixel from which the pointer takes a country whole: where the province
/// borders are gone and those of the states thin down (`province_k` and `state_k` in `map.wgsl`).
/// A state is a few pixels wide by then.
const COUNTRIES_FROM: f32 = 2.2;
/// Pixels per texel at which the ground starts to show up close, and at which it is all there.
const GROUND_FROM: f32 = 1.0;
const GROUND_FULL: f32 = 2.5;
/// Pixels per texel at the closest: near enough to see the houses of a city, or, without the
/// borders as vectors, to see the steps of `provinces.png` no greater than they are.
const CLOSEST: f32 = 40.0;
const CLOSEST_STEPS: f32 = 6.0;

/// Map data kept on the CPU: the id texture for picking, adjacency for labels.
pub struct MapData {
    pub width: u32,
    pub height: u32,
    pub ids: Vec<u16>,
    pub province_count: u32,
    /// Owner index of each province id (index 0 = water). Owner index is country index + 1.
    pub owner_of: Vec<u16>,
    /// Whether each province id is a colony of its owner.
    pub colony_of: Vec<bool>,
    /// State id of each province id (0 = water or no state).
    pub state_of: Vec<u16>,
    /// Political palette, by province id.
    pub palette: Vec<[u8; 4]>,
    pub field_width: u32,
    pub field_height: u32,
    /// RG8: r = sea distance to land, g = land distance to a country border.
    pub fields: Vec<u8>,
    pub labels: Vec<Label>,
    /// Shaded relief, 8-bit, 128 = flat; same extent as the ids, any resolution.
    pub relief: Relief,
    /// The look of the land up close.
    pub ground: ground::Ground,
    /// Where the woods stand; without them the ground only turns greener.
    pub forest: Option<forest::Forest>,
    /// The borders as vectors, for the click; without them it reads `ids`.
    pub vector: Option<vector::VectorMap>,
}

pub struct Relief {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Relief {
    /// A 1×1 flat relief, for when `relief.png` is missing.
    pub fn flat() -> Self {
        Self {
            width: 1,
            height: 1,
            pixels: vec![128],
        }
    }

    pub fn load(path: &Path) -> Option<Self> {
        let img = image::open(path).ok()?.to_luma8();
        Some(Self {
            width: img.width(),
            height: img.height(),
            pixels: img.into_raw(),
        })
    }
}

/// A country name placed over one contiguous block of its provinces.
#[derive(Clone, Debug)]
pub struct Label {
    pub country: usize,
    /// Anchor in texels.
    pub at: Pos2,
    /// Rough extent in texels, for sizing the text.
    pub extent: Vec2,
}

#[derive(Debug)]
pub enum LoadError {
    Io(String),
    Format(String),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Io(e) | LoadError::Format(e) => f.write_str(e),
        }
    }
}

/// Reads a 16-bit grayscale PNG into ids.
pub fn read_ids(path: &Path) -> Result<(u32, u32, Vec<u16>), LoadError> {
    let file =
        std::fs::File::open(path).map_err(|e| LoadError::Io(format!("{}: {e}", path.display())))?;
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let mut reader = decoder
        .read_info()
        .map_err(|e| LoadError::Format(format!("{}: {e}", path.display())))?;
    let info = reader.info();
    if info.bit_depth != png::BitDepth::Sixteen || info.color_type != png::ColorType::Grayscale {
        return Err(LoadError::Format(format!(
            "{}: expected 16-bit grayscale, got {:?} {:?}",
            path.display(),
            info.bit_depth,
            info.color_type
        )));
    }
    let (w, h) = (info.width, info.height);
    let mut buf = vec![0u8; reader.output_buffer_size().unwrap_or(0)];
    reader
        .next_frame(&mut buf)
        .map_err(|e| LoadError::Format(format!("{}: {e}", path.display())))?;
    let ids = buf
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_be_bytes(*b))
        .collect();
    Ok((w, h, ids))
}

impl MapData {
    pub fn build(world: &World, width: u32, height: u32, ids: Vec<u16>, relief: Relief) -> Self {
        let province_count = world.provinces.len() as u32;
        let mut owner_of = vec![0u16; province_count as usize + 1];
        let mut colony_of = vec![false; province_count as usize + 1];
        let mut state_of = vec![0u16; province_count as usize + 1];
        for p in &world.provinces {
            owner_of[p.def.id as usize] = p.owner.map_or(0, |c| c as u16 + 1);
            colony_of[p.def.id as usize] = p.def.colony;
            state_of[p.def.id as usize] = p.def.state;
        }
        let palette = political_palette(world);
        let (field_width, field_height, fields) = distance_fields(width, height, &ids, &owner_of);
        let labels = place_labels(world, width, height, &ids, &owner_of);
        let ground = ground::Ground::build(world, width, height, &ids, &state_of, &[]);
        Self {
            width,
            height,
            ids,
            province_count,
            owner_of,
            colony_of,
            state_of,
            palette,
            field_width,
            field_height,
            fields,
            labels,
            relief,
            ground,
            forest: None,
            vector: None,
        }
    }

    /// Owners, colonies, colours, borders and labels again, after the owners of the world
    /// changed (a border operation).
    pub fn rebuild_owners(&mut self, world: &World) {
        for p in &world.provinces {
            let i = p.def.id as usize;
            self.owner_of[i] = p.owner.map_or(0, |c| c as u16 + 1);
            self.colony_of[i] = p.def.colony;
        }
        self.palette = political_palette(world);
        let (fw, fh, fields) = distance_fields(self.width, self.height, &self.ids, &self.owner_of);
        self.field_width = fw;
        self.field_height = fh;
        self.fields = fields;
        self.labels = place_labels(world, self.width, self.height, &self.ids, &self.owner_of);
    }

    /// The texels the states `states` (map state ids) cover, or `None` when none is on the map.
    /// Reads every other texel: once per framing, not per frame.
    pub fn states_bounds(&self, states: &std::collections::BTreeSet<u16>) -> Option<Rect> {
        if states.is_empty() {
            return None;
        }
        let (mut lo, mut hi) = (Pos2::new(f32::MAX, f32::MAX), Pos2::new(f32::MIN, f32::MIN));
        let w = self.width as usize;
        for (i, id) in self.ids.iter().enumerate().step_by(2) {
            let s = self.state_of.get(usize::from(*id)).copied().unwrap_or(0);
            if s != 0 && states.contains(&s) {
                let (x, y) = ((i % w) as f32, (i / w) as f32);
                lo = Pos2::new(lo.x.min(x), lo.y.min(y));
                hi = Pos2::new(hi.x.max(x), hi.y.max(y));
            }
        }
        (lo.x <= hi.x).then(|| Rect::from_min_max(lo, hi))
    }

    pub fn id_at(&self, texel: Pos2) -> u16 {
        self.id_drawn(texel, true)
    }

    /// The province drawn at a map texel: by the smooth borders, or by the steps of the image.
    fn id_drawn(&self, texel: Pos2, smooth: bool) -> u16 {
        if texel.x < 0.0 || texel.y < 0.0 {
            return 0;
        }
        let (x, y) = (texel.x as u32, texel.y as u32);
        if x >= self.width || y >= self.height {
            return 0;
        }
        match &self.vector {
            Some(v) if smooth => v.at(texel.x, texel.y),
            _ => self.ids[(y * self.width + x) as usize],
        }
    }
}

pub fn political_palette(world: &World) -> Vec<[u8; 4]> {
    let mut palette = vec![[0, 0, 0, 255]; world.provinces.len() + 1];
    for p in &world.provinces {
        let c = p
            .owner
            .map(|c| world.countries[c].def.color)
            .unwrap_or(bf_ui_kit::palette::map::UNOWNED);
        palette[p.def.id as usize] = [c.0, c.1, c.2, 255];
    }
    palette
}

/// Two-pass chamfer distance on a downsampled grid.
fn distance_fields(width: u32, height: u32, ids: &[u16], owner_of: &[u16]) -> (u32, u32, Vec<u8>) {
    let fw = width.div_ceil(FIELD_DIVISOR);
    let fh = height.div_ceil(FIELD_DIVISOR);
    let n = (fw * fh) as usize;
    let owner_at = |fx: u32, fy: u32| -> u16 {
        let x = (fx * FIELD_DIVISOR + FIELD_DIVISOR / 2).min(width - 1);
        let y = (fy * FIELD_DIVISOR + FIELD_DIVISOR / 2).min(height - 1);
        let id = ids[(y * width + x) as usize];
        if id == 0 {
            return 0;
        }
        match owner_of.get(id as usize).copied().unwrap_or(0) {
            0 => u16::MAX,
            o => o,
        }
    };
    let mut owner = vec![0u16; n];
    for fy in 0..fh {
        for fx in 0..fw {
            owner[(fy * fw + fx) as usize] = owner_at(fx, fy);
        }
    }
    // Seeds: sea cells next to land (for r) and land cells next to another owner (for g).
    let big = f32::MAX / 4.0;
    let mut sea = vec![big; n];
    let mut border = vec![big; n];
    for fy in 0..fh {
        for fx in 0..fw {
            let i = (fy * fw + fx) as usize;
            let me = owner[i];
            if me == 0 {
                // Sea distance counts from land cells.
                continue;
            }
            sea[i] = 0.0;
            let mut edge = false;
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (fx as i32 + dx, fy as i32 + dy);
                if nx < 0 || ny < 0 || nx >= fw as i32 || ny >= fh as i32 {
                    continue;
                }
                if owner[(ny as u32 * fw + nx as u32) as usize] != me {
                    edge = true;
                }
            }
            if edge {
                border[i] = 0.0;
            }
        }
    }
    chamfer(&mut sea, fw, fh);
    chamfer(&mut border, fw, fh);
    let mut out = vec![0u8; n * 2];
    for i in 0..n {
        let q = |d: f32| ((d / FIELD_RANGE).clamp(0.0, 1.0) * 255.0).round() as u8;
        out[i * 2] = if owner[i] == 0 { q(sea[i]) } else { 0 };
        // Also for sea cells: the shader blends neighbouring cells, and a sea cell at full distance
        // would clear the rim along the coast in blocks of a cell.
        out[i * 2 + 1] = q(border[i]);
    }
    (fw, fh, out)
}

fn chamfer(d: &mut [f32], w: u32, h: u32) {
    let (a, b) = (1.0f32, std::f32::consts::SQRT_2);
    let w = w as usize;
    let h = h as usize;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + a);
            }
            if y > 0 {
                v = v.min(d[i - w] + a);
                if x > 0 {
                    v = v.min(d[i - w - 1] + b);
                }
                if x + 1 < w {
                    v = v.min(d[i - w + 1] + b);
                }
            }
            d[i] = v;
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            let mut v = d[i];
            if x + 1 < w {
                v = v.min(d[i + 1] + a);
            }
            if y + 1 < h {
                v = v.min(d[i + w] + a);
                if x + 1 < w {
                    v = v.min(d[i + w + 1] + b);
                }
                if x > 0 {
                    v = v.min(d[i + w - 1] + b);
                }
            }
            d[i] = v;
        }
    }
}

/// One label per contiguous block of a country's provinces that is large enough to read.
fn place_labels(
    world: &World,
    width: u32,
    height: u32,
    ids: &[u16],
    owner_of: &[u16],
) -> Vec<Label> {
    let pc = owner_of.len();
    // Adjacency between provinces of the same owner, from the texture.
    let mut adjacency: BTreeSet<(u16, u16)> = BTreeSet::new();
    let w = width as usize;
    for y in 0..height as usize {
        let row = &ids[y * w..(y + 1) * w];
        for x in 0..w {
            let a = row[x];
            if a == 0 {
                continue;
            }
            let mut link = |b: u16| {
                if b != 0 && b != a && owner_of[a as usize] == owner_of[b as usize] {
                    adjacency.insert((a.min(b), a.max(b)));
                }
            };
            if x + 1 < w {
                link(row[x + 1]);
            }
            if y + 1 < height as usize {
                link(ids[(y + 1) * w + x]);
            }
        }
    }
    // Union-find over provinces.
    let mut parent: Vec<usize> = (0..pc).collect();
    fn find(p: &mut [usize], x: usize) -> usize {
        let mut r = x;
        while p[r] != r {
            p[r] = p[p[r]];
            r = p[r];
        }
        r
    }
    for (a, b) in adjacency {
        let (ra, rb) = (find(&mut parent, a as usize), find(&mut parent, b as usize));
        if ra != rb {
            parent[ra.max(rb)] = ra.min(rb);
        }
    }
    struct Acc {
        owner: u16,
        pixels: f64,
        sx: f64,
        sy: f64,
        min: Pos2,
        max: Pos2,
    }
    let mut groups: std::collections::BTreeMap<usize, Acc> = Default::default();
    for p in &world.provinces {
        let id = p.def.id as usize;
        let owner = owner_of[id];
        if owner == 0 || p.def.pixels == 0 {
            continue;
        }
        let root = find(&mut parent, id);
        let px = p.def.pixels as f64;
        let c = Pos2::new(p.def.center.0, p.def.center.1);
        let half = (px.sqrt() as f32) * 0.5;
        let e = groups.entry(root).or_insert(Acc {
            owner,
            pixels: 0.0,
            sx: 0.0,
            sy: 0.0,
            min: c,
            max: c,
        });
        e.pixels += px;
        e.sx += c.x as f64 * px;
        e.sy += c.y as f64 * px;
        e.min = e.min.min(c - Vec2::splat(half));
        e.max = e.max.max(c + Vec2::splat(half));
    }
    let mut labels: Vec<Label> = groups
        .into_values()
        .filter(|g| g.pixels >= 900.0)
        .map(|g| {
            let mut at = Pos2::new((g.sx / g.pixels) as f32, (g.sy / g.pixels) as f32);
            // A weighted centre can fall in the sea for curved shapes; nudge it onto the owner.
            if owner_of[ids_at(ids, width, height, at) as usize] != g.owner {
                at = Pos2::new((g.min.x + g.max.x) / 2.0, (g.min.y + g.max.y) / 2.0);
            }
            Label {
                country: g.owner as usize - 1,
                at,
                extent: (g.max - g.min).max(Vec2::splat((g.pixels.sqrt()) as f32)),
            }
        })
        .collect();
    labels.sort_by(|a, b| b.extent.x.total_cmp(&a.extent.x));
    labels
}

fn ids_at(ids: &[u16], width: u32, height: u32, at: Pos2) -> u16 {
    let x = (at.x.max(0.0) as u32).min(width - 1);
    let y = (at.y.max(0.0) as u32).min(height - 1);
    ids[(y * width + x) as usize]
}

/// Camera over the map texture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Texel at the centre of the view.
    pub center: Pos2,
    /// Screen points per texel, at the centre.
    pub zoom: f32,
    /// Radians the sheet leans away from the viewer; [`MapView`] sets it by the zoom.
    pub tilt: f32,
    /// Whether the camera may go back to the table around the map.
    pub table: bool,
    /// Whether the borders are smooth up close: the camera may come as near as the cities.
    pub smooth: bool,
}

/// How far the eye is from the sheet, in heights of the view.
const EYE: f32 = 2.0;
/// The most the sheet leans away, in radians.
const MOST_TILT: f32 = 0.42;
/// The rim of the table that may show before it counts as in sight, in its units.
const RIM: f32 = 14.0;

impl Camera {
    pub fn at(center: Pos2, zoom: f32) -> Self {
        Self {
            center,
            zoom,
            tilt: 0.0,
            table: false,
            smooth: true,
        }
    }

    pub fn fit(map: &MapData, view: Vec2) -> Self {
        Self::at(
            Pos2::new(map.width as f32 / 2.0, map.height as f32 * 0.42),
            (view.x / map.width as f32).max(view.y / map.height as f32),
        )
    }

    /// The zoom that shows the whole map: the first stop on the way back.
    pub fn whole(map: &MapData, view: Vec2) -> f32 {
        (view.x / map.width as f32).min(view.y / map.height as f32)
    }

    /// The farthest: the map fills the view, or the table does.
    fn min_zoom(&self, map: &MapData, view: Vec2) -> f32 {
        let size = if self.table {
            table::bounds(map).size()
        } else {
            Vec2::new(map.width as f32, map.height as f32)
        };
        (view.x / size.x).max(view.y / size.y)
    }

    pub fn clamp(&mut self, map: &MapData, view: Vec2) {
        let closest = if self.smooth && map.vector.is_some() {
            CLOSEST
        } else {
            CLOSEST_STEPS
        };
        self.zoom = self.zoom.clamp(self.min_zoom(map, view), closest);
        let on = if self.table {
            table::bounds(map)
        } else {
            sheet(map)
        };
        self.center = inside(self.center, on, view / self.zoom);
    }

    /// Leans the sheet away as the camera comes closer than the whole map.
    fn lean(&mut self, map: &MapData, view: Vec2, on: bool) {
        self.tilt = if on {
            let near = self.zoom / Self::whole(map, view) - 1.0;
            (near * 0.24).clamp(0.0, MOST_TILT)
        } else {
            0.0
        };
    }

    /// Whether any of the table is in the view: it is drawn then.
    fn shows_table(&self, map: &MapData, rect: Rect) -> bool {
        self.table && !sheet(map).contains_rect(self.sight(rect))
    }

    /// Whether the table shows around the map.
    fn table_in_sight(&self, map: &MapData, view: Vec2) -> bool {
        let rim = RIM * table::unit(map);
        let seen = Rect::from_center_size(self.center, view / self.zoom);
        self.zoom < Self::whole(map, view) * 0.985
            || !sheet(map).expand(rim).x_range().contains(seen.min.x)
            || !sheet(map).expand(rim).x_range().contains(seen.max.x)
            || (seen.height() < map.height as f32
                && !(sheet(map).expand(rim).y_range().contains(seen.min.y)
                    && sheet(map).expand(rim).y_range().contains(seen.max.y)))
    }

    /// Where a point of the screen, from the centre of the view, falls on the sheet: in points
    /// from the same centre, as if it lay flat.
    fn flat(&self, rect: Rect, at: Vec2) -> Vec2 {
        if self.tilt == 0.0 {
            return at;
        }
        let eye = EYE * rect.height();
        let (s, c) = self.tilt.sin_cos();
        let y = at.y * eye / (eye * c + at.y * s);
        Vec2::new(at.x * (1.0 - y * s / eye), y)
    }

    pub fn to_texel(&self, rect: Rect, screen: Pos2) -> Pos2 {
        self.center + self.flat(rect, screen - rect.center()) / self.zoom
    }

    pub fn to_screen(&self, rect: Rect, texel: Pos2) -> Pos2 {
        let p = (texel - self.center) * self.zoom;
        if self.tilt == 0.0 {
            return rect.center() + p;
        }
        let eye = EYE * rect.height();
        let (s, c) = self.tilt.sin_cos();
        // What lies behind the eye goes far below the view, never above it.
        let away = (1.0 - p.y * s / eye).max(0.05);
        rect.center() + Vec2::new(p.x, p.y * c) / away
    }

    /// The part of the map in view, in texels. With the sheet leaning, its far side is wider
    /// than its near one: this holds both.
    pub fn sight(&self, rect: Rect) -> Rect {
        Rect::from_points(
            &[
                rect.left_top(),
                rect.right_top(),
                rect.left_bottom(),
                rect.right_bottom(),
            ]
            .map(|p| self.to_texel(rect, p)),
        )
    }

    /// Paints an image that covers `texels` of the map, leaning with it.
    pub fn paint_image(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        texture: egui::TextureId,
        texels: Rect,
    ) {
        if !self.sight(rect).intersects(texels) {
            return;
        }
        // A leaning rectangle is no rectangle: in strips, each nearly one.
        let n = if self.tilt == 0.0 { 1 } else { 24 };
        let mut mesh = egui::Mesh::with_texture(texture);
        for j in 0..=n {
            for i in 0..=n {
                let uv = Pos2::new(i as f32 / n as f32, j as f32 / n as f32);
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: self.to_screen(rect, texels.min + uv.to_vec2() * texels.size()),
                    uv,
                    color: Color32::WHITE,
                });
                if i < n && j < n {
                    let a = j * (n + 1) + i;
                    mesh.add_triangle(a, a + 1, a + n + 1);
                    mesh.add_triangle(a + 1, a + n + 1, a + n + 2);
                }
            }
        }
        painter.add(egui::Shape::mesh(mesh));
    }

    /// Moves to show `texel` at the centre at `zoom`.
    pub fn look_at(&mut self, texel: Pos2, zoom: f32) {
        self.center = texel;
        self.zoom = zoom;
    }

    /// Frames `bounds` (texels) in a view of `view` points, with a margin around it.
    pub fn frame(&mut self, map: &MapData, view: Vec2, bounds: Rect) {
        let margin = 1.4;
        let w = (bounds.width() * margin).max(40.0);
        let h = (bounds.height() * margin).max(40.0);
        self.center = bounds.center();
        self.zoom = (view.x / w).min(view.y / h);
        self.clamp(map, view);
    }

    /// Moves by a drag or the keys, in texels. Past the edge of the map the table pulls back.
    fn go(&mut self, map: &MapData, view: Vec2, by: Vec2) {
        if self.table {
            let half = view / self.zoom / 2.0;
            let on = sheet(map);
            self.center.x += pull(self.center.x, by.x, on.x_range(), half.x);
            self.center.y += pull(self.center.y, by.y, on.y_range(), half.y);
        } else {
            self.center += by;
        }
        self.clamp(map, view);
    }

    /// Zooms by `factor` around `at` (a point of the view, or its centre).
    fn zoom_by(&mut self, map: &MapData, rect: Rect, factor: f32, at: Pos2, tilt: bool) {
        let view = rect.size();
        let on_map = !self.table_in_sight(map, view);
        let mut held = self.to_texel(rect, at);
        if self.table && factor > 1.0 {
            // From the table the camera goes for the nearest place of the map.
            held = sheet(map).clamp(held);
        }
        let spot = self.to_screen(rect, held) - rect.center();
        self.zoom *= factor;
        self.clamp(map, view);
        self.lean(map, view, tilt);
        self.center = held - self.flat(rect, spot) / self.zoom;
        let whole = Self::whole(map, view);
        if self.table && self.zoom < whole {
            // The further back, the more the table comes to the middle.
            let back = (whole - self.zoom) / (whole - self.min_zoom(map, view)).max(f32::EPSILON);
            self.center += (table::bounds(map).center() - self.center) * back * 0.25;
        }
        if self.table && on_map && self.zoom >= whole {
            self.center = inside(self.center, sheet(map), view / self.zoom);
        }
        self.clamp(map, view);
    }
}

/// The map itself, in texels.
fn sheet(map: &MapData) -> Rect {
    Rect::from_min_size(Pos2::ZERO, Vec2::new(map.width as f32, map.height as f32))
}

/// The nearest centre that keeps a view of `size` inside `on`; its middle where it does not fit.
fn inside(center: Pos2, on: Rect, size: Vec2) -> Pos2 {
    let axis = |c: f32, r: egui::Rangef, size: f32| {
        if size >= r.span() {
            r.center()
        } else {
            c.clamp(r.min + size / 2.0, r.max - size / 2.0)
        }
    };
    Pos2::new(
        axis(center.x, on.x_range(), size.x),
        axis(center.y, on.y_range(), size.y),
    )
}

/// How much of a step the camera takes at `p`: all of it over the map, less and less as it
/// leaves for the table.
fn pull(p: f32, step: f32, on: egui::Rangef, half: f32) -> f32 {
    let past = (on.min + half * 0.75 - p).max(p - on.max + half * 0.75);
    let leaving = (step < 0.0) == (p < on.center());
    if past > 0.0 && leaving {
        step * 0.38 / (1.0 + 2.2 * past / half)
    } else {
        step
    }
}

/// The stop at the whole map: going back, the camera halts there, and only a second movement
/// shows the table.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Stop {
    /// 0: free; 1: halted; 2: halted once, may go on.
    stage: u8,
    last: f64,
    /// The map is going to the middle of the view.
    settling: bool,
}

/// A pause this long, in seconds, begins another movement of the wheel or the keys.
const ANOTHER: f64 = 0.38;

impl Stop {
    /// Whether going from `from` to `to` halts at `whole`.
    fn halts(&mut self, from: f32, to: f32, whole: f32, now: f64) -> bool {
        if now - self.last > ANOTHER && self.stage == 1 {
            self.stage = 2;
        }
        self.last = now;
        if to > whole * 1.03 {
            self.stage = 0;
        }
        let halts = to < from && from >= whole * 0.999 && to < whole && self.stage < 2;
        if halts {
            self.settling |= self.stage == 0;
            self.stage = 1;
        }
        halts
    }
}

/// What happened on the map this frame.
#[derive(Default)]
pub struct MapResponse {
    pub hovered_province: Option<u16>,
    pub clicked_province: Option<u16>,
    /// The monument built in the game that was clicked, when the cities show.
    pub clicked_monument: Option<String>,
    /// The monument of 1925 whose drawing is under the pointer, when the cities show.
    pub hovered_landmark: Option<landmark::Standing>,
    pub clicked_sea: bool,
    /// The camera is so far back that the pointer means the country, not one of its states.
    pub far: bool,
    /// Where the pointer is over the map, in texels, on land or at sea.
    pub hovered_at: Option<Pos2>,
    /// Where the click fell, in texels, on land or at sea.
    pub clicked_at: Option<Pos2>,
    /// The secondary button pressed and released on the spot; a drag with it moves the map.
    pub still_click: Option<StillClick>,
    /// The pointer over the map while it is drawn on ([`MapMode::Annotate`]).
    pub pen: PenPointer,
}

/// A click with the secondary button on the spot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StillClick {
    pub texel: Pos2,
    /// The same point on the screen.
    pub pos: Pos2,
    /// Province id; `None` is water.
    pub province: Option<u16>,
}

/// The primary button over the map this frame, in texels, for the drawing tools.
#[derive(Clone, Debug, Default)]
pub struct PenPointer {
    pub hover: Option<Pos2>,
    /// Where the press began.
    pub origin: Option<Pos2>,
    /// Every position since the last frame while the button was down: a slow frame loses no
    /// curve.
    pub path: Vec<Pos2>,
    pub down: bool,
    /// Pressed and released on the spot, or all within this frame.
    pub clicked: bool,
}

/// How the map is used on the current screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MapMode {
    /// Slowly drifting, darkened, no interaction: the main menu background.
    Backdrop,
    Interactive,
    /// Drawn on: wheel and keys move it, clicks pick nothing. The primary button moves the map
    /// only with `pan`; the middle and right ones always do.
    Annotate {
        pan: bool,
    },
}

pub struct MapView {
    pub camera: Option<Camera>,
    pub hovered_owner: Option<usize>,
    pub selected_owner: Option<usize>,
    pub show_labels: bool,
    /// 0 turns the terrain shading off, 1 is full.
    pub relief_strength: f32,
    /// Whether the provinces are drawn as vectors up close; off, always from `provinces.png`.
    pub vector: bool,
    /// Whether the political map shows the ground (crops, pasture, bare land) up close.
    pub ground: bool,
    /// The cities, seen with the ground at the closest.
    pub cities: cities::Cities,
    /// The trade zones, seen with the ground.
    pub zones: zones::Zones,
    /// Whether the names of the cities are in English.
    pub english: bool,
    /// Whether the camera may go back to the table the map lies on.
    pub table: bool,
    /// Whether the sheet leans away as the camera comes closer.
    pub tilt: bool,
    /// What the objects on the table say.
    pub desk: table::Desk,
    stop: Stop,
    /// Map mode.
    pub lens: lens::Lens,
    /// Current province colours and a version that changes with them; the GPU side uploads a
    /// version it has not seen, whichever frame gets drawn.
    palette: Arc<Vec<[u8; 4]>>,
    palette_version: u64,
}

impl MapView {
    pub fn new(map: &MapData) -> Self {
        Self {
            camera: None,
            hovered_owner: None,
            selected_owner: None,
            show_labels: true,
            relief_strength: 1.0,
            vector: true,
            ground: true,
            table: true,
            tilt: true,
            desk: table::Desk::default(),
            stop: Stop::default(),
            cities: cities::Cities::default(),
            zones: zones::Zones::default(),
            english: false,
            lens: lens::Lens::Political,
            palette: Arc::new(map.palette.clone()),
            palette_version: 1,
        }
    }

    pub fn set_palette(&mut self, palette: Vec<[u8; 4]>) {
        self.palette = Arc::new(palette);
        self.palette_version += 1;
    }

    /// How much of the ground shows, 0 to 1. The other lenses speak through their colours, so
    /// they keep them whole.
    fn ground_shown(&self, texel_per_px: f32) -> f32 {
        if !self.ground || self.lens != lens::Lens::Political {
            return 0.0;
        }
        let k = (1.0 / texel_per_px - GROUND_FROM) / (GROUND_FULL - GROUND_FROM);
        let k = k.clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    /// The map and what lies on the table around it.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        map: &MapData,
        world: &World,
        names: &dyn Fn(usize) -> String,
        mode: MapMode,
    ) -> MapResponse {
        let out = self.show_sheet(ui, rect, map, world, names, mode);
        self.paint_table(ui, rect, map);
        out
    }

    /// The map alone, for who draws on it: what lies on the table comes over the sheet's edge, so
    /// `paint_table` goes after all that is laid on the map.
    pub fn show_sheet(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        map: &MapData,
        world: &World,
        names: &dyn Fn(usize) -> String,
        mode: MapMode,
    ) -> MapResponse {
        let sense = match mode {
            MapMode::Backdrop => Sense::hover(),
            MapMode::Interactive | MapMode::Annotate { .. } => Sense::click_and_drag(),
        };
        let response = ui.interact(rect, ui.make_persistent_id("map"), sense);
        let view = rect.size();
        let camera = self.camera.get_or_insert_with(|| {
            let mut c = Camera::fit(map, view);
            if mode == MapMode::Backdrop {
                c.zoom *= 1.6;
                c.center = Pos2::new(map.width as f32 * 0.52, map.height as f32 * 0.33);
            } else {
                c.zoom *= 1.15;
            }
            c
        });
        let mut out = MapResponse::default();
        let live = mode != MapMode::Backdrop;
        camera.table = self.table && live;
        camera.smooth = self.vector;
        let tilt = self.tilt && live;
        camera.clamp(map, view);
        camera.lean(map, view, tilt);
        let whole = Camera::whole(map, view);
        let now = ui.input(|i| i.time);
        // One movement of the zoom, which may halt at the whole map.
        let stop = &mut self.stop;
        let mut zoom_by = |camera: &mut Camera, factor: f32, at: Pos2| {
            let halts = camera.table && stop.halts(camera.zoom, camera.zoom * factor, whole, now);
            let factor = if halts { whole / camera.zoom } else { factor };
            camera.zoom_by(map, rect, factor, at, tilt);
        };
        let mut moved = false;

        match mode {
            MapMode::Backdrop => {
                let t = ui.input(|i| i.time) as f32;
                camera.center.x += ui.input(|i| i.stable_dt).min(0.1) * 6.0;
                camera.center.y += (t * 0.05).sin() * 0.02;
                ui.ctx().request_repaint();
            }
            MapMode::Interactive | MapMode::Annotate { .. } => {
                use egui::PointerButton::{Middle, Primary, Secondary};
                let drawing = matches!(mode, MapMode::Annotate { .. });
                let pan = match mode {
                    MapMode::Annotate { pan } => {
                        response.dragged_by(Middle)
                            || response.dragged_by(Secondary)
                            || (pan && response.dragged_by(Primary))
                    }
                    _ => response.dragged(),
                };
                if pan && let Some(p) = response.interact_pointer_pos() {
                    let from = camera.to_texel(rect, p - response.drag_delta());
                    camera.go(map, view, from - camera.to_texel(rect, p));
                    moved = true;
                }
                if let Some(pointer) = response.hover_pos() {
                    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                    if scroll != 0.0 {
                        // Among the cities the steps are longer, not to take twice as many.
                        let step = if camera.zoom < CLOSEST_STEPS {
                            0.0025
                        } else {
                            0.005
                        };
                        zoom_by(camera, (scroll * step).exp(), pointer);
                    }
                    let at = camera.to_texel(rect, pointer);
                    let id = map.id_drawn(at, self.vector);
                    if !drawing {
                        out.hovered_at = Some(at);
                    }
                    if id != 0 && !drawing {
                        out.hovered_province = Some(id);
                    }
                }
                use crate::keys::{held, id};
                let ctx = ui.ctx();
                let axis = |neg: &str, pos: &str| {
                    f32::from(u8::from(held(ctx, pos))) - f32::from(u8::from(held(ctx, neg)))
                };
                let dt = ui.input(|i| i.stable_dt).min(0.1);
                let pan = Vec2::new(
                    axis(id::PAN_LEFT, id::PAN_RIGHT),
                    axis(id::PAN_UP, id::PAN_DOWN),
                ) * dt
                    * 700.0;
                if pan != Vec2::ZERO {
                    camera.go(map, view, pan / camera.zoom);
                    moved = true;
                    ui.ctx().request_repaint();
                }
                let zoom = axis(id::ZOOM_OUT, id::ZOOM_IN);
                if zoom != 0.0 {
                    zoom_by(camera, (zoom * dt * 1.6).exp(), rect.center());
                    ui.ctx().request_repaint();
                }
                if !drawing
                    && response.clicked()
                    && let Some(p) = response.interact_pointer_pos()
                {
                    let texel = camera.to_texel(rect, p);
                    out.clicked_at = Some(texel);
                    if self.vector
                        && cities::Cities::shown(camera.zoom * ui.ctx().pixels_per_point()) > 0.5
                    {
                        out.clicked_monument = self.cities.monument_at(texel, world);
                    }
                    let id = map.id_drawn(texel, self.vector);
                    if id == 0 {
                        out.clicked_sea = true;
                    } else {
                        out.clicked_province = Some(id);
                    }
                }
                if !drawing
                    && response.secondary_clicked()
                    && let Some(pos) = response.interact_pointer_pos()
                {
                    let texel = camera.to_texel(rect, pos);
                    let id = map.id_drawn(texel, self.vector);
                    out.still_click = Some(StillClick {
                        texel,
                        pos,
                        province: (id != 0).then_some(id),
                    });
                }
            }
        }
        if moved {
            self.stop.settling = false;
        }
        if self.stop.settling {
            let to = inside(camera.center, sheet(map), view / camera.zoom) - camera.center;
            let dt = ui.input(|i| i.stable_dt).min(0.1);
            if to.length() * camera.zoom < 0.5 {
                camera.center += to;
                self.stop.settling = false;
            } else {
                camera.center += to * (1.0 - (-dt * 9.0).exp());
                ui.ctx().request_repaint();
            }
        }
        camera.clamp(map, view);
        camera.lean(map, view, tilt);
        let camera = *camera;
        if matches!(mode, MapMode::Annotate { .. }) {
            let texel = |p: Pos2| camera.to_texel(rect, p);
            // The response locks the context too: read it before the input, not inside it.
            let hover = response.hover_pos().map(texel);
            let held = response.is_pointer_button_down_on();
            let clicked = response.clicked();
            let over = response.contains_pointer();
            out.pen = ui.input(|i| {
                // In a slow frame the press, the way and the release may all come at once, and
                // the response reports neither a click nor a drag.
                let (mut pressed, mut released, mut path) = (None, false, Vec::new());
                for e in &i.events {
                    match e {
                        egui::Event::PointerMoved(p) if !released => path.push(texel(*p)),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed: down,
                            ..
                        } => {
                            released = !down;
                            if *down {
                                // The way to the press is no part of the drawing.
                                pressed = Some(*pos);
                                path.clear();
                            }
                        }
                        _ => {}
                    }
                }
                PenPointer {
                    hover,
                    origin: pressed.or(i.pointer.press_origin()).map(texel),
                    path,
                    down: held && i.pointer.primary_down(),
                    clicked: clicked || (over && released && pressed.is_some()),
                }
            });
        }

        self.hovered_owner = out
            .hovered_province
            .and_then(|id| world.provinces.get(id as usize - 1))
            .and_then(|p| p.owner);
        if out.hovered_province.is_some() && mode == MapMode::Interactive {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        let ppp = ui.ctx().pixels_per_point();
        let view_size = view / camera.zoom;
        let origin = camera.center - view_size / 2.0;
        let texel_per_px = 1.0 / (camera.zoom * ppp);
        out.far = texel_per_px >= COUNTRIES_FROM;
        let sight = camera.sight(rect);
        let table_shown = camera.shows_table(map, rect);
        let uniforms = gpu::Uniforms {
            view_origin: [origin.x, origin.y],
            view_size: [view_size.x, view_size.y],
            map_size: [map.width as f32, map.height as f32],
            texel_per_px,
            vector: u32::from(self.vector && texel_per_px < VECTOR_BELOW),
            time: ui.input(|i| i.time) as f32,
            hovered: self.hovered_owner.map_or(0, |o| o as u32 + 1),
            selected: self.selected_owner.map_or(0, |o| o as u32 + 1),
            dim: if mode == MapMode::Backdrop { 0.35 } else { 0.0 },
            relief: self.relief_strength,
            // Map modes carry meaning in their colours; soften only the political map.
            pastel: if self.lens == lens::Lens::Political {
                0.34
            } else {
                0.08
            },
            ground: self.ground_shown(texel_per_px),
            tilt: camera.tilt,
            table_colors: table::materials(self.desk.year),
            table: f32::from(u8::from(table_shown)),
            // The folds show from afar only: up close they would pass for borders.
            fold: if camera.table {
                (4.0 - 3.0 * camera.zoom / whole).clamp(0.0, 1.0)
            } else {
                0.0
            },
            _pad: [0.0; 2],
        };
        let shown = if uniforms.vector == 1 && uniforms.ground > 0.0 {
            cities::Cities::shown(1.0 / texel_per_px)
        } else {
            0.0
        };
        let mut scene = cities::Scene {
            shown,
            ..Default::default()
        };
        if shown > 0.0 {
            let more;
            (scene.cities, more) = self.cities.in_sight(sight, map, world);
            if more {
                ui.ctx().request_repaint();
            }
            if shown > 0.5
                && let Some(at) = out.hovered_at
            {
                let standing = self.cities.standing_at(at, 2.0 / camera.zoom);
                out.hovered_landmark = standing.map(landmark::Standing::from);
            }
        }
        ui.painter().add(egui_wgpu::Callback::new_paint_callback(
            rect,
            gpu::MapCallback {
                uniforms,
                palette: Arc::clone(&self.palette),
                palette_version: self.palette_version,
                size: [view.x, view.y].map(|v| ((v * ppp).round() as u32).max(1)),
                sight,
                cities: scene,
            },
        ));

        zones::paint(
            &ui.painter().with_clip_rect(rect),
            rect,
            &camera,
            (world, &self.cities),
            &mut self.zones,
            uniforms.ground,
        );
        if self.show_labels {
            self.paint_labels(ui, rect, &camera, map, names, mode);
            if shown > 0.0 {
                self.paint_cities(ui, rect, &camera, sight, shown);
            }
        }
        out
    }

    /// What lies on the table, over the edge of the map.
    pub fn paint_table(&self, ui: &Ui, rect: Rect, map: &MapData) {
        if let Some(camera) = self.camera.filter(|c| c.shows_table(map, rect)) {
            table::paint(ui, rect, &camera, map, &self.desk);
        }
    }

    /// The names of the cities, under each; where two meet, the greater city keeps its own.
    fn paint_cities(&self, ui: &Ui, rect: Rect, camera: &Camera, sight: Rect, shown: f32) {
        let painter = ui.painter().with_clip_rect(rect);
        let mut taken: Vec<Rect> = Vec::new();
        for city in self.cities.names(sight) {
            let size = (8.0 + city.radius * camera.zoom * 0.12).clamp(11.0, 22.0);
            let text = if self.english {
                &city.name.en
            } else {
                &city.name.pt
            };
            let font = bf_ui_kit::theme::serif(size);
            let at = camera.to_screen(rect, city.at + Vec2::new(0.0, city.south * 1.05));
            let ink = bf_ui_kit::palette::map::label_ink((shown * 235.0) as u8);
            let galley = painter.layout_no_wrap(text.clone(), font, ink);
            let r = Align2::CENTER_TOP.anchor_size(at, galley.size());
            if taken.iter().any(|t| t.intersects(r)) {
                continue;
            }
            taken.push(r.expand(3.0));
            let paper = bf_ui_kit::palette::map::label_paper((shown * 150.0) as u8);
            painter.rect_filled(r.expand2(Vec2::new(5.0, 1.0)), 2.0, paper);
            painter.galley(r.min, galley, ink);
        }
    }

    fn paint_labels(
        &self,
        ui: &Ui,
        rect: Rect,
        camera: &Camera,
        map: &MapData,
        names: &dyn Fn(usize) -> String,
        mode: MapMode,
    ) {
        let painter = ui.painter().with_clip_rect(rect);
        let alpha = if mode == MapMode::Backdrop { 90 } else { 200 };
        let mut taken: Vec<Rect> = Vec::new();
        for label in &map.labels {
            let name = names(label.country).to_uppercase();
            let chars = name.chars().count().max(3) as f32;
            let width_px = label.extent.x * camera.zoom * 0.72;
            let size = (width_px / (chars * 0.78))
                .min(label.extent.y * camera.zoom * 0.45)
                .min(44.0);
            if size < 9.0 {
                continue;
            }
            let pos = camera.to_screen(rect, label.at);
            if !rect.expand(200.0).contains(pos) {
                continue;
            }
            let mut job = egui::text::LayoutJob::default();
            job.append(
                &name,
                0.0,
                egui::TextFormat {
                    font_id: bf_ui_kit::theme::serif(size),
                    color: bf_ui_kit::palette::map::label_ink(alpha),
                    extra_letter_spacing: size * 0.18,
                    ..Default::default()
                },
            );
            let galley = painter.layout_job(job);
            let r = Align2::CENTER_CENTER.anchor_size(pos, galley.size());
            if taken.iter().any(|t| t.intersects(r)) {
                continue;
            }
            taken.push(r);
            painter.galley(r.min, galley, Color32::BLACK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rim_of_a_coast_goes_on_over_the_first_sea_cell() {
        // One province on the left half, sea on the right.
        let (width, height) = (64, 16);
        let ids: Vec<u16> = (0..width * height)
            .map(|i| u16::from(i % width < width / 2))
            .collect();
        let (fw, _, field) = distance_fields(width, height, &ids, &[0, 1]);
        let rim = |cell: u32| field[((fw + cell) * 2 + 1) as usize];
        let coast = fw / 2 - 1;
        assert_eq!(rim(coast), 0);
        // One cell away on either side weighs the same: no step along the shore.
        assert_eq!(rim(coast + 1), rim(coast - 1));
    }

    const VIEW: Rect = Rect {
        min: Pos2::new(40.0, 20.0),
        max: Pos2::new(1960.0, 1100.0),
    };

    fn data() -> MapData {
        MapData {
            width: 8192,
            height: 4103,
            ids: Vec::new(),
            province_count: 0,
            owner_of: Vec::new(),
            colony_of: Vec::new(),
            state_of: Vec::new(),
            palette: Vec::new(),
            field_width: 0,
            field_height: 0,
            fields: Vec::new(),
            labels: Vec::new(),
            relief: Relief::flat(),
            ground: ground::Ground {
                width: 0,
                height: 0,
                colour: Vec::new(),
                cover: Vec::new(),
            },
            forest: None,
            vector: None,
        }
    }

    #[test]
    fn a_leaning_sheet_goes_to_the_screen_and_back() {
        let mut camera = Camera::at(Pos2::new(4000.0, 1500.0), 3.0);
        camera.tilt = MOST_TILT;
        for p in [
            VIEW.min,
            VIEW.max,
            VIEW.center(),
            VIEW.right_top(),
            Pos2::new(700.0, 90.0),
        ] {
            let back = camera.to_screen(VIEW, camera.to_texel(VIEW, p));
            assert!((back - p).length() < 0.05, "{p:?} came back as {back:?}");
            assert!(
                camera
                    .sight(VIEW)
                    .expand(0.01)
                    .contains(camera.to_texel(VIEW, p))
            );
        }
        // The far side of the sheet, above, is the wider one.
        let width = |y: f32| {
            let at = |x: f32| camera.to_texel(VIEW, Pos2::new(x, y)).x;
            at(VIEW.max.x) - at(VIEW.min.x)
        };
        assert!(width(VIEW.min.y) > width(VIEW.max.y) * 1.2);
    }

    #[test]
    fn the_zoom_holds_the_place_under_the_pointer() {
        let map = data();
        let mut camera = Camera::at(Pos2::new(4000.0, 1500.0), 1.0);
        camera.table = true;
        camera.lean(&map, VIEW.size(), true);
        let p = Pos2::new(1500.0, 300.0);
        let held = camera.to_texel(VIEW, p);
        for factor in [1.2, 1.5, 0.8] {
            camera.zoom_by(&map, VIEW, factor, p, true);
            let now = camera.to_texel(VIEW, p);
            assert!((now - held).length() < 0.05, "{held:?} went to {now:?}");
        }
    }

    #[test]
    fn going_back_halts_at_the_whole_map_and_then_shows_the_table() {
        let map = data();
        let view = VIEW.size();
        let whole = Camera::whole(&map, view);
        let mut camera = Camera::at(Pos2::new(3000.0, 1500.0), whole * 1.2);
        camera.table = true;
        let mut stop = Stop::default();
        let mut back = |camera: &mut Camera, now: f64| {
            let halts = stop.halts(camera.zoom, camera.zoom * 0.9, whole, now);
            let factor = if halts { whole / camera.zoom } else { 0.9 };
            camera.zoom_by(&map, VIEW, factor, VIEW.center(), true);
        };
        for i in 0..20 {
            back(&mut camera, f64::from(i) * 0.05);
        }
        assert!((camera.zoom - whole).abs() < whole * 1e-4);
        for i in 0..20 {
            back(&mut camera, 2.0 + f64::from(i) * 0.05);
        }
        let seen = Rect::from_center_size(camera.center, view / camera.zoom);
        let table = table::bounds(&map);
        assert!(table.expand(1.0).contains_rect(seen));
        assert!(
            seen.width() > table.width() * 0.95,
            "the table fills the view"
        );
        // Without the table it stays on the map.
        camera.table = false;
        camera.clamp(&map, view);
        let seen = Rect::from_center_size(camera.center, view / camera.zoom);
        assert!(sheet(&map).expand(0.5).contains_rect(seen));
    }

    /// With the smooth borders off the camera goes back to where the steps of the image are no
    /// greater than they are, and the pointer reads the image, which is what is drawn.
    #[test]
    fn without_smooth_borders_the_camera_and_the_pointer_follow_the_image() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/map");
        let bytes = std::fs::read(dir.join("provinces.arcs")).expect("the borders");
        let arcs = bf_map::Arcs::from_bytes(&bytes).expect("the borders");
        let mut map = data();
        (map.width, map.height, map.ids) = read_ids(&dir.join("provinces.png")).expect("the map");
        map.vector = Some(vector::build(&arcs).expect("the borders").0);

        let mut camera = Camera::at(Pos2::new(4000.0, 1500.0), 1000.0);
        camera.clamp(&map, VIEW.size());
        assert_eq!(camera.zoom, CLOSEST);
        camera.smooth = false;
        camera.clamp(&map, VIEW.size());
        assert_eq!(camera.zoom, CLOSEST_STEPS);

        let mut apart = 0;
        for i in 0..200_000_u32 {
            let texel = Pos2::new(
                (i * 7919 % (map.width * 4)) as f32 / 4.0 + 0.1,
                (i * 104 % (map.height * 4)) as f32 / 4.0 + 0.1,
            );
            let image = ids_at(&map.ids, map.width, map.height, texel);
            assert_eq!(map.id_drawn(texel, false), image);
            apart += u32::from(map.id_drawn(texel, true) != image);
        }
        assert!(apart > 0, "the smooth borders never leave the image");
    }

    /// The texts among `shape`, each with its place.
    fn texts(shape: &egui::Shape, out: &mut Vec<(String, Pos2)>) {
        match shape {
            egui::Shape::Vec(all) => all.iter().for_each(|s| texts(s, out)),
            egui::Shape::Text(t) => out.push((t.galley.text().to_owned(), t.pos)),
            _ => {}
        }
    }

    /// A merge once kept the call that paints the table twice, one after the other: the picture
    /// barely changes and every frame pays for two.
    #[test]
    fn a_frame_paints_the_table_once() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let world = World::load(
            &root.join("assets/map/provinces.ron"),
            &root.join("data/scenario/1925/countries.ron"),
        )
        .expect("the world");
        let map = data();
        let mut view = MapView::new(&map);
        view.camera = Some(Camera::at(sheet(&map).center(), 0.01));
        view.desk = table::Desk {
            year: 1925,
            day: 17,
            month: "March".into(),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        bf_ui_kit::theme::install(&ctx);
        // The fonts are there from the second frame on.
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        let mut frame = ctx.run_ui(egui::RawInput::default(), |ui| {
            view.show(
                ui,
                VIEW,
                &map,
                &world,
                &|_| String::new(),
                MapMode::Interactive,
            );
        });
        frame.textures_delta.clear();
        let mut found = Vec::new();
        for s in &frame.shapes {
            texts(&s.shape, &mut found);
        }
        let days = found.iter().filter(|(t, _)| t == "17").count();
        assert_eq!(days, 1, "the calendar's day, among {found:?}");
    }
}
