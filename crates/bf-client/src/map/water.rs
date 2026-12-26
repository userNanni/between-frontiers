//! Ways over the water between two places of the map: the shortest in km on the globe, with every
//! step on water, then pulled taut, moved off the shore and rounded. For drawing only: the game's
//! own routes go from zone to zone (`bf_sim::sea`) and say nothing of where a ship passes.
//!
//! The search goes over blocks of `BLOCK` texels, each by its texel farthest from land; the land is
//! asked texel by texel, along everything that is drawn.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::sync::Arc;

use bf_sim::scenario::MapMeta;
use bf_sim::sea::Ice;
use egui::{Pos2, Vec2};

use super::sea::SeaLayer;
use crate::world::{project, unproject};

const BLOCK: i32 = 8;
/// The steps from a block to the others: half of them, the rest are the same backwards.
const STEPS: [(i32, i32); 16] = [
    (1, 0),
    (0, 1),
    (1, 1),
    (-1, 1),
    (2, 1),
    (1, 2),
    (-2, 1),
    (-1, 2),
    (3, 1),
    (1, 3),
    (-3, 1),
    (-1, 3),
    (3, 2),
    (2, 3),
    (-3, 2),
    (-2, 3),
];
/// How far off the shore a line keeps where there is room, in texels.
const OFF_SHORE: i32 = 10;
/// How far from the axis of a passage a line may run over land, in texels.
const BESIDE: i32 = 3;
/// How far a port may be from the water of its line, in texels.
const PORT: f32 = 120.0;
/// Beside a line, in texels: more than the rounding of a coordinate, less than anyone sees.
const HAIR: f32 = 0.02;
/// A river's way has come to the ocean this near to one of its nodes, in texels.
const MOUTH: f32 = 12.0;
/// Rounding a corner may come this near to land, in thirds of a texel.
const OFF_CAPE: i32 = 15;
/// Km to a unit of the search.
const UNITS: f64 = 100.0;

/// The straits and canals too narrow for the image, where a line crosses what is land in it: by
/// the key of the strait in `seas.ron`, and the longitude and latitude of its axis.
const PASSAGES: [(&str, &[(f64, f64)]); 5] = [
    (
        "kiel_canal",
        &[
            (8.9, 53.95),
            (9.15, 53.89),
            (9.7, 54.3),
            (10.15, 54.37),
            (10.3, 54.5),
        ],
    ),
    (
        "dardanelles",
        &[(26.0, 40.0), (26.4, 40.15), (26.75, 40.45), (27.2, 40.6)],
    ),
    ("bosporus", &[(28.95, 40.9), (29.05, 41.1), (29.15, 41.35)]),
    (
        "suez_canal",
        &[
            (32.35, 31.4),
            (32.31, 31.27),
            (32.32, 30.6),
            (32.58, 29.95),
            (32.55, 29.7),
        ],
    ),
    (
        "panama_canal",
        &[
            (-79.95, 9.5),
            (-79.92, 9.35),
            (-79.6, 9.05),
            (-79.55, 8.93),
            (-79.45, 8.7),
        ],
    ),
];

/// The water of the map as it stands with some canals open.
pub struct Water {
    layer: Arc<SeaLayer>,
    w: i32,
    h: i32,
    /// Zones closed all year by the ice, by id.
    ice: [bool; 256],
    /// From each texel to the nearest land, in thirds of a texel; 0 on land.
    shore: Vec<u8>,
    /// Texels of land beside the open passages, where a line may pass.
    beside: HashSet<u32>,
    /// The latitude of each row, in radians, and its cosine.
    lat: Vec<(f64, f64)>,
    /// Blocks to a row, and in all.
    row: i32,
    blocks: usize,
    /// The point of each block, then those of the passages.
    nodes: Vec<Pos2>,
    /// The steps of `STEPS` open from each block.
    open: Vec<u16>,
    /// The ways in, along and out of the passages.
    links: HashMap<u32, Vec<u32>>,
    /// Nodes joined to the ocean.
    ocean: Vec<bool>,
}

/// The keys of the passages open on `date` (ISO).
pub fn open_on(layer: &SeaLayer, date: &str) -> Vec<&'static str> {
    PASSAGES
        .iter()
        .map(|(key, _)| *key)
        .filter(|key| {
            layer
                .graph
                .file
                .straits
                .iter()
                .any(|s| s.key == *key && s.opened.as_deref().is_none_or(|opened| opened <= date))
        })
        .collect()
}

/// Every texel the straight way from `a` to `b` touches, while `f` says so.
fn along(a: Pos2, b: Pos2, mut f: impl FnMut(i32, i32) -> bool) -> bool {
    let (ax, ay) = (f64::from(a.x), f64::from(a.y));
    let (dx, dy) = (f64::from(b.x) - ax, f64::from(b.y) - ay);
    let (mut x, mut y) = (ax.floor() as i32, ay.floor() as i32);
    let (ex, ey) = (b.x.floor() as i32, b.y.floor() as i32);
    let (sx, sy) = (if dx < 0.0 { -1 } else { 1 }, if dy < 0.0 { -1 } else { 1 });
    let next = |at: f64, cell: i32, d: f64| {
        if d == 0.0 {
            f64::INFINITY
        } else {
            (f64::from(cell + i32::from(d > 0.0)) - at) / d
        }
    };
    let (mut tx, mut ty) = (next(ax, x, dx), next(ay, y, dy));
    let mut left = (ex - x).abs() + (ey - y).abs();
    if !f(x, y) {
        return false;
    }
    while left > 0 {
        // The last texel is reached whatever the rounding says.
        if (tx <= ty && x != ex) || y == ey {
            x += sx;
            tx += (1.0 / dx).abs();
        } else {
            y += sy;
            ty += (1.0 / dy).abs();
        }
        if !f(x, y) {
            return false;
        }
        left -= 1;
    }
    true
}

impl Water {
    pub fn new(layer: Arc<SeaLayer>, meta: &MapMeta, open: &[&str]) -> Self {
        let (w, h) = (layer.width as i32, layer.height as i32);
        let mut ice = [false; 256];
        for z in &layer.graph.file.zones {
            if let Some(slot) = ice.get_mut(usize::from(z.id)) {
                *slot = z.ice == Ice::Permanent;
            }
        }
        let mut shore: Vec<u8> = layer
            .ids()
            .iter()
            .map(|&z| {
                if z == 0 || ice[usize::from(z)] {
                    0
                } else {
                    u8::MAX
                }
            })
            .collect();
        let at = |x: i32, y: i32| (y * w + x.rem_euclid(w)) as usize;
        let mut beside = HashSet::new();
        let mut canals: Vec<Vec<Pos2>> = Vec::new();
        for (key, axis) in PASSAGES {
            let axis: Vec<Pos2> = axis
                .iter()
                .filter_map(|&(lon, lat)| project(meta, lon, lat))
                .map(Pos2::from)
                .collect();
            if axis.len() < 2 {
                continue;
            }
            let dense = resampled(&axis, 3.0);
            if !open.contains(&key) {
                // What the image has of a canal's lakes and cuts goes with it.
                for p in dense.iter().take(dense.len().saturating_sub(2)).skip(2) {
                    around(*p, 14, h, |x, y, far| {
                        if far < 14.0 {
                            shore[at(x, y)] = 0;
                        }
                    });
                }
                continue;
            }
            for s in axis.windows(2) {
                along(s[0], s[1], |x, y| {
                    let texel = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                    around(texel, BESIDE, h, |x, y, _| {
                        beside.insert(at(x, y) as u32);
                    });
                    around(texel, 1, h, |x, y, _| shore[at(x, y)] = u8::MAX);
                    true
                });
            }
            canals.push(dense);
        }
        measure(&mut shore, w, h);
        let lat = (0..h)
            .map(|y| {
                let lat = unproject(meta, 0.0, y as f32 + 0.5).1.to_radians();
                (lat, lat.cos())
            })
            .collect();
        let (row, rows) = (w / BLOCK, h / BLOCK);
        let mut out = Self {
            layer,
            w,
            h,
            ice,
            shore,
            beside,
            lat,
            row,
            blocks: (row * rows) as usize,
            nodes: Vec::new(),
            open: Vec::new(),
            links: HashMap::new(),
            ocean: Vec::new(),
        };
        out.join(rows, &canals, meta);
        out
    }

    fn join(&mut self, rows: i32, canals: &[Vec<Pos2>], meta: &MapMeta) {
        let row = self.row;
        let mut wet = vec![false; self.blocks];
        for j in 0..rows {
            for i in 0..row {
                let (mut best, mut at) = (0, (0, 0));
                for y in j * BLOCK..(j + 1) * BLOCK {
                    for x in i * BLOCK..(i + 1) * BLOCK {
                        let far = self.shore[(y * self.w + x) as usize];
                        if far > best {
                            (best, at) = (far, (x, y));
                        }
                    }
                }
                wet[(j * row + i) as usize] = best > 0;
                self.nodes
                    .push(Pos2::new(at.0 as f32 + 0.5, at.1 as f32 + 0.5));
            }
        }
        self.open = (0..self.blocks as i32)
            .map(|n| {
                let mut mask = 0;
                if !wet[n as usize] {
                    return mask;
                }
                for (k, step) in STEPS.iter().enumerate() {
                    if let Some(m) = self.step(n, *step, 1)
                        && wet[m as usize]
                        && self.sees(n as u32, m as u32)
                    {
                        mask |= 1 << k;
                    }
                }
                mask
            })
            .collect();
        for axis in canals {
            let first = self.nodes.len() as u32;
            self.nodes.extend(axis);
            let last = self.nodes.len() as u32 - 1;
            let mut links: Vec<(u32, u32)> = (first..last).map(|n| (n, n + 1)).collect();
            for end in [first, first + 1, last - 1, last] {
                let p = self.nodes[end as usize];
                let near = 30 / BLOCK + 1;
                let (i, j) = (p.x as i32 / BLOCK, p.y as i32 / BLOCK);
                for y in (j - near).max(0)..=(j + near).min(rows - 1) {
                    for x in i - near..=i + near {
                        let n = (y * row + x.rem_euclid(row)) as u32;
                        if wet[n as usize]
                            && self.way(p, self.nodes[n as usize]).length() < 30.0
                            && self.sees(end, n)
                        {
                            links.push((end, n));
                        }
                    }
                }
            }
            for (a, b) in links {
                self.links.entry(a).or_default().push(b);
                self.links.entry(b).or_default().push(a);
            }
        }
        // What is joined to the middle of the Atlantic: not the Caspian.
        let mut ocean = vec![false; self.nodes.len()];
        let start = project(meta, -35.0, 30.0)
            .map(|(x, y)| (y as i32 / BLOCK * row + x as i32 / BLOCK) as u32)
            .filter(|n| wet.get(*n as usize) == Some(&true));
        let mut queue: VecDeque<u32> = start.into_iter().collect();
        queue.iter().for_each(|n| ocean[*n as usize] = true);
        while let Some(n) = queue.pop_front() {
            self.neighbours(n, |m| {
                if !std::mem::replace(&mut ocean[m as usize], true) {
                    queue.push_back(m);
                }
            });
        }
        self.ocean = ocean;
    }

    /// The block `times` a step away.
    fn step(&self, n: i32, (dx, dy): (i32, i32), times: i32) -> Option<i32> {
        let (x, y) = (n % self.row + dx * times, n / self.row + dy * times);
        let inside = y >= 0 && y < self.blocks as i32 / self.row;
        inside.then(|| y * self.row + x.rem_euclid(self.row))
    }

    fn neighbours(&self, n: u32, mut f: impl FnMut(u32)) {
        if (n as usize) < self.blocks {
            for (k, step) in STEPS.iter().enumerate() {
                if self.open[n as usize] & (1 << k) != 0
                    && let Some(m) = self.step(n as i32, *step, 1)
                {
                    f(m as u32);
                }
                if let Some(m) = self.step(n as i32, *step, -1)
                    && self.open[m as usize] & (1 << k) != 0
                {
                    f(m as u32);
                }
            }
        }
        for &m in self.links.get(&n).into_iter().flatten() {
            f(m);
        }
    }

    /// From `a` to `b` the shorter way around the globe.
    fn way(&self, a: Pos2, b: Pos2) -> Vec2 {
        way(self.w as f32, a, b)
    }

    /// The width of the map, in texels.
    pub fn width(&self) -> f32 {
        self.w as f32
    }

    fn sees(&self, a: u32, b: u32) -> bool {
        let (a, b) = (self.nodes[a as usize], self.nodes[b as usize]);
        self.clear(a, a + self.way(a, b)) > 0
    }

    /// From a texel to the nearest land, in thirds of a texel.
    fn off(&self, x: i32, y: i32) -> u8 {
        if y < 0 || y >= self.h {
            return 0;
        }
        self.shore[(y * self.w + x.rem_euclid(self.w)) as usize]
    }

    /// The least of `off` along the straight way from `a` to `b`: 0 when it touches land. By the
    /// shore it is asked a hair to each side as well: a way that grazes the corner of a texel of
    /// land would be over it or not by the rounding of its ends, or by which end comes first.
    fn clear(&self, a: Pos2, b: Pos2) -> i32 {
        let least = |by: Vec2| {
            let mut least = u8::MAX;
            along(a + by, b + by, |x, y| {
                least = least.min(self.off(x, y));
                least > 0
            });
            i32::from(least)
        };
        let at = least(Vec2::ZERO);
        if !(1..=2 * 3).contains(&at) {
            return at;
        }
        let hair = (b - a).normalized().rot90() * HAIR;
        at.min(least(hair)).min(least(-hair))
    }

    /// Whether the straight way `new` is over water and nowhere nearer the shore than the corner
    /// `old` it takes the place of, but for what is `want` thirds of a texel off it. Each point is
    /// held against the old one beside it: an islet at the far end says nothing of the cape here.
    fn keeps_off(&self, new: [Pos2; 2], old: [Pos2; 3], want: i32) -> bool {
        if self.clear(new[0], new[1]) == 0 {
            return false;
        }
        let beside = |p: Pos2| {
            let on = |a: Pos2, b: Pos2| {
                let (way, off) = (b - a, p - a);
                a + way * (off.dot(way) / way.length_sq().max(1e-6)).clamp(0.0, 1.0)
            };
            let (q, r) = (on(old[0], old[1]), on(old[1], old[2]));
            if p.distance(q) < p.distance(r) { q } else { r }
        };
        along(new[0], new[1], |x, y| {
            let off = i32::from(self.off(x, y));
            off >= want || {
                let was = beside(Pos2::new(x as f32 + 0.5, y as f32 + 0.5));
                off >= i32::from(self.off(was.x.floor() as i32, was.y.floor() as i32)).min(want)
            }
        })
    }

    fn km(&self, a: Pos2, b: Pos2) -> f64 {
        let row = |p: Pos2| self.lat[(p.y as i32).clamp(0, self.h - 1) as usize];
        let ((la, ca), (lb, cb)) = (row(a), row(b));
        let lon = f64::from(self.way(a, b).x) / f64::from(self.w) * std::f64::consts::TAU;
        let h = ((lb - la) / 2.0).sin().powi(2) + ca * cb * (lon / 2.0).sin().powi(2);
        2.0 * 6371.0 * h.sqrt().min(1.0).asin()
    }

    /// The node of the ocean where the line of a port ends.
    pub fn port(&self, at: Pos2) -> Option<u32> {
        let near = PORT as i32 / BLOCK + 1;
        let (i, j) = (at.x as i32 / BLOCK, at.y as i32 / BLOCK);
        let rows = self.blocks as i32 / self.row;
        let mut best: Option<(f32, u32)> = None;
        for y in (j - near).max(0)..=(j + near).min(rows - 1) {
            for x in i - near..=i + near {
                let n = (y * self.row + x.rem_euclid(self.row)) as u32;
                if !self.ocean[n as usize] {
                    continue;
                }
                let far = self.way(at, self.nodes[n as usize]).length();
                if far <= PORT && best.is_none_or(|b| (far, n) < b) {
                    best = Some((far, n));
                }
            }
        }
        best.map(|(_, n)| n)
    }

    /// The shortest ways from a node to others: their km and the nodes on the way.
    pub fn ways(&self, from: u32, to: &[u32]) -> Vec<Option<(f64, Vec<u32>)>> {
        let mut far = vec![u32::MAX; self.nodes.len()];
        let mut before = vec![u32::MAX; self.nodes.len()];
        let mut left: HashSet<u32> = to.iter().copied().collect();
        let mut heap = BinaryHeap::from([Reverse((0u32, from))]);
        far[from as usize] = 0;
        while let Some(Reverse((d, n))) = heap.pop() {
            if d > far[n as usize] {
                continue;
            }
            left.remove(&n);
            if left.is_empty() {
                break;
            }
            self.neighbours(n, |m| {
                let step = self.km(self.nodes[n as usize], self.nodes[m as usize]) * UNITS;
                let d = d + step.round() as u32;
                if d < far[m as usize] {
                    far[m as usize] = d;
                    before[m as usize] = n;
                    heap.push(Reverse((d, m)));
                }
            });
        }
        to.iter()
            .map(|&t| {
                let km = far[t as usize];
                (km < u32::MAX).then(|| {
                    let mut way = vec![t];
                    while let Some(&b) = before.get(way[way.len() - 1] as usize)
                        && b != u32::MAX
                    {
                        way.push(b);
                    }
                    way.reverse();
                    (f64::from(km) / UNITS, way)
                })
            })
            .collect()
    }

    /// The line of a way, in texels. It does not jump at the edge of the map: past it, it goes on
    /// beyond the width.
    pub fn line(&self, way: &[u32]) -> Vec<Pos2> {
        let mut out: Vec<Pos2> = Vec::with_capacity(way.len());
        for &n in way {
            let p = self.nodes[n as usize];
            out.push(match out.last() {
                Some(&last) => last + self.way(last, p),
                None => p,
            });
        }
        let line = self.off_shore(self.with_capes(self.taut(out, 1)));
        let line = self.taut(self.off_shore(self.with_capes(line)), OFF_SHORE);
        self.rounded(line)
    }

    /// Drops every point whose neighbours see each other over water, and cuts the corners left
    /// short; neither comes nearer the shore than `want` texels, where the line was farther.
    fn taut(&self, mut p: Vec<Pos2>, want: i32) -> Vec<Pos2> {
        let want = want * 3;
        for turn in 0..40 {
            if p.len() < 3 {
                break;
            }
            let mut moved = false;
            let mut out = vec![p[0]];
            for i in 1..p.len() - 1 {
                let last = out[out.len() - 1];
                if self.keeps_off([last, p[i + 1]], [last, p[i], p[i + 1]], want) {
                    moved = true;
                } else {
                    out.push(p[i]);
                }
            }
            out.push(p[p.len() - 1]);
            p = out;
            if turn < 39 {
                let mut cut = vec![p[0]];
                for c in p.windows(3) {
                    let short = [0.5, 0.25, 0.1].into_iter().find_map(|part| {
                        let (u, v) = (c[1].lerp(c[0], part), c[1].lerp(c[2], part));
                        (u.distance(v) > 1.5 && self.keeps_off([u, v], [u, c[1], v], want))
                            .then_some([u, v])
                    });
                    match short {
                        Some(ends) => {
                            moved = true;
                            cut.extend(ends);
                        }
                        None => cut.push(c[1]),
                    }
                }
                cut.push(p[p.len() - 1]);
                p = cut;
            }
            if !moved {
                break;
            }
        }
        p
    }

    /// Puts a point where a stretch passes nearest the shore, away from its ends, so that it can be
    /// moved off as the corners are.
    fn with_capes(&self, p: Vec<Pos2>) -> Vec<Pos2> {
        let mut out: Vec<Pos2> = p.first().copied().into_iter().collect();
        for s in p.windows(2) {
            let far = |q: &Pos2| q.distance(s[0]).min(q.distance(s[1])) > OFF_SHORE as f32 * 0.5;
            let off = |q: &Pos2| self.off(q.x.floor() as i32, q.y.floor() as i32);
            let cape = resampled(s, 1.0)
                .into_iter()
                .filter(far)
                .min_by_key(off)
                .filter(|q| i32::from(off(q)) < OFF_SHORE * 3);
            out.extend(cape);
            out.push(s[1]);
        }
        out
    }

    /// Moves each point off the shore, by the shortest way that finds room and keeps the stretches
    /// on both sides over water.
    fn off_shore(&self, mut p: Vec<Pos2>) -> Vec<Pos2> {
        for i in 1..p.len().saturating_sub(1) {
            let (x, y) = (p[i].x.floor() as i32, p[i].y.floor() as i32);
            let want = OFF_SHORE * 3;
            if i32::from(self.off(x, y)) >= want {
                continue;
            }
            let mut places: Vec<(f32, Pos2)> = Vec::new();
            around(p[i], OFF_SHORE, self.h, |x, y, far| {
                let off = i32::from(self.off(x, y)).min(want) as f32 / 3.0;
                let at = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                places.push((off - 0.3 * far, at));
            });
            places.sort_by(|a, b| b.0.total_cmp(&a.0));
            let had = i32::from(self.off(x, y)) as f32 / 3.0;
            let found = places
                .iter()
                .take_while(|(worth, _)| *worth > had)
                .find(|(_, at)| self.clear(p[i - 1], *at) > 0 && self.clear(*at, p[i + 1]) > 0);
            if let Some((_, at)) = found {
                p[i] = *at;
            }
        }
        p
    }

    /// Where a node stands (tests).
    #[cfg(test)]
    pub fn node(&self, n: u32) -> Pos2 {
        self.nodes[n as usize]
    }

    /// Where the line of a port ends that stands up a river: where its way down first comes to the
    /// ocean, or where it comes nearest. In a straight line from London the nearest water is the
    /// Channel's, not the Thames'.
    pub fn mouth(&self, down: &[Pos2]) -> Option<u32> {
        let mut best: Option<(f32, u32)> = None;
        for p in down {
            let Some(n) = self.port(*p) else { continue };
            let gap = self.way(*p, self.nodes[n as usize]).length();
            if best.is_none_or(|b| gap < b.0) {
                best = Some((gap, n));
            }
            if gap <= MOUTH {
                break;
            }
        }
        best.map(|b| b.1)
    }

    /// Cuts each corner four times over, as much as the water beside it lets, and never nearer to
    /// a cape than the line already was, but for what is well off it.
    pub fn rounded(&self, mut p: Vec<Pos2>) -> Vec<Pos2> {
        for _ in 0..4 {
            if p.len() < 3 {
                break;
            }
            let mut out = vec![p[0]];
            for c in p.windows(3) {
                let (a, m, b) = (c[0], c[1], c[2]);
                let (la, lb) = (a.distance(m), m.distance(b));
                let mut cut = None;
                for part in [0.3, 0.15, 0.07, 0.03] {
                    let r = la.min(lb) * part;
                    if r < 0.5 {
                        break;
                    }
                    let (u, v) = (m.lerp(a, r / la), m.lerp(b, r / lb));
                    if self.keeps_off([u, v], [u, m, v], OFF_CAPE)
                        && self.clear(out[out.len() - 1], u) > 0
                        && self.clear(v, b) > 0
                    {
                        cut = Some([u, v]);
                        break;
                    }
                }
                match cut {
                    Some(ends) => out.extend(ends),
                    None => out.push(m),
                }
            }
            out.push(p[p.len() - 1]);
            p = out;
        }
        p
    }

    /// Texels of land or lasting ice under a line, but for those beside an open passage.
    pub fn over_land(&self, line: &[Pos2]) -> usize {
        let mut n = 0;
        for s in line.windows(2) {
            along(s[0], s[1], |x, y| {
                let at = y * self.w + x.rem_euclid(self.w);
                let bad = y < 0 || y >= self.h || {
                    let z = self.layer.ids()[at as usize];
                    z == 0 || self.ice[usize::from(z)]
                };
                n += usize::from(bad && !self.beside.contains(&(at as u32)));
                true
            });
        }
        n
    }

    /// Whether the straight way between two points is all over water.
    pub fn free(&self, a: Pos2, b: Pos2) -> bool {
        self.clear(a, b) > 0
    }

    /// The sharpest corner of a line where it is `off` texels or more from land, in degrees.
    pub fn sharpest(&self, line: &[Pos2], off: i32) -> f32 {
        line.windows(3)
            .filter(|c| {
                i32::from(self.off(c[1].x.floor() as i32, c[1].y.floor() as i32)) >= off * 3
            })
            .map(|c| {
                let (a, b) = (c[1] - c[0], c[2] - c[1]);
                (a.x * b.y - a.y * b.x).atan2(a.dot(b)).abs().to_degrees()
            })
            .fold(0.0, f32::max)
    }
}

/// From `a` to `b` the shorter way around a map of this width.
pub fn way(width: f32, a: Pos2, b: Pos2) -> Vec2 {
    let mut d = b - a;
    d.x -= width * (d.x / width).round();
    d
}

/// The texels up to `reach` from the one of `at` on each side, with how far each is.
fn around(at: Pos2, reach: i32, h: i32, mut f: impl FnMut(i32, i32, f32)) {
    let (cx, cy) = (at.x.floor() as i32, at.y.floor() as i32);
    for y in (cy - reach).max(0)..=(cy + reach).min(h - 1) {
        for x in cx - reach..=cx + reach {
            f(x, y, ((x - cx) as f32).hypot((y - cy) as f32));
        }
    }
}

/// The same line by points no farther apart than `step`; its own points stay.
pub fn resampled(line: &[Pos2], step: f32) -> Vec<Pos2> {
    let mut out: Vec<Pos2> = line.first().copied().into_iter().collect();
    for s in line.windows(2) {
        let n = (s[0].distance(s[1]) / step).ceil().max(1.0) as u32;
        out.extend((1..=n).map(|i| s[0].lerp(s[1], i as f32 / n as f32)));
    }
    out
}

/// Fills what is not 0 with how far the nearest 0 is, in thirds of a texel: 3 to a side and 4 to a
/// corner. Twice over, so that it carries around the edge of the map.
fn measure(shore: &mut [u8], w: i32, h: i32) {
    let at = |x: i32, y: i32| (y * w + x.rem_euclid(w)) as usize;
    for _ in 0..2 {
        for y in 0..h {
            for x in 0..w {
                let mut d = shore[at(x, y)].min(shore[at(x - 1, y)].saturating_add(3));
                if y > 0 {
                    d = d
                        .min(shore[at(x, y - 1)].saturating_add(3))
                        .min(shore[at(x - 1, y - 1)].saturating_add(4))
                        .min(shore[at(x + 1, y - 1)].saturating_add(4));
                }
                shore[at(x, y)] = d;
            }
        }
        for y in (0..h).rev() {
            for x in (0..w).rev() {
                let mut d = shore[at(x, y)].min(shore[at(x + 1, y)].saturating_add(3));
                if y + 1 < h {
                    d = d
                        .min(shore[at(x, y + 1)].saturating_add(3))
                        .min(shore[at(x - 1, y + 1)].saturating_add(4))
                        .min(shore[at(x + 1, y + 1)].saturating_add(4));
                }
                shore[at(x, y)] = d;
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub fn assets() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
    }

    pub fn meta() -> MapMeta {
        let text = std::fs::read_to_string(assets().join("map/provinces.ron")).unwrap();
        ron::from_str::<bf_sim::scenario::MapFile>(&text)
            .unwrap()
            .meta
    }

    fn water(meta: &MapMeta, shut: &str) -> Water {
        let layer = Arc::new(super::super::sea::load(&assets()).unwrap());
        let open = open_on(&layer, "1925-01-01");
        assert_eq!(open.len(), PASSAGES.len());
        let open: Vec<&str> = open.into_iter().filter(|k| *k != shut).collect();
        Water::new(layer, meta, &open)
    }

    /// The water with all the passages open, read once for all the tests: it takes seconds.
    pub fn all_open() -> &'static Water {
        static ALL: std::sync::LazyLock<Water> = std::sync::LazyLock::new(|| water(&meta(), ""));
        &ALL
    }

    fn way(w: &Water, meta: &MapMeta, a: (f64, f64), b: (f64, f64)) -> (f64, Vec<Pos2>) {
        let port = |p: (f64, f64)| {
            let at = Pos2::from(project(meta, p.0, p.1).unwrap());
            w.port(at).expect("a port on the ocean")
        };
        let (km, nodes) = w.ways(port(a), &[port(b)]).remove(0).expect("a way");
        (km, w.line(&nodes))
    }

    const LONDON: (f64, f64) = (0.9, 51.5);
    const NEW_YORK: (f64, f64) = (-73.9, 40.45);
    const SAN_FRANCISCO: (f64, f64) = (-122.7, 37.7);
    const TOKYO: (f64, f64) = (139.8, 35.2);
    const SYDNEY: (f64, f64) = (151.4, -33.9);

    #[test]
    fn the_straight_way_touches_every_texel_between() {
        let mut seen = Vec::new();
        along(Pos2::new(0.5, 0.5), Pos2::new(3.5, 1.5), |x, y| {
            seen.push((x, y));
            true
        });
        assert_eq!(seen.first(), Some(&(0, 0)));
        assert_eq!(seen.last(), Some(&(3, 1)));
        // From each to the next by a side, never by a corner.
        assert!(
            seen.windows(2)
                .all(|s| (s[0].0 - s[1].0).abs() + (s[0].1 - s[1].1).abs() == 1)
        );
        let mut back = 0;
        along(Pos2::new(3.5, 1.5), Pos2::new(-2.2, -4.9), |_, _| {
            back += 1;
            true
        });
        assert_eq!(back, 6 + 6 + 1);
    }

    #[test]
    fn ways_keep_to_the_water_and_go_through_the_open_canals() {
        let meta = meta();
        let all = all_open();
        let far = [
            (LONDON, NEW_YORK),
            (LONDON, SYDNEY),
            (LONDON, (30.9, 46.3)),
            (LONDON, (122.3, 31.2)),
            ((8.4, 54.0), (29.3, 59.95)),
            (TOKYO, SAN_FRANCISCO),
            (NEW_YORK, SAN_FRANCISCO),
            (LONDON, (-57.5, -34.8)),
        ];
        for (a, b) in far {
            let (km, line) = way(all, &meta, a, b);
            assert_eq!(all.over_land(&line), 0, "{a:?} {b:?}");
            let corner = all.sharpest(&line, 12);
            println!(
                "{a:?} {b:?}: {km:.0} km, {} points, {corner:.1}°",
                line.len()
            );
            assert!(corner <= 10.0, "{a:?} {b:?}: {corner}");
        }
        // Tokyo to San Francisco leaves by one side of the map and comes in by the other.
        let (_, line) = way(all, &meta, TOKYO, SAN_FRANCISCO);
        let width = meta.width as f32;
        assert!(line.iter().any(|p| p.x > width || p.x < 0.0));
        assert!(
            line.windows(2)
                .all(|s| (s[0].x - s[1].x).abs() < width / 2.0)
        );
        // London to Sydney goes by Suez: the south of Africa is farther.
        let cape = Pos2::from(project(&meta, 18.0, -33.0).unwrap()).y;
        let (km, line) = way(all, &meta, LONDON, SYDNEY);
        assert!(
            line.iter()
                .filter(|p| p.x < width * 0.6)
                .all(|p| p.y < cape)
        );
        assert!((20_500.0..22_300.0).contains(&km), "{km}");
    }

    #[test]
    fn a_line_keeps_off_the_cape_it_rounds() {
        let meta = meta();
        let all = all_open();
        let (_, line) = way(all, &meta, NEW_YORK, SAN_FRANCISCO);
        // Between Cuba and Haiti there is room for both sides.
        let [north, south] =
            [21.0, 19.5].map(|lat| Pos2::from(project(&meta, -74.0, lat).unwrap()).y);
        let off = resampled(&line, 1.0)
            .into_iter()
            .filter(|p| (north..south).contains(&p.y) && p.x < meta.width as f32 * 0.5)
            .map(|p| all.off(p.x.floor() as i32, p.y.floor() as i32))
            .min();
        println!("off Cuba: {off:?} thirds of a texel");
        assert!(off.is_some_and(|o| o >= 4 * 3), "{off:?}");
    }

    #[test]
    fn a_shut_panama_sends_new_york_around_the_south() {
        let meta = meta();
        let (open, _) = way(all_open(), &meta, NEW_YORK, SAN_FRANCISCO);
        let shut = water(&meta, "panama_canal");
        let (km, line) = way(&shut, &meta, NEW_YORK, SAN_FRANCISCO);
        let south = Pos2::from(project(&meta, -70.0, -50.0).unwrap()).y;
        assert!(line.iter().any(|p| p.y > south));
        assert!(km > open * 1.8, "{km} against {open}");
        assert_eq!(shut.over_land(&line), 0);
    }
}
