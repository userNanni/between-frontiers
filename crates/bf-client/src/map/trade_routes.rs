//! The sea routes of the trade between countries, on the sea lens: a line from port to port for
//! each of the pairs that trade most by sea, and one line of their sum where they go together. The
//! value of a pair is the simulation's; the course is an illustration (`water`), and so is the
//! port, the greatest port city of each country (docs/map-pipeline.pt-BR.md, "Rotas do comércio").
//!
//! The ways are looked for in a thread of their own, never in a frame, and kept.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use bf_sim::scenario::MapMeta;
use bf_sim::sea::{Ice, RouteOptions, SeaGraph};
use egui::{
    Color32, ColorImage, Mesh, Pos2, Rect, Shape, TextureHandle, TextureOptions, Vec2,
    epaint::Vertex,
};

use super::sea::SeaLayer;
use super::water::{self, Water, resampled};
use super::{Camera, cities::Cities};
use crate::trade_view::{SeaPair, TradeView};
use crate::world::World;

/// The part of all the trade by sea that the lines stand for, and the most lines.
const SHARE: f64 = 0.8;
const MOST: usize = 40;
/// The lines drawn with the whole world in view, the largest first.
const AFAR: usize = 25;
/// A line already on the map stays while its pair trades this part of what a new one needs.
const SLACK: f64 = 0.9;
/// What a stretch carries in a year, in the simulation's dollars, from which it is drawn thicker:
/// the quartiles of the stretches of 1925, by length. They do not move with the years.
const STEPS: [f64; 3] = [1.0e8, 3.0e8, 1.0e9];
/// How thick each step is drawn, in points.
const THICK: [f32; 4] = [1.4, 2.2, 3.4, 5.0];
/// Two lines closer than this that go the same way are one, in texels.
const TOGETHER: f32 = 6.0;
/// The points of a line are no farther apart than this, in texels.
const FINE: f32 = 4.0;
/// Fewer points than this together, or apart, are not worth a change.
const FEW: usize = 8;
/// The side of a square of the index of points, in texels.
const SQUARE: f32 = 8.0;
/// A dash and the gap after it, in points, and the pixels of its picture in a point.
const DASH: [f32; 2] = [9.0, 6.0];
const PIXELS: f32 = 2.0;
/// How near the pointer takes a line, in points.
const NEAR: f32 = 7.0;

/// A pair to be drawn: where its line may end on each side, the first choice first.
#[derive(Clone, Debug, PartialEq)]
struct Wanted {
    pair: SeaPair,
    ports: [Vec<Pos2>; 2],
}

/// The pairs that have a line, the largest first; `before` are those that have one already.
fn choose(pairs: &[SeaPair], all: f64, before: &BTreeSet<[usize; 2]>) -> Vec<SeaPair> {
    let weight = |p: &SeaPair| {
        if before.contains(&p.countries) {
            p.value / SLACK
        } else {
            p.value
        }
    };
    let mut by_weight: Vec<SeaPair> = pairs.iter().filter(|p| p.value > 0.0).copied().collect();
    by_weight.sort_by(|a, b| {
        weight(b)
            .total_cmp(&weight(a))
            .then(a.countries.cmp(&b.countries))
    });
    let mut sum = 0.0;
    let mut out: Vec<SeaPair> = by_weight
        .into_iter()
        .take(MOST)
        .take_while(|p| {
            let short = sum < SHARE * all;
            sum += p.value;
            short
        })
        .collect();
    out.sort_by(|a, b| {
        b.value
            .total_cmp(&a.value)
            .then(a.countries.cmp(&b.countries))
    });
    out
}

/// Where the lines of a country may end: its port cities at home, the most people first; without
/// one, the home coast nearest the capital, which is the port of the simulation's account.
fn ports(world: &World, cities: &Cities, graph: &SeaGraph, country: usize) -> Vec<Pos2> {
    let Some(c) = world.countries.get(country) else {
        return Vec::new();
    };
    let mut towns: Vec<(f64, Pos2)> = c
        .states
        .iter()
        .filter_map(|&s| cities.port(s, world))
        .collect();
    towns.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.x.total_cmp(&b.1.x)));
    let mut out: Vec<Pos2> = towns.into_iter().map(|(_, at)| at).collect();
    let (lon, lat) = c.def.capital_lon_lat;
    if out.is_empty()
        && let Some(capital) = crate::world::project(&world.map.meta, lon, lat).map(Pos2::from)
    {
        out.extend(
            c.states
                .iter()
                .filter_map(|&s| world.states.get(s))
                .filter(|s| graph.is_coastal(s.def.id))
                .map(|s| Pos2::from(s.def.center))
                .min_by(|a, b| a.distance(capital).total_cmp(&b.distance(capital))),
        );
    }
    out
}

/// A stretch of a pair's way: from one point to another of a run.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    run: usize,
    from: usize,
    to: usize,
}

/// A line as it is drawn, with what goes along each point of it in a year.
#[derive(Clone, Debug, Default)]
struct Run {
    points: Vec<Pos2>,
    /// From the first point to each, in texels.
    along: Vec<f32>,
    values: Vec<f64>,
}

#[derive(Clone, Debug)]
struct Line {
    pair: SeaPair,
    parts: Vec<Part>,
}

/// The lines of the map, each stretch once however many pairs go along it.
#[derive(Clone, Debug, Default)]
struct Net {
    runs: Vec<Run>,
    /// The largest pair first.
    lines: Vec<Line>,
}

/// Points by where they are, going around the edge of the map.
struct Index {
    width: f32,
    squares: HashMap<(i32, i32), Vec<(usize, usize)>>,
}

impl Index {
    fn square(&self, p: Pos2) -> (i32, i32) {
        (
            (p.x.rem_euclid(self.width) / SQUARE) as i32,
            (p.y / SQUARE).floor() as i32,
        )
    }

    fn add(&mut self, run: usize, points: &[Pos2]) {
        for (i, p) in points.iter().enumerate() {
            let square = self.square(*p);
            self.squares.entry(square).or_default().push((run, i));
        }
    }

    /// The point of a run nearest `p` that goes the way of `d` or against it.
    fn nearest(&self, runs: &[Run], p: Pos2, d: Vec2) -> Option<(usize, usize)> {
        let across = (self.width / SQUARE) as i32;
        let (x, y) = self.square(p);
        let mut best: Option<(f32, usize, usize)> = None;
        for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
            let key = ((x + dx).rem_euclid(across), y + dy);
            for &(r, i) in self.squares.get(&key).into_iter().flatten() {
                let points = &runs[r].points;
                let far = water::way(self.width, p, points[i]).length();
                let same_way = d.normalized().dot(heading(points, i)).abs() > 0.9;
                if far <= TOGETHER && same_way && best.is_none_or(|b| (far, r, i) < b) {
                    best = Some((far, r, i));
                }
            }
        }
        best.map(|(_, r, i)| (r, i))
    }
}

/// Which way a line goes at one of its points.
fn heading(points: &[Pos2], i: usize) -> Vec2 {
    let before = points[i.saturating_sub(1)];
    let after = points[(i + 1).min(points.len() - 1)];
    (after - before).normalized()
}

/// Lays the lines one over another, the largest first: where one goes beside another that is
/// already there it adds to it, and leaves it on a switch where they part.
fn bundle(lines: &[(SeaPair, Arc<Vec<Pos2>>)], water: &Water) -> Net {
    let mut net = Net::default();
    let mut index = Index {
        width: water.width(),
        squares: HashMap::new(),
    };
    for (pair, line) in lines {
        let points = resampled(line, FINE);
        if points.len() < 2 {
            continue;
        }
        let mut on: Vec<Option<(usize, usize)>> = (0..points.len())
            .map(|i| index.nearest(&net.runs, points[i], heading(&points, i)))
            .collect();
        settle(&mut on);
        let born = net.runs.len();
        let mut parts = Vec::new();
        let mut i = 0;
        while i < on.len() {
            let start = i;
            let run = on[i].map(|o| o.0);
            while i < on.len() && on[i].map(|o| o.0) == run {
                i += 1;
            }
            match run {
                Some(run) => {
                    let at = || on[start..i].iter().flatten().map(|o| o.1);
                    let (from, to) = (at().min().unwrap_or(0), at().max().unwrap_or(0));
                    parts.push(Part { run, from, to });
                }
                None => {
                    let own = parted(&points, &on, start..i, &net.runs, water);
                    let mut along = vec![0.0];
                    for s in own.windows(2) {
                        along.push(along[along.len() - 1] + s[0].distance(s[1]));
                    }
                    parts.push(Part {
                        run: net.runs.len(),
                        from: 0,
                        to: own.len() - 1,
                    });
                    net.runs.push(Run {
                        values: vec![0.0; own.len()],
                        points: own,
                        along,
                    });
                }
            }
        }
        let mut done: HashSet<(usize, usize)> = HashSet::new();
        for p in &parts {
            for i in p.from..=p.to {
                if done.insert((p.run, i)) {
                    net.runs[p.run].values[i] += pair.value;
                }
            }
        }
        // Its own runs join the index only now: a line does not run beside itself.
        for run in born..net.runs.len() {
            index.add(run, &net.runs[run].points);
        }
        net.lines.push(Line { pair: *pair, parts });
    }
    net
}

/// Forgets the short changes: a few points beside another line are a crossing, and a few apart
/// between two stretches along the same one are a wobble.
fn settle(on: &mut [Option<(usize, usize)>]) {
    let spans = |on: &[Option<(usize, usize)>],
                 same: fn(&Option<(usize, usize)>) -> Option<usize>| {
        let mut out: Vec<std::ops::Range<usize>> = Vec::new();
        for i in 0..on.len() {
            match out.last_mut() {
                Some(s) if same(&on[i]) == same(&on[s.start]) => s.end = i + 1,
                _ => out.push(i..i + 1),
            }
        }
        out
    };
    let run = |o: &Option<(usize, usize)>| o.map(|o| o.0);
    for s in spans(on, run) {
        if on[s.start].is_none() && s.start > 0 && s.end < on.len() && s.len() < FEW {
            let (a, b) = (on[s.start - 1], on[s.end]);
            if a.map(|o| o.0) == b.map(|o| o.0) {
                on[s].fill(a);
            }
        }
    }
    for s in spans(on, run) {
        if s.len() < FEW {
            on[s].fill(None);
        }
    }
}

/// The points of a stretch of its own, joined to the lines it comes from and goes to.
fn parted(
    points: &[Pos2],
    on: &[Option<(usize, usize)>],
    own: std::ops::Range<usize>,
    runs: &[Run],
    water: &Water,
) -> Vec<Pos2> {
    // The last points of the other line before they part, brought beside `at`, and how many points
    // of its own a slanting way out may leave behind.
    let lead = |edge: usize, step: isize, room: usize| -> Option<(Vec<Pos2>, usize)> {
        let (run, i) = on.get(edge).copied().flatten()?;
        let other = &runs[run].points;
        let before = edge
            .checked_add_signed(-3 * step)
            .and_then(|e| on.get(e).copied().flatten())
            .filter(|o| o.0 == run)
            .map_or(i, |o| o.1);
        let mut tail: Vec<Pos2> = vec![other[i]];
        if before != i {
            let back = if before < i { -1 } else { 1 };
            tail.extend((1..=3).filter_map(|k| other.get(i.checked_add_signed(back * k)?)));
        }
        let near = points[edge];
        let tail: Vec<Pos2> = tail
            .iter()
            .map(|p| near + water::way(water.width(), near, *p))
            .collect();
        [10, 6, 3, 1, 0]
            .into_iter()
            .filter(|skip| *skip < room)
            .find(|skip| {
                let to = edge.checked_add_signed(step * (*skip as isize + 1));
                to.and_then(|to| points.get(to))
                    .is_some_and(|to| water.free(tail[0], *to))
            })
            .map(|skip| (tail, skip))
    };
    let room = (own.len() / 3).max(1);
    let first = own.start.checked_sub(1).and_then(|e| lead(e, 1, room));
    let last = lead(own.end, -1, room);
    let joined = |smooth: bool| {
        let mut out: Vec<Pos2> = Vec::new();
        let (mut from, mut to) = (own.start, own.end);
        if let Some((tail, skip)) = &first {
            out.extend(tail.iter().rev());
            from += skip;
        }
        if let Some((_, skip)) = &last {
            to -= skip;
        }
        out.extend(&points[from..to.max(from + 1)]);
        if let Some((tail, _)) = &last {
            out.extend(tail);
        }
        if smooth {
            out = water.rounded(out);
        }
        resampled(&straightened(&out), FINE)
    };
    [true, false]
        .into_iter()
        .map(joined)
        .find(|l| l.len() > 1 && water.over_land(l) == 0)
        .unwrap_or_else(|| {
            let mut alone = points[own.clone()].to_vec();
            if alone.len() < 2 {
                alone.push(alone[0]);
            }
            alone
        })
}

/// The same line without the points that lie on the way from one to the next.
fn straightened(line: &[Pos2]) -> Vec<Pos2> {
    let mut out: Vec<Pos2> = Vec::with_capacity(line.len());
    for (i, &p) in line.iter().enumerate() {
        if let (Some(&a), Some(&b)) = (out.last(), line.get(i + 1)) {
            let (u, v) = ((p - a).normalized(), (b - p).normalized());
            if (u.x * v.y - u.y * v.x).abs() < 1e-3 && u.dot(v) > 0.0 {
                continue;
            }
        }
        out.push(p);
    }
    out
}

/// What the thread is asked for: the pairs, and the day, for the canals open on it.
#[derive(Clone, Debug, PartialEq)]
struct Asked {
    wanted: Vec<Wanted>,
    open: Vec<&'static str>,
}

/// All the lines, and those of the whole world in view.
#[derive(Clone, Debug, Default)]
struct Drawn {
    near: Net,
    far: Net,
}

/// The ways found so far, by the two nodes they join, the lesser first.
#[derive(Default)]
struct Known {
    water: Option<(Vec<&'static str>, Water)>,
    lines: HashMap<[u32; 2], Option<Arc<Vec<Pos2>>>>,
}

impl Known {
    fn draw(&mut self, layer: &Arc<SeaLayer>, meta: &MapMeta, asked: &Asked) -> Drawn {
        if self.water.as_ref().is_none_or(|w| w.0 != asked.open) {
            self.lines.clear();
            let water = Water::new(Arc::clone(layer), meta, &asked.open);
            self.water = Some((asked.open.clone(), water));
        }
        let Some((_, water)) = &self.water else {
            return Drawn::default();
        };
        let ends: Vec<Option<[u32; 2]>> = asked
            .wanted
            .iter()
            .map(|w| {
                let [a, b] = &w.ports;
                let node = |ports: &Vec<Pos2>| ports.iter().find_map(|p| water.port(*p));
                let (a, b) = (node(a)?, node(b)?);
                (a != b).then_some([a.min(b), a.max(b)])
            })
            .collect();
        let mut new: HashMap<u32, Vec<u32>> = HashMap::new();
        for [a, b] in ends.iter().flatten() {
            if !self.lines.contains_key(&[*a, *b]) {
                new.entry(*a).or_default().push(*b);
            }
        }
        for (a, to) in new {
            for (b, way) in to.iter().zip(water.ways(a, &to)) {
                let line = way.map(|(_, way)| water.line(&way));
                let line = line.filter(|l| {
                    let wrong = water.over_land(l);
                    if wrong > 0 {
                        let (a, b) = (l[0], l[l.len() - 1]);
                        eprintln!(
                            "between-frontiers: sea routes: from {a:?} to {b:?}, {wrong} texels over land: not drawn"
                        );
                    }
                    wrong == 0
                });
                self.lines.insert([a, *b], line.map(Arc::new));
            }
        }
        let lines: Vec<(SeaPair, Arc<Vec<Pos2>>)> = asked
            .wanted
            .iter()
            .zip(&ends)
            .filter_map(|(w, ends)| Some((w.pair, self.lines.get(&(*ends)?)?.clone()?)))
            .collect();
        Drawn {
            far: bundle(&lines[..lines.len().min(AFAR)], water),
            near: bundle(&lines, water),
        }
    }
}

/// The zones that alone cut the trade of a pair, as they are lit on the map.
struct Cutting {
    pair: [usize; 2],
    /// The borders and the day's month they were worked out for.
    owners: usize,
    month: String,
    zones: BTreeSet<u16>,
    lit: Vec<(TextureHandle, Rect)>,
}

/// The routes of the lens, as they stand.
pub struct TradeRoutes {
    /// Leaves them out, to measure what they cost.
    pub hidden: bool,
    ask: Sender<Asked>,
    answer: Receiver<Drawn>,
    asked: Option<Asked>,
    waiting: usize,
    drawn: Drawn,
    /// The trade and the closed pairs last seen, and how many borders had changed.
    seen: Option<(Arc<TradeView>, Arc<Vec<(u16, u16)>>, usize, bool)>,
    chosen: Vec<SeaPair>,
    year: Option<i32>,
    tile: Option<TextureHandle>,
    cutting: Option<Cutting>,
}

impl TradeRoutes {
    /// Starts the thread that looks for the ways; it ends with this.
    pub fn new(layer: Arc<SeaLayer>, meta: MapMeta, ctx: egui::Context) -> Self {
        let (ask, asked) = channel::<Asked>();
        let (done, answer) = channel();
        let looked = std::thread::Builder::new()
            .name("sea-routes".into())
            .spawn(move || {
                let mut known = Known::default();
                while let Ok(asked) = asked.recv() {
                    if done.send(known.draw(&layer, &meta, &asked)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
        if let Err(e) = looked {
            eprintln!("between-frontiers: sea routes: {e}");
        }
        Self {
            hidden: false,
            ask,
            answer,
            asked: None,
            waiting: 0,
            drawn: Drawn::default(),
            seen: None,
            chosen: Vec::new(),
            year: None,
            tile: None,
            cutting: None,
        }
    }

    /// The year the figures are of.
    pub fn year(&self) -> Option<i32> {
        self.year
    }

    /// The zones that alone cut the trade of `pair`, and their light over the map.
    pub fn cutting(
        &mut self,
        ctx: &egui::Context,
        world: &World,
        layer: &SeaLayer,
        pair: [usize; 2],
        date: &str,
    ) -> (&BTreeSet<u16>, &[(TextureHandle, Rect)]) {
        let month = date.get(..7).unwrap_or(date);
        self.cutting
            .take_if(|c| c.pair != pair || c.owners != world.owners_seen || c.month != month);
        let c = self.cutting.get_or_insert_with(|| {
            let zones = cutting(world, &layer.graph, pair, date);
            let colour = bf_ui_kit::palette::sea::LIT_CHOSEN;
            Cutting {
                pair,
                owners: world.owners_seen,
                month: month.to_owned(),
                lit: layer.lit(ctx, "sea-cutting", &zones, colour),
                zones,
            }
        });
        (&c.zones, &c.lit)
    }

    /// Whether what was asked for last is not in yet (tests).
    pub fn waiting(&self) -> bool {
        self.waiting > 0
    }

    /// The pairs with a line (tests).
    pub fn pairs(&self) -> Vec<SeaPair> {
        self.drawn.near.lines.iter().map(|l| l.pair).collect()
    }

    /// Each stretch of the lines near by, with its length in texels and what goes along it (tests).
    pub fn stretches(&self) -> Vec<(f32, f64)> {
        let runs = self.drawn.near.runs.iter();
        runs.flat_map(|r| {
            let long = r.along.windows(2).map(|w| w[1] - w[0]);
            long.zip(r.values.iter().copied())
        })
        .collect()
    }

    /// Takes what the thread has done, and asks again when the trade, the closed pairs or the
    /// borders have changed.
    pub fn follow(
        &mut self,
        world: &World,
        cities: &Cities,
        layer: &SeaLayer,
        trade: Option<&Arc<TradeView>>,
        closed: &Arc<Vec<(u16, u16)>>,
        date: &str,
    ) {
        while let Ok(drawn) = self.answer.try_recv() {
            self.drawn = drawn;
            self.waiting = self.waiting.saturating_sub(1);
        }
        let Some(trade) = trade else {
            self.seen = None;
            self.asked = None;
            self.drawn = Drawn::default();
            return;
        };
        let figures = world.live_states.is_some();
        if self.seen.as_ref().is_some_and(|(t, c, owners, had)| {
            Arc::ptr_eq(t, trade)
                && Arc::ptr_eq(c, closed)
                && *owners == world.owners_seen
                && *had == figures
        }) {
            return;
        }
        self.seen = Some((
            Arc::clone(trade),
            Arc::clone(closed),
            world.owners_seen,
            figures,
        ));
        // Another campaign, or a leap in this one, starts from nothing.
        if self.year.is_none_or(|y| !(y..=y + 1).contains(&trade.year)) {
            self.chosen.clear();
        }
        let before = self.chosen.iter().map(|p| p.countries).collect();
        self.chosen = choose(&trade.by_sea, trade.all_by_sea, &before);
        if self.year != Some(trade.year) {
            self.year = Some(trade.year);
            let sum: f64 = self.chosen.iter().map(|p| p.value).sum();
            eprintln!(
                "between-frontiers: sea routes of {}: {} lines, {:.0} % of the trade by sea",
                trade.year,
                self.chosen.len(),
                sum / trade.all_by_sea.max(f64::MIN_POSITIVE) * 100.0
            );
        }
        let wanted = self
            .chosen
            .iter()
            .filter(|p| {
                let [a, b] = p.countries.map(|c| c as u16);
                closed.binary_search(&(a, b)).is_err()
            })
            .map(|p| Wanted {
                pair: *p,
                ports: p.countries.map(|c| ports(world, cities, &layer.graph, c)),
            })
            .collect();
        let asked = Asked {
            wanted,
            open: water::open_on(layer, date),
        };
        if self.asked.as_ref() != Some(&asked) && self.ask.send(asked.clone()).is_ok() {
            self.waiting += 1;
            self.asked = Some(asked);
        }
    }

    /// The lines at this distance: fewer with the whole world in view.
    fn net(&self, sight: Rect, width: f32) -> &Net {
        if sight.width() >= width * 0.8 {
            &self.drawn.far
        } else {
            &self.drawn.near
        }
    }

    /// The pairs whose lines pass under `at` (texels), the largest first.
    pub fn under(&self, at: Pos2, camera: &Camera, rect: Rect, width: f32) -> Vec<SeaPair> {
        if self.hidden {
            return Vec::new();
        }
        let net = self.net(camera.sight(rect), width);
        let near = NEAR / camera.zoom;
        let mut best: Option<(f32, usize, usize)> = None;
        for (r, run) in net.runs.iter().enumerate() {
            for (i, s) in run.points.windows(2).enumerate() {
                let a = at + water::way(width, at, s[0]);
                let way = s[1] - s[0];
                let part = ((at - a).dot(way) / way.length_sq().max(f32::EPSILON)).clamp(0.0, 1.0);
                let far = at.distance(a + way * part);
                if far <= near && best.is_none_or(|b| far < b.0) {
                    best = Some((far, r, i));
                }
            }
        }
        let Some((_, r, i)) = best else {
            return Vec::new();
        };
        net.lines
            .iter()
            .filter(|l| {
                l.parts
                    .iter()
                    .any(|p| p.run == r && p.from <= i + 1 && p.to >= i)
            })
            .map(|l| l.pair)
            .collect()
    }

    /// Draws the lines, the one of `lit` in another colour over the rest.
    pub fn paint(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        camera: &Camera,
        width: f32,
        lit: Option<[usize; 2]>,
    ) {
        if self.hidden {
            return;
        }
        let tile = self.tile.get_or_insert_with(|| {
            painter
                .ctx()
                .load_texture("sea-route", tile(), TextureOptions::LINEAR_REPEAT)
        });
        let mut mesh = Mesh::with_texture(tile.id());
        let sight = camera.sight(rect);
        let net = self.net(sight, width);
        let view = View {
            camera,
            rect,
            sight: sight.expand(16.0 / camera.zoom),
            width,
        };
        // The largest pairs come first in the list and last on the map.
        for run in net.runs.iter().rev() {
            let mut from = 0;
            for i in 1..=run.points.len() {
                let step = |i: usize| step(run.values[i]);
                if i == run.points.len() || step(i) != step(from) {
                    let to = i.min(run.points.len() - 1);
                    view.lay(&mut mesh, run, from..=to, step(from), Color32::WHITE);
                    from = i;
                }
            }
        }
        let line = lit.and_then(|lit| net.lines.iter().find(|l| l.pair.countries == lit));
        for p in line.iter().flat_map(|l| &l.parts) {
            let run = &net.runs[p.run];
            let thick = step(run.values[(p.from + p.to) / 2]);
            let colour = bf_ui_kit::palette::sea::TRADE_LIT;
            view.lay(&mut mesh, run, p.from..=p.to, thick, colour);
        }
        if !mesh.is_empty() {
            painter.add(Shape::mesh(mesh));
        }
    }
}

fn step(value: f64) -> usize {
    STEPS.iter().filter(|s| value >= **s).count()
}

/// The zones that, closed alone, cut the trade between two countries: from the ports of one no
/// way is left to those of the other. The same question the blockade asks (`war::sea`).
pub fn cutting(world: &World, graph: &SeaGraph, pair: [usize; 2], date: &str) -> BTreeSet<u16> {
    let zones = |country: usize| -> Vec<u16> {
        let Some(c) = world.countries.get(country) else {
            return Vec::new();
        };
        let of = |states: &[usize]| -> Vec<u16> {
            let mut out: Vec<u16> = states
                .iter()
                .filter_map(|&s| world.states.get(s))
                .flat_map(|s| graph.ports_of(s.def.id).iter().map(|(z, _)| *z))
                .collect();
            out.sort_unstable();
            out.dedup();
            out
        };
        let home = of(&c.states);
        if home.is_empty() {
            of(&c.colonial_states)
        } else {
            home
        }
    };
    let [a, b] = pair.map(zones);
    let o = RouteOptions::open(date);
    let joined = |blocked: &BTreeSet<u16>| {
        let (far, _) = graph.reach(&a, blocked, &o);
        b.iter().any(|z| far[usize::from(*z)] != u32::MAX)
    };
    if !joined(&BTreeSet::new()) {
        return BTreeSet::new();
    }
    graph
        .file
        .zones
        .iter()
        .filter(|z| z.ice != Ice::Permanent)
        .map(|z| z.id)
        .filter(|z| !joined(&BTreeSet::from([*z])))
        .collect()
}

/// A light dash with a dark edge, and a gap: neither a border, nor a river, nor a railway.
fn tile() -> ColorImage {
    use bf_ui_kit::palette::sea::{TRADE, TRADE_EDGE};
    let long = DASH[0] + DASH[1];
    let [w, h] = [(long * PIXELS) as usize, 16];
    let pixels = (0..w * h)
        .map(|i| {
            let x = ((i % w) as f32 + 0.5) / PIXELS;
            // Across, the line takes the middle half of the strip.
            let y = (((i / w) as f32 + 0.5) / h as f32 - 0.5).abs() * 4.0;
            let along = (x - long / 2.0).abs() - DASH[0] / 2.0;
            let soft = |v: f32| v.clamp(0.0, 1.0);
            let edge = soft(1.0 - along) * soft((1.7 - y) / 0.4);
            let core = soft(0.5 - along * 2.0) * soft((1.0 - y) / 0.3 + 0.5);
            TRADE_EDGE
                .gamma_multiply(edge)
                .blend(TRADE.gamma_multiply(core))
        })
        .collect();
    ColorImage::new([w, h], pixels)
}

struct View<'a> {
    camera: &'a Camera,
    rect: Rect,
    /// What may show, in texels.
    sight: Rect,
    width: f32,
}

impl View<'_> {
    /// Lays part of a run, on both sides of the edge of the map when it goes over it.
    fn lay(
        &self,
        mesh: &mut Mesh,
        run: &Run,
        part: std::ops::RangeInclusive<usize>,
        thick: usize,
        colour: Color32,
    ) {
        let (points, along) = (&run.points[part.clone()], &run.along[part]);
        for copy in -1..=1 {
            let by = copy as f32 * self.width;
            // Drawn since the last break: the place on the screen and how far along the line.
            let mut strip: Vec<(Pos2, f32)> = Vec::new();
            for (s, a) in points.windows(2).zip(along.windows(2)) {
                let ends = [s[0], s[1]].map(|p| Pos2::new(p.x + by, p.y));
                let Some([from, to]) = within(ends, self.width) else {
                    finish(mesh, &mut strip, thick, colour);
                    continue;
                };
                if !self.sight.intersects(Rect::from_two_pos(ends[0], ends[1])) {
                    finish(mesh, &mut strip, thick, colour);
                    continue;
                }
                let put = |part: f32| {
                    let at = self
                        .camera
                        .to_screen(self.rect, ends[0].lerp(ends[1], part));
                    let along = a[0] + (a[1] - a[0]) * part;
                    (at, along * self.camera.zoom / (DASH[0] + DASH[1]))
                };
                if strip.is_empty() {
                    strip.push(put(from));
                }
                // From afar the points are closer than the eye needs.
                let next = put(to);
                let last = strip[strip.len() - 1].0;
                if last.distance(next.0) >= 3.0 || to < 1.0 {
                    strip.push(next);
                }
            }
            finish(mesh, &mut strip, thick, colour);
        }
    }
}

/// The part of a stretch that lies on the map, from 0 to 1 along it.
fn within(ends: [Pos2; 2], width: f32) -> Option<[f32; 2]> {
    let (a, b) = (ends[0].x, ends[1].x);
    let inside = |x: f32| (0.0..=width).contains(&x);
    let at = |x: f32| ((x - a) / (b - a)).clamp(0.0, 1.0);
    match (inside(a), inside(b)) {
        (true, true) => Some([0.0, 1.0]),
        (true, false) => Some([0.0, at(if b < 0.0 { 0.0 } else { width })]),
        (false, true) => Some([at(if a < 0.0 { 0.0 } else { width }), 1.0]),
        (false, false) => None,
    }
}

/// Lays a strip on the mesh, two corners at each point, and empties it.
fn finish(mesh: &mut Mesh, strip: &mut Vec<(Pos2, f32)>, thick: usize, colour: Color32) {
    // The line is the middle half of the strip: the rest is its edge.
    let half = THICK[thick.min(THICK.len() - 1)];
    for i in 0..if strip.len() < 2 { 0 } else { strip.len() } {
        let (at, along) = strip[i];
        let before = strip[i.saturating_sub(1)].0;
        let after = strip[(i + 1).min(strip.len() - 1)].0;
        let side = (after - before).normalized().rot90() * half;
        let first = mesh.vertices.len() as u32;
        for (pos, v) in [(at - side, 0.0), (at + side, 1.0)] {
            mesh.vertices.push(Vertex {
                pos,
                uv: Pos2::new(along, v),
                color: colour,
            });
        }
        if i > 0 {
            mesh.add_triangle(first - 2, first - 1, first);
            mesh.add_triangle(first - 1, first, first + 1);
        }
    }
    strip.clear();
}

#[cfg(test)]
mod tests {
    use super::super::water::tests::{meta, water};
    use super::*;

    fn pair(a: usize, b: usize, value: f64) -> SeaPair {
        SeaPair {
            countries: [a, b],
            value,
        }
    }

    fn countries(pairs: &[SeaPair]) -> Vec<[usize; 2]> {
        pairs.iter().map(|p| p.countries).collect()
    }

    #[test]
    fn a_pair_without_trade_has_no_line_and_the_order_does_not_matter() {
        let mut pairs = vec![
            pair(0, 1, 50.0),
            pair(0, 2, 0.0),
            pair(1, 2, 20.0),
            pair(2, 3, 20.0),
            pair(3, 4, 10.0),
        ];
        let chosen = choose(&pairs, 100.0, &BTreeSet::new());
        // The three first come to 90 % of it; the two first, to 70.
        assert_eq!(countries(&chosen), [[0, 1], [1, 2], [2, 3]]);
        pairs.reverse();
        assert_eq!(choose(&pairs, 100.0, &BTreeSet::new()), chosen);
        let many: Vec<_> = (1..100).map(|i| pair(0, i, 1.0)).collect();
        assert_eq!(choose(&many, 99.0, &BTreeSet::new()).len(), MOST);
    }

    #[test]
    fn a_line_leaves_only_well_below_the_one_that_takes_its_place() {
        let mut pairs: Vec<_> = (1..MOST).map(|i| pair(0, i, 100.0)).collect();
        pairs.extend([pair(1, 2, 10.0), pair(1, 3, 9.5)]);
        let before = BTreeSet::from([[1, 3]]);
        let last = |p: &[SeaPair]| p[p.len() - 1].countries;
        assert_eq!(last(&choose(&pairs, 1e6, &BTreeSet::new())), [1, 2]);
        assert_eq!(last(&choose(&pairs, 1e6, &before)), [1, 3]);
        pairs[MOST].value = 8.9;
        assert_eq!(last(&choose(&pairs, 1e6, &before)), [1, 2]);
    }

    #[test]
    fn a_line_over_the_edge_of_the_map_is_cut_at_it() {
        let ends = [Pos2::new(-10.0, 5.0), Pos2::new(30.0, 5.0)];
        assert_eq!(within(ends, 100.0), Some([0.25, 1.0]));
        let ends = [Pos2::new(90.0, 5.0), Pos2::new(110.0, 7.0)];
        assert_eq!(within(ends, 100.0), Some([0.0, 0.5]));
        assert_eq!(within(ends.map(|p| p + Vec2::new(50.0, 0.0)), 100.0), None);
    }

    #[test]
    fn a_stretch_in_common_is_one_line_of_the_sum() {
        let meta = meta();
        let water = water(&meta, "");
        let at = |lon: f64, lat: f64| {
            let p = Pos2::from(crate::world::project(&meta, lon, lat).unwrap());
            water.port(p).unwrap()
        };
        // From London to New York, to Buenos Aires, to Bombay and to Sydney.
        let to = [
            at(-73.9, 40.45),
            at(-57.5, -34.8),
            at(72.6, 18.9),
            at(151.4, -33.9),
        ];
        let from = at(0.9, 51.5);
        let lines: Vec<(SeaPair, Arc<Vec<Pos2>>)> = water
            .ways(from, &to)
            .into_iter()
            .enumerate()
            .map(|(i, way)| {
                let line = water.line(&way.unwrap().1);
                (pair(0, i + 1, 8.0 / f64::from(1 << i)), Arc::new(line))
            })
            .collect();
        let net = bundle(&lines, &water);
        for (i, run) in net.runs.iter().enumerate() {
            assert_eq!(water.over_land(&run.points), 0, "run {i}");
            let corner = water.sharpest(&run.points, 12);
            println!("run {i}: {} points, {corner:.1}°", run.points.len());
            assert!(corner <= 10.0, "run {i}: {corner}");
        }
        // All four go through the Strait of Dover, as one.
        let on = |lon: f64, lat: f64| -> Vec<(f32, f64)> {
            let at = Pos2::from(crate::world::project(&meta, lon, lat).unwrap());
            let mut out = Vec::new();
            for r in &net.runs {
                let far = |i: &usize| r.points[*i].distance(at);
                let near = (0..r.points.len()).min_by(|a, b| far(a).total_cmp(&far(b)));
                out.extend(
                    near.filter(|i| far(i) < 40.0)
                        .map(|i| (r.points[i].y, r.values[i])),
                );
            }
            out
        };
        let dover: Vec<f64> = on(1.4, 50.95).iter().map(|p| p.1).collect();
        assert_eq!(dover, [15.0]);
        // Down the Channel the one to New York leaves the others, which go round Brittany: two
        // lines there are two ways, with clear water between them.
        let channel = on(-2.0, 49.9);
        println!("down the Channel: {channel:?}");
        assert_eq!(channel.iter().map(|p| p.1).sum::<f64>(), 15.0);
        for two in channel.windows(2) {
            assert!((two[0].0 - two[1].0).abs() > TOGETHER, "{channel:?}");
        }
        // What each pair goes along is one way from end to end.
        for (line, (_, own)) in net.lines.iter().zip(&lines) {
            let long = |p: &Part| net.runs[p.run].along[p.to] - net.runs[p.run].along[p.from];
            let along: f32 = line.parts.iter().map(long).sum();
            let own: f32 = own.windows(2).map(|s| s[0].distance(s[1])).sum();
            assert!((along / own - 1.0).abs() < 0.02, "{along} against {own}");
        }
    }

    #[test]
    fn the_dash_has_a_clear_gap_and_clear_sides() {
        let tile = tile();
        let [w, h] = tile.size;
        assert!((0..w).all(|x| tile[(x, 0)].a() < 60 && tile[(x, h - 1)].a() < 60));
        assert_eq!(tile[(0, h / 2)].a(), 0);
        assert!(tile[(w / 2, h / 2)].r() > 180);
    }
}
