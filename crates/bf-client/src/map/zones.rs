//! Trade zones: the parts of the world that buy and sell most now, each made of neighbouring states
//! of one country, as a glow on the map up close. What they trade is worked out from the
//! simulation's last week, so the zones move as the century goes.

use std::sync::Arc;

use bf_sim::econ::Catalogue;
use bf_sim::game::GameWorld;
use egui::{Mesh, Pos2, Rect, Shape, Vec2};
use laplace_schelling::Fixed;

use super::{Camera, cities::Cities};
use crate::world::World;

/// The least part of what the world trades that makes a zone, and the most zones.
const LEAST: f64 = 0.0015;
const MOST: usize = 60;
/// How far from the state in its middle a zone reaches, in km between their centres.
const NEAR: f64 = 250.0;
const EARTH: f64 = 6371.0;

/// Neighbouring states of one country that trade much together.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    /// Indices in `World::states`; the first has the greatest city, where the glow lies.
    pub states: Vec<usize>,
    /// Its part of what all the states buy and sell, 0 to 1.
    pub share: f64,
    /// The goods it sells more of than it buys, and those it buys more of than it sells, the
    /// greatest balance first: indices in [`Traded::goods`], [`NAMED`] at most and no trifle.
    pub sells: Vec<usize>,
    pub buys: Vec<usize>,
}

/// How many goods the tip of a zone names on each side, and the least balance that makes one worth
/// a name, as a part of all that the zone sells, or buys.
const NAMED: usize = 3;
const TRIFLE: f64 = 0.005;

/// What each state (index in `World::states`) sold and bought in a week, by good, at its market's
/// prices.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Traded {
    /// The keys of the goods that travel.
    pub goods: Vec<String>,
    /// A row of `goods` for each state.
    sold: Vec<f64>,
    bought: Vec<f64>,
}

impl Traded {
    fn new(goods: Vec<String>, states: usize) -> Self {
        let cells = vec![0.0; goods.len() * states];
        Self {
            goods,
            sold: cells.clone(),
            bought: cells,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.sold.is_empty()
    }

    /// What each state sold and bought in all.
    pub fn of_states(&self) -> Vec<f64> {
        let rows = |v: &[f64]| -> Vec<f64> {
            let rows = v.chunks_exact(self.goods.len().max(1));
            rows.map(|r| r.iter().sum()).collect()
        };
        let mut all = rows(&self.sold);
        for (all, bought) in all.iter_mut().zip(rows(&self.bought)) {
            *all += bought;
        }
        all
    }

    /// What these states sold in all and what they bought, by good.
    pub fn by_good(&self, states: &[usize]) -> [Vec<f64>; 2] {
        let n = self.goods.len();
        [&self.sold, &self.bought].map(|side| {
            let of = |g: usize| states.iter().map(|s| side[s * n + g]).sum();
            (0..n).map(of).collect()
        })
    }

    /// The goods these states sold more of than they bought, and those they bought more of than
    /// they sold, by how much more: what is left over goes out of the zone, or comes in.
    fn balance(&self, states: &[usize]) -> [Vec<usize>; 2] {
        let [sold, bought] = self.by_good(states);
        let over = |side: &[f64], other: &[f64]| {
            let least = side.iter().sum::<f64>() * TRIFLE;
            let mut goods: Vec<(f64, usize)> = side
                .iter()
                .zip(other)
                .map(|(a, b)| a - b)
                .zip(0..)
                .filter(|(v, _)| *v > least)
                .collect();
            goods.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            goods.into_iter().take(NAMED).map(|(_, g)| g).collect()
        };
        [over(&sold, &bought), over(&bought, &sold)]
    }
}

/// The zones of the world as it stands, kept until the figures or the borders change.
#[derive(Default)]
pub struct Zones {
    /// By state, those within [`NEAR`], itself among them.
    near: Vec<Vec<usize>>,
    /// What `list` was made from: the trade of the states, the borders, and the people.
    seen: Option<(Arc<Traded>, usize, bool)>,
    /// The greatest first.
    list: Vec<Zone>,
    /// Whether they were on the map in the last frame.
    on_map: bool,
}

impl Zones {
    pub fn list(&self) -> &[Zone] {
        &self.list
    }

    /// Makes the zones anew when what they come from has changed.
    pub fn follow(&mut self, world: &World, cities: &Cities) {
        let people = world.live_states.is_some();
        if let Some((traded, borders, had_people)) = &self.seen
            && Arc::ptr_eq(traded, &world.live_traded)
            && (*borders, *had_people) == (world.owners_seen, people)
        {
            return;
        }
        self.seen = Some((Arc::clone(&world.live_traded), world.owners_seen, people));
        if self.near.len() != world.states.len() {
            self.near = near(world);
        }
        let owners: Vec<_> = world.states.iter().map(|s| s.owner).collect();
        self.list = join(&world.live_traded.of_states(), &owners, &self.near);
        for zone in &mut self.list {
            [zone.sells, zone.buys] = world.live_traded.balance(&zone.states);
            // By people; the states come in order of trade, which settles a tie.
            let mut people: Vec<_> = zone
                .states
                .iter()
                .map(|&s| (cities.people(s, world).unwrap_or(0.0), s))
                .collect();
            people.sort_by(|a, b| b.0.total_cmp(&a.0));
            zone.states = people.into_iter().map(|(_, s)| s).collect();
        }
    }

    /// The zone a state is part of, while the map shows them.
    pub fn of_state(&self, state: usize) -> Option<&Zone> {
        let mut zones = self.list.iter();
        self.on_map
            .then(|| zones.find(|z| z.states.contains(&state)))?
    }
}

fn near(world: &World) -> Vec<Vec<usize>> {
    let at: Vec<[f64; 3]> = world
        .states
        .iter()
        .map(|s| {
            let (x, y) = s.def.center;
            let (lon, lat) = crate::world::unproject(&world.map.meta, x, y);
            let (lon, lat) = (lon.to_radians(), lat.to_radians());
            [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()]
        })
        .collect();
    let least = (NEAR / EARTH).cos();
    at.iter()
        .map(|a| {
            at.iter()
                .enumerate()
                .filter(|(_, b)| a[0] * b[0] + a[1] * b[1] + a[2] * b[2] >= least)
                .map(|(i, _)| i)
                .collect()
        })
        .collect()
}

/// The zones, the greatest first: again and again the state whose surroundings trade most takes
/// its neighbours of the same owner that no zone has yet. States in order of what they trade.
fn join(traded: &[f64], owners: &[Option<usize>], near: &[Vec<usize>]) -> Vec<Zone> {
    let states = traded.len().min(owners.len()).min(near.len());
    let all: f64 = traded[..states].iter().sum();
    let mut free: Vec<bool> = owners[..states].iter().map(Option::is_some).collect();
    let around = |s: usize| {
        near[s]
            .iter()
            .copied()
            .filter(move |&n| n < states && owners[n] == owners[s])
    };
    let mut sums: Vec<f64> = (0..states)
        .map(|s| around(s).map(|n| traded[n]).sum())
        .collect();
    let mut out = Vec::new();
    while out.len() < MOST {
        let Some(middle) = (0..states)
            .filter(|&s| free[s])
            .max_by(|&a, &b| sums[a].total_cmp(&sums[b]).then(b.cmp(&a)))
        else {
            break;
        };
        let mut taken: Vec<usize> = around(middle).filter(|&n| free[n]).collect();
        let share = taken.iter().map(|&s| traded[s]).sum::<f64>() / all.max(1.0);
        if share < LEAST {
            break;
        }
        for &s in &taken {
            free[s] = false;
            for n in around(s) {
                sums[n] -= traded[s];
            }
        }
        taken.sort_by(|&a, &b| traded[b].total_cmp(&traded[a]).then(a.cmp(&b)));
        out.push(Zone {
            states: taken,
            share,
            sells: Vec::new(),
            buys: Vec::new(),
        });
    }
    out
}

/// What each state sold and bought last week, at its market's prices: only goods that travel, not
/// services nor what clears inside the state. What its plants made and sold, what they used, and
/// its part, by income, of what the market bought besides.
pub fn traded(world: &GameWorld, cat: &Catalogue) -> Traded {
    let econ = &world.econ;
    let f = |x: Fixed| x.to_f64_lossy();
    // The goods that travel, and the column of each.
    let travel: Vec<usize> = (0..cat.goods.len())
        .filter(|&g| cat.goods[g].tradable && !cat.goods[g].local)
        .collect();
    let mut column = vec![None; cat.goods.len()];
    for (c, &g) in travel.iter().enumerate() {
        column[g] = Some(c);
    }
    let n = travel.len();
    let states = econ.regions.iter().map(|r| usize::from(r.state)).max();
    let keys = travel.iter().map(|&g| cat.goods[g].key.clone()).collect();
    let mut out = Traded::new(keys, states.unwrap_or(0));
    let mut income = vec![0.0; econ.markets.len()];
    let mut used = vec![0.0; econ.markets.len() * n];
    let place = |r: &bf_sim::econ::Region| usize::from(r.state).checked_sub(1);
    let earned = |r: &bf_sim::econ::Region| r.pops.iter().map(|p| f(p.income)).sum::<f64>();
    for r in &econ.regions {
        let (Some(at), Some(m)) = (place(r), econ.markets.get(usize::from(r.market))) else {
            continue;
        };
        let used = &mut used[usize::from(r.market) * n..][..n];
        for p in &r.plants {
            let b = &cat.buildings[usize::from(p.kind)];
            let method = &b.methods[usize::from(p.method)];
            let run = p.levels as f64
                * f(p.staffing * bf_sim::econ::plant_tfp(r, m, b))
                * f(p.utilization)
                * f(p.input_ratio);
            for &(g, q) in &method.outputs {
                let g = usize::from(g);
                if let Some(c) = column[g] {
                    out.sold[at * n + c] += run * f(q) * f(m.price[g]) * f(m.sell_ratio[g]);
                }
            }
            for &(g, q) in &method.inputs {
                let g = usize::from(g);
                if let Some(c) = column[g] {
                    let value = run * f(q) * f(m.price[g]);
                    out.bought[at * n + c] += value;
                    used[c] += value;
                }
            }
        }
        income[usize::from(r.market)] += earned(r);
    }
    // The households' part, and the state's: the market's purchases that no plant made. A good
    // the plants used more of than the market counts takes its excess from the others.
    let mut rest = vec![0.0; econ.markets.len() * n];
    for (i, m) in econ.markets.iter().enumerate() {
        let rest = &mut rest[i * n..][..n];
        let mut all = 0.0;
        for (c, &g) in travel.iter().enumerate() {
            let exports = (-f(m.net_import[g])).max(0.0);
            let bought = (f(m.demand[g]) - exports).max(0.0) * f(m.buy_ratio[g]) * f(m.price[g]);
            let left = bought - used[i * n + c];
            all += left;
            rest[c] = left.max(0.0);
        }
        let over: f64 = rest.iter().sum();
        let part = if over > 0.0 { all.max(0.0) / over } else { 0.0 };
        rest.iter_mut().for_each(|v| *v *= part);
    }
    for r in &econ.regions {
        let mi = usize::from(r.market);
        if let Some(at) = place(r)
            && income.get(mi).is_some_and(|all| *all > 0.0)
        {
            let part = earned(r) / income[mi];
            for (c, rest) in rest[mi * n..][..n].iter().enumerate() {
                out.bought[at * n + c] += rest * part;
            }
        }
    }
    out
}

/// How far the glow of a zone goes, in texels, and the most it takes of the screen: up close it
/// stays around the city instead of covering everything.
fn reach(share: f64) -> f32 {
    (6.0 + 220.0 * share.sqrt() as f32).min(45.0)
}
const WIDEST: f32 = 150.0;

/// How strong the glow is beside the greatest zone's.
fn strength(share: f64, greatest: f64) -> f32 {
    0.4 + 0.6 * (share / greatest.max(f64::EPSILON)).sqrt() as f32
}

/// Lays the zones on the map, `shown` from 0 to 1, each around its greatest city.
pub fn paint(
    painter: &egui::Painter,
    rect: Rect,
    camera: &Camera,
    (world, cities): (&World, &Cities),
    zones: &mut Zones,
    shown: f32,
) {
    zones.on_map = shown > 0.0;
    if !zones.on_map {
        return;
    }
    zones.follow(world, cities);
    let greatest = zones.list.first().map_or(1.0, |z| z.share);
    for z in &zones.list {
        let heart = z.states[0];
        let state = &world.states[heart];
        let at = cities
            .of_state(heart)
            .unwrap_or(Pos2::new(state.def.center.0, state.def.center.1));
        let at = camera.to_screen(rect, at);
        let r = Vec2::new(1.0, 0.8) * (reach(z.share) * camera.zoom).min(WIDEST);
        if rect.intersects(Rect::from_center_size(at, r * 2.0)) {
            painter.add(glow(at, r, shown * strength(z.share, greatest)));
        }
    }
}

/// Rings from the middle out: how far, and how strong.
const RINGS: [(f32, f32); 5] = [
    (0.0, 0.46),
    (0.25, 0.36),
    (0.5, 0.20),
    (0.75, 0.07),
    (1.0, 0.0),
];

fn glow(at: Pos2, r: Vec2, shown: f32) -> Shape {
    const SIDES: u32 = 48;
    let mut mesh = Mesh::default();
    for (far, strong) in RINGS {
        let color = bf_ui_kit::palette::map::trade_glow((strong * shown * 255.0) as u8);
        for i in 0..SIDES {
            let a = i as f32 / SIDES as f32 * std::f32::consts::TAU;
            mesh.colored_vertex(at + Vec2::new(a.cos() * r.x, a.sin() * r.y) * far, color);
        }
    }
    for ring in 0..RINGS.len() as u32 - 1 {
        for i in 0..SIDES {
            let (a, b) = (ring * SIDES + i, ring * SIDES + (i + 1) % SIDES);
            mesh.add_triangle(a, b, a + SIDES);
            mesh.add_triangle(b, b + SIDES, a + SIDES);
        }
    }
    Shape::mesh(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// States in a row, each near the next two on both sides.
    fn row(states: usize) -> Vec<Vec<usize>> {
        (0..states)
            .map(|s| (s.saturating_sub(2)..(s + 3).min(states)).collect())
            .collect()
    }

    #[test]
    fn a_zone_joins_the_neighbours_of_one_country() {
        let mut traded = vec![1.0; 900];
        traded[7] = 60.0;
        traded[8] = 50.0;
        traded[9] = 2.0;
        traded[10] = 40.0;
        traded[200] = 90.0;
        let mut owners = vec![Some(0); 900];
        owners[10] = Some(1);
        let zones = join(&traded, &owners, &row(900));
        // State 10 lies within reach of 8, across the border.
        assert_eq!(zones[0].states, [7, 8, 9, 5, 6]);
        assert_eq!(zones[1].states, [200, 196, 197, 198, 199]);
        assert_eq!(zones[2].states, [10]);
        let all: f64 = traded.iter().sum();
        assert!((zones[0].share - 114.0 / all).abs() < 1e-12);
        assert!(
            strength(zones[0].share, zones[0].share) > strength(zones[1].share, zones[0].share)
        );
        assert!(reach(zones[0].share) >= reach(zones[1].share));
        assert!(zones.len() <= MOST);
        let mut once: Vec<_> = zones.iter().flat_map(|z| &z.states).collect();
        let states = once.len();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), states, "no state in two zones");
    }

    #[test]
    fn a_zone_names_the_goods_that_go_out_of_it_and_come_in() {
        let goods = ["coal", "steel", "wine", "tea", "silk"].map(String::from);
        let mut t = Traded::new(goods.to_vec(), 3);
        t.sold[..10].copy_from_slice(&[5.0, 0.0, 1.0, 0.1, 0.0, 1.0, 9.0, 1.5, 0.0, 2.0]);
        t.sold[13] = 99.0;
        t.bought[..10].copy_from_slice(&[1.0, 6.0, 0.0, 4.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.99]);
        for (is, should) in t.of_states().iter().zip([17.1, 16.49, 99.0]) {
            assert!((is - should).abs() < 1e-9, "{is} {should}");
        }
        // The steel of one goes to the other in part, and only what is left counts. The balance of
        // silk is a trifle, and the third state is not of the zone.
        assert_eq!(t.balance(&[0, 1]), [vec![0, 1, 2], vec![3]]);
        assert_eq!(t.balance(&[0]), [vec![0, 2], vec![1, 3]]);
        assert_eq!(t.balance(&[1]), [vec![1, 2], vec![]]);
        // No good is on both sides, and what the zone sells and buys still makes its trade.
        let [sold, bought] = t.by_good(&[0, 1]);
        let all: f64 = sold.iter().chain(&bought).sum();
        assert!((all - 33.59).abs() < 1e-9, "{all}");
        assert!(Traded::default().of_states().is_empty());
    }

    #[test]
    fn the_map_gives_back_the_place_of_a_point() {
        let meta = bf_sim::scenario::MapMeta {
            width: 8192,
            height: 4103,
            projection: "miller".into(),
            lat_top: 84.0,
            lat_bottom: -58.0,
            sources: Vec::new(),
        };
        for (lon, lat) in [(-0.1, 51.5), (139.7, 35.7), (-43.2, -22.9)] {
            let (x, y) = crate::world::project(&meta, lon, lat).expect("on the map");
            let back = crate::world::unproject(&meta, x, y);
            assert!((back.0 - lon).abs() < 1e-3 && (back.1 - lat).abs() < 1e-3);
        }
    }

    #[test]
    fn little_trade_makes_no_zone() {
        assert!(join(&[], &[], &[]).is_empty());
        assert!(join(&[0.0; 4], &[Some(0); 4], &row(4)).is_empty());
        assert!(
            join(&[9.0; 4], &[None; 4], &row(4)).is_empty(),
            "no one's land"
        );
        // Each state alone: one part in 1000 is too little.
        let alone: Vec<_> = (0..1000).map(|s| vec![s]).collect();
        assert!(join(&vec![1.0; 1000], &vec![Some(0); 1000], &alone).is_empty());
    }
}
