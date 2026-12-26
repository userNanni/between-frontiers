//! The sea routes of the trade between countries, on the sea lens: a line from port to port for
//! each of the pairs that trade most by sea, and one line of their sum where they go together. The
//! value of a pair is the simulation's; the course is an illustration (`water`), and so is the
//! port, the greatest port city of each country (docs/map-pipeline.pt-BR.md, "Rotas do comércio").
//!
//! The ways are looked for in a thread of their own, never in a frame, and kept.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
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
const STEPS: [f64; 3] = [5.8e9, 1.0e10, 1.6e10];
/// How thick each step is drawn, in points.
const THICK: [f32; 4] = [1.4, 2.2, 3.4, 5.0];
/// Two lines closer than this that go the same way are one, in texels.
const TOGETHER: f32 = 6.0;
/// And a line leaves the one it goes along only when it is this far from it, in texels.
const APART: f32 = 12.0;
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
    ports: [Vec<Vec<Pos2>>; 2],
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
fn ports(world: &World, cities: &Cities, graph: &SeaGraph, country: usize) -> Vec<Vec<Pos2>> {
    let Some(c) = world.countries.get(country) else {
        return Vec::new();
    };
    let mut towns: Vec<(f64, &[Pos2])> = c
        .states
        .iter()
        .filter_map(|&s| cities.port(s, world))
        .collect();
    towns.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1[0].x.total_cmp(&b.1[0].x)));
    let mut out: Vec<Vec<Pos2>> = towns.into_iter().map(|(_, way)| way.to_vec()).collect();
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
                .min_by(|a, b| a.distance(capital).total_cmp(&b.distance(capital)))
                .map(|at| vec![at]),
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
    ends: Ends,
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

    /// The runs near `p` that go the way of `d` or against it: how far each is, and by which point.
    fn near(&self, runs: &[Run], p: Pos2, d: Vec2) -> Near {
        let across = (self.width / SQUARE) as i32;
        let (x, y) = self.square(p);
        let mut best = Near::new();
        for (dx, dy) in (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy))) {
            let key = ((x + dx).rem_euclid(across), y + dy);
            for &(r, i) in self.squares.get(&key).into_iter().flatten() {
                let points = &runs[r].points;
                let far = water::way(self.width, p, points[i]).length();
                let same_way = d.normalized().dot(heading(points, i)).abs() > 0.9;
                if far <= APART && same_way && best.get(&r).is_none_or(|b| (far, i) < *b) {
                    best.insert(r, (far, i));
                }
            }
        }
        best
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
        let near: Vec<Near> = (0..points.len())
            .map(|i| {
                let mut near = index.near(&net.runs, points[i], heading(&points, i));
                // On the other side of an island it is another way.
                near.retain(|run, n| {
                    let way = water::way(index.width, points[i], net.runs[*run].points[n.1]);
                    water.free(points[i], points[i] + way)
                });
                near
            })
            .collect();
        let on = settle(&near);
        let born = net.runs.len();
        // Where it comes to each run and where it leaves it. A run of its own says where on the
        // others it starts and ends.
        let mut joined: Option<(usize, usize)> = None;
        let mut legs: Vec<(usize, usize, usize)> = Vec::new();
        let mut i = 0;
        while i < on.len() {
            let start = i;
            let run = on[i].map(|o| o.0);
            while i < on.len() && on[i].map(|o| o.0) == run {
                i += 1;
            }
            if let (Some((run, from)), Some((_, to))) = (on[start], on[i - 1]) {
                if let Some((_, from)) = joined.take().filter(|j| j.0 == run) {
                    legs.push((run, from, to));
                } else if let Some(last) = legs.last_mut() {
                    let (out, into) = change(index.width, &net.runs, *last, (run, from, to));
                    last.2 = out;
                    legs.push((run, into, to));
                } else {
                    legs.push((run, from, to));
                }
                continue;
            }
            let (own, ends) = parted(&points, &on, start..i, &net.runs, water);
            let mut along = vec![0.0];
            for s in own.windows(2) {
                along.push(along[along.len() - 1] + s[0].distance(s[1]));
            }
            if let (Some(last), Some((run, at))) = (legs.last_mut(), ends[0])
                && last.0 == run
            {
                last.2 = at;
            }
            joined = ends[1];
            legs.push((net.runs.len(), 0, own.len() - 1));
            net.runs.push(Run {
                values: vec![0.0; own.len()],
                points: own,
                along,
                ends,
            });
        }
        let parts: Vec<Part> = legs
            .iter()
            .map(|&(run, a, b)| Part {
                run,
                from: a.min(b),
                to: a.max(b),
            })
            .collect();
        let mut done: HashSet<(usize, usize)> = HashSet::new();
        for p in &parts {
            let values = &mut net.runs[p.run].values;
            for (i, value) in values.iter_mut().enumerate().take(p.to + 1).skip(p.from) {
                if done.insert((p.run, i)) {
                    *value += pair.value;
                }
            }
        }
        // Its own runs join the index only now: a line does not run beside itself.
        for (i, run) in net.runs.iter().enumerate().skip(born) {
            index.add(i, &run.points);
        }
        net.lines.push(Line { pair: *pair, parts });
    }
    net
}

/// The runs near a point: how far each is, and by which of its points.
type Near = BTreeMap<usize, (f32, usize)>;

/// Which run a line goes along at each of its points, and where on it. Of those beside it, the one
/// that goes with it the farthest, and that one to its end: a line that took the nearest at each
/// point would go from one to another and back all the way down a channel. A few points beside a
/// run are a crossing, but at a port. Between two stretches beside runs, a stretch never `APART` from them, or of
/// a few points, is not a line of its own.
fn settle(near: &[Near]) -> Vec<Option<(usize, usize)>> {
    // The last point beside a run, going on along it from a point.
    let end = |run: usize, from: usize| {
        let mut last = from;
        for (i, n) in near.iter().enumerate().skip(from) {
            match n.get(&run) {
                Some(n) if n.0 <= TOGETHER => last = i,
                None if i - last >= FEW => break,
                _ => {}
            }
        }
        last + 1
    };
    let mut out = vec![None; near.len()];
    let mut i = 0;
    while i < near.len() {
        let best = near[i]
            .iter()
            .filter(|(_, n)| n.0 <= TOGETHER)
            .map(|(&run, _)| (end(run, i), std::cmp::Reverse(run)))
            .max();
        let Some((to, std::cmp::Reverse(run))) =
            best.filter(|b| b.0 - i >= FEW || i == 0 || b.0 == near.len())
        else {
            i += 1;
            continue;
        };
        let mut at = None;
        for k in i..to {
            at = near[k].get(&run).map(|n| n.1).or(at);
            out[k] = at.map(|at| (run, at));
        }
        i = to;
    }
    let mut i = 0;
    while i < out.len() {
        let start = i;
        while i < out.len() && out[i].is_none() {
            i += 1;
        }
        if start > 0
            && i < out.len()
            && let (Some(before), Some(after)) = (out[start - 1], out[i])
        {
            // Along the one before as long as it is near, then along the next.
            let along = |run: usize, k: usize| near[k].get(&run).map(|n| (run, n.1));
            let few = i - start < FEW;
            let turn = (start..i)
                .find(|&k| along(before.0, k).is_none())
                .unwrap_or(i);
            if few || (turn..i).all(|k| along(after.0, k).is_some()) {
                let mut last = before;
                for (k, place) in out.iter_mut().enumerate().take(i).skip(start) {
                    if k < turn {
                        last = along(before.0, k).unwrap_or(last);
                    } else if let Some(at) = along(after.0, k) {
                        last = at;
                    }
                    *place = Some(last);
                }
            }
        }
        i = i.max(start + 1);
    }
    out
}

/// Where a line leaves a run and where it comes to the next, each leg being the run, where it
/// comes to it and where it leaves it: at the point where one starts from the other, if it does.
fn change(
    width: f32,
    runs: &[Run],
    last: (usize, usize, usize),
    next: (usize, usize, usize),
) -> (usize, usize) {
    let end = |run: usize, k: usize| {
        if k == 0 {
            0
        } else {
            runs[run].points.len() - 1
        }
    };
    let from = |a: usize, b: usize| {
        (0..2).find_map(|k| {
            let (on, at) = runs[a].ends[k]?;
            (on == b).then(|| (end(a, k), at))
        })
    };
    let found = match (from(next.0, last.0), from(last.0, next.0)) {
        (Some((into, out)), _) | (None, Some((out, into))) => Some((out, into)),
        _ => None,
    };
    // Not if it had to turn back for it.
    let onward = |a: usize, b: usize, to: usize, from: usize| (b >= a) == (to >= from);
    found
        .filter(|&(out, into)| {
            onward(last.1, last.2, out, last.1) && onward(next.1, next.2, next.2, into)
        })
        .unwrap_or_else(|| {
            // Neither starts from the other: each goes on along its run for as long as that brings
            // it closer to the other, so that no points between the two are left out of the sum.
            let nearer = |run: usize, (from, to): (usize, usize), onto: Pos2| {
                let points = &runs[run].points;
                let far = |k: usize| water::way(width, points[k], onto).length();
                let step = if to >= from { 1 } else { -1 };
                let mut at = to;
                while let Some(k) = at.checked_add_signed(step).filter(|k| *k < points.len())
                    && far(k) < far(at)
                {
                    at = k;
                }
                at
            };
            let into = nearer(next.0, (next.2, next.1), runs[last.0].points[last.2]);
            let out = nearer(last.0, (last.1, last.2), runs[next.0].points[into]);
            (out, into)
        })
}

/// Where the two ends of a run lie on others: the run and the point.
type Ends = [Option<(usize, usize)>; 2];

/// The points of a stretch of its own, joined to the lines it comes from and goes to, and where.
fn parted(
    points: &[Pos2],
    on: &[Option<(usize, usize)>],
    own: std::ops::Range<usize>,
    runs: &[Run],
    water: &Water,
) -> (Vec<Pos2>, Ends) {
    // The last points of the other line before they part, brought beside `at`, how many points of
    // its own a slanting way out may leave behind, and where on the other line it starts: the
    // longest slant that keeps to the water, from a little earlier if there is none from the end.
    let lead = |edge: usize, step: isize, room: usize, most: usize| {
        let (run, _) = on.get(edge).copied().flatten()?;
        let other = &runs[run].points;
        let beside = |back: isize| {
            let at = edge.checked_add_signed(-back * step)?;
            on.get(at).copied().flatten().filter(|o| o.0 == run)
        };
        let near = points[edge];
        [0, 6, 12, 20].into_iter().find_map(|back| {
            let (_, i) = beside(back)?;
            let mut tail: Vec<Pos2> = vec![other[i]];
            // No farther back than the line itself goes along it.
            let start = (1..=8)
                .rev()
                .find_map(|k| beside(back + k))
                .map_or(i, |o| o.1);
            let start = start.clamp(i.saturating_sub(8), i + 8);
            if start < i {
                tail.extend(other[start..i].iter().rev());
            } else {
                tail.extend(&other[i + 1..=start]);
            }
            let tail: Vec<Pos2> = tail
                .iter()
                .map(|p| near + water::way(water.width(), near, *p))
                .collect();
            [30, 20, 14, 10, 6, 3, 1, 0]
                .into_iter()
                .filter(|skip| *skip < room && *skip <= most)
                .find(|skip| {
                    let to = edge.checked_add_signed(step * (*skip as isize + 1));
                    to.and_then(|to| points.get(to))
                        .is_some_and(|to| water.free(tail[0], *to))
                })
                .map(|skip| (tail, skip, (run, i, start)))
        })
    };
    // Two slants share the stretch.
    let both = own.start > 0 && own.end < on.len();
    let room = (own.len() * 2 / if both { 5 } else { 3 }).max(1);
    let joined = |most: usize, smooth: bool| {
        let first = own
            .start
            .checked_sub(1)
            .and_then(|e| lead(e, 1, room, most));
        let last = lead(own.end, -1, room, most);
        let mut out: Vec<Pos2> = Vec::new();
        let (mut from, mut to) = (own.start, own.end);
        if let Some((tail, skip, _)) = &first {
            out.extend(tail.iter().rev());
            from += skip;
        }
        if let Some((_, skip, _)) = &last {
            to -= skip;
        }
        out.extend(&points[from..to.max(from + 1)]);
        if let Some((tail, _, _)) = &last {
            out.extend(tail);
        }
        // Rounded by its long sides: a corner between points close together is hardly cut.
        out = straightened(&out);
        if smooth {
            out = straightened(&water.rounded(out));
        }
        out = resampled(&out, FINE);
        let ends = [first.map(|l| l.2), last.map(|l| l.2)];
        let start = ends[0].map(|e| part_from(&mut out, runs, e, water.width()));
        out.reverse();
        let end = ends[1].map(|e| part_from(&mut out, runs, e, water.width()));
        out.reverse();
        (out, [start, end])
    };
    [30, 10, 3, 0]
        .into_iter()
        .flat_map(|most| [(most, true), (most, false)])
        .map(|(most, smooth)| joined(most, smooth))
        .find(|(l, _)| l.len() > 1 && water.over_land(l) == 0)
        .unwrap_or_else(|| {
            let mut alone = points[own.clone()].to_vec();
            if alone.len() < 2 {
                alone.push(alone[0]);
            }
            (alone, [None, None])
        })
}

/// Drops the first points of a line that lie on the run it leaves, which it does somewhere between
/// two of its points, `near` the line's own way and `far` from it: says where it does.
fn part_from(
    line: &mut Vec<Pos2>,
    runs: &[Run],
    (run, near, far): (usize, usize, usize),
    width: f32,
) -> (usize, usize) {
    let other = &runs[run].points;
    let off = |p: Pos2| {
        (near.min(far)..=near.max(far))
            .map(|k| {
                let to = water::way(width, p, other[k]);
                let across = to - heading(other, k) * to.dot(heading(other, k));
                (to.length(), across.length(), k)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((0.0, 0.0, near))
    };
    // It is on the run while it is within a third of a texel, not past the last point asked.
    let on = line
        .iter()
        .take_while(|p| {
            let (far, across, _) = off(**p);
            across < 0.33 && far <= FINE
        })
        .count();
    let first = on.saturating_sub(1).min(line.len().saturating_sub(2));
    line.drain(..first);
    let (_, _, k) = off(line[0]);
    let to = water::way(width, line[0], other[k]);
    line[0] += to;
    // The nearest point of the run may be past the next one of the line.
    while line.len() > 2 && line[0].distance(line[1]) < FINE * 0.75 {
        line.remove(1);
    }
    (run, k)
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
                let node = |ports: &Vec<Vec<Pos2>>| ports.iter().find_map(|p| water.mouth(p));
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

/// Answers what is asked until nobody asks or listens: only the last of what is waiting, for the
/// rest is out of date. What cannot be drawn leaves no lines, says so and does not end the thread.
/// `after` runs once each answer is there to be taken.
fn work(
    asked: &Receiver<(u64, Asked)>,
    done: &Sender<(u64, Drawn)>,
    mut draw: impl FnMut(&Asked) -> Drawn,
    mut after: impl FnMut(),
) {
    while let Ok(first) = asked.recv() {
        let (number, asked) = asked.try_iter().last().unwrap_or(first);
        // `Known` keeps only what is whole: it can go on after a panic.
        let drawn = catch_unwind(AssertUnwindSafe(|| draw(&asked))).unwrap_or_else(|_| {
            eprintln!("between-frontiers: sea routes: no lines, the search failed");
            Drawn::default()
        });
        if done.send((number, drawn)).is_err() {
            break;
        }
        after();
    }
}

/// The zones that alone cut the trade of a pair.
struct Cutting {
    pair: [usize; 2],
    /// The borders and the day's month they were worked out for.
    owners: usize,
    month: String,
    zones: BTreeSet<u16>,
}

/// A picture of a zone alone, in pieces, and where each lies on the map.
type Lit = Vec<(TextureHandle, Rect)>;

/// The trade, the closed pairs, how many borders had changed and whether there were figures.
type Seen = (Arc<TradeView>, Arc<Vec<(u16, u16)>>, usize, bool);

/// The routes of the lens, as they stand.
pub struct TradeRoutes {
    /// Leaves them out, to measure what they cost.
    pub hidden: bool,
    /// Each question has a number, and its answer the same.
    ask: Sender<(u64, Asked)>,
    answer: Receiver<(u64, Drawn)>,
    asked: Option<Asked>,
    sent: u64,
    answered: u64,
    /// The last question of another campaign: its answer is not drawn, nor any before it.
    stale: u64,
    drawn: Drawn,
    /// What was last seen.
    seen: Option<Seen>,
    chosen: Vec<SeaPair>,
    year: Option<i32>,
    tile: Option<TextureHandle>,
    cutting: Option<Cutting>,
    /// The zones lit so far. They never change: each is painted once.
    lit: HashMap<u16, Lit>,
}

impl TradeRoutes {
    /// Starts the thread that looks for the ways; it ends with this.
    pub fn new(layer: Arc<SeaLayer>, meta: MapMeta, ctx: egui::Context) -> Self {
        let (ask, asked) = channel();
        let (done, answer) = channel();
        let looked = std::thread::Builder::new()
            .name("sea-routes".into())
            .spawn(move || {
                let mut known = Known::default();
                let draw = |asked: &Asked| known.draw(&layer, &meta, asked);
                work(&asked, &done, draw, || ctx.request_repaint());
            });
        if let Err(e) = looked {
            eprintln!("between-frontiers: sea routes: {e}");
        }
        Self {
            hidden: false,
            ask,
            answer,
            asked: None,
            sent: 0,
            answered: 0,
            stale: 0,
            drawn: Drawn::default(),
            seen: None,
            chosen: Vec::new(),
            year: None,
            tile: None,
            cutting: None,
            lit: HashMap::new(),
        }
    }

    /// Leaves the campaign: its lines go, and so does what is still being looked for. The ways
    /// found stay for the next one.
    pub fn forget(&mut self) {
        self.stale = self.sent;
        self.asked = None;
        self.drawn = Drawn::default();
        self.seen = None;
        self.chosen.clear();
        self.year = None;
        self.cutting = None;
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
    ) -> (&BTreeSet<u16>, Vec<&(TextureHandle, Rect)>) {
        let month = date.get(..7).unwrap_or(date);
        self.cutting
            .take_if(|c| c.pair != pair || c.owners != world.owners_seen || c.month != month);
        let c = self.cutting.get_or_insert_with(|| Cutting {
            pair,
            owners: world.owners_seen,
            month: month.to_owned(),
            zones: cutting(world, &layer.graph, pair, date),
        });
        for z in &c.zones {
            self.lit.entry(*z).or_insert_with(|| {
                let colour = bf_ui_kit::palette::sea::LIT_CHOSEN;
                layer.lit(ctx, "sea-cutting", &BTreeSet::from([*z]), colour)
            });
        }
        let lit = c.zones.iter().flat_map(|z| &self.lit[z]).collect();
        (&c.zones, lit)
    }

    /// Whether what was asked for last is not in yet (tests).
    pub fn waiting(&self) -> bool {
        self.answered < self.sent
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
        while let Ok((number, drawn)) = self.answer.try_recv() {
            self.answered = number;
            if number > self.stale {
                self.drawn = drawn;
            }
        }
        let Some(trade) = trade else {
            self.forget();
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
        // A leap in time starts from nothing.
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
        if self.asked.as_ref() != Some(&asked)
            && self.ask.send((self.sent + 1, asked.clone())).is_ok()
        {
            self.sent += 1;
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
                    .any(|p| p.run == r && p.from <= i && p.to > i)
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
    use super::super::water::tests::{all_open, assets, meta};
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
    fn the_thread_answers_the_last_question_and_outlives_a_panic() {
        let asked = |n: usize| Asked {
            wanted: vec![
                Wanted {
                    pair: pair(0, 1, 1.0),
                    ports: Default::default(),
                };
                n
            ],
            open: Vec::new(),
        };
        let (ask, questions) = channel();
        let (done, answers) = channel::<(u64, Drawn)>();
        for n in 1..=3 {
            ask.send((n, asked(n as usize))).unwrap();
        }
        let mut again = Some(ask);
        let mut seen = Vec::new();
        let mut got = Vec::new();
        let draw = |a: &Asked| {
            seen.push(a.wanted.len());
            if let Some(ask) = again.take() {
                ask.send((4, asked(4))).unwrap();
                panic!("the first search fails, to see that the next is made");
            }
            Drawn {
                near: Net {
                    runs: vec![Run::default()],
                    lines: Vec::new(),
                },
                far: Net::default(),
            }
        };
        // Each answer is there by the time the map is told to look.
        let after = || got.extend(answers.try_recv().map(|(n, d)| (n, d.near.runs.len())));
        work(&questions, &done, draw, after);
        assert_eq!(seen, [3, 4]);
        assert_eq!(got, [(3, 0), (4, 1)]);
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

    /// The pairs that traded most by sea in 1925, in the simulation, in billions.
    #[rustfmt::skip]
    const OF_1925: [(&str, &str, f64); 40] = [
            ("USA", "CHN", 9.32),
            ("CHN", "RAJ", 7.12),
            ("GBR", "USA", 6.91),
            ("USA", "RAJ", 6.56),
            ("FRA", "USA", 6.30),
            ("GER", "RAJ", 6.07),
            ("GBR", "RAJ", 6.05),
            ("CHN", "JAP", 5.80),
            ("GER", "USA", 5.72),
            ("GBR", "SOV", 5.50),
            ("GER", "SOV", 5.47),
            ("GBR", "CHN", 5.29),
            ("GER", "CHN", 5.21),
            ("GBR", "GER", 5.00),
            ("FRA", "GER", 4.66),
            ("FRA", "CHN", 4.52),
            ("FRA", "RAJ", 4.49),
            ("GBR", "NLD", 4.43),
            ("USA", "JAP", 4.20),
            ("GBR", "ITA", 4.15),
            ("FRA", "SOV", 3.91),
            ("ITA", "USA", 3.18),
            ("SOV", "RAJ", 3.17),
            ("NLD", "USA", 3.09),
            ("ITA", "GER", 3.00),
            ("JAP", "RAJ", 2.99),
            ("GBR", "CAN", 2.97),
            ("SOV", "USA", 2.90),
            ("ITA", "CHN", 2.73),
            ("GBR", "JAP", 2.71),
            ("ITA", "SOV", 2.58),
            ("NLD", "GER", 2.49),
            ("GBR", "POL", 2.39),
            ("GBR", "ESP", 2.39),
            ("ITA", "RAJ", 2.38),
            ("GER", "CAN", 1.98),
            ("GER", "JAP", 1.96),
            ("NLD", "CHN", 1.95),
            ("FRA", "JAP", 1.94),
            ("SOV", "JAP", 1.84),
    ];

    fn town(country: &str) -> (f64, f64) {
        match country {
            "USA" => (-73.9, 40.45),
            "GBR" => (0.9, 51.5),
            "FRA" => (5.3, 43.2),
            "GER" => (8.4, 54.0),
            "SOV" => (29.3, 59.95),
            "CHN" => (122.3, 31.2),
            "JAP" => (139.8, 35.2),
            "RAJ" => (72.6, 18.9),
            "NLD" => (4.4, 52.4),
            "ITA" => (14.1, 40.7),
            "CAN" => (-66.0, 49.5),
            "POL" => (18.8, 54.5),
            "ESP" => (2.3, 41.3),
            _ => panic!("no port for {country}"),
        }
    }

    #[test]
    fn a_port_up_a_river_sends_its_ships_down_it() {
        let meta = meta();
        let water = all_open();
        let bytes = std::fs::read(assets().join("map/rivers.arcs")).unwrap();
        let rivers = super::super::cities::Rivers::new(&bf_map::Arcs::from_bytes(&bytes).unwrap());
        let mut wrong = Vec::new();
        // Where each river comes to the sea, within three quarters of a degree.
        for (town, at, sea) in [
            ("London", (-0.1187, 51.5019), (0.9, 51.5)),
            ("Antwerp", (4.4131, 51.2223), (3.6, 51.4)),
            ("Rotterdam", (4.4780, 51.9219), (4.0, 52.0)),
            ("Bremen", (8.8, 53.08), (8.3, 53.7)),
            ("Hamburg", (9.9981, 53.552), (8.8, 53.95)),
            ("Rouen", (1.08, 49.4304), (0.1, 49.45)),
            ("Bordeaux", (-0.597, 44.852), (-1.1, 45.6)),
            ("Shanghai", (121.4346, 31.2184), (121.9, 31.4)),
            ("Bangkok", (100.5147, 13.7519), (100.6, 13.4)),
        ] {
            let p = crate::world::project(&meta, at.0, at.1).unwrap();
            let down = rivers.along([p.0, p.1]);
            let place = |n: u32| {
                let p = water.node(n);
                crate::world::unproject(&meta, p.x, p.y)
            };
            let (lon, lat) = place(water.mouth(&down).unwrap());
            println!(
                "{town}: {lon:.2} {lat:.2}, straight {:.2?}, {} points",
                place(water.port(down[0]).unwrap()),
                down.len()
            );
            let off = (lon - sea.0).hypot(lat - sea.1);
            if off >= 0.75 {
                wrong.push(format!("{town}: {off:.2} degrees off"));
                for p in &down {
                    let q = water.node(water.port(*p).unwrap());
                    let (lon, lat) = crate::world::unproject(&meta, p.x, p.y);
                    println!("  {lon:.2} {lat:.2}: {:.1} texels", p.distance(q));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn a_stretch_in_common_is_one_line_of_the_sum() {
        let meta = meta();
        let water = all_open();
        let tags: BTreeSet<&str> = OF_1925.iter().flat_map(|p| [p.0, p.1]).collect();
        let tags: Vec<&str> = tags.into_iter().collect();
        let index = |tag: &str| tags.iter().position(|t| *t == tag).unwrap();
        let port = |tag: &str| {
            let (lon, lat) = town(tag);
            let p = Pos2::from(crate::world::project(&meta, lon, lat).unwrap());
            water.port(p).unwrap()
        };
        let lines: Vec<(SeaPair, Arc<Vec<Pos2>>)> = OF_1925
            .iter()
            .map(|&(a, b, value)| {
                let way = water.ways(port(a), &[port(b)]).remove(0).unwrap();
                let line = water.line(&way.1);
                assert_eq!(water.over_land(&line), 0, "{a} {b}");
                (pair(index(a), index(b), value), Arc::new(line))
            })
            .collect();
        let net = bundle(&lines, water);
        let place = |p: Pos2| {
            let (lon, lat) = crate::world::unproject(&meta, p.x, p.y);
            format!("{lon:.1} {lat:.1}")
        };
        for (i, run) in net.runs.iter().enumerate() {
            let corner = water.sharpest(&run.points, 12);
            println!(
                "run {i}: {} points, {corner:.1}°, from {} to {}, joined {:?}",
                run.points.len(),
                place(run.points[0]),
                place(run.points[run.points.len() - 1]),
                run.ends
            );
            assert_eq!(water.over_land(&run.points), 0, "run {i}");
            // A run that leaves another and comes back to one is worth a line only when it is long.
            if let [Some(_), Some(_)] = run.ends {
                assert!(run.points.len() > 2 * FEW, "run {i} is a rung");
            }
        }
        for run in &net.runs {
            for c in run
                .points
                .windows(3)
                .filter(|c| water.sharpest(c, 12) > 10.0)
            {
                println!("corner at {}: {:.1}°", place(c[1]), water.sharpest(c, 12));
            }
        }
        for (i, run) in net.runs.iter().enumerate() {
            let corner = water.sharpest(&run.points, 12);
            assert!(corner <= 10.0, "run {i}: {corner}");
        }
        // No two runs go side by side, but for where one leaves the other.
        let mut index = Index {
            width: water.width(),
            squares: HashMap::new(),
        };
        for (i, run) in net.runs.iter().enumerate() {
            let mut longest: BTreeMap<usize, usize> = BTreeMap::new();
            let mut now: BTreeMap<usize, usize> = BTreeMap::new();
            for (k, p) in run.points.iter().enumerate() {
                let near = index.near(&net.runs, *p, heading(&run.points, k));
                now.retain(|r, _| near.get(r).is_some_and(|n| n.0 <= TOGETHER * 0.5));
                for (r, _) in near.iter().filter(|(_, n)| n.0 <= TOGETHER * 0.5) {
                    let n = now.entry(*r).or_default();
                    *n += 1;
                    let most = longest.entry(*r).or_default();
                    *most = (*most).max(*n);
                }
            }
            longest.retain(|_, n| *n > FEW);
            for (other, n) in longest {
                let joined = run.ends.iter().flatten().any(|e| e.0 == other);
                assert!(
                    joined && n <= 2 * FEW,
                    "run {i}: {n} points beside {other}, joined {joined}"
                );
            }
            index.add(i, &run.points);
        }
        // What each pair goes along is one way from end to end, each part where the last one ends,
        // and going with the others makes it little longer: on a short way, the third side of a
        // small triangle.
        for (line, (_, way)) in net.lines.iter().zip(&lines) {
            let [a, b] = line.pair.countries.map(|c| tags[c]);
            let ends = |p: &Part| [p.from, p.to].map(|k| net.runs[p.run].points[k]);
            let gap = |p: [Pos2; 2], q: [Pos2; 2]| {
                let each = p
                    .iter()
                    .flat_map(|p| q.map(|q| water::way(water.width(), *p, q)));
                each.map(egui::Vec2::length).fold(f32::MAX, f32::min)
            };
            for (p, q) in line.parts.iter().zip(&line.parts[1..]) {
                let gap = gap(ends(p), ends(q));
                assert!(gap <= TOGETHER, "{a} {b}: {gap} between {p:?} and {q:?}");
            }
            let long = |p: &Part| net.runs[p.run].along[p.to] - net.runs[p.run].along[p.from];
            let along: f32 = line.parts.iter().map(long).sum();
            let own: f32 = way.windows(2).map(|s| s[0].distance(s[1])).sum();
            if (along / own - 1.0).abs() > 0.03 {
                println!("{a} {b}: {along} against {own}");
            }
            assert!(
                (along - own).abs() < (own * 0.03).max(20.0),
                "{a} {b}: {along} against {own}, {:?}",
                line.parts
            );
        }
        // All that leaves London for the west goes through the Strait of Dover as one: the sum of
        // what goes along the runs there is what those pairs trade, in one run.
        let dover = Pos2::from(crate::world::project(&meta, 1.4, 50.95).unwrap());
        let there: Vec<f64> = net
            .runs
            .iter()
            .filter_map(|r| {
                let near = r.points.iter().position(|p| p.distance(dover) < 8.0)?;
                Some(r.values[near])
            })
            .collect();
        let through: f64 = lines
            .iter()
            .filter(|(_, way)| resampled(way, FINE).iter().any(|p| p.distance(dover) < 8.0))
            .map(|(pair, _)| pair.value)
            .sum();
        assert!(through > 50.0, "{through}");
        assert!(
            there.len() == 1 && (there[0] - through).abs() < 1e-6,
            "{there:?} against {through}"
        );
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
