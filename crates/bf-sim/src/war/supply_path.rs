//! FN1, supply by the path (switch `supply_path`, docs/war.pt-BR.md, "Suprimento: o que chega à
//! frente"): what reaches each front is what the route from the base carries, leg by leg
//! (`calc::supply`), times the ammunition the market delivered.
//!
//! - **Route:** from the capital's state, through the states the country controls, to the
//!   state it holds at the front, the shortest by the distance between the states' centres; a
//!   front whose land does not reach the capital starts at a port the country controls there,
//!   after a sea leg from its home ports (the sea graph, or `overseas_km` without it).
//! - **Capacity of a leg:** the transport the state it enters used last week, in lots, times
//!   `requisition` (the share the army takes, or the one the government fixed: IU1,
//!   `GameWorld::war_levers`) and `tkm_per_transport_lot`; the routes that
//!   enter the same state share it by the tonne-kilometres each asks there. The sea leg has no
//!   limit (the merchant fleet is not followed: dependency).
//! - **Need:** `need_kg_man_day` for each man on the front, a week.
//! - **Cut off:** a front no route reaches gets `cut_off` of its need (what the troops carry and
//!   take from the land).

use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::calc::{self, Leg};
use super::catalogue::{Mode, Rules};
use super::fight::FightSetup;
use crate::game::GameWorld;
use crate::sea::RouteOptions;

/// The rules of the supply by the path (`data/military/rules.ron`, `supply_path`). All are
/// DESIGN values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplyPathRules {
    /// What a man on the front needs a day, kg: food, ammunition, fuel and parts.
    pub need_kg_man_day: u32,
    /// Share of a state's transport the army takes for its fronts, per mille.
    pub requisition: u32,
    /// Share of its need a front no route reaches gets, per mille.
    pub cut_off: u32,
    /// Km of the sea leg to a front overseas when the sea graph is absent.
    pub overseas_km: u32,
}

/// What the supply by the path needs, built at load with the switch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupplyPathSetup {
    pub rules: SupplyPathRules,
    /// Index of the `transportation` good among the local goods.
    pub transport: usize,
    /// FN1b (`Switches::army_transport`): the army buys the transport its routes ask in each
    /// state it crosses, which the state's other buyers then lack; off, it reads a share of what
    /// the state used.
    pub buys: bool,
}

/// FN1b: the transport the army ordered in each region last week, lots, by region index (the
/// week of the economy adds it to the region's demand and the treasury pays for what arrives).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmyTransport {
    pub orders: Vec<(u32, Fixed)>,
}

impl ArmyTransport {
    pub fn is_empty(&self) -> bool {
        self.orders.is_empty()
    }

    /// The lots ordered in region `r`.
    pub fn lots(&self, r: u32) -> Fixed {
        self.orders
            .binary_search_by_key(&r, |(k, _)| *k)
            .map_or(Fixed::ZERO, |i| self.orders[i].1)
    }
}

impl HashState for ArmyTransport {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.orders.len());
        for (r, q) in &self.orders {
            h.write_u32(*r);
            q.hash_state(h);
        }
    }
}

/// A week of the supply by the path: the share of its need each front gets, by (country, state
/// it holds at the front), with the route that carries it, and the army's transport orders
/// (FN1b; empty off), by region.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SupplyWeek {
    pub fill: BTreeMap<(u16, u16), Fixed>,
    pub routes: BTreeMap<(u16, u16), RouteFill>,
    pub orders: Vec<(u32, Fixed)>,
}

/// What a front's route carried this week, for the screen (the bottleneck the design leaves to
/// it): the share of the need, whether no route reached it, the sea leg, the states entered, and
/// the state whose leg carries least.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteFill {
    pub fill: Fixed,
    /// No route reached the front: it gets `cut_off`.
    pub cut: bool,
    pub sea_km: Option<i64>,
    /// The states entered from the base, in order, with the km of each leg.
    pub legs: Vec<(u16, i64)>,
    /// The state of the leg that carries least (none on a sea-only route).
    pub bottleneck: Option<u16>,
    /// Tonnes a week the front needs.
    pub need_t: Fixed,
}

fn milli(v: u32) -> Fixed {
    Fixed::from_ratio(i64::from(v), 1000)
}

/// The km between the centres of two states; 1 when either is unknown.
fn km(setup: &FightSetup, a: u16, b: u16) -> i64 {
    match (setup.centre_km.get(&a), setup.centre_km.get(&b)) {
        (Some(&(x0, y0)), Some(&(x1, y1))) => {
            let (dx, dy) = (i128::from(x1 - x0), i128::from(y1 - y0));
            ((dx * dx + dy * dy).max(0) as u128).isqrt().max(1) as i64
        }
        _ => 1,
    }
}

/// A route: the sea leg's km (if it starts at a port), then the states entered, with the km of
/// each leg.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Route {
    pub sea_km: Option<i64>,
    pub legs: Vec<(u16, i64)>,
}

/// Shortest routes, by land, from `sources` (state, km already travelled, sea km) through
/// `held`, to every state of `held` reached.
fn routes(
    setup: &FightSetup,
    held: &BTreeSet<u16>,
    sources: &[(u16, i64, Option<i64>)],
) -> BTreeMap<u16, Route> {
    let mut dist: BTreeMap<u16, i64> = BTreeMap::new();
    let mut prev: BTreeMap<u16, u16> = BTreeMap::new();
    let mut start: BTreeMap<u16, Option<i64>> = BTreeMap::new();
    let mut heap = BinaryHeap::new();
    for &(s, d, sea) in sources {
        if held.contains(&s) && dist.get(&s).is_none_or(|&x| d < x) {
            dist.insert(s, d);
            start.insert(s, sea);
            heap.push(std::cmp::Reverse((d, s)));
        }
    }
    while let Some(std::cmp::Reverse((d, s))) = heap.pop() {
        if dist.get(&s).is_some_and(|&x| d > x) {
            continue;
        }
        for &t in setup.neighbours.get(&s).map_or(&[][..], Vec::as_slice) {
            if !held.contains(&t) {
                continue;
            }
            let nd = d + km(setup, s, t);
            if dist.get(&t).is_none_or(|&x| nd < x) {
                dist.insert(t, nd);
                prev.insert(t, s);
                start.remove(&t);
                heap.push(std::cmp::Reverse((nd, t)));
            }
        }
    }
    dist.keys()
        .map(|&t| {
            let mut legs = Vec::new();
            let mut at = t;
            while let Some(&p) = prev.get(&at) {
                legs.push((at, km(setup, p, at)));
                at = p;
            }
            legs.reverse();
            let sea_km = start.get(&at).copied().flatten();
            (t, Route { sea_km, legs })
        })
        .collect()
}

/// The route of each front state of `c` in `fronts`; `None` for one no route reaches.
pub fn routes_of(
    sp: &SupplyPathSetup,
    setup: &FightSetup,
    held: &BTreeSet<u16>,
    capital: Option<u16>,
    fronts: &BTreeSet<u16>,
) -> BTreeMap<u16, Option<Route>> {
    let home = capital
        .filter(|s| held.contains(s))
        .map(|s| routes(setup, held, &[(s, 0, None)]))
        .unwrap_or_default();
    let missing: Vec<u16> = fronts
        .iter()
        .copied()
        .filter(|s| !home.contains_key(s))
        .collect();
    let mut away = BTreeMap::new();
    if !missing.is_empty() {
        // Ports the country holds outside the capital's land, after the sea leg from its home
        // ports.
        let sea = setup.sea.as_ref().map(|s| &s.graph);
        let zones_of = |states: &mut dyn Iterator<Item = u16>| -> Vec<u16> {
            let mut z: Vec<u16> = match sea {
                Some(g) => states
                    .flat_map(|s| g.ports_of(s).iter().map(|(z, _)| *z))
                    .collect(),
                None => Vec::new(),
            };
            z.sort_unstable();
            z.dedup();
            z
        };
        let home_zones = zones_of(&mut home.keys().copied());
        let reach = sea.filter(|_| !home_zones.is_empty()).map(|g| {
            g.reach(
                &home_zones,
                &BTreeSet::new(),
                &RouteOptions::open("9999-12-31"),
            )
            .0
        });
        let sources: Vec<(u16, i64, Option<i64>)> = held
            .iter()
            .filter(|s| !home.contains_key(s))
            .filter_map(|&s| {
                let km = match (sea, &reach) {
                    (Some(g), Some(dist)) => g
                        .ports_of(s)
                        .iter()
                        .filter_map(|(z, _)| dist.get(usize::from(*z)).copied())
                        .filter(|&d| d != u32::MAX)
                        .min()
                        .map(i64::from)?,
                    (Some(g), None) if !g.ports_of(s).is_empty() => i64::from(sp.rules.overseas_km),
                    (None, _) => i64::from(sp.rules.overseas_km),
                    _ => return None,
                };
                Some((s, km, Some(km)))
            })
            .collect();
        if !sources.is_empty() {
            away = routes(setup, held, &sources);
        }
    }
    fronts
        .iter()
        .map(|&s| (s, home.get(&s).or_else(|| away.get(&s)).cloned()))
        .collect()
}

/// Each state's transport last week: (the region that stands for it, lots used, lots the other
/// buyers asked, the share of the demand met). The army's own order is left out of the other
/// buyers' demand.
fn transport(sp: &SupplyPathSetup, world: &GameWorld) -> BTreeMap<u16, (u32, Fixed, Fixed, Fixed)> {
    let mut out: BTreeMap<u16, (u32, Fixed, Fixed, Fixed)> = BTreeMap::new();
    for (ri, r) in world.econ.regions.iter().enumerate() {
        if let Some(l) = r.local.get(sp.transport) {
            let (demand, buy) = (l.demand.max(Fixed::ZERO), l.buy.max(Fixed::ZERO));
            let own = world.army_transport.lots(ri as u32);
            let e = out
                .entry(r.state)
                .or_insert((ri as u32, Fixed::ZERO, Fixed::ZERO, buy));
            e.1 += demand * buy;
            e.2 += (demand - own).max(Fixed::ZERO);
        }
    }
    out
}

/// The share of its need each front gets by its route, by (country, state it holds at the
/// front), for the `men` on each.
pub fn fills(
    sp: &SupplyPathSetup,
    rules: &Rules,
    setup: &FightSetup,
    world: &GameWorld,
    men: &BTreeMap<(u16, u16), u64>,
) -> SupplyWeek {
    let mut held: BTreeMap<u16, BTreeSet<u16>> = BTreeMap::new();
    for (ri, r) in world.econ.regions.iter().enumerate() {
        let c = world.war.fighting.controller(ri as u32, r.market);
        held.entry(c).or_default().insert(r.state);
    }
    let mut fronts: BTreeMap<u16, BTreeSet<u16>> = BTreeMap::new();
    for &(c, s) in men.keys() {
        fronts.entry(c).or_default().insert(s);
    }
    let need = |m: u64| -> Fixed {
        Fixed::from_ratio(
            (u128::from(m) * u128::from(sp.rules.need_kg_man_day) * 7).min(i64::MAX as u128) as i64,
            1000,
        )
    };
    // Every route, then the tonne-kilometres asked of each state.
    let mut all: BTreeMap<(u16, u16), Option<Route>> = BTreeMap::new();
    for (&c, fs) in &fronts {
        let tag = world
            .countries
            .iter()
            .nth(usize::from(c))
            .map(|(_, x)| &x.tag);
        let capital = tag.and_then(|t| setup.capitals.get(t)).copied();
        let empty = BTreeSet::new();
        let h = held.get(&c).unwrap_or(&empty);
        for (s, r) in routes_of(sp, setup, h, capital, fs) {
            all.insert((c, s), r);
        }
    }
    let mut asked: BTreeMap<u16, Fixed> = BTreeMap::new();
    // The country whose routes cross each state (the one that controls it).
    let mut whose: BTreeMap<u16, u16> = BTreeMap::new();
    for (k, r) in &all {
        if let Some(r) = r {
            let t = need(men[k]);
            for &(s, d) in &r.legs {
                *asked.entry(s).or_default() += t * d;
                whose.entry(s).or_insert(k.0);
            }
        }
    }
    let used = transport(sp, world);
    let lot = rules.tkm_per_transport_lot;
    // IU1: the share the country's government fixed, or the rule's.
    let share_of = |s: u16| {
        let fixed = whose
            .get(&s)
            .and_then(|&c| world.war_levers.requisition_of(c));
        milli(fixed.map_or(sp.rules.requisition, u32::from))
    };
    // The tonne-kilometres a week the army has in each state: off FN1b a share of what the
    // state used; with it, what it orders (what its routes ask, at most the share of the other
    // buyers' demand) times the share of the demand the state met last week.
    let mut orders: Vec<(u32, Fixed)> = Vec::new();
    let mut cap: BTreeMap<u16, Fixed> = BTreeMap::new();
    for (&s, &tkm) in &asked {
        let Some(&(r, use_, others, buy)) = used.get(&s) else {
            continue;
        };
        let share = share_of(s);
        if sp.buys {
            let want = if lot.is_positive() {
                tkm / lot
            } else {
                Fixed::ZERO
            };
            let order = want.min(others * share).max(Fixed::ZERO);
            if order.is_positive() {
                orders.push((r, order));
            }
            cap.insert(s, order * buy * lot);
        } else {
            cap.insert(s, use_ * (share * lot));
        }
    }
    orders.sort_by_key(|(r, _)| *r);
    let mut fill = BTreeMap::new();
    let mut routes = BTreeMap::new();
    for (k, r) in all {
        let t = need(men[&k]);
        let out = match r {
            None => RouteFill {
                fill: milli(sp.rules.cut_off),
                cut: true,
                need_t: t,
                ..RouteFill::default()
            },
            Some(r) => {
                let mut legs: Vec<Leg> = Vec::new();
                if let Some(d) = r.sea_km {
                    legs.push(Leg {
                        mode: Mode::Sea,
                        km: Fixed::from_int(d),
                        capacity_tkm: Fixed::MAX,
                        interdiction: Fixed::ZERO,
                    });
                }
                for &(s, d) in &r.legs {
                    let cap = cap.get(&s).copied().unwrap_or(Fixed::ZERO);
                    let total = asked.get(&s).copied().unwrap_or(Fixed::ZERO);
                    let mine = t * d;
                    let cap = if total > mine && total.is_positive() {
                        cap * (mine / total)
                    } else {
                        cap
                    };
                    legs.push(Leg {
                        mode: Mode::Rail,
                        km: Fixed::from_int(d),
                        capacity_tkm: cap,
                        interdiction: Fixed::ZERO,
                    });
                }
                let (f, bottleneck) = if t.is_positive() {
                    let s = calc::supply(rules, t, &legs);
                    let land = usize::from(r.sea_km.is_some());
                    (
                        s.fill,
                        s.bottleneck
                            .and_then(|b| b.checked_sub(land))
                            .and_then(|b| r.legs.get(b))
                            .map(|l| l.0),
                    )
                } else {
                    (Fixed::ONE, None)
                };
                RouteFill {
                    fill: f,
                    cut: false,
                    sea_km: r.sea_km,
                    legs: r.legs,
                    bottleneck,
                    need_t: t,
                }
            }
        };
        fill.insert(k, out.fill);
        routes.insert(k, out);
    }
    SupplyWeek {
        fill,
        routes,
        orders,
    }
}
