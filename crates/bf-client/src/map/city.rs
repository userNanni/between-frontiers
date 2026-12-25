//! The shape of a city on the map up close: blocks around a centre, built by rule from what the
//! simulation says of the state (how many live in towns, how much of the work is industry, a
//! port) and from where it lies. The same city always comes out the same: the seed is its key.
//!
//! Lengths are texels of the map, 4.9 km at the equator: the ground of a city is about as wide as
//! in life, its blocks and houses far greater, so that they read.

use std::f32::consts::{PI, TAU};

use super::landmark::{self, Bridge, Look, Models};
use crate::state_view::Stage;

/// How a wall or a roof is painted by the shader.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skin {
    Plain = 0,
    Windows = 1,
    Tiles = 2,
    Glass = 3,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub at: [f32; 3],
    /// The last one is the skin.
    pub normal: [i8; 4],
    pub color: [u8; 4],
    /// Along the wall and up it.
    pub uv: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GroundVertex {
    pub at: [f32; 2],
    pub color: [u8; 4],
}

pub type Rgb = [f32; 3];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Roof {
    /// Two slopes, the ridge along the street.
    Gable,
    /// Two slopes, the gable to the street.
    GableFront,
    Hip,
    Mansard,
    Flat,
    /// The saw teeth of a factory.
    Saw,
}

/// How the houses of a part of the world look.
struct Style {
    walls: &'static [Rgb],
    roofs: &'static [Rgb],
    roof: Roof,
    height: f32,
    /// Width of a house on the street.
    front: f32,
    chimneys: f32,
}

const BRITISH: Style = Style {
    walls: &[
        [0.62, 0.38, 0.29],
        [0.70, 0.50, 0.38],
        [0.82, 0.74, 0.61],
        [0.56, 0.35, 0.28],
    ],
    roofs: &[[0.36, 0.37, 0.41], [0.44, 0.36, 0.34], [0.40, 0.41, 0.45]],
    roof: Roof::Gable,
    height: 0.13,
    front: 0.15,
    chimneys: 0.6,
};
const FRENCH: Style = Style {
    walls: &[[0.92, 0.86, 0.72], [0.88, 0.81, 0.68], [0.94, 0.89, 0.78]],
    roofs: &[[0.44, 0.51, 0.60], [0.39, 0.45, 0.54], [0.48, 0.54, 0.61]],
    roof: Roof::Mansard,
    height: 0.21,
    front: 0.21,
    chimneys: 0.35,
};
const GERMAN: Style = Style {
    walls: &[
        [0.89, 0.81, 0.64],
        [0.83, 0.67, 0.51],
        [0.80, 0.76, 0.67],
        [0.90, 0.86, 0.74],
    ],
    roofs: &[[0.66, 0.30, 0.20], [0.58, 0.27, 0.19], [0.70, 0.36, 0.24]],
    roof: Roof::Gable,
    height: 0.17,
    front: 0.17,
    chimneys: 0.3,
};
const DUTCH: Style = Style {
    walls: &[
        [0.55, 0.30, 0.23],
        [0.68, 0.42, 0.31],
        [0.86, 0.79, 0.67],
        [0.48, 0.27, 0.22],
    ],
    roofs: &[[0.62, 0.31, 0.21], [0.34, 0.32, 0.35], [0.56, 0.28, 0.20]],
    roof: Roof::GableFront,
    height: 0.18,
    front: 0.095,
    chimneys: 0.2,
};
const CENTRAL: Style = Style {
    walls: &[
        [0.93, 0.83, 0.57],
        [0.91, 0.78, 0.63],
        [0.88, 0.87, 0.78],
        [0.84, 0.72, 0.52],
    ],
    roofs: &[[0.70, 0.37, 0.25], [0.63, 0.33, 0.23]],
    roof: Roof::Hip,
    height: 0.18,
    front: 0.20,
    chimneys: 0.25,
};
const LATIN: Style = Style {
    walls: &[
        [0.89, 0.70, 0.46],
        [0.86, 0.60, 0.44],
        [0.93, 0.83, 0.63],
        [0.92, 0.89, 0.81],
    ],
    roofs: &[[0.74, 0.43, 0.29], [0.68, 0.38, 0.26]],
    roof: Roof::Hip,
    height: 0.16,
    front: 0.19,
    chimneys: 0.05,
};
const NORDIC: Style = Style {
    walls: &[
        [0.74, 0.30, 0.22],
        [0.91, 0.77, 0.43],
        [0.88, 0.86, 0.79],
        [0.62, 0.66, 0.62],
    ],
    roofs: &[[0.31, 0.31, 0.34], [0.60, 0.30, 0.21]],
    roof: Roof::Gable,
    height: 0.15,
    front: 0.15,
    chimneys: 0.4,
};
const AMERICAN: Style = Style {
    walls: &[
        [0.60, 0.36, 0.28],
        [0.70, 0.55, 0.42],
        [0.80, 0.75, 0.66],
        [0.52, 0.33, 0.27],
    ],
    roofs: &[[0.46, 0.44, 0.42], [0.55, 0.52, 0.48], [0.40, 0.38, 0.38]],
    roof: Roof::Flat,
    height: 0.24,
    front: 0.20,
    chimneys: 0.1,
};
const LEVANTINE: Style = Style {
    walls: &[[0.90, 0.84, 0.71], [0.85, 0.76, 0.61], [0.94, 0.91, 0.83]],
    roofs: &[[0.86, 0.80, 0.67], [0.80, 0.72, 0.58]],
    roof: Roof::Flat,
    height: 0.13,
    front: 0.15,
    chimneys: 0.0,
};
const EASTERN: Style = Style {
    walls: &[[0.74, 0.66, 0.54], [0.82, 0.77, 0.67], [0.58, 0.42, 0.33]],
    roofs: &[[0.33, 0.36, 0.39], [0.40, 0.42, 0.43], [0.29, 0.31, 0.35]],
    roof: Roof::Hip,
    height: 0.10,
    front: 0.16,
    chimneys: 0.0,
};
const TROPICAL: Style = Style {
    walls: &[[0.86, 0.80, 0.66], [0.78, 0.67, 0.50], [0.90, 0.86, 0.77]],
    roofs: &[[0.62, 0.52, 0.36], [0.60, 0.40, 0.31], [0.55, 0.50, 0.44]],
    roof: Roof::Hip,
    height: 0.10,
    front: 0.16,
    chimneys: 0.0,
};

/// By the first part of the state's key, the country of today, and the place where that does not
/// say.
fn style(state: &str, lon: f32, lat: f32) -> &'static Style {
    let land = state.split('-').next().unwrap_or(state);
    match land {
        "GBR" | "IRL" | "IMN" | "JEY" | "GGY" => &BRITISH,
        "FRA" | "MCO" | "LUX" => &FRENCH,
        "DEU" | "GER" | "POL" | "LTU" | "LVA" | "EST" | "SAA" => &GERMAN,
        "NLD" | "BEL" => &DUTCH,
        "AUT" | "HUN" | "CZE" | "SVK" | "CHE" | "LIE" | "ROU" | "SVN" | "HRV" | "SRB" | "UKR"
        | "MDA" | "BLR" | "RUS" => &CENTRAL,
        "DNK" | "SWE" | "NOR" | "FIN" | "ISL" | "FRO" | "GRL" | "ALA" => &NORDIC,
        "USA" | "CAN" | "AUS" | "NZL" => &AMERICAN,
        "CHN" | "JPN" | "KOR" | "PRK" | "TWN" | "MNG" | "HKG" | "MAC" | "VNM" => &EASTERN,
        "TUR" | "SYR" | "IRQ" | "IRN" | "SAU" | "EGY" | "LBY" | "TUN" | "DZA" | "MAR" | "AFG"
        | "PAK" | "YEM" | "OMN" | "JOR" | "KWT" | "UZB" | "TKM" | "TJK" | "SDN" => &LEVANTINE,
        "ITA" | "ESP" | "PRT" | "GRC" | "MLT" | "CYP" | "ALB" | "BGR" => &LATIN,
        // The Americas south of the United States.
        _ if lon < -30.0 && lat < 33.0 => &LATIN,
        _ => &TROPICAL,
    }
}

/// What a city is built from. Two that are equal look the same.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// Its key says how the houses look.
    pub state: String,
    /// What tells this city from every other.
    pub seed: String,
    /// The centre, in texels of the map.
    pub at: [f32; 2],
    pub lon_lat: [f32; 2],
    /// Radius of the built ground.
    pub radius: f32,
    /// Share of the outer blocks that are works, 0 to 1.
    pub industry: f32,
    pub port: bool,
    /// How many ships lie off it, 0 to 3.
    pub ships: u8,
    /// A freighter lies in its river.
    pub berth: bool,
    /// 0 up to 1949, 1 up to 1984, 2 after.
    pub era: u8,
    /// The landmarks that stand in it.
    pub landmarks: Vec<Landmark>,
    /// Its landmarks stand in open country: no streets and no houses.
    pub open: bool,
}

/// A landmark as the city sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Landmark {
    /// Where it stands in life, in texels of the map; the city moves it off the water, or onto
    /// the river when it is a bridge.
    pub at: [f32; 2],
    pub model: String,
    pub stage: Stage,
    /// Begun in the game; else it stood already in 1925.
    pub played: bool,
}

impl Plan {
    /// The landmark as it stands here; alone in open country it keeps its size.
    fn look(&self, model: &str) -> Look {
        landmark::fit(model, if self.open { f32::MAX } else { self.radius })
    }

    /// How far south of the centre the ground of the city and of its landmarks reaches, in texels.
    pub fn south(&self) -> f32 {
        let of = |l: &Landmark| {
            let look = self.look(&l.model);
            let ground = if look.bridge == Bridge::None {
                look.deep
            } else {
                0.0
            };
            l.at[1] - self.at[1] + ground * UNIT
        };
        let marks = self.landmarks.iter().map(of);
        marks.fold(self.radius * UNIT, f32::max)
    }
}

/// With fewer people than this there is no town to speak of.
pub const TOWNS: f64 = 10_000.0;

/// The radius of a city of so many people, if it is one. The ground grows with the people, so the
/// radius with their root.
pub fn radius(people: f64) -> Option<f32> {
    (people >= TOWNS).then(|| (1.25 * (people / 1e6).sqrt() as f32).clamp(0.36, 3.6))
}

/// What the ground is around the city.
pub trait Site {
    /// The sea or a lake.
    fn water(&self, x: f32, y: f32) -> bool;
    /// Distance to the nearest great river, and which way it lies; far away when none is near.
    fn river(&self, x: f32, y: f32) -> (f32, [f32; 2]);
    /// The courses of the great rivers within `reach` of a point, each unbroken.
    fn courses(&self, x: f32, y: f32, reach: f32) -> Vec<Course>;
}

/// A stretch of a great river.
#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    /// 0 for the greatest rivers, 1 for the least.
    pub small: f32,
    pub points: Vec<[f32; 2]>,
}

#[derive(Default)]
pub struct Shape {
    pub ground: Vec<GroundVertex>,
    /// Triangles in the texels of the map around the centre.
    pub solid: Vec<Vertex>,
    pub marks: Vec<Mark>,
}

/// A landmark as it came to stand, in the same texels.
#[derive(Clone, Debug)]
pub struct Mark {
    pub model: String,
    pub at: [f32; 2],
    /// Its triangles in [`Shape::solid`].
    part: std::ops::Range<usize>,
    outline: Outline,
}

impl Mark {
    /// Whether its drawing covers this place, `slack` around it included.
    pub fn covers(&self, p: [f32; 2], slack: f32) -> bool {
        self.outline.holds(p, slack)
    }
}

/// How far a drawing goes west and east, in [`Outline::ROWS`] rows from its north to its south, as
/// it shows from above: its top leans north. What it surrounds, like the inside of an arch, is
/// part of it.
#[derive(Clone, Debug, Default)]
struct Outline {
    north: f32,
    south: f32,
    rows: Vec<[f32; 2]>,
}

impl Outline {
    const ROWS: usize = 24;

    fn new(solid: &[Vertex]) -> Self {
        let seen = |v: &Vertex| [v.at[0], v.at[1] - v.at[2] * LEAN];
        let ys = || solid.iter().map(|v| seen(v)[1]);
        let (north, south) = (ys().fold(f32::MAX, f32::min), ys().fold(f32::MIN, f32::max));
        if north >= south {
            return Self::default();
        }
        let mut out = Self {
            north,
            south,
            rows: vec![[f32::MAX, f32::MIN]; Self::ROWS],
        };
        for t in solid.as_chunks::<3>().0 {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let (a, b) = (seen(&t[a]), seen(&t[b]));
                let steps = 1 + (2.0 * out.row(b[1]).abs_diff(out.row(a[1])) as f32) as usize;
                for i in 0..=steps {
                    let k = i as f32 / steps as f32;
                    let (x, y) = (a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k);
                    let row = out.row(y);
                    let [west, east] = &mut out.rows[row];
                    (*west, *east) = (west.min(x), east.max(x));
                }
            }
        }
        out
    }

    fn row(&self, y: f32) -> usize {
        let part = (y - self.north) / (self.south - self.north);
        ((part * Self::ROWS as f32) as usize).min(Self::ROWS - 1)
    }

    fn holds(&self, p: [f32; 2], slack: f32) -> bool {
        !self.rows.is_empty() && (self.north - slack..=self.south + slack).contains(&p[1]) && {
            let [west, east] = self.rows[self.row(p[1])];
            (west - slack..=east + slack).contains(&p[0])
        }
    }
}

/// Where a landmark came to stand: around the centre, turned by, and the ground it takes.
#[derive(Clone, Copy, Debug)]
struct Stand {
    at: [f32; 2],
    turn: f32,
    /// Half its width and half its depth.
    clear: [f32; 2],
    height: f32,
}

/// How far north the top of a thing one unit tall shows, seen up close.
const LEAN: f32 = 0.72;

impl Stand {
    /// Whether `p` is on its ground.
    fn holds(&self, p: [f32; 2]) -> bool {
        let [x, y] = [0, 1].map(|i| (p[i] - self.at[i]) / self.clear[i]);
        x * x + y * y < 1.0
    }

    /// How far its ground reaches from its middle towards `way`, a vector of length one.
    fn reach(&self, way: [f32; 2]) -> f32 {
        1.0 / (way[0] / self.clear[0]).hypot(way[1] / self.clear[1])
    }

    /// Whether the top of this one shows over the foot of `other`, north of it.
    fn covers(&self, other: &Self) -> bool {
        let north = self.at[1] - other.at[1];
        // Its top is narrow, the foot of the other as wide as its ground.
        (self.at[0] - other.at[0]).abs() < other.clear[0] + 0.05
            && north > 0.0
            && north - self.height * LEAN < other.clear[1]
    }

    /// Whether the two stand clear of each other, their grounds and what is seen of them.
    fn apart(&self, other: &Self) -> bool {
        let d = [other.at[0] - self.at[0], other.at[1] - self.at[1]];
        let l = d[0].hypot(d[1]).max(1e-6);
        let way = d.map(|v| v / l);
        l >= self.reach(way) + other.reach(way) && !self.covers(other) && !other.covers(self)
    }
}

/// The least a bridge turns away from north and south, in radians.
const SLANT: f32 = 0.65;

/// Finds the ground of a landmark as near as may be to where it stands in life, clear of what is
/// `taken` by those before it. A bridge goes where its water is.
fn stand(
    plan: &Plan,
    l: &Landmark,
    look: &Look,
    river: &River,
    site: &dyn Site,
    taken: &[Stand],
) -> Stand {
    let from_centre = |x: f32, y: f32| [x - plan.at[0], y - plan.at[1]];
    let plain = Stand {
        at: from_centre(l.at[0], l.at[1]),
        turn: look.turn,
        clear: [look.clear, look.deep],
        height: look.height,
    };
    // Outwards ring by ring: the first spot that serves is the nearest.
    let spots = (0..60).flat_map(|r| {
        let r = r as f32 * 0.05;
        (0..24).map(move |i| {
            let t = i as f32 / 24.0 * TAU;
            [l.at[0] + t.cos() * r, l.at[1] + t.sin() * r]
        })
    });
    if look.bridge == Bridge::Strait {
        return plain;
    }
    if look.bridge == Bridge::River {
        for [x, y] in spots {
            let (d, way) = site.river(x, y);
            if (0.005..0.08).contains(&d) {
                // The model lies along y. Seen end on it is a mere strip, so over a river that
                // runs east and west it crosses at a slant.
                let across = way[1].atan2(way[0]) - PI / 2.0;
                let across = across - (across / PI).round() * PI;
                let on = [x + way[0], y + way[1]];
                // How far from the river its nearer end comes down.
                let clears = |turn: f32| {
                    let l = look.height * 0.9;
                    let (dx, dy) = (-turn.sin() * l, turn.cos() * l);
                    let end = |k: f32| site.river(on[0] + dx * k, on[1] + dy * k).0;
                    end(1.0).min(end(-1.0))
                };
                let turn = if across.abs() >= SLANT {
                    across
                } else if clears(SLANT) > clears(-SLANT) {
                    SLANT
                } else {
                    -SLANT
                };
                return Stand {
                    at: from_centre(on[0], on[1]),
                    turn,
                    ..plain
                };
            }
        }
        return plain;
    }
    // How far the water of a river is, as broad as it is in the city.
    let off = |x: f32, y: f32| {
        let water = river.to_water(from_centre(x, y));
        site.river(x, y).0.min(water)
    };
    // A river is seen only from near by, so a wide ground looks for it from many points. `gap` is
    // how much of the room it would have from the river it asks for.
    let dry = |x: f32, y: f32, gap: f32| {
        let here = Stand {
            at: from_centre(x, y),
            ..plain
        };
        taken.iter().all(|t| here.apart(t))
            && off(x, y) > look.deep.min(0.36) * gap
            && (0..8).all(|i| {
                // A creek between two of these points does not count, and the Empire State may
                // stay by Manhattan.
                let (s, c) = (i as f32 / 8.0 * TAU).sin_cos();
                !site.water(x + c * look.clear, y + s * look.deep)
            })
            && (0..12).all(|i| {
                let (s, c) = (i as f32 / 12.0 * TAU).sin_cos();
                let at = |k: f32| off(x + c * look.clear * k, y + s * look.deep * k);
                at(1.0) > 0.06 && at(0.6) > (look.deep * 0.4).min(0.36) * gap
            })
    };
    // Between the bends of a river there may be no such room: then its ground may reach the bank.
    [1.0, 0.3]
        .into_iter()
        .flat_map(|gap| spots.clone().map(move |s| (s, gap)))
        .find(|&([x, y], gap)| dry(x, y, gap))
        .map_or(plain, |([x, y], _)| Stand {
            at: from_centre(x, y),
            ..plain
        })
}

struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut t = (self.0 ^ (self.0 >> 15)).wrapping_mul(1 | self.0);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f32 / 4_294_967_296.0
    }

    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[((self.next() * of.len() as f32) as usize).min(of.len() - 1)]
    }

    /// `c` a little lighter or darker.
    fn tone(&mut self, c: Rgb) -> Rgb {
        let k = 0.9 + self.next() * 0.2;
        c.map(|v| (v * k).clamp(0.0, 1.0))
    }
}

fn rgba(c: Rgb, a: f32) -> [u8; 4] {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    [b(c[0]), b(c[1]), b(c[2]), b(a)]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn len3(a: [f32; 3]) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn lerp2(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// A box on the ground.
struct Block {
    at: [f32; 2],
    turn: f32,
    size: [f32; 2],
    from: f32,
    height: f32,
}

#[derive(Default)]
pub struct Builder {
    pub(super) out: Vec<Vertex>,
}

impl Builder {
    pub fn triangle(&mut self, p: [[f32; 3]; 3], color: [u8; 3]) {
        let (u, v) = (sub(p[1], p[0]), sub(p[2], p[0]));
        let n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        // Towards who looks, from above and the south: the models' own turning is not to trust.
        let l = len3(n).max(1e-12) * if n[1] * 0.72 + n[2] < 0.0 { -1.0 } else { 1.0 };
        let n = n.map(|c| (c / l * 127.0).round() as i8);
        for at in p {
            self.out.push(Vertex {
                at,
                normal: [n[0], n[1], n[2], Skin::Plain as i8],
                color: [color[0], color[1], color[2], 255],
                uv: [0.0; 2],
            });
        }
    }

    /// A square beam from `a` to `b`, `wa` and `wb` thick at each end.
    pub fn beam(&mut self, a: [f32; 3], b: [f32; 3], (wa, wb): (f32, f32), color: Rgb) {
        let d = sub(b, a);
        let l = len3(d).max(1e-9);
        let d = d.map(|v| v / l);
        // Across it: level, and what is left.
        let flat = d[0].hypot(d[1]);
        let s = if flat < 1e-4 {
            [1.0, 0.0, 0.0]
        } else {
            [-d[1] / flat, d[0] / flat, 0.0]
        };
        let t = [
            d[1] * s[2] - d[2] * s[1],
            d[2] * s[0] - d[0] * s[2],
            d[0] * s[1] - d[1] * s[0],
        ];
        let at = |p: [f32; 3], w: f32, i: f32, j: f32| {
            let k = |c: usize| p[c] + (s[c] * i + t[c] * j) * w / 2.0;
            [k(0), k(1), k(2)]
        };
        let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        for i in 0..4 {
            let ((i0, j0), (i1, j1)) = (ring[i], ring[(i + 1) % 4]);
            let (mi, mj) = ((i0 + i1) / 2.0, (j0 + j1) / 2.0);
            let n = [0, 1, 2].map(|c| s[c] * mi + t[c] * mj);
            self.quad(
                [
                    at(a, wa, i0, j0),
                    at(a, wa, i1, j1),
                    at(b, wb, i1, j1),
                    at(b, wb, i0, j0),
                ],
                n,
                color,
                [[0.0; 2]; 4],
                Skin::Plain,
            );
        }
    }

    /// A plain box with a flat top.
    pub fn slab(
        &mut self,
        at: [f32; 2],
        turn: f32,
        size: [f32; 2],
        from: f32,
        height: f32,
        c: Rgb,
    ) {
        let block = Block {
            at,
            turn,
            size,
            from,
            height,
        };
        self.house(&block, c, Roof::Flat, c.map(|v| v * 1.15), 0.0, Skin::Plain);
    }

    fn quad(&mut self, p: [[f32; 3]; 4], n: [f32; 3], color: Rgb, uv: [[f32; 2]; 4], skin: Skin) {
        let b = |v: f32| (v.clamp(-1.0, 1.0) * 127.0).round() as i8;
        let normal = [b(n[0]), b(n[1]), b(n[2]), skin as i8];
        let color = rgba(color, 1.0);
        for i in [0, 1, 2, 0, 2, 3] {
            self.out.push(Vertex {
                at: p[i],
                normal,
                color,
                uv: uv[i],
            });
        }
    }

    /// A flat face that looks up.
    fn face(&mut self, p: [[f32; 3]; 4], color: Rgb, skin: Skin) {
        let (u, v) = (sub(p[1], p[0]), sub(p[3], p[0]));
        let mut n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let l = len3(n).max(1e-9) * if n[2] < 0.0 { -1.0 } else { 1.0 };
        n = n.map(|c| c / l);
        let (w, h) = (len3(u), len3(v));
        self.quad(p, n, color, [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]], skin);
    }

    fn house(&mut self, b: &Block, wall: Rgb, roof: Roof, tiles: Rgb, rise: f32, skin: Skin) {
        let (s, c) = b.turn.sin_cos();
        let at = |u: f32, v: f32, z: f32| [b.at[0] + u * c - v * s, b.at[1] + u * s + v * c, z];
        let (hw, hd) = (b.size[0] / 2.0, b.size[1] / 2.0);
        let z = b.from + b.height;
        let normals = [[s, -c, 0.0], [c, s, 0.0], [-s, c, 0.0], [-c, -s, 0.0]];
        let corners = [[-hw, -hd], [hw, -hd], [hw, hd], [-hw, hd]];
        for i in 0..4 {
            let (p, q) = (corners[i], corners[(i + 1) % 4]);
            let l = b.size[i % 2];
            self.quad(
                [
                    at(p[0], p[1], b.from),
                    at(q[0], q[1], b.from),
                    at(q[0], q[1], z),
                    at(p[0], p[1], z),
                ],
                normals[i],
                wall,
                [[0.0, 0.0], [l, 0.0], [l, b.height], [0.0, b.height]],
                skin,
            );
        }
        // The eaves.
        let (w, d, top) = (hw + 0.012, hd + 0.012, z + rise);
        let none = [[0.0; 2]; 4];
        match roof {
            Roof::Gable => {
                for e in [-1.0, 1.0] {
                    let slope = [
                        at(-w, e * d, z),
                        at(w, e * d, z),
                        at(w, 0.0, top),
                        at(-w, 0.0, top),
                    ];
                    self.face(slope, tiles, Skin::Tiles);
                    let ridge = at(e * hw, 0.0, top);
                    let end = [at(e * hw, -hd, z), at(e * hw, hd, z), ridge, ridge];
                    self.quad(end, [e * c, e * s, 0.0], wall, none, Skin::Plain);
                }
            }
            Roof::GableFront => {
                for e in [-1.0, 1.0] {
                    let slope = [
                        at(e * w, -d, z),
                        at(e * w, d, z),
                        at(0.0, d, top),
                        at(0.0, -d, top),
                    ];
                    self.face(slope, tiles, Skin::Tiles);
                    let ridge = at(0.0, e * hd, top);
                    let end = [at(-hw, e * hd, z), at(hw, e * hd, z), ridge, ridge];
                    self.quad(end, [-e * s, e * c, 0.0], wall, none, Skin::Plain);
                }
            }
            Roof::Hip => {
                let (r, q) = ((hw - hd).max(0.0), (hd - hw).max(0.0));
                let a = [
                    at(-r, -q, top),
                    at(r, -q, top),
                    at(r, q, top),
                    at(-r, q, top),
                ];
                let e = [at(-w, -d, z), at(w, -d, z), at(w, d, z), at(-w, d, z)];
                for i in 0..4 {
                    let j = (i + 1) % 4;
                    self.face([e[i], e[j], a[j], a[i]], tiles, Skin::Tiles);
                }
            }
            Roof::Mansard => {
                let (i_, z2) = (0.022, z + 0.055);
                let inner = [
                    [-hw + i_, -hd + i_],
                    [hw - i_, -hd + i_],
                    [hw - i_, hd - i_],
                    [-hw + i_, hd - i_],
                ];
                let peak = at(0.0, 0.0, z2 + 0.022);
                for i in 0..4 {
                    let j = (i + 1) % 4;
                    let (a, b2) = (inner[i], inner[j]);
                    let (p, q) = (corners[i], corners[j]);
                    let steep = [
                        at(p[0], p[1], z),
                        at(q[0], q[1], z),
                        at(b2[0], b2[1], z2),
                        at(a[0], a[1], z2),
                    ];
                    self.face(steep, tiles, Skin::Tiles);
                    let flat = [at(a[0], a[1], z2), at(b2[0], b2[1], z2), peak, peak];
                    self.face(flat, tiles.map(|v| v * 1.12), Skin::Plain);
                }
            }
            Roof::Saw => {
                let n = (b.size[0] / 0.1).round().max(2.0) as usize;
                for i in 0..n {
                    let u = -hw + b.size[0] * i as f32 / n as f32;
                    let v = u + b.size[0] / n as f32;
                    let up = z + 0.05;
                    let slope = [at(u, -hd, z), at(v, -hd, up), at(v, hd, up), at(u, hd, z)];
                    self.face(slope, tiles, Skin::Tiles);
                    let pane = [at(v, -hd, z), at(v, -hd, up), at(v, hd, up), at(v, hd, z)];
                    self.quad(pane, [c, s, 0.0], [0.55, 0.66, 0.72], none, Skin::Plain);
                }
            }
            Roof::Flat => {
                let lid = [
                    at(-hw, -hd, z),
                    at(hw, -hd, z),
                    at(hw, hd, z),
                    at(-hw, hd, z),
                ];
                self.face(lid, tiles, Skin::Plain);
            }
        }
    }

    /// A solid turned around an upright line, by (radius, height, colour) from the bottom.
    fn turned(&mut self, at: [f32; 2], profile: &[(f32, f32, Rgb)], sides: usize) {
        for pair in profile.windows(2) {
            let ((r1, z1, color), (r2, z2, _)) = (pair[0], pair[1]);
            let (dr, dz) = (r1 - r2, z2 - z1);
            let l = dr.hypot(dz).max(1e-6);
            for i in 0..sides {
                let a = TAU * i as f32 / sides as f32;
                let b = TAU * (i + 1) as f32 / sides as f32;
                let m = (a + b) / 2.0;
                let p = |r: f32, t: f32, z: f32| [at[0] + t.cos() * r, at[1] + t.sin() * r, z];
                self.quad(
                    [p(r1, a, z1), p(r1, b, z1), p(r2, b, z2), p(r2, a, z2)],
                    [m.cos() * dz / l, m.sin() * dz / l, dr / l],
                    color,
                    [[0.0; 2]; 4],
                    Skin::Plain,
                );
            }
        }
    }

    fn chimney(&mut self, at: [f32; 2], top: f32, color: Rgb) {
        let mouth = [0.25, 0.22, 0.22];
        self.turned(
            at,
            &[
                (0.030, 0.0, color),
                (0.019, top, mouth),
                (0.023, top + 0.02, mouth),
                (0.0, top + 0.02, mouth),
            ],
            6,
        );
    }

    fn tree(&mut self, at: [f32; 2], size: f32, tone: f32) {
        let mix = |a: f32, b: f32| a + (b - a) * tone;
        let leaf = [mix(0.27, 0.42), mix(0.39, 0.49), mix(0.17, 0.22)];
        let shade = leaf.map(|v| v * 0.72);
        self.turned(
            at,
            &[
                (0.05 * size, 0.0, shade),
                (0.38 * size, 0.30 * size, leaf),
                (0.30 * size, 0.72 * size, leaf),
                (0.0, size, leaf),
            ],
            5,
        );
    }
}

const BRICK: Rgb = [0.60, 0.33, 0.25];
const PAVED: Rgb = [0.70, 0.64, 0.53];

/// Cities are laid out in units of their own, this many texels each: the measures of the houses
/// and of the landmarks are in these.
pub const UNIT: f32 = 1.5;

/// A site in the units of the city at `at`.
struct Laid<'a> {
    site: &'a dyn Site,
    at: [f32; 2],
}

impl Laid<'_> {
    fn out(&self, x: f32, y: f32) -> (f32, f32) {
        (
            self.at[0] + (x - self.at[0]) * UNIT,
            self.at[1] + (y - self.at[1]) * UNIT,
        )
    }
}

impl Site for Laid<'_> {
    fn water(&self, x: f32, y: f32) -> bool {
        let (x, y) = self.out(x, y);
        self.site.water(x, y)
    }

    fn river(&self, x: f32, y: f32) -> (f32, [f32; 2]) {
        let (x, y) = self.out(x, y);
        let (d, way) = self.site.river(x, y);
        (d / UNIT, way.map(|v| v / UNIT))
    }

    fn courses(&self, x: f32, y: f32, reach: f32) -> Vec<Course> {
        let (x, y) = self.out(x, y);
        let mut out = self.site.courses(x, y, reach * UNIT);
        for p in out.iter_mut().flat_map(|c| &mut c.points) {
            *p = [0, 1].map(|i| self.at[i] + (p[i] - self.at[i]) / UNIT);
        }
        out
    }
}

/// How much of the way out to `p` from the centre of a city at `at` can be built on, 0 to 1: up to
/// the water too wide for the city to go on beyond it. A centre in the water itself, as the coast
/// of the map may leave a port, looks for the land first.
fn dry_way(site: &dyn Site, at: [f32; 2], p: [f32; 2]) -> f32 {
    const STEP: f32 = 0.06;
    const WIDE: f32 = 0.30;
    let steps = (p[0].hypot(p[1]) / STEP).ceil().max(1.0);
    let (mut landed, mut wet) = (false, 0.0);
    for i in 0..=steps as usize {
        let k = i as f32 / steps;
        if !site.water(at[0] + p[0] * k, at[1] + p[1] * k) {
            (landed, wet) = (true, 0.0);
        } else if landed {
            wet += STEP;
            if wet > WIDE {
                return (k - wet / STEP / steps).max(0.0);
            }
        }
    }
    1.0
}

/// The city of `plan` in texels around its centre; `models` are the landmarks' ready-made meshes.
pub fn build(plan: &Plan, site: &dyn Site, models: &Models) -> Shape {
    let mut plan = plan.clone();
    for l in &mut plan.landmarks {
        l.at = [0, 1].map(|i| plan.at[i] + (l.at[i] - plan.at[i]) / UNIT);
    }
    let mut out = lay_out(&plan, &Laid { site, at: plan.at }, models);
    for v in &mut out.ground {
        v.at = v.at.map(|c| c * UNIT);
    }
    for v in &mut out.solid {
        v.at = v.at.map(|c| c * UNIT);
    }
    for m in &mut out.marks {
        m.at = m.at.map(|c| c * UNIT);
        m.outline = Outline::new(&out.solid[m.part.clone()]);
    }
    let room = |m: &Mark| (m.at, plan.look(&m.model).clear * UNIT);
    let clear: Vec<_> = out.marks.iter().map(room).collect();
    // After all else, so that the ships change nothing of the city.
    let mut ships = Builder { out: out.solid };
    super::ship::moor(&plan, site, &clear, &mut ships);
    if let Some((at, turn)) = berth(&plan, site, &out.marks) {
        super::ship::freighter(
            at.map(|c| c * UNIT),
            turn,
            super::ship::UP_RIVER,
            &mut ships,
        );
    }
    out.solid = ships.out;
    out
}

/// Where in the river of a city a freighter lies, around its centre and in its units, and which way
/// it points: along the bank, near the centre and as side on to whoever looks as the river allows.
fn berth(plan: &Plan, site: &dyn Site, marks: &[Mark]) -> Option<([f32; 2], f32)> {
    if !plan.berth {
        return None;
    }
    let river = River::new(plan, &Laid { site, at: plan.at });
    let length = super::ship::UP_RIVER / UNIT;
    let beam = length * 0.1;
    let mut best: Option<(f32, [f32; 2], f32)> = None;
    for c in &river.courses {
        // The steps of a course are 0.05 at most: so many of them are longer than the ship.
        for w in c.windows(9) {
            let (a, r, b) = (w[1].at, w[4], w[7].at);
            let mut way = [b[0] - a[0], b[1] - a[1]];
            // The bow to the east, and so the left hand to the north. There the houses of the south
            // bank, which lean north, do not cover the ship.
            if way[0] < 0.0 {
                way = way.map(|v| -v);
            }
            let l = way[0].hypot(way[1]).max(1e-6);
            let (cos, sin) = (way[0] / l, way[1] / l);
            let off = (r.half - beam - 0.012).max(0.0);
            let at = [r.at[0] + sin * off, r.at[1] - cos * off];
            let point = |x: f32, y: f32| [at[0] + cos * x - sin * y, at[1] + sin * x + cos * y];
            let afloat = [-0.5, -0.25, 0.0, 0.25, 0.5].iter().all(|x| {
                [-beam, beam]
                    .iter()
                    .all(|&y| river.to_water(point(x * length, y)) < 0.0)
            });
            let clear = marks.iter().all(|m| {
                let m_at = m.at.map(|v| v / UNIT);
                dist(m_at, at) > plan.look(&m.model).clear + length * 0.5
            });
            let far = at[0].hypot(at[1]) / plan.radius + sin.abs() * 0.6;
            if afloat && clear && best.is_none_or(|(least, ..)| far < least) {
                best = Some((far, at, sin.atan2(cos)));
            }
        }
    }
    best.map(|(_, at, turn)| (at, turn))
}

/// How near its rivers a built city comes with what stands on the ground, less than 0 in the
/// water.
#[cfg(test)]
pub fn least_to_water(plan: &Plan, site: &dyn Site, shape: &Shape) -> f32 {
    let river = River::new(plan, &Laid { site, at: plan.at });
    let low = shape.solid.iter().filter(|v| v.at[2] == 0.0);
    low.map(|v| river.to_water([v.at[0] / UNIT, v.at[1] / UNIT]))
        .fold(f32::MAX, f32::min)
}

/// Half the width of a river under a bridge that crosses it: a line there would be lost.
const UNDER: f32 = 0.15;
/// Half the greatest width of a river in a city.
const MOST: f32 = 0.16;

/// How much of [`UNDER`] a river takes on so far from a bridge.
fn near_bridge(d: f32) -> f32 {
    let k = (1.0 - d / 1.1).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Where the bridges over rivers of a city stand.
fn river_bridges(plan: &Plan, site: &dyn Site) -> Vec<[f32; 2]> {
    let looks = plan.landmarks.iter().map(|l| (l, landmark::look(&l.model)));
    looks
        .filter(|(_, look)| look.bridge == Bridge::River)
        .map(|(l, look)| stand(plan, l, &look, &River::default(), site, &[]).at)
        .collect()
}

/// A step of a river in a city.
#[derive(Clone, Copy, Debug)]
struct Reach {
    at: [f32; 2],
    /// Half its width.
    half: f32,
    /// How much it covers: at the end the line on the map takes over, in its own colour.
    shown: f32,
}

/// The rivers of a city, around its centre: each course in short steps.
/// Among the houses a river is broad; it thins out, by the edge of the city, to its line on the
/// map.
#[derive(Default)]
struct River {
    courses: Vec<Vec<Reach>>,
}

impl River {
    fn new(plan: &Plan, site: &dyn Site) -> Self {
        const STEP: f32 = 0.05;
        let bridges = river_bridges(plan, site);
        if plan.open && bridges.is_empty() {
            return Self::default();
        }
        let step = |at: [f32; 2], small: f32| {
            // The width of the line as `vs_river` draws it at the closest.
            let line = (0.11 - 0.094 * small) / UNIT;
            let broad = (MOST - 0.08 * small).min(plan.radius * 0.14).max(line);
            let k = ((1.2 - at[0].hypot(at[1]) / plan.radius) / 0.85).clamp(0.0, 1.0);
            let k = if plan.open { 0.0 } else { k };
            let half = line + (broad - line) * k * k * (3.0 - 2.0 * k);
            let bridge = bridges.iter().map(|&b| near_bridge(dist(b, at)));
            let bridge = bridge.fold(0.0, f32::max);
            Reach {
                at,
                half: half + (UNDER - half).max(0.0) * bridge,
                shown: (k.max(bridge) / 0.2).min(1.0),
            }
        };
        let far = bridges.iter().map(|b| b[0].hypot(b[1]) + 1.1);
        let reach = far.fold(plan.radius * 1.2, f32::max);
        let near = site.courses(plan.at[0], plan.at[1], reach);
        // Where a river goes on as another, or runs into it, they meet as wide as the greater.
        let ends = near.iter().flat_map(|c| {
            let ends = [c.points.first(), c.points.last()];
            ends.into_iter().flatten().map(|&p| (p, c.small))
        });
        let ends: Vec<([f32; 2], f32)> = ends.collect();
        let meeting = |p: Option<&[f32; 2]>, own: f32| {
            let same = |q: [f32; 2]| p.is_some_and(|&p| dist(p, q) < 0.02);
            let met = ends
                .iter()
                .filter(|(q, _)| same(*q))
                .map(|(_, small)| *small);
            met.fold(own, f32::min)
        };
        let mut courses = Vec::new();
        for c in &near {
            let whole: f32 = c.points.windows(2).map(|w| dist(w[0], w[1])).sum();
            let (from, to) = (
                meeting(c.points.first(), c.small),
                meeting(c.points.last(), c.small),
            );
            // By how far along the course it is.
            let small = |along: f32| {
                let ease = |met: f32, d: f32| {
                    let k = (d / 0.9).clamp(0.0, 1.0);
                    met + (c.small - met) * k * k * (3.0 - 2.0 * k)
                };
                ease(from, along).min(ease(to, whole - along))
            };
            let mut along = 0.0;
            let mut out: Vec<Reach> = Vec::new();
            let mut add = |x: f32, y: f32, along: f32| {
                let p = [x - plan.at[0], y - plan.at[1]];
                // The sea has a colour and a shore of its own.
                if p[0].hypot(p[1]) > reach || site.water(x, y) {
                    if out.len() > 1 {
                        courses.push(std::mem::take(&mut out));
                    }
                    out.clear();
                } else {
                    out.push(step(p, small(along)));
                }
            };
            for w in c.points.windows(2) {
                let steps = (dist(w[0], w[1]) / STEP).ceil().max(1.0);
                for i in 0..steps as usize {
                    let [x, y] = lerp2(w[0], w[1], i as f32 / steps);
                    add(x, y, along + dist(w[0], w[1]) * i as f32 / steps);
                }
                along += dist(w[0], w[1]);
            }
            if let Some(&[x, y]) = c.points.last() {
                add(x, y, whole);
            }
            if out.len() > 1 {
                courses.push(out);
            }
        }
        Self { courses }
    }

    /// The way from `p` to the middle of the river whose water comes nearest, and half its width
    /// there.
    fn nearest(&self, p: [f32; 2]) -> Option<([f32; 2], f32)> {
        let mut best: Option<([f32; 2], f32)> = None;
        let mut least = f32::MAX;
        // The steps are short enough to look at their ends alone.
        for r in self.courses.iter().flatten() {
            let way = [r.at[0] - p[0], r.at[1] - p[1]];
            let d = (way[0] * way[0] + way[1] * way[1]).sqrt() - r.half;
            if d < least {
                (least, best) = (d, Some((way, r.half)));
            }
        }
        best
    }

    /// How far `p` is from the water, less than 0 in it.
    fn to_water(&self, p: [f32; 2]) -> f32 {
        self.nearest(p)
            .map_or(f32::MAX, |(way, half)| way[0].hypot(way[1]) - half)
    }

    /// The water with its banks, to be laid over the ground of the city.
    fn drawn(&self, mut push: impl FnMut([f32; 2], Rgb, f32)) {
        // All the banks first, for the waters to run into each other where they meet.
        for (color, bank) in [([0.50, 0.46, 0.40], 0.025), ([0.150, 0.290, 0.385], 0.0)] {
            for c in &self.courses {
                // The banks go as the river thins to its line.
                let wide = |r: &Reach| r.half + bank * ((r.half - 0.05) / 0.04).clamp(0.0, 1.0);
                // Turning little by little, so that the sides do not cross at a bend.
                let way = |i: usize| {
                    let (a, b) = (c[i.saturating_sub(2)].at, c[(i + 2).min(c.len() - 1)].at);
                    let l = dist(a, b).max(1e-6);
                    [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
                };
                let side = |i: usize, s: f32| {
                    let (r, way, h) = (&c[i], way(i), wide(&c[i]) * s);
                    ([r.at[0] - way[1] * h, r.at[1] + way[0] * h], r.shown)
                };
                for i in 0..c.len() - 1 {
                    let k = [
                        side(i, 1.0),
                        side(i + 1, 1.0),
                        side(i + 1, -1.0),
                        side(i, -1.0),
                    ];
                    for n in [0, 1, 2, 0, 2, 3] {
                        push(k[n].0, color, k[n].1);
                    }
                    // Where it bends sharply its outer side would be cut short, and where it
                    // meets another its end is round.
                    let (a, b) = (way(i), way(i + 1));
                    let end = i == 0 || i + 2 == c.len();
                    let r = &c[if i == 0 { 0 } else { i + 1 }];
                    if r.shown == 1.0 && (end || a[0] * b[0] + a[1] * b[1] < 0.97) {
                        let at = |k: usize| {
                            let (sin, cos) = (k as f32 / 12.0 * TAU).sin_cos();
                            [r.at[0] + cos * wide(r), r.at[1] + sin * wide(r)]
                        };
                        for k in 0..12 {
                            for p in [r.at, at(k), at(k + 1)] {
                                push(p, color, 1.0);
                            }
                        }
                    }
                }
            }
        }
    }
}

fn lay_out(plan: &Plan, site: &dyn Site, models: &Models) -> Shape {
    let style = style(&plan.state, plan.lon_lat[0], plan.lon_lat[1]);
    let seed = plan
        .seed
        .bytes()
        .fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b)));
    let mut rng = Rng(seed);
    let (s1, s2, s3) = (rng.next() * TAU, rng.next() * TAU, rng.next() * TAU);
    let (turn, works_side) = (rng.next() * TAU, rng.next() * TAU);
    let radius = plan.radius;
    let avenues = 6 + (rng.next() * 4.0) as usize;
    // No city is a circle, nor its streets straight.
    let outline = |t: f32| {
        1.0 + 0.17 * (2.0 * t + s1).sin()
            + 0.10 * (3.0 * t + s2).sin()
            + 0.05 * (7.0 * t + s3).sin()
    };
    let bend = |x: f32, y: f32| {
        [
            x + 0.13 * (y * 1.7 + s1).sin() + 0.05 * (y * 4.1 + s2).sin(),
            y + 0.13 * (x * 1.6 + s2).sin() + 0.05 * (x * 4.3 + s3).sin(),
        ]
    };
    let polar = |t: f32, r: f32| bend(t.cos() * r, t.sin() * r);
    let river = River::new(plan, site);
    let wet = |p: [f32; 2], bank: f32| {
        let (x, y) = (p[0] + plan.at[0], p[1] + plan.at[1]);
        let d = site.river(x, y).0;
        // A broad river needs less of a gap to be seen between the houses than a line does.
        let broad = || {
            river
                .nearest(p)
                .is_some_and(|(way, half)| way[0].hypot(way[1]) < bank + half * 0.6)
        };
        site.water(x, y) || d < bank || d < bank + MOST && broad()
    };

    let mut ground: Vec<GroundVertex> = Vec::new();
    let mut push = |p: [f32; 2], c: Rgb, a: f32| {
        ground.push(GroundVertex {
            at: p,
            color: rgba(c, a),
        });
    };
    // The paved ground, fading out at the edge.
    let rim = |i: usize, k: f32| {
        let t = (i % 48) as f32 / 48.0 * TAU;
        let p = polar(t, radius * outline(t) * k);
        let dry = dry_way(site, plan.at, p);
        // A little into the water, for the shore to cut it.
        let dry = if dry < 1.0 {
            (dry + 0.12).min(1.0)
        } else {
            dry
        };
        [p[0] * dry, p[1] * dry]
    };
    for i in 0..if plan.open { 0 } else { 48 } {
        let (a, b, c, d) = (
            rim(i, 0.98),
            rim(i + 1, 0.98),
            rim(i, 1.14),
            rim(i + 1, 1.14),
        );
        for (p, alpha) in [
            ([0.0, 0.0], 1.0),
            (a, 0.92),
            (b, 0.92),
            (a, 0.92),
            (b, 0.92),
            (d, 0.0),
            (a, 0.92),
            (d, 0.0),
            (c, 0.0),
        ] {
            push(p, PAVED, alpha);
        }
    }
    river.drawn(&mut push);
    let mut lot = |k: [[f32; 2]; 4], c: Rgb| {
        for i in [0, 1, 2, 0, 2, 3] {
            push(k[i], c, 1.0);
        }
    };

    let mut b = Builder::default();
    let mut taken: Vec<Stand> = Vec::new();
    let mut marks = Vec::new();
    for l in &plan.landmarks {
        let look = plan.look(&l.model);
        let s = stand(plan, l, &look, &river, site, &taken);
        if look.bridge == Bridge::None {
            let color = if l.stage == Stage::Done {
                look.ground
            } else {
                landmark::EARTH
            };
            // Paved in rings, so that it reads as a square and not as a gap among the houses.
            let shades = [(1.0, 0.86), (0.93, 1.0), (0.70, 0.93), (0.65, 1.0)];
            for (k, shade) in shades {
                let ring = |i: usize| {
                    let (sin, cos) = (i as f32 / 32.0 * TAU).sin_cos();
                    let [w, d] = s.clear.map(|c| c * k);
                    [s.at[0] + cos * w, s.at[1] + sin * d]
                };
                for i in 0..16 {
                    lot(
                        [s.at, ring(2 * i), ring(2 * i + 1), ring(2 * i + 2)],
                        color.map(|v| v * shade),
                    );
                }
            }
        }
        let from = b.out.len();
        landmark::raise(&mut b, &l.model, &look, models, (s.at, s.turn), l.stage);
        marks.push(Mark {
            model: l.model.clone(),
            at: s.at,
            part: from..b.out.len(),
            outline: Outline::default(),
        });
        if look.bridge != Bridge::None {
            // Its ends come down among the houses too.
            for k in [-0.8, 0.8] {
                let l = look.height * k;
                taken.push(Stand {
                    at: [s.at[0] - s.turn.sin() * l, s.at[1] + s.turn.cos() * l],
                    height: 0.0,
                    ..s
                });
            }
        }
        taken.push(s);
    }
    const RING: f32 = 0.47;
    let modern = plan.era;
    let rings = if plan.open {
        0
    } else {
        (radius * 1.35 / RING).ceil() as usize
    };
    for ring in 0..rings {
        let inner = if ring == 0 {
            0.10
        } else {
            0.36 + (ring as f32 - 1.0) * RING
        };
        let outer = 0.36 + ring as f32 * RING;
        let middle = (inner + outer) / 2.0;
        let around = ((TAU * middle / 0.60 / avenues as f32).round() as usize).max(1) * avenues;
        for j in 0..around {
            let a0 = turn + j as f32 / around as f32 * TAU;
            let a1 = a0 + TAU / around as f32;
            let am = (a0 + a1) / 2.0;
            // 0 at the centre, 1 at the edge.
            let out = middle / (radius * outline(am));
            if out > 1.02 || (out > 0.70 && rng.next() < (out - 0.70) * 1.5) {
                continue;
            }
            let wide = (around / avenues).max(1);
            let gap = |k: usize| {
                if k.is_multiple_of(wide) {
                    0.05 / outer
                } else {
                    0.028 / outer
                }
            };
            let (g0, g1) = (gap(j), gap(j + 1));
            let k = [
                polar(a0 + g0, inner + 0.032),
                polar(a1 - g1, inner + 0.032),
                polar(a1 - g1, outer - 0.032),
                polar(a0 + g0, outer - 0.032),
            ];
            let mid = lerp2(k[0], k[2], 0.5);
            if dry_way(site, plan.at, mid) < 1.0 {
                continue;
            }
            let free = |k: &[[f32; 2]; 4], bank: f32| {
                let mid = lerp2(k[0], k[2], 0.5);
                !k.iter().any(|&p| wet(p, bank))
                    && !wet(mid, bank * 1.5)
                    && !taken
                        .iter()
                        .any(|s| k.iter().chain([&mid]).any(|&p| s.holds(p)))
            };
            if !free(&k, 0.13) {
                // What is left of the block beside the water or a landmark, a house to each part.
                let part = |u: f32, v: f32| lerp2(lerp2(k[0], k[1], u), lerp2(k[3], k[2], u), v);
                for i in 0..9 {
                    let (u, v) = ((i % 3) as f32 / 3.0, (i / 3) as f32 / 3.0);
                    let (w, h) = (u + 1.0 / 3.0, v + 1.0 / 3.0);
                    let k = [part(u, v), part(w, v), part(w, h), part(u, h)];
                    if !free(&k, 0.10) {
                        continue;
                    }
                    lot(k, [0.60, 0.57, 0.46]);
                    if rng.next() < 0.15 {
                        b.tree(lerp2(k[0], k[2], 0.5), 0.14, rng.next());
                        continue;
                    }
                    let (along, across) = (dist(k[0], k[1]), dist(k[1], k[2]));
                    let house = Block {
                        at: lerp2(k[0], k[2], 0.5),
                        turn: (k[1][1] - k[0][1]).atan2(k[1][0] - k[0][0]),
                        size: [along * 0.94, across * 0.86],
                        from: 0.0,
                        height: style.height * (1.05 - out * 0.4) * (0.86 + rng.next() * 0.3),
                    };
                    let (wall, tiles) = (rng.pick(style.walls), rng.pick(style.roofs));
                    let (wall, tiles) = (rng.tone(wall), rng.tone(tiles));
                    b.house(&house, wall, style.roof, tiles, 0.055, Skin::Windows);
                }
                continue;
            }
            let luck = rng.next();
            let suburb = out > 0.62;
            let works = plan.industry > 0.0
                && out > 0.48
                && (am - works_side).cos() > 1.0 - plan.industry * 1.25
                && luck < 0.8;
            if !works && luck > 0.94 && ring > 0 {
                lot(k, [0.47, 0.58, 0.33]);
                for _ in 0..7 {
                    let (u, v) = (0.12 + rng.next() * 0.76, 0.12 + rng.next() * 0.76);
                    let at = lerp2(lerp2(k[0], k[1], u), lerp2(k[3], k[2], u), v);
                    b.tree(at, 0.17 + rng.next() * 0.08, rng.next());
                }
                continue;
            }
            lot(
                k,
                if works {
                    [0.50, 0.46, 0.41]
                } else if suburb {
                    [0.56, 0.60, 0.38]
                } else {
                    [0.60, 0.57, 0.46]
                },
            );
            if works {
                works_block(&mut b, &mut rng, k, mid, modern);
                continue;
            }
            // Blocks of flats around the towns after the war, towers in the middle later.
            if modern == 2 && !suburb && radius > 1.4 && rng.next() < 0.12 {
                let glass = rng.pick(&[[0.42, 0.56, 0.66], [0.50, 0.60, 0.66], [0.36, 0.46, 0.55]]);
                let tower = Block {
                    at: mid,
                    turn: am,
                    size: [0.19 + rng.next() * 0.05, 0.17 + rng.next() * 0.04],
                    from: 0.0,
                    height: 0.5 + rng.next() * 0.2 * radius,
                };
                b.house(
                    &tower,
                    glass,
                    Roof::Flat,
                    [0.55, 0.58, 0.60],
                    0.0,
                    Skin::Glass,
                );
                continue;
            }
            if modern > 0 && suburb && rng.next() < 0.2 * f32::from(modern) {
                for i in [-1.0, 0.0, 1.0] {
                    let slab = Block {
                        at: [mid[0] + am.cos() * i * 0.135, mid[1] + am.sin() * i * 0.135],
                        turn: am + PI / 2.0,
                        size: [0.30, 0.075],
                        from: 0.0,
                        height: 0.20 + 0.09 * f32::from(modern),
                    };
                    let wall = rng.tone([0.84, 0.81, 0.74]);
                    b.house(
                        &slab,
                        wall,
                        Roof::Flat,
                        [0.62, 0.60, 0.57],
                        0.0,
                        Skin::Windows,
                    );
                }
                continue;
            }
            houses(&mut b, &mut rng, style, k, mid, out, suburb);
        }
    }
    if plan.port {
        quays(&mut b, &mut rng, plan, &river, site);
    }
    Shape {
        ground,
        solid: b.out,
        marks,
    }
}

fn works_block(b: &mut Builder, rng: &mut Rng, k: [[f32; 2]; 4], mid: [f32; 2], modern: u8) {
    let along = [k[1][0] - k[0][0], k[1][1] - k[0][1]];
    let (turn, l) = (along[1].atan2(along[0]), along[0].hypot(along[1]));
    for v in [0.28, 0.74] {
        let hall = Block {
            at: lerp2(lerp2(k[0], k[3], v), lerp2(k[1], k[2], v), 0.5),
            turn,
            size: [l * 0.78, 0.145],
            from: 0.0,
            height: 0.10 + rng.next() * 0.05,
        };
        let wall = rng.tone(if modern == 2 {
            [0.72, 0.73, 0.72]
        } else {
            BRICK
        });
        let roof = if rng.next() < 0.6 {
            Roof::Saw
        } else {
            Roof::Gable
        };
        let tiles = rng.tone([0.45, 0.43, 0.42]);
        b.house(&hall, wall, roof, tiles, 0.05, Skin::Windows);
    }
    if rng.next() < if modern == 2 { 0.25 } else { 0.62 } {
        let n = 1 + (rng.next() * 2.0) as usize;
        for i in 0..n {
            let at = [
                mid[0] + (i as f32 - 0.5) * 0.16,
                mid[1] + (rng.next() - 0.5) * 0.05,
            ];
            let (top, color) = (0.46 + rng.next() * 0.26, rng.tone(BRICK));
            b.chimney(at, top, color);
        }
    } else if rng.next() < 0.45 {
        let c = [0.56, 0.58, 0.56];
        b.turned(
            mid,
            &[
                (0.10, 0.0, c),
                (0.10, 0.17, c),
                (0.07, 0.20, c),
                (0.0, 0.21, c),
            ],
            10,
        );
    }
}

/// Houses along the four streets of a block, a yard in the middle.
fn houses(
    b: &mut Builder,
    rng: &mut Rng,
    style: &Style,
    k: [[f32; 2]; 4],
    mid: [f32; 2],
    out: f32,
    suburb: bool,
) {
    for e in 0..4 {
        let (p, q) = (k[e], k[(e + 1) % 4]);
        let l = dist(p, q);
        if l < 0.07 {
            continue;
        }
        let d = [(q[0] - p[0]) / l, (q[1] - p[1]) / l];
        let mut n = [-d[1], d[0]];
        if (mid[0] - p[0]) * n[0] + (mid[1] - p[1]) * n[1] < 0.0 {
            n = [-n[0], -n[1]];
        }
        let deep = if suburb { 0.095 } else { 0.125 };
        let start = if e % 2 == 1 { deep } else { 0.004 };
        let room = l - 2.0 * start;
        if room < 0.07 {
            continue;
        }
        let front = if suburb {
            style.front * 0.92 + 0.03
        } else {
            style.front * (0.9 + rng.next() * 0.25)
        };
        let count = (room / front).round().max(1.0) as usize;
        let wide = room / count as f32;
        for i in 0..count {
            let s = start + (i as f32 + 0.5) * wide;
            let at = |inside: f32| {
                [
                    p[0] + d[0] * s + n[0] * inside,
                    p[1] + d[1] * s + n[1] * inside,
                ]
            };
            if suburb && rng.next() < 0.24 + out * 0.18 {
                if rng.next() < 0.55 {
                    b.tree(at(0.07), 0.12 + rng.next() * 0.07, rng.next());
                }
                continue;
            }
            let height = if suburb {
                style.height * (0.55 + rng.next() * 0.25)
            } else {
                style.height * (1.12 - out * 0.35) * (0.86 + rng.next() * 0.30)
            };
            let house = Block {
                at: at(deep / 2.0 + 0.006),
                turn: d[1].atan2(d[0]),
                size: [if suburb { wide * 0.80 } else { wide * 0.985 }, deep],
                from: 0.0,
                height,
            };
            let roof = if suburb && style.roof == Roof::Mansard {
                Roof::Hip
            } else {
                style.roof
            };
            let rise = match style.roof {
                Roof::GableFront => 0.075,
                Roof::Hip => 0.05,
                _ => 0.062,
            };
            let (wall, tiles) = (rng.pick(style.walls), rng.pick(style.roofs));
            let (wall, tiles) = (rng.tone(wall), rng.tone(tiles));
            b.house(&house, wall, roof, tiles, rise, Skin::Windows);
            if rng.next() < style.chimneys {
                let o = house.size[0] * 0.3;
                let stack = Block {
                    at: [house.at[0] + d[0] * o, house.at[1] + d[1] * o],
                    turn: house.turn,
                    size: [0.022, 0.026],
                    from: height,
                    height: 0.09,
                };
                b.house(
                    &stack,
                    [0.55, 0.36, 0.29],
                    Roof::Flat,
                    [0.3, 0.2, 0.18],
                    0.0,
                    Skin::Plain,
                );
            }
        }
    }
}

/// Cranes and sheds where the city meets the water.
fn quays(b: &mut Builder, rng: &mut Rng, plan: &Plan, river: &River, site: &dyn Site) {
    let most = 4 + (plan.radius * 2.0) as usize;
    let mut built = 0;
    for _ in 0..160 {
        if built >= most {
            break;
        }
        let (t, r) = (rng.next() * TAU, (0.45 + rng.next() * 0.75) * plan.radius);
        let at = [t.cos() * r, t.sin() * r];
        let (x, y) = (at[0] + plan.at[0], at[1] + plan.at[1]);
        if site.water(x, y) || dry_way(site, plan.at, at) < 1.0 {
            continue;
        }
        let (d, way) = site.river(x, y);
        // The crane stands on the bank and the shed behind it, clear of the next bend.
        let by_river = river.nearest(at).filter(|(way, half)| {
            let d = way[0].hypot(way[1]);
            let (c, s) = (way[0] / d.max(1e-6), way[1] / d.max(1e-6));
            let shed =
                [0.0, 0.12, 0.24].map(|o| [at[0] - c * 0.14 - s * o, at[1] - s * 0.14 + c * o]);
            d > 0.12
                && (0.05..0.22).contains(&(d - half))
                && shed.iter().all(|&p| river.to_water(p) > 0.07)
        });
        let to_water = if let Some((way, _)) = by_river {
            Some(way[1].atan2(way[0]))
        } else if river.to_water(at) < 0.34 {
            None
        } else if (0.12..0.34).contains(&d) {
            Some(way[1].atan2(way[0]))
        } else {
            (0..8)
                .map(|i| i as f32 / 8.0 * TAU)
                .find(|a| site.water(x + a.cos() * 0.32, y + a.sin() * 0.32))
        };
        let Some(dir) = to_water else { continue };
        built += 1;
        let (s, c) = dir.sin_cos();
        let color = rng.pick(&[[0.72, 0.50, 0.20], [0.35, 0.45, 0.52], [0.62, 0.26, 0.20]]);
        let mut part = |o: [f32; 2],
                        turn: f32,
                        size: [f32; 2],
                        from: f32,
                        height: f32,
                        color: Rgb,
                        roof: Roof| {
            let block = Block {
                at: [at[0] + c * o[0] - s * o[1], at[1] + s * o[0] + c * o[1]],
                turn,
                size,
                from,
                height,
            };
            b.house(
                &block,
                color,
                roof,
                color.map(|v| v * 0.8),
                0.045,
                Skin::Plain,
            );
        };
        for side in [-0.03, 0.03] {
            part(
                [0.0, side],
                dir,
                [0.016, 0.014],
                0.0,
                0.25,
                color,
                Roof::Flat,
            );
        }
        part([0.0, 0.0], dir, [0.08, 0.07], 0.24, 0.05, color, Roof::Flat);
        part(
            [0.13, 0.0],
            dir,
            [0.26, 0.014],
            0.29,
            0.014,
            color,
            Roof::Flat,
        );
        let shed = rng.tone(BRICK);
        part(
            [-0.14, 0.12],
            dir + PI / 2.0,
            [0.24, 0.10],
            0.0,
            0.10,
            shed,
            Roof::Gable,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Land everywhere west of `shore`, no river.
    struct Coast {
        shore: f32,
    }

    impl Site for Coast {
        fn water(&self, x: f32, _y: f32) -> bool {
            x > self.shore
        }

        fn river(&self, _x: f32, _y: f32) -> (f32, [f32; 2]) {
            (f32::MAX, [0.0, 0.0])
        }

        fn courses(&self, _x: f32, _y: f32, _reach: f32) -> Vec<Course> {
            Vec::new()
        }
    }

    fn plan(radius: f32) -> Plan {
        Plan {
            state: "FRA-ILE-DE-FRANCE".into(),
            seed: "FRA-ILE-DE-FRANCE".into(),
            at: [100.0, 100.0],
            lon_lat: [2.3, 48.9],
            radius,
            industry: 0.3,
            port: true,
            ships: 0,
            berth: false,
            era: 0,
            open: false,
            landmarks: vec![Landmark {
                at: [101.0, 100.0],
                model: "eiffel_tower".into(),
                stage: Stage::Done,
                played: false,
            }],
        }
    }

    #[test]
    fn ships_change_nothing_of_the_city_and_none_lies_inland() {
        let of = |shore, ships| {
            let plan = Plan { ships, ..plan(2.0) };
            build(&plan, &Coast { shore }, &Models::default()).solid
        };
        let (none, some) = (of(101.0, 0), of(101.0, 3));
        assert!(some.len() > none.len());
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&none),
            bytemuck::cast_slice::<_, u8>(&some[..none.len()])
        );
        assert!(some[none.len()..].iter().all(|v| 100.0 + v.at[0] > 101.0));
        assert_eq!(of(f32::MAX, 3).len(), of(f32::MAX, 0).len());
    }

    #[test]
    fn a_freighter_lies_in_the_river_along_its_bank() {
        let mut plan = plan(2.0);
        plan.landmarks.clear();
        let of = |berth, site: &dyn Site| {
            let plan = Plan {
                berth,
                ..plan.clone()
            };
            build(&plan, site, &Models::default()).solid
        };
        let (none, some) = (of(false, &Thames), of(true, &Thames));
        assert!(some.len() > none.len());
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&none),
            bytemuck::cast_slice::<_, u8>(&some[..none.len()])
        );
        let river = River::new(
            &plan,
            &Laid {
                site: &Thames,
                at: plan.at,
            },
        );
        for v in &some[none.len()..] {
            assert!(river.to_water([v.at[0] / UNIT, v.at[1] / UNIT]) < 0.0);
        }
        // No river, no ship.
        let dry = Coast { shore: f32::MAX };
        assert_eq!(of(true, &dry).len(), of(false, &dry).len());
    }

    #[test]
    fn the_same_city_comes_out_the_same_and_grows_with_its_people() {
        let inland = Coast { shore: f32::MAX };
        let (a, b) = (
            build(&plan(2.0), &inland, &Models::default()),
            build(&plan(2.0), &inland, &Models::default()),
        );
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&a.solid),
            bytemuck::cast_slice::<_, u8>(&b.solid)
        );
        assert!(build(&plan(3.0), &inland, &Models::default()).solid.len() > a.solid.len());
        assert!(radius(4e6) > radius(1e6) && radius(5e3).is_none());
        assert_eq!(a.solid.len() % 3, 0);
    }

    /// A river along y = 100.
    struct Thames;

    impl Site for Thames {
        fn water(&self, _x: f32, _y: f32) -> bool {
            false
        }

        fn river(&self, _x: f32, y: f32) -> (f32, [f32; 2]) {
            ((y - 100.0).abs(), [0.0, 100.0 - y])
        }

        fn courses(&self, x: f32, _y: f32, reach: f32) -> Vec<Course> {
            vec![Course {
                small: 0.5,
                points: vec![[x - reach, 100.0], [x + reach, 100.0]],
            }]
        }
    }

    #[test]
    fn a_bridge_crosses_the_river_and_never_end_on() {
        let l = Landmark {
            at: [100.3, 99.8],
            model: "tower_bridge".into(),
            stage: Stage::Done,
            played: false,
        };
        let s = stand(
            &plan(2.0),
            &l,
            &landmark::look(&l.model),
            &River::default(),
            &Thames,
            &[],
        );
        assert!(s.at[1].abs() < 1e-3, "{s:?}");
        assert!((SLANT..1.0).contains(&s.turn.abs()), "{s:?}");
    }

    #[test]
    fn a_river_is_broad_among_the_houses_and_thins_little_by_little() {
        let mut plan = plan(2.0);
        plan.landmarks.clear();
        let bridge = Landmark {
            at: [101.0, 100.0],
            model: "tower_bridge".into(),
            stage: Stage::Done,
            played: false,
        };
        for landmarks in [vec![], vec![bridge]] {
            plan.landmarks = landmarks;
            let river = River::new(&plan, &Thames);
            let [course] = &river.courses[..] else {
                panic!("one course")
            };
            let halves: Vec<f32> = course.iter().map(|r| r.half).collect();
            assert!(halves[halves.len() / 2] > 0.10);
            assert!(halves[0] < 0.05 && *halves.last().unwrap() < 0.05);
            // Less than a pixel a step at the closest look.
            assert!(halves.windows(2).all(|w| (w[0] - w[1]).abs() < 0.012));
            assert!(river.to_water([0.0, 0.0]) < 0.0 && river.to_water([0.0, 0.5]) > 0.3);
        }
    }

    /// Along y = 100 a great river goes on as a small one at x = 100.
    struct Upstream;

    impl Site for Upstream {
        fn water(&self, _x: f32, _y: f32) -> bool {
            false
        }

        fn river(&self, x: f32, y: f32) -> (f32, [f32; 2]) {
            Thames.river(x, y)
        }

        fn courses(&self, x: f32, _y: f32, reach: f32) -> Vec<Course> {
            [(0.0, x - reach, 100.0), (1.0, 100.0, x + reach)]
                .map(|(small, from, to)| Course {
                    small,
                    points: vec![[from, 100.0], [to, 100.0]],
                })
                .to_vec()
        }
    }

    #[test]
    fn a_river_that_goes_on_as_a_smaller_one_does_not_jump_in_width() {
        let mut plan = plan(2.0);
        plan.landmarks.clear();
        let river = River::new(&plan, &Upstream);
        let halves: Vec<f32> = river.courses.iter().flatten().map(|r| r.half).collect();
        assert!(halves.windows(2).all(|w| (w[0] - w[1]).abs() < 0.012));
        let (great, small) = (river.nearest([-1.0, 0.0]), river.nearest([1.0, 0.0]));
        assert!(great.expect("near").1 > small.expect("near").1 + 0.03);
    }

    #[test]
    fn no_house_stands_in_the_river() {
        let mut plan = plan(2.0);
        plan.landmarks.clear();
        let river = River::new(&plan, &Thames);
        let shape = build(&plan, &Thames, &Models::default());
        let low = shape.solid.iter().filter(|v| v.at[2] == 0.0);
        let near = low.map(|v| river.to_water([v.at[0] / UNIT, v.at[1] / UNIT]));
        let near = near.fold(f32::MAX, f32::min);
        assert!((0.0..0.3).contains(&near), "{near}");
    }

    #[test]
    fn a_landmark_covers_its_drawing_and_not_the_ground_beside_it() {
        // A gate one wide and one tall: two posts and what they carry.
        let post = |x: f32| {
            let v = |x: f32, z: f32| Vertex {
                at: [x, 0.0, z],
                ..bytemuck::Zeroable::zeroed()
            };
            [v(x, 0.0), v(x + 0.1, 0.0), v(x, 1.0)]
        };
        let mut solid = [post(0.0), post(0.9)].concat();
        let (mut a, mut b) = (solid[2], solid[5]);
        (a.at[2], b.at[2]) = (0.9, 0.9);
        solid.extend([solid[2], solid[5], a, b, a, solid[5]]);
        let gate = Outline::new(&solid);
        assert!(gate.holds([0.5, -0.3], 0.0), "under the arch");
        assert!(gate.holds([0.05, -0.02], 0.0) && gate.holds([0.5, -0.7], 0.0));
        assert!(!gate.holds([0.5, 0.1], 0.0) && gate.holds([0.5, 0.1], 0.2));
        assert!(!gate.holds([1.2, -0.3], 0.0) && !gate.holds([0.5, -0.8], 0.0));
        assert!(!Outline::new(&[]).holds([0.0, 0.0], 9.0));
    }

    #[test]
    fn landmarks_side_by_side_in_life_do_not_stand_in_each_other() {
        let mut plan = plan(2.0);
        plan.landmarks.push(Landmark {
            at: [101.1, 100.2],
            model: "arc_de_triomphe".into(),
            ..plan.landmarks[0].clone()
        });
        let shape = build(&plan, &Coast { shore: f32::MAX }, &Models::default());
        let [Mark { at: a, .. }, Mark { at: b, .. }] = &shape.marks[..] else {
            panic!("{:?}", shape.marks)
        };
        let ground = |m: &str| landmark::look(m).clear * UNIT;
        // The arch stands south of the tower, whose top leans the other way.
        let wide = ground("eiffel_tower") + ground("arc_de_triomphe");
        assert!(
            dist(*a, [1.0, 0.0]) < 1e-3,
            "the first keeps its place: {a:?}"
        );
        assert!(
            (0.75 * wide..wide + 0.2).contains(&dist(*a, *b)),
            "{a:?} {b:?}"
        );
    }

    #[test]
    fn the_top_of_a_tower_does_not_cross_what_stands_behind_it() {
        let at = |y: f32, model: &str| {
            let look = landmark::look(model);
            Stand {
                at: [0.0, y],
                turn: 0.0,
                clear: [look.clear, look.deep],
                height: look.height,
            }
        };
        let arch = at(0.0, "arc_de_triomphe");
        assert!(!at(1.0, "eiffel_tower").apart(&arch));
        assert!(at(1.5, "eiffel_tower").apart(&arch));
        // The other way about the arch is low, and the two may be nearer.
        assert!(at(-1.0, "eiffel_tower").apart(&arch));
    }

    #[test]
    fn a_wide_landmark_is_smaller_in_a_small_city() {
        let clear = |radius: f32| landmark::fit("colosseum", radius).clear;
        assert!(clear(1.0) < 0.6 && clear(1.0) < clear(1.3));
        assert_eq!(clear(2.0), landmark::look("colosseum").clear);
    }

    /// Water from x = 101 to so far east.
    struct Strait(f32);

    impl Site for Strait {
        fn water(&self, x: f32, _y: f32) -> bool {
            (101.0..self.0).contains(&x)
        }

        fn river(&self, _x: f32, _y: f32) -> (f32, [f32; 2]) {
            (f32::MAX, [0.0, 0.0])
        }

        fn courses(&self, _x: f32, _y: f32, _reach: f32) -> Vec<Course> {
            Vec::new()
        }
    }

    #[test]
    fn a_city_stays_on_its_side_of_a_strait_but_not_of_a_creek() {
        let mut plan = plan(2.0);
        plan.landmarks.clear();
        let east = |to: f32| {
            let shape = build(&plan, &Strait(to), &Models::default());
            shape.solid.iter().map(|v| v.at[0]).fold(f32::MIN, f32::max)
        };
        assert!(east(101.3) > 2.0, "{}", east(101.3));
        assert!(east(102.0) < 1.0 + 0.32 * UNIT, "{}", east(102.0));
    }

    #[test]
    fn nothing_stands_in_the_water() {
        // The shore runs half a texel east of the centre.
        let shape = build(&plan(2.0), &Coast { shore: 100.5 }, &Models::default());
        assert!(!shape.solid.is_empty());
        assert!(!shape.ground.is_empty());
        // A crane may reach over the water, up to its arm.
        let east = shape.solid.iter().map(|v| v.at[0]).fold(f32::MIN, f32::max);
        assert!(east < 0.5 + 0.32 * UNIT, "{east}");
        let low = shape.solid.iter().filter(|v| v.at[2] == 0.0);
        assert!(low.map(|v| v.at[0]).fold(f32::MIN, f32::max) < 0.5 + 0.06 * UNIT);
    }
}
