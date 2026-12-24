//! Farms along the rivers of the deserts, for the map up close. `land.ron` says how much of a
//! state is under crops, not where; in a desert they live off the river, so the part of the crops
//! that falls to the desert goes to its banks. What does not fit there stays spread over the state,
//! as in the rest of the world (`ground.rs`).

use bf_map::Arcs;

use crate::world::World;

/// The farms go no further than this from a river, in texels: about 13 km at the latitude of the
/// Nile.
pub const WIDEST: f32 = 3.0;
/// A strip narrower than this would not be seen: the farms then gather along part of the river.
const NARROWEST: f32 = 0.5;
/// Length of river, in texels, that has farms or not as a whole.
const STRETCH: f32 = 4.0;
/// Length, in texels, along which a strip widens and narrows.
const SWELL: f32 = 12.0;
/// Times the widths are tried and corrected.
const ROUNDS: u16 = 4;
/// Points measured per texel, along each axis.
const FINE: f32 = 2.0;
/// Side of a tile of points.
const TILE: usize = 32;

/// The strips, on each side of each stretch of river.
pub struct Banks {
    /// By arc and point: how wide the farms are to the left and to the right of the stretch that
    /// begins there, in texels.
    pub widths: Vec<Vec<[f32; 2]>>,
    /// By state id: the share of its land with farms on the banks.
    pub placed: Vec<f32>,
}

/// Some river with one state on one side of it.
struct Stretch {
    state: usize,
    /// The great rivers come first, the rest by lot.
    turn: f32,
    /// How much of the width beyond `NARROWEST` it takes, up to 1.
    part: f32,
}

impl Stretch {
    /// The width of the state's farms that would reach `far` from this stretch.
    fn widest_for(&self, far: f32) -> f32 {
        far.min(NARROWEST) + (far - NARROWEST).max(0.0) / self.part
    }

    /// Its own width, given that of the state's farms.
    fn width(&self, wide: f32) -> f32 {
        wide.min(NARROWEST) + (wide - NARROWEST).max(0.0) * self.part
    }
}

/// A great river waters more land than a small one, and no valley is as wide all along. The data
/// says neither, only how much there is in all.
fn part(rank: u16, x: f32, y: f32) -> f32 {
    let small = (f32::from(rank.saturating_sub(1)) / 9.0).min(1.0);
    let (x, y) = (x / SWELL, y / SWELL);
    let (i, j) = (x.floor(), y.floor());
    let ease = |f: f32| f * f * (3.0 - 2.0 * f);
    let (fx, fy) = (ease(x - i), ease(y - j));
    let lot = |di: usize, dj: usize| super::forest::lot(i as usize + di, j as usize + dj);
    let row = |dj: usize| lot(0, dj) * (1.0 - fx) + lot(1, dj) * fx;
    let swell = row(0) * (1.0 - fy) + row(1) * fy;
    (1.0 - 0.55 * small) * (0.6 + 0.4 * swell)
}

const NONE: u32 = u32::MAX;

/// A piece of a course with the stretches to its left and right.
struct Chord {
    a: [f32; 2],
    b: [f32; 2],
    sides: [u32; 2],
}

/// A point of the map by a river.
#[derive(Clone, Copy)]
struct Near {
    /// Distance to the nearest stretch, and which it is.
    far: f32,
    of: u32,
    state: u16,
    /// The last round in which it was covered.
    seen: u16,
}

const FAR: Near = Near {
    far: f32::MAX,
    of: NONE,
    state: 0,
    seen: 0,
};

impl Banks {
    pub fn build(world: &World, rivers: &Arcs, width: u32, ids: &[u16], state_of: &[u16]) -> Self {
        let mut wanted = Vec::new();
        for (state, land) in world.states.iter().zip(&world.land) {
            let id = usize::from(state.def.id);
            if wanted.len() <= id {
                wanted.resize(id + 1, 0.0);
            }
            if let Some(land) = land {
                let sum = |all: bool| -> f32 {
                    let of = land.climate.iter();
                    of.filter(|(c, _)| all || c == "hot_desert" || c == "cold_desert")
                        .map(|c| c.1)
                        .sum()
                };
                let crops = (land.cropland_km2 / state.def.area_km2.max(1.0)).clamp(0.0, 1.0);
                wanted[id] = crops * sum(false) / sum(true).max(1e-6);
            }
        }
        lay(rivers, width as usize, ids, state_of, &wanted)
    }
}

/// `wanted` is the share of each state's land to put by its rivers.
fn lay(rivers: &Arcs, width: usize, ids: &[u16], state_of: &[u16], wanted: &[f32]) -> Banks {
    let state = |x: f32, y: f32| -> usize {
        if x < 0.0 || y < 0.0 || x as usize >= width {
            return 0;
        }
        let id = ids.get(y as usize * width + x as usize).copied();
        usize::from(
            id.and_then(|i| state_of.get(usize::from(i)))
                .map_or(0, |s| *s),
        )
    };
    let mut land = vec![0u32; wanted.len()];
    let mut by_id = vec![0u32; state_of.len()];
    for &id in ids {
        if let Some(n) = by_id.get_mut(usize::from(id)) {
            *n += 1;
        }
    }
    for (n, &s) in by_id.iter().zip(state_of).skip(1) {
        if let Some(l) = land.get_mut(usize::from(s)) {
            *l += n;
        }
    }

    let mut stretches: Vec<Stretch> = Vec::new();
    // By arc, point and side: the stretch it is of.
    let mut of: Vec<Vec<[u32; 2]>> = Vec::with_capacity(rivers.arcs.len());
    let mut chords: Vec<Chord> = Vec::new();
    // Length of river bank of each state, in texels.
    let mut long = vec![0.0f32; wanted.len()];
    for arc in &rivers.arcs {
        let mut sides = vec![[NONE; 2]; arc.points.len()];
        // On each side: how much is left of the stretch, and which it is.
        let mut open = [(0.0f32, NONE); 2];
        let mut chord: Option<Chord> = None;
        for (i, pair) in arc.points.windows(2).enumerate() {
            let [a, b] = [pair[0], pair[1]].map(|p| {
                let (x, y) = rivers.texel(p);
                [x as f32, y as f32]
            });
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy).max(1e-6);
            let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            for (k, sign) in [(0, 1.0), (1, -1.0)] {
                let off = sign * NARROWEST / 2.0 / len;
                let s = state(mid[0] + dy * off, mid[1] - dx * off);
                if wanted.get(s).is_none_or(|w| *w <= 0.0) {
                    open[k] = (0.0, NONE);
                    continue;
                }
                let same = stretches
                    .get(open[k].1 as usize)
                    .is_some_and(|o| o.state == s);
                if open[k].0 <= 0.0 || !same {
                    open[k] = (STRETCH, stretches.len() as u32);
                    let lot = super::forest::lot(mid[0] as usize, mid[1] as usize);
                    stretches.push(Stretch {
                        state: s,
                        turn: f32::from(arc.left) + lot * 3.0,
                        part: part(arc.left, mid[0], mid[1]),
                    });
                }
                open[k].0 -= len;
                long[s] += len;
                sides[i][k] = open[k].1;
            }
            // Points much closer to each other than those of the land are taken together.
            match &mut chord {
                Some(c)
                    if c.sides == sides[i] && (b[0] - c.a[0]).hypot(b[1] - c.a[1]) < 0.5 / FINE =>
                {
                    c.b = b;
                }
                _ => {
                    chords.extend(chord.take());
                    chord = (sides[i] != [NONE; 2]).then_some(Chord {
                        a,
                        b,
                        sides: sides[i],
                    });
                }
            }
        }
        chords.extend(chord);
        of.push(sides);
    }

    // The points by the rivers of each state, those of the water and of other states left out.
    let points = |s: usize| land[s] as f32 * FINE * FINE;
    // Along a straight course the farms would be this wide; the bends and the forks take a part of
    // it twice, so there is room for more. Further out there is nothing to measure.
    let reach: Vec<f32> = (0..wanted.len())
        .map(|s| {
            let straight = wanted[s] * land[s] as f32 / long[s].max(1.0);
            (straight * 5.0 + 0.8).min(WIDEST)
        })
        .collect();
    let of_side = |i: u32| stretches.get(i as usize).map_or(0.0, |s| reach[s.state]);
    let mut near = Points::new(width, ids.len() / width.max(1));
    for c in &chords {
        near.measure(c, of_side(c.sides[0]).max(of_side(c.sides[1])));
    }
    let mut banks: Vec<Vec<(f32, u32)>> = vec![Vec::new(); wanted.len()];
    near.each(|x, y, n| {
        let s = state(x, y);
        n.state = s as u16;
        let stretch = &stretches[n.of as usize];
        let wide = stretch.widest_for(n.far);
        if stretch.state == s && wide < reach[s] {
            banks[s].push((wide, n.of));
        }
    });
    let mut turns: Vec<Vec<u32>> = vec![Vec::new(); wanted.len()];
    for (i, s) in stretches.iter().enumerate() {
        turns[s.state].push(i as u32);
    }
    for t in &mut turns {
        let turn = |i: &u32| stretches[*i as usize].turn;
        t.sort_by(|a, b| turn(a).total_cmp(&turn(b)));
    }
    let mut widths = vec![0.0f32; stretches.len()];
    let want: Vec<f32> = (0..wanted.len()).map(|s| wanted[s] * points(s)).collect();
    // A strip has round ends and may reach into the next state, so it covers more than its own
    // points: cover the land, compare and correct.
    let mut goals = want.clone();
    let mut covered = Vec::new();
    for round in 1..=ROUNDS {
        for (s, near) in banks.iter_mut().enumerate() {
            choose(
                near,
                &turns[s],
                &stretches,
                goals[s].round() as usize,
                reach[s],
                &mut widths,
            );
        }
        covered = vec![0u32; wanted.len()];
        for c in &chords {
            near.cover(c, &widths, round, &mut covered);
        }
        for ((goal, &want), &got) in goals.iter_mut().zip(&want).zip(&covered) {
            *goal = (*goal + want - got as f32).max(0.0);
        }
    }
    let placed = (0..wanted.len())
        .map(|s| covered[s] as f32 / points(s).max(1.0))
        .collect();
    let width = |i: u32| widths.get(i as usize).copied().unwrap_or(0.0);
    Banks {
        widths: of
            .iter()
            .map(|a| a.iter().map(|s| s.map(width)).collect())
            .collect(),
        placed,
    }
}

/// Widths for the stretches of a state (`turns`, in their order) so that they take `goal` of the
/// points `near` them (`Stretch::widest_for`), `widest` at most.
fn choose(
    near: &mut [(f32, u32)],
    turns: &[u32],
    stretches: &[Stretch],
    goal: usize,
    widest: f32,
    widths: &mut [f32],
) {
    let mut room = std::collections::HashMap::new();
    let mut narrow = 0;
    for n in near.iter().filter(|n| n.0 < NARROWEST) {
        *room.entry(n.1).or_insert(0) += 1;
        narrow += 1;
    }
    if narrow <= goal {
        let wide = if goal < near.len() {
            near.select_nth_unstable_by(goal, |a, b| a.0.total_cmp(&b.0))
                .1
                .0
        } else {
            widest
        };
        for &i in turns {
            widths[i as usize] = stretches[i as usize].width(wide.max(NARROWEST));
        }
        return;
    }
    let mut got = 0;
    for &i in turns {
        let more = room.get(&i).copied().unwrap_or(0);
        // Up to the nearest to the goal.
        let farmed = more > 0 && got + more / 2 < goal;
        widths[i as usize] = if farmed { NARROWEST } else { 0.0 };
        if farmed {
            got += more;
        }
    }
}

/// The points of the map by the rivers, in tiles: most of the world is far from any of these.
struct Points {
    across: usize,
    down: usize,
    tiles: Vec<Option<Box<[Near; TILE * TILE]>>>,
}

impl Points {
    fn new(width: usize, height: usize) -> Self {
        let tiles = |n: usize| (n * FINE as usize).div_ceil(TILE);
        let (across, down) = (tiles(width), tiles(height));
        Self {
            across,
            down,
            tiles: (0..across * down).map(|_| None).collect(),
        }
    }

    /// The points up to `reach` from a chord, with the distance and the stretch on their side.
    fn around(&mut self, c: &Chord, reach: f32, mut f: impl FnMut(&mut Near, f32, u32)) {
        let Chord { a, b, sides } = c;
        let range = |k: usize, tiles: usize| {
            let from = ((a[k].min(b[k]) - reach) * FINE).max(0.0) as usize;
            let to = ((a[k].max(b[k]) + reach) * FINE).max(0.0) as usize;
            from..(to + 1).min(tiles * TILE)
        };
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let long = (dx * dx + dy * dy).max(1e-9);
        for j in range(1, self.down) {
            for i in range(0, self.across) {
                let (px, py) = (
                    (i as f32 + 0.5) / FINE - a[0],
                    (j as f32 + 0.5) / FINE - a[1],
                );
                let at = ((px * dx + py * dy) / long).clamp(0.0, 1.0);
                let far = (px - dx * at).hypot(py - dy * at);
                let side = sides[usize::from(dx * py - dy * px > 0.0)];
                if far >= reach || side == NONE {
                    continue;
                }
                let tile = &mut self.tiles[j / TILE * self.across + i / TILE];
                let tile = tile.get_or_insert_with(|| Box::new([FAR; TILE * TILE]));
                f(&mut tile[j % TILE * TILE + i % TILE], far, side);
            }
        }
    }

    fn measure(&mut self, c: &Chord, reach: f32) {
        self.around(c, reach, |n, far, of| {
            if far < n.far {
                (n.far, n.of) = (far, of);
            }
        });
    }

    /// Counts by state the points under the strips of a chord, each once a round.
    fn cover(&mut self, c: &Chord, widths: &[f32], round: u16, covered: &mut [u32]) {
        let width = |i: u32| widths.get(i as usize).copied().unwrap_or(0.0);
        let reach = width(c.sides[0]).max(width(c.sides[1]));
        if reach <= 0.0 {
            return;
        }
        self.around(c, reach, |n, far, of| {
            if far < width(of) && n.seen != round {
                n.seen = round;
                if let Some(c) = covered.get_mut(usize::from(n.state)) {
                    *c += u32::from(n.state != 0);
                }
            }
        });
    }

    fn each(&mut self, mut f: impl FnMut(f32, f32, &mut Near)) {
        for (t, tile) in self.tiles.iter_mut().enumerate() {
            for (k, n) in tile.iter_mut().flat_map(|t| t.iter_mut()).enumerate() {
                if n.of != NONE {
                    let (i, j) = (
                        t % self.across * TILE + k % TILE,
                        t / self.across * TILE + k / TILE,
                    );
                    f((i as f32 + 0.5) / FINE, (j as f32 + 0.5) / FINE, n);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTH: usize = 80;

    /// Two states of 40 × 40 side by side, with a river down each of the columns given.
    fn valley(wanted: [f32; 2], columns: &[(u16, i32)]) -> (Banks, [f32; 2]) {
        let ids: Vec<u16> = (0..WIDTH * 40)
            .map(|i| (i % WIDTH / 40) as u16 + 1)
            .collect();
        let rivers = Arcs {
            width: WIDTH as u32,
            height: 40,
            scale: 64,
            provinces: 12,
            arcs: columns
                .iter()
                .map(|&(rank, x)| bf_map::Arc {
                    left: rank,
                    right: 0,
                    points: (0..=40).map(|y| (x * 64 + 20 + y * 10, y * 64)).collect(),
                })
                .collect(),
        };
        let shares = [0.0, wanted[0], wanted[1]];
        let banks = lay(&rivers, WIDTH, &ids, &[0, 1, 2], &shares);
        // What the map draws: every point within the width of a stretch, on its side.
        let mut drawn = [0u32; 2];
        for j in 0..160 {
            for i in 0..320 {
                let (x, y) = ((i as f32 + 0.5) / 4.0, (j as f32 + 0.5) / 4.0);
                let under = rivers.arcs.iter().zip(&banks.widths).any(|(a, w)| {
                    // The rivers run a little aslant, not to fall in with the points measured.
                    let river = (a.points[0].0 as f32 + y * 10.0) / 64.0;
                    // Walking down the map, the left hand is to the east.
                    let side = usize::from(x < river);
                    (x - river).abs() * 0.988 < w[y as usize][side]
                });
                drawn[i / 160] += u32::from(under);
            }
        }
        (banks, drawn.map(|n| n as f32 / 25600.0))
    }

    #[test]
    fn the_farms_by_the_river_take_the_share_of_the_state() {
        for wanted in [[0.10, 0.04], [0.02, 0.0], [0.005, 0.12]] {
            let (banks, drawn) = valley(wanted, &[(1, 20), (1, 60)]);
            for k in 0..2 {
                assert!(
                    (drawn[k] - wanted[k]).abs() < 0.004,
                    "{drawn:?} for {wanted:?}"
                );
                assert!((banks.placed[k + 1] - drawn[k]).abs() < 0.004);
            }
        }
    }

    #[test]
    fn what_does_not_fit_by_the_river_is_not_placed() {
        let (banks, drawn) = valley([0.5, 0.5], &[(1, 20)]);
        // At most the greatest width on both sides, a little less where the valley narrows.
        assert!(
            (0.09..0.15).contains(&banks.placed[1]),
            "{:?}",
            banks.placed
        );
        assert!((drawn[0] - banks.placed[1]).abs() < 0.004);
        // Without a river nothing is.
        assert_eq!(banks.placed[2], 0.0);
        assert_eq!(drawn[1], 0.0);
    }

    #[test]
    fn a_great_river_has_wider_farms_than_a_small_one() {
        let (banks, _) = valley([0.12, 0.0], &[(9, 10), (1, 30)]);
        let mean = |a: usize| banks.widths[a].iter().map(|w| w[0]).sum::<f32>() / 40.0;
        assert!(mean(0) > NARROWEST && mean(1) > mean(0) * 1.4);
    }

    #[test]
    fn a_great_river_is_farmed_before_a_small_one() {
        let (banks, _) = valley([0.02, 0.0], &[(9, 10), (1, 30)]);
        let farmed = |a: usize| banks.widths[a].iter().filter(|w| w[0] > 0.0).count();
        assert_eq!(farmed(0), 0);
        assert!(farmed(1) > 20);
    }

    /// On the real map: what the strips cover, measured finer than they were laid, is what the
    /// ground was told.
    #[test]
    fn the_farms_of_the_real_rivers_have_the_area_they_are_said_to() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let assets = root.join("assets/map");
        let scenario = root.join("data/scenario/1925");
        let mut world = World::load(
            &assets.join("provinces.ron"),
            &scenario.join("countries.ron"),
        )
        .unwrap();
        let land = std::fs::read_to_string(scenario.join("land.ron")).unwrap();
        world.attach_resources(None, Some(ron::from_str(&land).unwrap()));
        let (w, _, ids) = crate::map::read_ids(&assets.join("provinces.png")).unwrap();
        let mut state_of = vec![0u16; world.provinces.len() + 1];
        for p in &world.provinces {
            state_of[usize::from(p.def.id)] = p.def.state;
        }
        let bytes = std::fs::read(assets.join("rivers.arcs")).unwrap();
        let mut rivers = Arcs::from_bytes(&bytes).unwrap();
        crate::map::vector::Mesh::round_courses(&mut rivers);
        let t = std::time::Instant::now();
        let banks = Banks::build(&world, &rivers, w, &ids, &state_of);
        println!("laid in {:.0} ms", t.elapsed().as_secs_f64() * 1e3);

        const PER: f32 = 5.0;
        let mut under = std::collections::HashSet::new();
        for (arc, widths) in rivers.arcs.iter().zip(&banks.widths) {
            for (p, wide) in arc.points.windows(2).zip(widths) {
                let far = wide[0].max(wide[1]);
                if far <= 0.0 {
                    continue;
                }
                let [a, b] = [p[0], p[1]].map(|p| {
                    let (x, y) = rivers.texel(p);
                    [x as f32, y as f32]
                });
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let cells = |k: usize| {
                    ((a[k].min(b[k]) - far) * PER) as i32..=((a[k].max(b[k]) + far) * PER) as i32
                };
                for j in cells(1) {
                    for i in cells(0) {
                        let (x, y) = ((i as f32 + 0.5) / PER, (j as f32 + 0.5) / PER);
                        let (px, py) = (x - a[0], y - a[1]);
                        let along = (px * dx + py * dy) / (dx * dx + dy * dy).max(1e-9);
                        let along = along.clamp(0.0, 1.0);
                        let side = usize::from(dx * py - dy * px > 0.0);
                        if (px - dx * along).hypot(py - dy * along) < wide[side] {
                            under.insert((i, j));
                        }
                    }
                }
            }
        }
        let state = |x: usize, y: usize| {
            let id = ids.get(y * w as usize + x).copied().unwrap_or(0);
            usize::from(state_of[usize::from(id)])
        };
        let mut drawn = vec![0.0f32; banks.placed.len()];
        for (i, j) in under {
            drawn[state(i as usize / PER as usize, j as usize / PER as usize)] += 1.0 / (PER * PER);
        }
        let mut texels = vec![0.0f32; banks.placed.len()];
        for &id in &ids {
            texels[usize::from(state_of[usize::from(id)])] += 1.0;
        }
        // Widths by state, by length of river: how the valleys come out.
        let mut wide: std::collections::BTreeMap<usize, Vec<f32>> = Default::default();
        for (arc, widths) in rivers.arcs.iter().zip(&banks.widths) {
            for (p, w) in arc.points.iter().zip(widths) {
                let (x, y) = rivers.texel(*p);
                wide.entry(state(x as usize, y as usize))
                    .or_default()
                    .extend(w.iter().filter(|w| **w > 0.0));
            }
        }
        for (s, l) in world.states.iter().zip(&world.land) {
            let id = usize::from(s.def.id);
            let (Some(l), true) = (l, banks.placed[id] > 0.0) else {
                continue;
            };
            let km2 = |share: f32| share * s.def.area_km2;
            let (said, drawn) = (km2(banks.placed[id]), km2(drawn[id] / texels[id]));
            let mut wide = wide.remove(&id).unwrap_or_default();
            wide.sort_by(f32::total_cmp);
            let tenth = |n: usize| wide.get(wide.len() * n / 10).copied().unwrap_or(0.0);
            println!(
                "{:22} crops {:8.0} banks {said:8.0} drawn {drawn:8.0} off {:+.1} % wide {:.2} {:.2} {:.2}",
                s.def.key,
                l.cropland_km2,
                (drawn - said) / l.cropland_km2 * 100.0,
                tenth(1),
                tenth(5),
                tenth(9)
            );
            // Some states have fewer farms than a few texels.
            let off = (drawn - said).abs();
            assert!(off < (l.cropland_km2 * 0.02).max(80.0), "{}", s.def.key);
            assert!(
                said < l.cropland_km2 * 1.02 + 80.0,
                "{}: more farms by the rivers than there are",
                s.def.key
            );
        }
    }
}
