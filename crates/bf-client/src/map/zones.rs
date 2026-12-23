//! Trade zones: the states that buy and sell most now, as a glow on the map up close. What they
//! trade is worked out from the simulation's last week, so the zones move as the century goes.

use bf_sim::econ::Catalogue;
use bf_sim::game::GameWorld;
use egui::{Mesh, Pos2, Rect, Shape, Vec2};
use laplace_schelling::Fixed;

use super::{Camera, cities::Cities};
use crate::world::World;

/// The least part of what the world trades that makes a zone of a state, and the most zones.
const LEAST: f64 = 0.0015;
const MOST: usize = 60;

/// A state among those that trade most.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    /// Index in `World::states`.
    pub state: usize,
    /// Its part of what all the states buy and sell, 0 to 1.
    pub share: f64,
}

/// The zones of the world as it stands, the greatest first.
pub fn read(world: &GameWorld, cat: &Catalogue) -> Vec<Zone> {
    greatest(&traded(world, cat))
}

fn greatest(traded: &[f64]) -> Vec<Zone> {
    let all: f64 = traded.iter().sum();
    let mut out: Vec<Zone> = traded
        .iter()
        .enumerate()
        .map(|(state, v)| Zone {
            state,
            share: v / all.max(1.0),
        })
        .filter(|z| z.share >= LEAST)
        .collect();
    out.sort_by(|a, b| b.share.total_cmp(&a.share).then(a.state.cmp(&b.state)));
    out.truncate(MOST);
    out
}

/// What each state (index in `World::states`) sold and bought last week, at its market's prices:
/// only goods that travel, not services nor what clears inside the state. What its plants made and
/// sold, what they used, and its part, by income, of what the market bought besides.
pub fn traded(world: &GameWorld, cat: &Catalogue) -> Vec<f64> {
    let econ = &world.econ;
    let f = |x: Fixed| x.to_f64_lossy();
    let travels: Vec<bool> = cat.goods.iter().map(|g| g.tradable && !g.local).collect();
    let mut out = Vec::new();
    let mut income = vec![0.0; econ.markets.len()];
    let mut used = vec![0.0; econ.markets.len()];
    let place = |r: &bf_sim::econ::Region| usize::from(r.state).checked_sub(1);
    let earned = |r: &bf_sim::econ::Region| r.pops.iter().map(|p| f(p.income)).sum::<f64>();
    for r in &econ.regions {
        let (Some(at), Some(m)) = (place(r), econ.markets.get(usize::from(r.market))) else {
            continue;
        };
        if out.len() <= at {
            out.resize(at + 1, 0.0);
        }
        let value = |goods: &[(u16, Fixed)], ratio: Option<&[Fixed]>| -> f64 {
            goods
                .iter()
                .map(|&(g, q)| (usize::from(g), q))
                .filter(|&(g, _)| travels[g])
                .map(|(g, q)| f(q) * f(m.price[g]) * ratio.map_or(1.0, |r| f(r[g])))
                .sum()
        };
        for p in &r.plants {
            let b = &cat.buildings[usize::from(p.kind)];
            let method = &b.methods[usize::from(p.method)];
            let run = p.levels as f64
                * f(p.staffing * bf_sim::econ::plant_tfp(r, m, b))
                * f(p.utilization)
                * f(p.input_ratio);
            let inputs = run * value(&method.inputs, None);
            out[at] += run * value(&method.outputs, Some(&m.sell_ratio)) + inputs;
            used[usize::from(r.market)] += inputs;
        }
        income[usize::from(r.market)] += earned(r);
    }
    // The households' part, and the state's: the market's purchases that no plant made.
    let rest: Vec<f64> = econ
        .markets
        .iter()
        .zip(&used)
        .map(|(m, used)| {
            let bought: f64 = (0..cat.goods.len())
                .filter(|&g| travels[g])
                .map(|g| {
                    let exports = (-f(m.net_import[g])).max(0.0);
                    (f(m.demand[g]) - exports).max(0.0) * f(m.buy_ratio[g]) * f(m.price[g])
                })
                .sum();
            (bought - used).max(0.0)
        })
        .collect();
    for r in &econ.regions {
        let mi = usize::from(r.market);
        if let Some(at) = place(r)
            && income.get(mi).is_some_and(|all| *all > 0.0)
        {
            out[at] += rest[mi] * earned(r) / income[mi];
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

/// Lays the zones in `sight` on the map, `shown` from 0 to 1, each around the city of its state.
pub fn paint(
    painter: &egui::Painter,
    rect: Rect,
    camera: &Camera,
    world: &World,
    cities: &Cities,
    shown: f32,
) {
    let greatest = world.live_zones.first().map_or(1.0, |z| z.share);
    for z in world.live_zones.iter() {
        let Some(state) = world.states.get(z.state) else {
            continue;
        };
        let at = cities
            .of_state(z.state)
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

    #[test]
    fn the_zones_are_the_states_that_trade_most() {
        let mut traded = vec![1.0; 900];
        traded[7] = 60.0;
        traded[200] = 90.0;
        let zones = greatest(&traded);
        assert_eq!(
            zones.iter().map(|z| z.state).collect::<Vec<_>>(),
            [200, 7],
            "one part in 1048 makes no zone"
        );
        assert!(greatest(&vec![1.0; 100]).len() == MOST);
        assert!(greatest(&[]).is_empty() && greatest(&[0.0; 4]).is_empty());
        assert!(reach(zones[0].share) >= reach(zones[1].share));
        assert!(
            strength(zones[0].share, zones[0].share) > strength(zones[1].share, zones[0].share)
        );
    }
}
