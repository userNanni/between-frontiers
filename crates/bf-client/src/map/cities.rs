//! The cities on the map up close: which ones are in sight, their shapes ([`super::city`]) and
//! the drawing of them.
//!
//! Each state has at most one city, from `data/map/cities.ron`; how great it is, its works and
//! its port come from the figures of the simulation. A shape is built when its city first comes
//! in sight, a few a frame, and again when its plan changes. The buildings need a depth buffer
//! that egui's pass has not, so they go into a texture of their own, drawn again only when the
//! view or a shape changes.

use std::collections::HashMap;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use egui::{Pos2, Rect};
use egui_wgpu::wgpu;

use super::MapData;
use super::city::{self, GroundVertex, Landmark, Plan, Shape, Vertex};
use super::landmark::{Models, MonumentDef, Name, Origin};
use crate::state_view::{Raised, Stage};
use crate::world::World;

/// Pixels per texel at which the cities start to show, and at which they are all there.
const FROM: f32 = 4.0;
const FULL: f32 = 6.5;
/// Shapes built in one frame, at some milliseconds each.
const A_FRAME: usize = 2;
/// Shapes kept while out of sight.
const KEPT: usize = 96;
/// How far past its radius a city reaches, in texels: the bends of its streets and its towers.
const MARGIN: f32 = 1.6;

/// One line of `data/map/cities.ron`.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct CityDef {
    pub state: String,
    pub en: String,
    pub pt: String,
    pub at: (f64, f64),
    /// Its people over those in the towns of its state, in 1925.
    #[serde(default = "a_town")]
    pub share: f64,
    /// The sea comes close enough for ships to lie off it.
    #[serde(default)]
    pub sea: bool,
    /// Ships of the sea come up its river.
    #[serde(default)]
    pub river: bool,
}

fn a_town() -> f64 {
    0.3
}

struct City {
    /// Key of its state.
    key: String,
    /// Index in `World::states`; none hides the city.
    state: Option<usize>,
    /// In the world open its state is still part of another: a mere town there, for the figures
    /// are those of the whole state.
    guest: bool,
    /// What the shape is drawn from: the key of the state, or of the monument.
    seed: String,
    name: Name,
    lon_lat: [f32; 2],
    at: [f32; 2],
    /// A town that stands here only for its landmark, of this radius; else the city of the
    /// state.
    town: Option<f32>,
    /// Not a town at all: a monument in open country.
    open: bool,
    /// Its people over those in the towns of its state.
    share: f64,
    /// By the sea.
    sea: bool,
    /// Up a river that ships of the sea come up.
    river: bool,
    /// Its place and, up a river, the points of the river from there on.
    down: Vec<Pos2>,
    landmarks: Vec<Landmark>,
}

/// The states with a city by the sea, in order of what they trade: the first so many have three
/// ships, a liner among them, the next two freighters, the next one, and the others none.
/// Set on the figures of January 1925 (docs/map-pipeline.pt-BR.md, "Navios").
const FLEETS: [(usize, u8); 3] = [(20, 3), (70, 2), (210, 1)];
/// How far past its rank in [`FLEETS`] a state keeps its ships, so that two states that trade
/// alike do not take them from each other month after month.
const HOLD: f32 = 1.1;

/// The ships of each state, from what the states trade, where the city of each lies, and the ships
/// they had. A port up a river has one ship at most, and takes no place from those by the sea.
fn fleets(traded: &[f64], by_sea: &[bool], up_river: &[bool], had: &[u8]) -> Vec<u8> {
    let mut rank: Vec<usize> = (0..traded.len().min(by_sea.len()))
        .filter(|&s| by_sea[s] && traded[s] > 0.0)
        .collect();
    rank.sort_by(|&a, &b| traded[b].total_cmp(&traded[a]).then(a.cmp(&b)));
    let mut out = vec![0; by_sea.len()];
    for (place, s) in rank.into_iter().enumerate() {
        let had = had.get(s).copied().unwrap_or(0);
        let fleet = FLEETS.iter().find(|&&(last, ships)| {
            place < last || had >= ships && (place as f32) < last as f32 * HOLD
        });
        out[s] = fleet.map_or(0, |&(_, ships)| ships);
    }
    let last = FLEETS[FLEETS.len() - 1].0;
    for s in (0..traded.len().min(up_river.len())).filter(|&s| up_river[s] && traded[s] > 0.0) {
        let place = (0..traded.len().min(by_sea.len()))
            .filter(|&o| by_sea[o] && traded[o] > traded[s])
            .count();
        let had = had.get(s).copied().unwrap_or(0) > 0;
        out[s] = u8::from(place < last || had && (place as f32) < last as f32 * HOLD);
    }
    out
}

/// A landmark this near a city, in texels, stands in it.
const IN_CITY: f32 = 3.0;
const TOWN: f32 = 1.1;

/// The rivers near a point, for the cities to leave them room.
#[derive(Default)]
pub struct Rivers {
    /// Stretches by cell of [`CELL`] texels, each in every cell it comes near.
    cells: HashMap<(i32, i32), Vec<[f32; 4]>>,
    courses: Vec<(Rect, city::Course)>,
}

const CELL: f32 = 4.0;
/// How far a city's river is followed to the sea, and how near the city it must come, in texels.
const DOWN: f32 = 150.0;
const BANK: f32 = 3.0;
/// Beyond this a river is not near.
const REACH: f32 = 0.6;

impl Rivers {
    pub fn new(arcs: &bf_map::Arcs) -> Self {
        let cell = |v: f32| (v / CELL).floor() as i32;
        let mut cells: HashMap<_, Vec<_>> = HashMap::new();
        for arc in &arcs.arcs {
            for pair in arc.points.windows(2) {
                let (a, b) = (arcs.texel(pair[0]), arcs.texel(pair[1]));
                let s = [a.0 as f32, a.1 as f32, b.0 as f32, b.1 as f32];
                for x in cell(s[0].min(s[2]) - REACH)..=cell(s[0].max(s[2]) + REACH) {
                    for y in cell(s[1].min(s[3]) - REACH)..=cell(s[1].max(s[3]) + REACH) {
                        cells.entry((x, y)).or_default().push(s);
                    }
                }
            }
        }
        let courses = arcs.arcs.iter().map(|arc| {
            let texel = |&p: &_| {
                let (x, y) = arcs.texel(p);
                [x as f32, y as f32]
            };
            let points: Vec<[f32; 2]> = arc.points.iter().map(texel).collect();
            let small = (f32::from(arc.left.saturating_sub(1)) / 9.0).min(1.0);
            let around = points.iter().fold(Rect::NOTHING, |mut r, p| {
                r.extend_with(Pos2::new(p[0], p[1]));
                r
            });
            (around, city::Course { small, points })
        });
        Self {
            cells,
            courses: courses.collect(),
        }
    }

    /// The points of the courses that lead away from a place, the nearest along the water first:
    /// upstream as well as down, for the courses do not say which way they run. Starts with the
    /// place itself.
    pub(super) fn along(&self, at: [f32; 2]) -> Vec<Pos2> {
        let at = Pos2::from(at);
        let key = |p: &[f32; 2]| (p[0].to_bits(), p[1].to_bits());
        let near = Rect::from_center_size(at, egui::Vec2::splat(2.0 * DOWN));
        let mut index = HashMap::new();
        let mut points: Vec<Pos2> = Vec::new();
        let mut next: Vec<Vec<usize>> = Vec::new();
        for (_, c) in self.courses.iter().filter(|(r, _)| r.intersects(near)) {
            let mut last: Option<usize> = None;
            for p in &c.points {
                let i = *index.entry(key(p)).or_insert_with(|| {
                    points.push(Pos2::from(*p));
                    next.push(Vec::new());
                    points.len() - 1
                });
                if let Some(l) = last {
                    next[l].push(i);
                    next[i].push(l);
                }
                last = Some(i);
            }
        }
        let mut out = vec![at];
        let from = |i: &usize| at.distance(points[*i]);
        let Some(start) = (0..points.len())
            .min_by(|a, b| from(a).total_cmp(&from(b)))
            .filter(|i| from(i) <= BANK)
        else {
            return out;
        };
        let mut far = vec![f32::MAX; points.len()];
        far[start] = 0.0;
        let mut open = vec![start];
        while let Some(k) = (0..open.len()).min_by(|a, b| far[open[*a]].total_cmp(&far[open[*b]])) {
            let i = open.swap_remove(k);
            if far[i] > DOWN {
                break;
            }
            out.push(points[i]);
            for &j in &next[i] {
                let d = far[i] + points[i].distance(points[j]);
                if d < far[j] {
                    if far[j] == f32::MAX {
                        open.push(j);
                    }
                    far[j] = d;
                }
            }
        }
        out
    }

    /// The courses within `reach` of a point, cut where they leave it.
    fn courses(&self, x: f32, y: f32, reach: f32) -> Vec<city::Course> {
        let mut out = Vec::new();
        let near = |w: &[[f32; 2]]| {
            let (dx, dy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let l = (dx * dx + dy * dy).max(1e-9);
            let t = (((x - w[0][0]) * dx + (y - w[0][1]) * dy) / l).clamp(0.0, 1.0);
            (w[0][0] + dx * t - x).hypot(w[0][1] + dy * t - y) <= reach
        };
        for (around, course) in &self.courses {
            if !around.expand(reach).contains(Pos2::new(x, y)) {
                continue;
            }
            let mut points: Vec<[f32; 2]> = Vec::new();
            for w in course.points.windows(2) {
                if near(w) {
                    if points.is_empty() {
                        points.push(w[0]);
                    }
                    points.push(w[1]);
                } else if !points.is_empty() {
                    out.push(city::Course {
                        small: course.small,
                        points: std::mem::take(&mut points),
                    });
                }
            }
            if !points.is_empty() {
                out.push(city::Course {
                    small: course.small,
                    points,
                });
            }
        }
        out
    }

    /// Distance to the nearest river and the way to it; `f32::MAX` past [`REACH`].
    fn nearest(&self, x: f32, y: f32) -> (f32, [f32; 2]) {
        let mut best = (f32::MAX, [0.0, 0.0]);
        let key = ((x / CELL).floor() as i32, (y / CELL).floor() as i32);
        for s in self.cells.get(&key).into_iter().flatten() {
            let (dx, dy) = (s[2] - s[0], s[3] - s[1]);
            let l = (dx * dx + dy * dy).max(1e-9);
            let t = (((x - s[0]) * dx + (y - s[1]) * dy) / l).clamp(0.0, 1.0);
            let way = [s[0] + dx * t - x, s[1] + dy * t - y];
            let d = way[0].hypot(way[1]);
            if d < best.0 && d <= REACH {
                best = (d, way);
            }
        }
        best
    }
}

struct Around<'a> {
    map: &'a MapData,
    rivers: &'a Rivers,
}

impl city::Site for Around<'_> {
    fn water(&self, x: f32, y: f32) -> bool {
        self.map.id_at(Pos2::new(x, y)) == 0
    }

    fn river(&self, x: f32, y: f32) -> (f32, [f32; 2]) {
        self.rivers.nearest(x, y)
    }

    fn courses(&self, x: f32, y: f32, reach: f32) -> Vec<city::Course> {
        self.rivers.courses(x, y, reach)
    }
}

/// A shape as the GPU takes it: the number tells one build from the next.
#[derive(Clone)]
pub struct Built {
    number: u64,
    at: [f32; 2],
    reach: f32,
    shape: Arc<Shape>,
}

/// The label of a city in sight.
pub struct Label<'a> {
    pub name: &'a Name,
    pub at: Pos2,
    pub radius: f32,
    /// How far south its ground and its landmarks reach.
    pub south: f32,
}

#[derive(Default)]
pub struct Cities {
    list: Vec<City>,
    rivers: Rivers,
    models: Models,
    /// By place in `list`.
    built: HashMap<usize, (Plan, Built)>,
    /// The monuments that stood in 1925.
    existing: Vec<MonumentDef>,
    /// The monuments the game may raise, those that show now, and how many of `list` stand
    /// without them.
    to_build: Vec<MonumentDef>,
    raised: Vec<Raised>,
    standing: usize,
    count: u64,
    /// The ships of each state, and the trade they were reckoned from.
    fleets: Vec<u8>,
    trade_seen: Option<Arc<super::zones::Traded>>,
}

impl Cities {
    pub fn new(defs: Vec<CityDef>, rivers: Rivers, models: Models, world: &World) -> Self {
        let list: Vec<_> = defs
            .into_iter()
            .filter_map(|def| {
                let (x, y) = crate::world::project(&world.map.meta, def.at.0, def.at.1)?;
                Some(City {
                    key: def.state.clone(),
                    state: None,
                    guest: false,
                    seed: def.state,
                    name: Name {
                        pt: def.pt,
                        en: def.en,
                    },
                    lon_lat: [def.at.0 as f32, def.at.1 as f32],
                    at: [x, y],
                    town: None,
                    open: false,
                    share: def.share,
                    sea: def.sea,
                    river: def.river,
                    down: match def.river {
                        true => rivers.along([x, y]),
                        false => vec![Pos2::new(x, y)],
                    },
                    landmarks: Vec::new(),
                })
            })
            .collect();
        let mut out = Self {
            standing: list.len(),
            list,
            rivers,
            models,
            ..Default::default()
        };
        out.follow(world, |_| None);
        out
    }

    /// Finds the state of each city again: to be called when the list of states changes. The city
    /// of a state the world does not have goes to the one it `came_from`; without either it is
    /// hidden.
    pub fn follow<'a>(&mut self, world: &World, came_from: impl Fn(&str) -> Option<&'a str>) {
        let states: HashMap<&str, usize> = world
            .states
            .iter()
            .enumerate()
            .map(|(i, s)| (s.def.key.as_str(), i))
            .collect();
        self.trade_seen = None;
        for city in &mut self.list {
            let own = states.get(city.key.as_str());
            city.guest = own.is_none();
            city.state = own.or_else(|| states.get(came_from(&city.key)?)).copied();
        }
    }

    /// Puts up a monument, whatever the game says of it: in the city beside it, or in a town of its own.
    pub fn add(&mut self, m: &MonumentDef, world: &World, stage: Stage) {
        self.put(m, world, stage, false);
        self.standing = self.list.len();
    }

    /// Shows the monuments of the game as they are now.
    pub fn raise(&mut self, raised: &[Raised], world: &World) {
        if self.raised == raised {
            return;
        }
        self.raised = raised.to_vec();
        let standing = self.standing;
        self.list.truncate(standing);
        self.built.retain(|i, _| *i < standing);
        for city in &mut self.list {
            city.landmarks.retain(|l| !l.played);
        }
        let defs = std::mem::take(&mut self.to_build);
        for r in raised {
            if let Some(m) = defs.iter().find(|m| m.key == r.key) {
                self.put(m, world, r.stage, true);
            }
        }
        self.to_build = defs;
    }

    fn put(&mut self, m: &MonumentDef, world: &World, stage: Stage, played: bool) {
        let (lon, lat) = m.position;
        let Some((x, y)) = crate::world::project(&world.map.meta, lon, lat) else {
            return;
        };
        let landmark = Landmark {
            at: [x, y],
            model: m.model.clone(),
            stage,
            played,
        };
        let far = |c: &City| (c.at[0] - x).hypot(c.at[1] - y);
        let near = self
            .list
            .iter_mut()
            .filter(|c| c.state.is_some() && far(c) < IN_CITY)
            .min_by(|a, b| far(a).total_cmp(&far(b)));
        if let Some(city) = near {
            city.landmarks.push(landmark);
            return;
        }
        let open = m.town.is_none();
        self.list.push(City {
            key: m.state.clone(),
            state: world.states.iter().position(|s| s.def.key == m.state),
            guest: false,
            seed: m.key.clone(),
            name: m.town.clone().unwrap_or_else(|| m.name.clone()),
            lon_lat: [lon as f32, lat as f32],
            at: [x, y],
            town: Some(super::landmark::look(&m.model).clear + if open { 0.0 } else { 0.9 }),
            open,
            share: 0.0,
            sea: false,
            river: false,
            down: vec![Pos2::new(x, y)],
            landmarks: vec![landmark],
        });
    }

    /// Puts up the monuments that stood already in 1925 and keeps the others for [`Self::raise`].
    pub fn add_all(&mut self, monuments: Vec<MonumentDef>, world: &World) {
        let (existing, to_build) = monuments
            .into_iter()
            .partition::<Vec<_>, _>(|m| m.origin == Origin::Existing);
        for m in &existing {
            self.add(m, world, Stage::Done);
        }
        self.existing = existing;
        self.to_build = to_build;
    }

    /// Where the landmark of this model is drawn, in texels, once its city is built.
    pub fn drawn_at(&self, model: &str) -> Option<Pos2> {
        self.built.values().find_map(|(_, b)| {
            let m = b.shape.marks.iter().find(|m| m.model == model)?;
            Some(Pos2::new(b.at[0] + m.at[0], b.at[1] + m.at[1]))
        })
    }

    /// The monument of 1925 whose drawing is at this place in the map, `slack` texels around it
    /// included; where two meet, the one in front answers.
    pub fn standing_at(&self, at: Pos2, slack: f32) -> Option<&MonumentDef> {
        let near = self
            .built
            .values()
            .filter(|(_, b)| at.distance(Pos2::from(b.at)) < b.reach);
        let marks = near.flat_map(|(_, b)| b.shape.marks.iter().map(move |m| (b.at, m)));
        let (_, front) = marks
            .filter(|(c, m)| m.covers([at.x - c[0], at.y - c[1]], slack))
            .max_by(|(c, m), (d, n)| (c[1] + m.at[1]).total_cmp(&(d[1] + n.at[1])))?;
        self.existing.iter().find(|d| d.model == front.model)
    }

    /// The monument of the game at this place in the map, in works or done.
    pub fn monument_at(&self, at: Pos2, world: &World) -> Option<String> {
        let far = |m: &MonumentDef| {
            // Where the city put it; before it is built, where it stands in life.
            let life = || {
                let (lon, lat) = m.position;
                let (x, y) = crate::world::project(&world.map.meta, lon, lat)?;
                Some(Pos2::new(x, y))
            };
            let d = at.distance(self.drawn_at(&m.model).or_else(life)?);
            (d < super::landmark::look(&m.model).clear * city::UNIT + 0.2).then_some(d)
        };
        let raised = self.raised.iter();
        let mut near: Vec<(f32, &str)> = raised
            .filter_map(|r| self.to_build.iter().find(|m| m.key == r.key))
            .filter_map(|m| Some((far(m)?, m.key.as_str())))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.first().map(|(_, key)| (*key).to_owned())
    }

    /// Where the city of a state stands (index in `World::states`), in texels.
    pub fn of_state(&self, state: usize) -> Option<Pos2> {
        self.city_of(state).map(|c| Pos2::new(c.at[0], c.at[1]))
    }

    pub fn name_of(&self, state: usize) -> Option<&Name> {
        self.city_of(state).map(|c| &c.name)
    }

    fn city_of(&self, state: usize) -> Option<&City> {
        self.list
            .iter()
            .find(|c| c.state == Some(state) && !c.guest && c.town.is_none())
    }

    /// The people of the city of a state now.
    pub fn people(&self, state: usize, world: &World) -> Option<f64> {
        let f = world.live_states.as_deref()?.states.get(state)?;
        Some(f.population as f64 * f.urban * self.city_of(state)?.share)
    }

    /// The people of the city of a state now and its way to the sea, when ships of the sea come to
    /// it: where it stands and, up a river, the points of the river from there on.
    pub fn port(&self, state: usize, world: &World) -> Option<(f64, &[Pos2])> {
        let c = self.city_of(state).filter(|c| c.sea || c.river)?;
        Some((self.people(state, world)?, &c.down))
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// How much of the cities shows at `px_per_texel`, 0 to 1.
    pub fn shown(px_per_texel: f32) -> f32 {
        let k = ((px_per_texel - FROM) / (FULL - FROM)).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    /// Reckons the ships anew when the trade of the states has changed, once a month.
    fn follow_trade(&mut self, world: &World) {
        let traded = &world.live_traded;
        if self
            .trade_seen
            .as_ref()
            .is_some_and(|seen| Arc::ptr_eq(seen, traded))
        {
            return;
        }
        self.trade_seen = Some(Arc::clone(traded));
        let mut by_sea = vec![false; world.states.len()];
        let mut up_river = by_sea.clone();
        for c in self.list.iter().filter(|c| !c.guest) {
            if let Some(s) = c.state {
                by_sea[s] |= c.sea;
                up_river[s] |= c.river && !c.sea;
            }
        }
        self.fleets = fleets(&traded.of_states(), &by_sea, &up_river, &self.fleets);
    }

    fn plan(&self, c: &City, world: &World, year: i32) -> Option<Plan> {
        let f = world.live_states.as_deref()?.states.get(c.state?)?;
        let town = c.town.or(c.guest.then_some(TOWN));
        let towns = f.population as f64 * f.urban;
        // The city of a state with towns is never less than a town.
        let people = if towns < city::TOWNS {
            towns
        } else {
            (towns * c.share).max(city::TOWNS)
        };
        // In steps, so that a month's few births do not build the city anew.
        let steps = |r: f32| ((r.ln() * 16.0).round() / 16.0).exp();
        let ships = if c.guest {
            0
        } else {
            self.fleets.get(c.state?).copied().unwrap_or(0)
        };
        Some(Plan {
            state: c.key.clone(),
            seed: c.seed.clone(),
            at: c.at,
            lon_lat: c.lon_lat,
            radius: match town {
                Some(r) => r,
                // A landmark stands even where no town does.
                None => city::radius(people)
                    .map(steps)
                    .or_else(|| (!c.landmarks.is_empty()).then_some(TOWN))?,
            },
            industry: if town.is_some() {
                0.0
            } else {
                (f.industry * 10.0).round() as f32 / 10.0
            },
            port: town.is_none() && f.plants.iter().any(|p| p.key == "port"),
            ships: if c.sea { ships } else { 0 },
            berth: c.river && !c.sea && ships > 0,
            landmarks: c.landmarks.clone(),
            open: c.open,
            era: match year {
                ..1950 => 0,
                1950..1985 => 1,
                _ => 2,
            },
        })
    }

    /// The cities within `sight` (texels), building what is missing; true when some are still
    /// to be built.
    pub fn in_sight(&mut self, sight: Rect, map: &MapData, world: &World) -> (Vec<Built>, bool) {
        let year = world
            .live_states
            .as_deref()
            .map_or(world.start.year, |s| s.month.0);
        if let Some(view) = world.live_states.as_deref() {
            self.raise(&view.monuments, world);
        }
        self.follow_trade(world);
        let (mut out, mut room, mut more) = (Vec::new(), A_FRAME, false);
        for i in 0..self.list.len() {
            let c = &self.list[i];
            let at = Pos2::new(c.at[0], c.at[1]);
            // The ships lie farther out than the greatest city goes.
            if !sight.expand(if c.sea { 9.0 } else { 6.0 }).contains(at) {
                continue;
            }
            let Some(plan) = self.plan(c, world, year) else {
                self.built.remove(&i);
                continue;
            };
            let old = self.built.get(&i);
            if old.is_none_or(|(p, _)| *p != plan) {
                if room == 0 {
                    // The old shape serves until its turn comes.
                    more = true;
                    out.extend(old.map(|(_, b)| b.clone()));
                    continue;
                }
                room -= 1;
                self.count += 1;
                let site = Around {
                    map,
                    rivers: &self.rivers,
                };
                let built = Built {
                    number: self.count,
                    at: plan.at,
                    reach: (plan.radius * city::UNIT * 1.35 + MARGIN).max(if plan.ships > 0 {
                        super::ship::far(&plan) + 1.0
                    } else {
                        0.0
                    }),
                    shape: Arc::new(city::build(&plan, &site, &self.models)),
                };
                self.built.insert(i, (plan, built));
            }
            out.extend(self.built.get(&i).map(|(_, b)| b.clone()));
        }
        if self.built.len() > KEPT + out.len() {
            let seen: std::collections::HashSet<u64> = out.iter().map(|b| b.number).collect();
            self.built.retain(|_, (_, b)| seen.contains(&b.number));
        }
        (out, more)
    }

    /// The names within `sight`, the greatest city first.
    pub fn names(&self, sight: Rect) -> Vec<Label<'_>> {
        let mut out: Vec<Label<'_>> = self
            .built
            .iter()
            .map(|(i, (plan, _))| Label {
                name: &self.list[*i].name,
                at: Pos2::new(plan.at[0], plan.at[1]),
                radius: plan.radius * city::UNIT,
                south: plan.south(),
            })
            .filter(|n| sight.contains(n.at))
            .collect();
        out.sort_by(|a, b| {
            b.radius
                .total_cmp(&a.radius)
                .then_with(|| a.name.en.cmp(&b.name.en))
        });
        out
    }
}

/// What the callback of a frame carries.
#[derive(Clone, Default)]
pub struct Scene {
    pub cities: Vec<Built>,
    /// 0 to 1.
    pub shown: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
struct Uniforms {
    zoom: f32,
    shown: f32,
    size: [f32; 2],
    tilt: f32,
    _pad: [f32; 3],
}

struct Mesh {
    ground: wgpu::Buffer,
    solid: wgpu::Buffer,
    /// Vertices of each.
    count: [u32; 2],
}

struct Targets {
    size: [u32; 2],
    smooth: wgpu::TextureView,
    depth: wgpu::TextureView,
    drawn: wgpu::TextureView,
    over: wgpu::BindGroup,
}

pub struct CitiesGpu {
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    over_layout: wgpu::BindGroupLayout,
    ground: wgpu::RenderPipeline,
    shadow: wgpu::RenderPipeline,
    solid: wgpu::RenderPipeline,
    over: wgpu::RenderPipeline,
    meshes: HashMap<u64, Mesh>,
    /// Where each city drawn lies from the corner of the view, in texels.
    places: wgpu::Buffer,
    targets: Option<Targets>,
    /// What the texture shows now: the view's corner, the zoom, the tilt and the cities.
    last: Option<([f32; 2], [f32; 2], Vec<u64>)>,
}

const DRAWN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;
const SAMPLES: u32 = 4;
/// Cities in one view.
const MOST: usize = 512;

const PREMULTIPLIED: wgpu::BlendState = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;

impl CitiesGpu {
    /// `near` is the layout of the textures the map's shader reads up close.
    pub fn new(
        device: &wgpu::Device,
        target: wgpu::TextureFormat,
        near: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("map cities"),
            source: wgpu::ShaderSource::Wgsl(include_str!("city.wgsl").into()),
        });
        let buffer = |label, size, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let uniforms = buffer(
            "map cities",
            std::mem::size_of::<Uniforms>() as u64,
            wgpu::BufferUsages::UNIFORM,
        );
        let places = buffer(
            "map cities, places",
            (MOST * 8) as u64,
            wgpu::BufferUsages::VERTEX,
        );
        let uniform = wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("map cities"),
            entries: &[uniform],
        });
        let over_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("map cities, laid on the map"),
            entries: &[
                uniform,
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("map cities"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let pipeline_layout = |label, groups: &[Option<&wgpu::BindGroupLayout>]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: groups,
                immediate_size: 0,
            })
        };
        let in_texture = pipeline_layout("map cities", &[Some(&layout), Some(near)]);
        let on_map = pipeline_layout("map cities, laid on the map", &[Some(&over_layout)]);
        let pipeline = |label, layout, (vs, fs), buffers: &[_], format, depth| {
            let multisample = wgpu::MultisampleState {
                count: if Option::is_some(&depth) { SAMPLES } else { 1 },
                ..Default::default()
            };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    buffers,
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(PREMULTIPLIED),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: depth,
                multisample,
                multiview_mask: None,
                cache: None,
            })
        };
        let depth = |write, compare, stencil| {
            Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(write),
                depth_compare: Some(compare),
                stencil,
                bias: wgpu::DepthBiasState::default(),
            })
        };
        // A shadow falls once on a spot, however many walls cast it.
        let once = wgpu::StencilFaceState {
            compare: wgpu::CompareFunction::Equal,
            fail_op: wgpu::StencilOperation::Keep,
            depth_fail_op: wgpu::StencilOperation::Keep,
            pass_op: wgpu::StencilOperation::IncrementClamp,
        };
        let once = wgpu::StencilState {
            front: once,
            back: once,
            read_mask: 0xFF,
            write_mask: 0xFF,
        };
        let place_ground = wgpu::vertex_attr_array![2 => Float32x2];
        let place_solid = wgpu::vertex_attr_array![4 => Float32x2];
        let of_ground = wgpu::vertex_attr_array![0 => Float32x2, 1 => Unorm8x4];
        let of_solid =
            wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Unorm8x4, 3 => Float32x2];
        let vertices = |stride: usize, attributes| {
            Some(wgpu::VertexBufferLayout {
                array_stride: stride as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes,
            })
        };
        let places_of = |attributes| {
            Some(wgpu::VertexBufferLayout {
                array_stride: 8,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes,
            })
        };
        let solid_buffers = [
            vertices(std::mem::size_of::<Vertex>(), &of_solid[..]),
            places_of(&place_solid[..]),
        ];
        let always = wgpu::CompareFunction::Always;
        Self {
            ground: pipeline(
                "map cities, ground",
                &in_texture,
                ("vs_ground", "fs_ground"),
                &[
                    vertices(std::mem::size_of::<GroundVertex>(), &of_ground[..]),
                    places_of(&place_ground[..]),
                ],
                DRAWN,
                depth(false, always, wgpu::StencilState::default()),
            ),
            shadow: pipeline(
                "map cities, shadows",
                &in_texture,
                ("vs_shadow", "fs_shadow"),
                &solid_buffers,
                DRAWN,
                depth(false, always, once),
            ),
            solid: pipeline(
                "map cities, buildings",
                &in_texture,
                ("vs_solid", "fs_solid"),
                &solid_buffers,
                DRAWN,
                depth(
                    true,
                    wgpu::CompareFunction::LessEqual,
                    wgpu::StencilState::default(),
                ),
            ),
            over: pipeline(
                "map cities, laid on the map",
                &on_map,
                ("vs_over", "fs_over"),
                &[],
                target,
                None,
            ),
            uniforms,
            bind_group,
            over_layout,
            meshes: HashMap::new(),
            places,
            targets: None,
            last: None,
        }
    }

    fn targets(&self, device: &wgpu::Device, size: [u32; 2]) -> Targets {
        let view = |label, format, samples, usage| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: size[0],
                        height: size[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                })
                .create_view(&wgpu::TextureViewDescriptor::default())
        };
        let none = wgpu::TextureUsages::empty();
        let drawn = view("map cities", DRAWN, 1, wgpu::TextureUsages::TEXTURE_BINDING);
        let over = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("map cities, laid on the map"),
            layout: &self.over_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&drawn),
                },
            ],
        });
        Targets {
            size,
            smooth: view("map cities, smooth", DRAWN, SAMPLES, none),
            depth: view("map cities, depth", DEPTH, SAMPLES, none),
            drawn,
            over,
        }
    }

    /// Draws the cities of `scene` for this view, unless the texture already shows them. `near`
    /// are the map's textures up close, drawn for the same view.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        near: &wgpu::BindGroup,
        map: &super::gpu::Uniforms,
        sight: Rect,
        size: [u32; 2],
        scene: &Scene,
    ) {
        if scene.shown <= 0.0 {
            // Far again: the memory goes back.
            if self.targets.is_some() {
                self.targets = None;
                self.meshes.clear();
                self.last = None;
            }
            return;
        }
        if self.targets.as_ref().is_none_or(|t| t.size != size) {
            self.targets = Some(self.targets(device, size));
            self.last = None;
        }
        let zoom = size[0] as f32 / map.view_size[0];
        let u = Uniforms {
            zoom,
            shown: scene.shown * (1.0 - map.dim),
            size: size.map(|v| v as f32),
            tilt: map.tilt,
            _pad: [0.0; 3],
        };
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&u));

        let [x, y] = map.view_origin;
        let seen: Vec<&Built> = scene
            .cities
            .iter()
            .filter(|c| {
                let at = Pos2::new(c.at[0], c.at[1]);
                sight.expand(c.reach).contains(at)
            })
            .take(MOST)
            .collect();
        let view = (
            map.view_origin,
            [zoom, map.tilt],
            seen.iter().map(|c| c.number).collect::<Vec<_>>(),
        );
        if self.last.as_ref() == Some(&view) {
            return;
        }
        self.last = Some(view);
        self.meshes
            .retain(|n, _| scene.cities.iter().any(|c| c.number == *n));
        for c in &seen {
            self.meshes.entry(c.number).or_insert_with(|| {
                let buffer = |label, bytes: &[u8]| {
                    let b = device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some(label),
                        // An empty buffer cannot be bound.
                        size: (bytes.len() as u64).max(4),
                        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                    queue.write_buffer(&b, 0, bytes);
                    b
                };
                Mesh {
                    ground: buffer("city ground", bytemuck::cast_slice(&c.shape.ground)),
                    solid: buffer("city buildings", bytemuck::cast_slice(&c.shape.solid)),
                    count: [c.shape.ground.len() as u32, c.shape.solid.len() as u32],
                }
            });
        }
        let places: Vec<[f32; 2]> = seen.iter().map(|c| [c.at[0] - x, c.at[1] - y]).collect();
        queue.write_buffer(&self.places, 0, bytemuck::cast_slice(&places));

        let Some(t) = &self.targets else { return };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("map cities"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &t.smooth,
                depth_slice: None,
                resolve_target: Some(&t.drawn),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &t.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0),
                    store: wgpu::StoreOp::Discard,
                }),
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_bind_group(1, near, &[]);
        pass.set_stencil_reference(0);
        pass.set_vertex_buffer(1, self.places.slice(..));
        for (pipeline, k) in [(&self.ground, 0), (&self.shadow, 1), (&self.solid, 1)] {
            pass.set_pipeline(pipeline);
            for (i, c) in seen.iter().enumerate() {
                let Some(m) = self.meshes.get(&c.number) else {
                    continue;
                };
                pass.set_vertex_buffer(0, [&m.ground, &m.solid][k].slice(..));
                pass.draw(0..m.count[k], i as u32..i as u32 + 1);
            }
        }
    }

    /// Lays the cities on the map.
    pub fn paint(&self, pass: &mut wgpu::RenderPass<'static>) {
        if let Some(t) = &self.targets {
            pass.set_pipeline(&self.over);
            pass.set_bind_group(0, &t.over, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_river_is_found_from_either_side_and_not_from_afar() {
        let arcs = bf_map::Arcs {
            width: 64,
            height: 64,
            scale: 64,
            provinces: 10,
            arcs: vec![bf_map::Arc {
                left: 1,
                right: 2,
                points: vec![(0, 640), (4096, 640)],
            }],
        };
        let r = Rivers::new(&arcs);
        let (d, way) = r.nearest(20.0, 10.25);
        assert!((d - 0.25).abs() < 1e-4 && way[1] < 0.0, "{d} {way:?}");
        assert!((r.nearest(20.0, 9.5).0 - 0.5).abs() < 1e-4);
        assert_eq!(r.nearest(20.0, 12.0).0, f32::MAX);
        assert_eq!(r.courses(20.0, 12.0, 3.0).len(), 1);
        assert!(r.courses(20.0, 14.0, 3.0).is_empty());
    }

    #[test]
    fn cities_show_only_up_close() {
        assert_eq!(Cities::shown(3.0), 0.0);
        assert_eq!(Cities::shown(8.0), 1.0);
    }

    #[test]
    fn a_state_that_trades_more_has_more_ships_and_does_not_lose_them_for_a_trifle() {
        let last = FLEETS[2].0;
        let states = last + 60;
        let mut traded: Vec<f64> = (0..states).map(|s| (states - s) as f64).collect();
        let mut by_sea = vec![true; states];
        by_sea[0] = false;
        let none = vec![false; states];
        traded[states - 1] = 0.0;
        let first = fleets(&traded, &by_sea, &none, &[]);
        assert_eq!((first[0], first[1], first[states - 1]), (0, 3, 0));
        assert!(first[1..].is_sorted_by(|a, b| a >= b));
        for (upto, ships) in FLEETS {
            assert_eq!((first[upto], first[upto + 1]), (ships, ships - 1));
            // The two on either side of the cut change places: neither loses, one gains.
            traded.swap(upto, upto + 1);
            let then = fleets(&traded, &by_sea, &none, &first);
            assert_eq!((then[upto], then[upto + 1]), (ships, ships));
            traded.swap(upto, upto + 1);
        }
        // One that falls far behind does lose them.
        traded[1] = 0.5;
        assert_eq!(fleets(&traded, &by_sea, &none, &first)[1], 0);
        assert_eq!(fleets(&[], &by_sea, &none, &first), vec![0; states]);

        // The first state has its port up a river: one ship, and those by the sea keep theirs.
        let mut up_river = none.clone();
        up_river[0] = true;
        let with = fleets(&traded, &by_sea, &up_river, &[]);
        assert_eq!(with[0], 1);
        assert_eq!(with[1..], fleets(&traded, &by_sea, &none, &[])[1..]);
        // Behind all of those that have one, it has none.
        traded[0] = 0.1;
        assert_eq!(fleets(&traded, &by_sea, &up_river, &[])[0], 0);
    }

    /// The map of the repo with its cities and landmarks, and the figures of January 1925.
    fn of_1925() -> (Cities, MapData, World) {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = |path: &str| std::fs::read_to_string(root.join(path)).expect(path);
        let mut world = World::load(
            &root.join("assets/map/provinces.ron"),
            &root.join("data/scenario/1925/countries.ron"),
        )
        .expect("the world");
        let (w, h, ids) =
            super::super::read_ids(&root.join("assets/map/provinces.png")).expect("the map");
        let mut map = MapData::build(&world, w, h, ids, super::super::Relief::flat());
        // The shore as the game reads it, finer than the ids.
        let bytes = std::fs::read(root.join("assets/map/provinces.arcs")).expect("the borders");
        let arcs = bf_map::Arcs::from_bytes(&bytes).expect("the borders");
        map.vector = Some(super::super::vector::build(&arcs).expect("the borders").0);
        let bytes = std::fs::read(root.join("assets/map/rivers.arcs")).expect("the rivers");
        let rivers = Rivers::new(&bf_map::Arcs::from_bytes(&bytes).expect("the rivers"));
        let (models, _) = Models::load(&root.join("assets/map/models"));
        let defs = ron::from_str(&text("data/map/cities.ron")).expect("the cities");
        let mut cities = Cities::new(defs, rivers, models, &world);
        let list: crate::map::landmark::MonumentsFile =
            ron::from_str(&text("data/history/monuments.ron")).expect("the monuments");
        cities.add_all(list.monuments, &world);
        let data = bf_sim::data::GameData::load(&root).expect("game data");
        let date = laplace_schelling::calendar::Date::new(1925, 1, 1);
        let figures =
            crate::state_view::read(&data.new_world(), &data.catalogue, date, &data.switches);
        world.live_states = figures.map(Arc::new);
        assert!(world.live_states.is_some());
        (cities, map, world)
    }

    #[test]
    fn no_city_of_the_map_stands_in_its_river() {
        let (cities, map, world) = of_1925();
        let site = Around {
            map: &map,
            rivers: &cities.rivers,
        };
        let (mut by_a_river, mut wet) = (0, Vec::new());
        for c in &cities.list {
            let Some(mut plan) = cities.plan(c, &world, 1925) else {
                continue;
            };
            // A bridge does stand in it.
            plan.landmarks.retain(|l| {
                super::super::landmark::look(&l.model).bridge
                    == super::super::landmark::Bridge::None
            });
            let shape = city::build(&plan, &site, &cities.models);
            let least = city::least_to_water(&plan, &site, &shape);
            by_a_river += usize::from(least < 1.0);
            if least < 0.0 {
                wet.push((c.name.en.clone(), least));
            }
        }
        assert!(by_a_river > 100);
        assert!(wet.is_empty(), "{wet:?}");
    }

    /// With `--nocapture` it lists the states by what they trade, from which `FLEETS` was set.
    #[test]
    fn ships_lie_on_the_sea_and_only_there() {
        let (mut cities, map, mut world) = of_1925();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let data = bf_sim::data::GameData::load(&root).expect("game data");
        let date = |day| laplace_schelling::calendar::Date::new(1925, 1, day);
        let mut game =
            bf_sim::game::Session::new(data.new_world(), 1925, date(1), 2, Some(data.rules()));
        while game.clock().date < date(8) {
            game.sim.step();
        }
        world.live_traded = Arc::new(super::super::zones::traded(game.world(), &data.catalogue));
        cities.follow_trade(&world);
        let site = Around {
            map: &map,
            rivers: &cities.rivers,
        };
        let traded = world.live_traded.of_states();
        let (mut ranked, mut up_river, mut full) = (Vec::new(), Vec::new(), 0);
        for c in &cities.list {
            let Some(mut plan) = cities.plan(c, &world, 1925) else {
                continue;
            };
            if !c.sea {
                assert_eq!(plan.ships, 0, "{}", c.key);
                assert!(!plan.berth || c.river, "{}", c.key);
                if c.river {
                    let mut drawn = |berth| {
                        plan.berth = berth;
                        city::build(&plan, &site, &cities.models).solid.len()
                    };
                    let ship = drawn(true) - drawn(false);
                    println!("{} up a river, vertices {ship}", c.name.en);
                    up_river.push((
                        c.key.as_str(),
                        cities.fleets[c.state.expect("a state")],
                        ship,
                    ));
                }
                continue;
            }
            let has = plan.ships;
            let city_at = plan.at;
            let mut lay = |ships| {
                plan.ships = ships;
                let mut out = city::Builder::default();
                super::super::ship::moor(&plan, &site, &[], &mut out);
                out.out
            };
            let fleets = [1, 2, 3].map(&mut lay);
            for w in fleets.windows(2) {
                let same = |(a, b): (&city::Vertex, &city::Vertex)| a.at == b.at;
                assert!(w[0].iter().zip(&w[1]).all(same), "{}: one moved", c.key);
            }
            for v in &fleets[2] {
                let at = [city_at[0] + v.at[0], city_at[1] + v.at[1]];
                assert!(city::Site::water(&site, at[0], at[1]), "{} on land", c.key);
            }
            let drawn = lay(has).len();
            full += usize::from(has > 0 && drawn > 0);
            ranked.push((traded[c.state.expect("a state")], c, has, drawn));
        }
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (place, (trade, c, has, drawn)) in ranked.iter().enumerate() {
            let place = place + 1;
            println!(
                "{place} {} {} {trade:.0} ships {has} vertices {drawn}",
                c.key, c.name.en
            );
        }
        let with = ranked.iter().filter(|r| r.2 > 0).count();
        println!(
            "{} by the sea, {with} with ships, {full} with room for them",
            ranked.len()
        );
        assert!(full * 20 >= with * 19, "{full} of {with}");
        let of = |key: &str| ranked.iter().find(|r| r.1.key == key).map_or(0, |r| r.3);
        for key in ["USA-NY", "JPN-TOKYO", "JPN-HANSHIN", "TUR-ISTANBUL"] {
            assert!(of(key) > 0, "{key} has no ship");
        }
        assert_eq!(up_river.len(), 9);
        for (key, ships, drawn) in up_river {
            assert!(
                ships == 1 && drawn > 0,
                "{key}: {ships} ships, {drawn} drawn"
            );
        }
    }

    /// In New York, Paris and Moscow the landmarks are nearer in life than they are wide here.
    #[test]
    fn crowded_landmarks_stand_apart_and_answer_the_click_where_drawn() {
        let (mut cities, map, mut world) = of_1925();
        let life = |cities: &Cities, model: &str| {
            let mut all = cities.list.iter().flat_map(|c| &c.landmarks);
            let l = all.find(|l| l.model == model).expect(model);
            Pos2::new(l.at[0], l.at[1])
        };
        let games: [&[&str]; 2] = [
            &["empire_state"],
            &["empire_state", "palace_of_soviets", "moscow_university"],
        ];
        for keys in games {
            let figures = Arc::make_mut(world.live_states.as_mut().expect("figures"));
            let raised: Vec<Raised> = keys
                .iter()
                .map(|k| Raised {
                    key: (*k).into(),
                    stage: Stage::Done,
                })
                .collect();
            figures.monuments.clone_from(&raised);
            cities.raise(&raised, &world);
            for group in [
                &["statue_of_liberty", "empire_state"][..],
                &["eiffel_tower", "arc_de_triomphe"],
                &["st_basil", "palace_of_soviets", "moscow_university"],
            ] {
                let group: Vec<&str> = group
                    .iter()
                    .copied()
                    .filter(|m| {
                        !m.starts_with("palace") && !m.starts_with("moscow") || keys.contains(m)
                    })
                    .collect();
                let sight = Rect::from_center_size(life(&cities, group[0]), egui::vec2(4.0, 4.0));
                while cities.in_sight(sight, &map, &world).1 {}
                let drawn: Vec<Pos2> = group.iter().map(|m| cities.drawn_at(m).expect(m)).collect();
                // How far apart, and in what shape, is the business of `city`: here none is lost.
                for (i, (m, at)) in group.iter().zip(&drawn).enumerate() {
                    let moved = at.distance(life(&cities, m));
                    println!("{m}: drawn {moved:.2} texels from life, at {at:?}");
                    for (n, other) in group.iter().zip(&drawn).skip(i + 1) {
                        let apart = at.distance(*other);
                        println!("{m} and {n}: {apart:.2} texels apart");
                        assert!(apart > 1.0, "{m} and {n}: {apart}");
                    }
                    // Its foot is its own; two texels south of it there is only the city.
                    let standing = |at: Pos2| cities.standing_at(at, 0.0).map(|d| d.model.as_str());
                    let foot = *at - egui::vec2(0.0, 0.1);
                    assert_eq!(standing(foot), (!keys.contains(m)).then_some(*m), "{m}");
                    assert_ne!(standing(*at + egui::vec2(0.0, 2.0)), Some(*m));
                    if keys.contains(m) {
                        let hit = cities.monument_at(*at, &world);
                        assert_eq!(hit.as_deref(), Some(*m), "a click on {m}");
                    }
                }
            }
        }
    }
}
