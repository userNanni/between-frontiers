//! EF1, the last plant of a kind in a country (`docs/economy.pt-BR.md`, "A última fábrica de um
//! tipo"). A plant wears out in whole levels, so a country with a single level of a kind loses
//! all of it on one January, however well it pays, and a country without a building trade cannot
//! build one: the first builder waits for the points only a builder makes. Two rules, each
//! behind its switch:
//!
//! - `game::Switches::last_plant_upkeep`: the country's fund pays each January for the year's
//!   wear of a last level that earns, in goods and building work; the part it cannot pay, or
//!   that the market has nothing of, wears out as before.
//! - `game::Switches::builder_from_goods`: where no builder is left, the first in the fund's
//!   queue goes up by hand: the fund buys the materials and pays the hands, over half a year.

use std::sync::atomic::{AtomicI64, Ordering};

use laplace_schelling::Fixed;

use super::catalogue::Catalogue;
use super::monthly::{level_capital, market_wages};
use super::state::{Market, Region};
use super::{Economy, fill, plant_tfp, prof};
use crate::game::GameWorld;

/// Months a builder raised by hand takes when nothing is short: a work's fastest pace
/// (`construction::MIN_WEEKS`).
const MONTHS: i64 = 6;

/// What the two rules did over a run, for the bench only (never read by the simulation): the
/// last levels kept (one a year each), the value ordered for them, the months of building by
/// hand, their materials and their wages; money in whole reference units.
pub static DONE: [AtomicI64; 5] = [const { AtomicI64::new(0) }; 5];

fn note(i: usize, v: i64) {
    DONE[i].fetch_add(v, Ordering::Relaxed);
}

/// The year's upkeep of one last level.
#[derive(Clone, Debug, PartialEq)]
pub struct Upkeep {
    pub region: usize,
    pub kind: u16,
    /// Share of the year's wear made good, 0–1.
    pub kept: Fixed,
    /// What the fund orders, construction points among the goods.
    pub goods: Vec<(u16, Fixed)>,
    /// The order at today's prices.
    pub cost: Fixed,
}

/// The last levels the funds keep up this January, best return first within each fund's cash.
/// `wear` is the year's wear of a level.
pub fn upkeep(cat: &Catalogue, world: &GameWorld, wear: Fixed) -> Vec<Upkeep> {
    let econ = &world.econ;
    // By market and kind: the levels, and where the last one seen stands.
    let nk = cat.buildings.len();
    let mut levels = vec![(0i64, 0usize); nk * econ.markets.len()];
    for (ri, r) in econ.regions.iter().enumerate() {
        for p in r.plants.iter().filter(|p| p.levels > 0) {
            let e = &mut levels[usize::from(r.market) * nk + usize::from(p.kind)];
            *e = (e.0 + p.levels, ri);
        }
    }
    let mut out = Vec::new();
    for (mi, m) in econ.markets.iter().enumerate() {
        let mut list: Vec<(Fixed, Upkeep)> = Vec::new();
        for (kind, b) in cat.buildings.iter().enumerate() {
            let (n, ri) = levels[mi * nk + kind];
            // The state replaces its own levels, and the crafts are left to fade.
            if n != 1 || b.public || b.informal || b.state_firm || b.traditional {
                continue;
            }
            let r = &econ.regions[ri];
            let Some(p) = r.plants.iter().find(|p| usize::from(p.kind) == kind) else {
                continue;
            };
            if p.profit <= Fixed::ZERO || world.industry.state_level(ri, p.kind) > 0 {
                continue;
            }
            let share = b.methods[usize::from(p.method)]
                .capital
                .unwrap_or(Fixed::ONE);
            let year = level_capital(cat, kind, 0, plant_tfp(r, m, b)) * share * wear;
            if year <= Fixed::ZERO {
                continue;
            }
            let (mut kept, mut goods, mut cost) = (Fixed::ZERO, Vec::new(), Fixed::ZERO);
            for &(g, part, work) in &b.construction {
                let gi = usize::from(g);
                // What nobody makes or brings in cannot mend anything.
                if m.buy_ratio[gi] <= Fixed::ZERO || m.price[gi] <= Fixed::ZERO {
                    continue;
                }
                let value = year.mul_ratio(part, 1000);
                let q = match cat.construction {
                    Some(cg) if work => value / cat.goods[usize::from(cg)].base_price,
                    _ => value / m.price[gi],
                };
                let g = if work {
                    cat.construction.unwrap_or(g)
                } else {
                    g
                };
                kept += Fixed::from_ratio(part, 1000);
                cost += q * m.price[usize::from(g)];
                goods.push((g, q));
            }
            if goods.is_empty() {
                continue;
            }
            list.push((
                p.profit / year,
                Upkeep {
                    region: ri,
                    kind: p.kind,
                    kept: kept.min(Fixed::ONE),
                    goods,
                    cost,
                },
            ));
        }
        list.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.kind.cmp(&b.1.kind)));
        // Upkeep comes before new works: the fund's cash bounds it, not what it promised them.
        let mut cash = m.pool.max(Fixed::ZERO);
        for (_, mut u) in list {
            if u.cost > cash {
                let paid = fill(cash, u.cost);
                if paid <= Fixed::ZERO {
                    break;
                }
                for (_, q) in &mut u.goods {
                    *q *= paid;
                }
                u.kept *= paid;
                u.cost = cash;
            }
            cash -= u.cost;
            out.push(u);
        }
    }
    out
}

/// The orders join the goods the fund buys week by week, at the week's price.
pub fn order(econ: &mut Economy, list: &[Upkeep]) {
    for u in list {
        let mi = usize::from(econ.regions[u.region].market);
        for &(g, q) in &u.goods {
            econ.markets[mi].construction[usize::from(g)] += q;
        }
        note(0, 1);
        note(1, u.cost.to_int_round());
    }
}

/// Whether `kind` is a building trade: its plants make construction points.
pub fn builds(cat: &Catalogue, kind: usize) -> bool {
    cat.construction.is_some_and(|cg| {
        cat.buildings[kind]
            .methods
            .iter()
            .any(|m| m.outputs.iter().any(|(g, _)| *g == cg))
    })
}

/// By market, whether no builder is left in it.
pub fn without_builder(cat: &Catalogue, econ: &Economy) -> Vec<bool> {
    let kinds: Vec<bool> = (0..cat.buildings.len()).map(|k| builds(cat, k)).collect();
    let mut out = vec![true; econ.markets.len()];
    for r in &econ.regions {
        if r.plants
            .iter()
            .any(|p| p.levels > 0 && kinds[usize::from(p.kind)])
        {
            out[usize::from(r.market)] = false;
        }
    }
    out
}

/// A month of building by hand.
struct Month {
    points: Fixed,
    goods: Vec<(u16, Fixed)>,
    wages: Fixed,
}

/// The month's step of a first builder of `points` in all, `left` to go: the materials and the
/// hands the trade's first method would take to make them, less where a material is short, and
/// no more than the fund's cash pays for.
fn month_by_hand(
    cat: &Catalogue,
    m: &Market,
    r: &Region,
    p: &super::state::Project,
    wage: Fixed,
) -> Option<Month> {
    let cg = cat.construction?;
    let b = &cat.buildings[usize::from(p.kind)];
    let hand = b.methods.first()?;
    let made = hand.outputs.iter().find(|(g, _)| *g == cg)?.1 * plant_tfp(r, m, b);
    if made <= Fixed::ZERO {
        return None;
    }
    let short: Fixed = hand
        .inputs
        .iter()
        .map(|&(g, q)| {
            super::week::input_loss_share(cat, hand, g, q)
                * (Fixed::ONE - m.buy_ratio[usize::from(g)].min(Fixed::ONE))
        })
        .sum();
    // The shortage slows the month, not the last stretch: a share of what is left would never end.
    let pace = (p.points / MONTHS).max(Fixed::EPSILON) * (Fixed::ONE - short).max(Fixed::ZERO);
    let mut points = pace.min(p.left);
    if points <= Fixed::ZERO {
        return None;
    }
    // Weeks of work of one level; the last points may be too few to count any, and still end it.
    let mut weeks = (points / made).max(Fixed::EPSILON);
    let level: Fixed = hand
        .inputs
        .iter()
        .map(|&(g, q)| q * m.price[usize::from(g)])
        .sum::<Fixed>()
        + wage * hand.workers;
    let cost = level * weeks;
    if cost > m.pool {
        let paid = fill(m.pool.max(Fixed::ZERO), cost);
        points *= paid;
        weeks *= paid;
    }
    if points <= Fixed::ZERO || weeks <= Fixed::ZERO {
        return None;
    }
    Some(Month {
        points,
        goods: hand.inputs.iter().map(|&(g, q)| (g, q * weeks)).collect(),
        wages: wage * hand.workers * weeks,
    })
}

/// The month's work on the first builder of each market without one: the first private one in
/// its queue on land the owner holds. The fund orders the materials (paid as they are bought,
/// like any work's) and pays the hands, whose savings the wages join: no money is made.
pub fn raise_first_builders(
    cat: &Catalogue,
    world: &mut GameWorld,
    wage_floor: bool,
    stopped: Option<&[bool]>,
) {
    let without = without_builder(cat, &world.econ);
    let waiting: Vec<(usize, usize)> = world
        .econ
        .markets
        .iter()
        .enumerate()
        .filter(|(mi, _)| without[*mi])
        .filter_map(|(mi, m)| {
            m.queue
                .iter()
                .position(|p| {
                    !p.public
                        && p.left > Fixed::ZERO
                        && builds(cat, usize::from(p.kind))
                        && !stopped.is_some_and(|s| s[p.region as usize])
                })
                .map(|i| (mi, i))
        })
        .collect();
    if waiting.is_empty() {
        return;
    }
    let wages = market_wages(&world.econ, wage_floor);
    let econ = &mut world.econ;
    for (mi, i) in waiting {
        let m = &econ.markets[mi];
        let ri = m.queue[i].region as usize;
        // The hands: the state's labourers, or its peasants where it has none.
        let pops = &econ.regions[ri].pops;
        let Some(hands) = [prof::LABORER, prof::PEASANT]
            .into_iter()
            .find(|&pi| pops[pi].size > 0)
        else {
            continue;
        };
        let Some(step) = month_by_hand(cat, m, &econ.regions[ri], &m.queue[i], wages[mi]) else {
            continue;
        };
        let m = &mut econ.markets[mi];
        m.queue[i].left -= step.points;
        let mut value = Fixed::ZERO;
        for (g, q) in step.goods {
            value += q * m.price[usize::from(g)];
            m.construction[usize::from(g)] += q;
        }
        m.pool -= step.wages;
        econ.regions[ri].pops[hands].savings += step.wages;
        note(2, 1);
        note(3, value.to_int_round());
        note(4, step.wages.to_int_round());
    }
}
