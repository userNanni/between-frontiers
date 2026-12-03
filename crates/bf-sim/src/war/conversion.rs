//! The war economy (EG1, the owner's recommended answer of 2026-12-02; `docs/war.pt-BR.md`,
//! "Economia de guerra"): civilian plants of goods close to a military one convert to it. The
//! military goods are made only by the buildings of `military_industry`, so converting is moving
//! levels from the civilian plant to the military plant of the same region; they pass through a
//! stock **in conversion**, idle, and the treasury pays the retooling as purchases of machinery
//! and tools. They come back the same way, to the plant they came from.
//!
//! - **The historical rule:** at war, with a military good bought below a share of what was
//!   asked, the state converts each month a share of the civilian levels of the good's sources,
//!   no more than what is missing; in peace (or with the goods bought and the military plants
//!   idle) for some months, the converted levels go back by the same share.
//! - **The player** (`GameCommand::SetWarEconomy`) fixes the share of the sources' levels to
//!   convert, at war or not; the way back follows the rule.
//!
//! Switch `war_economy`, off: the system is not scheduled and the state stays empty.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::econ::Catalogue;
use crate::game::GameWorld;

/// `data/military/war_economy.ron`, as written. Design values (see the file).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WarEconomyFile {
    /// (civilian building, military building) pairs, by key.
    pub pairs: Vec<(String, String)>,
    /// Months a level spends in conversion, each way.
    pub months: u16,
    /// The retooling of a level, as a share of the capital of a level of the military building.
    pub retool_share: f64,
    /// What the retooling buys, per mille.
    pub retool_goods: Vec<(String, i64)>,
    /// A military good bought below this share of what was asked is short.
    pub short_ratio: f64,
    /// The share of the sources' levels converted, or of the converted levels returned, a month.
    pub per_month: f64,
    /// The most of a source's levels the rule converts.
    pub ceiling: f64,
    /// The military plants' use below which, with the goods bought, the war economy is idle.
    pub idle_use: f64,
    /// Months at peace, or idle, before the levels go back.
    pub calm_months: u16,
}

/// The rules, resolved against the catalogue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WarEconomyRules {
    /// (civilian building, military building).
    pub pairs: Vec<(u16, u16)>,
    pub months: u16,
    pub retool_share: Fixed,
    pub retool_goods: Vec<(u16, i64)>,
    pub short_ratio: Fixed,
    pub per_month: Fixed,
    pub ceiling: Fixed,
    pub idle_use: Fixed,
    pub calm_months: u16,
}

impl WarEconomyFile {
    pub fn resolve(&self, cat: &Catalogue) -> Result<WarEconomyRules, String> {
        let building = |k: &str| {
            cat.building(k)
                .map(|b| b as u16)
                .ok_or_else(|| format!("military/war_economy.ron: unknown building {k}"))
        };
        let good = |k: &str| {
            cat.good(k)
                .ok_or_else(|| format!("military/war_economy.ron: unknown good {k}"))
        };
        let f = Fixed::from_f64_lossy;
        Ok(WarEconomyRules {
            pairs: self
                .pairs
                .iter()
                .map(|(a, b)| Ok((building(a)?, building(b)?)))
                .collect::<Result<_, String>>()?,
            months: self.months.max(1),
            retool_share: f(self.retool_share),
            retool_goods: self
                .retool_goods
                .iter()
                .map(|(k, w)| Ok((good(k)?, *w)))
                .collect::<Result<_, String>>()?,
            short_ratio: f(self.short_ratio),
            per_month: f(self.per_month),
            ceiling: f(self.ceiling),
            idle_use: f(self.idle_use),
            calm_months: self.calm_months,
        })
    }
}

/// Levels on their way between a civilian plant and a military one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Batch {
    pub region: u32,
    /// The civilian building and the military one.
    pub from: u16,
    pub to: u16,
    pub levels: i64,
    pub months_left: u16,
    /// Going back to the civilian plant.
    pub back: bool,
    /// What the retooling costs a week while it lasts.
    pub weekly_cost: Fixed,
}

/// Levels of a military plant that came from a civilian one, to go back to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Converted {
    pub region: u32,
    pub from: u16,
    pub to: u16,
    pub levels: i64,
}

/// `GameWorld::war_economy`: empty while the switch is off or nothing ever converted.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarEconomyState {
    /// By country: the share of the sources' levels the government fixed, per mille (`None`:
    /// the rule).
    pub fixed: Vec<Option<u16>>,
    pub batches: Vec<Batch>,
    pub converted: Vec<Converted>,
    /// By country: months in a row at peace, or with the goods bought and the military plants
    /// idle.
    pub calm: Vec<u16>,
    /// By market: the retooling the treasury buys this week (money), the sum of its batches.
    pub retool: Vec<Fixed>,
}

impl WarEconomyState {
    pub fn is_empty(&self) -> bool {
        self.fixed.iter().all(Option::is_none)
            && self.batches.is_empty()
            && self.converted.is_empty()
            && self.calm.iter().all(|c| *c == 0)
            && self.retool.iter().all(|r| *r == Fixed::ZERO)
    }

    /// The share country `ci`'s government fixed, per mille.
    pub fn fixed(&self, ci: usize) -> Option<u16> {
        self.fixed.get(ci).copied().flatten()
    }

    /// Fixes country `ci`'s share (`None`: back to the rule), cut to 1000.
    pub fn set(&mut self, ci: usize, v: Option<u16>) {
        if v.is_none() && self.fixed(ci).is_none() {
            return;
        }
        if self.fixed.len() <= ci {
            self.fixed.resize(ci + 1, None);
        }
        self.fixed[ci] = v.map(|v| v.min(1000));
    }

    /// Levels of pair (`from`, `to`) in region `ri` converted and on their way there.
    fn held(&self, ri: u32, from: u16, to: u16) -> i64 {
        let done: i64 = self
            .converted
            .iter()
            .filter(|c| (c.region, c.from, c.to) == (ri, from, to))
            .map(|c| c.levels)
            .sum();
        let going: i64 = self
            .batches
            .iter()
            .filter(|b| !b.back && (b.region, b.from, b.to) == (ri, from, to))
            .map(|b| b.levels)
            .sum();
        done + going
    }

    /// Levels in conversion in a country's regions (`market` of each region), both ways: what
    /// the screen shows.
    pub fn in_conversion(&self, region_market: impl Fn(u32) -> u16, ci: u16) -> i64 {
        self.batches
            .iter()
            .filter(|b| region_market(b.region) == ci)
            .map(|b| b.levels)
            .sum()
    }

    fn add_converted(&mut self, region: u32, from: u16, to: u16, levels: i64) {
        match self
            .converted
            .iter_mut()
            .find(|c| (c.region, c.from, c.to) == (region, from, to))
        {
            Some(c) => c.levels += levels,
            None => {
                self.converted.push(Converted {
                    region,
                    from,
                    to,
                    levels,
                });
                self.converted.sort_by_key(|c| (c.region, c.from, c.to));
            }
        }
        self.converted.retain(|c| c.levels > 0);
    }
}

impl HashState for WarEconomyState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u64(self.fixed.len() as u64);
        for v in &self.fixed {
            h.write_i64(v.map_or(-1, i64::from));
        }
        h.write_u64(self.batches.len() as u64);
        for b in &self.batches {
            h.write_u32(b.region);
            h.write_u16(b.from);
            h.write_u16(b.to);
            h.write_i64(b.levels);
            h.write_u16(b.months_left);
            h.write_u8(u8::from(b.back));
            b.weekly_cost.hash_state(h);
        }
        h.write_u64(self.converted.len() as u64);
        for c in &self.converted {
            h.write_u32(c.region);
            h.write_u16(c.from);
            h.write_u16(c.to);
            h.write_i64(c.levels);
        }
        h.write_u64(self.calm.len() as u64);
        for c in &self.calm {
            h.write_u16(*c);
        }
        h.write_u64(self.retool.len() as u64);
        for r in &self.retool {
            r.hash_state(h);
        }
    }
}

/// What a market's retooling buys this week: the money spread on the rules' goods at `price`.
pub fn retool_orders(rules: &WarEconomyRules, money: Fixed, price: &[Fixed]) -> Vec<(u16, Fixed)> {
    let weight: i64 = rules.retool_goods.iter().map(|(_, w)| *w).sum();
    if money <= Fixed::ZERO || weight <= 0 {
        return Vec::new();
    }
    rules
        .retool_goods
        .iter()
        .filter(|(g, _)| price[*g as usize].is_positive())
        .map(|&(g, w)| (g, money.mul_ratio(w, weight) / price[g as usize]))
        .collect()
}

/// One month of a country's war economy, from what it sees: the levels to start converting
/// (region, from, to, levels) and those to start sending back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub forward: Vec<(u32, u16, u16, i64)>,
    pub back: Vec<(u32, u16, u16, i64)>,
    pub calm: u16,
}

/// The monthly system (scheduled with `Switches::war_economy`).
pub struct WarEconomy {
    pub cat: Arc<Catalogue>,
    pub rules: Arc<WarEconomyRules>,
}

pub struct Changes {
    pub plans: Vec<Plan>,
}

/// The method a military plant new in a region starts with: that of the country's plant of the
/// kind with the most levels, or the first (the owner's E1).
fn method_in_country(world: &GameWorld, ci: u16, kind: u16) -> u8 {
    world
        .econ
        .regions
        .iter()
        .filter(|r| r.market == ci)
        .flat_map(|r| r.plants.iter().filter(|p| p.kind == kind && p.levels > 0))
        .max_by_key(|p| p.levels)
        .map_or(0, |p| p.method)
}

/// The levels of a plant the state owns (`econ::industry`): they stay put.
fn state_owned(world: &GameWorld, ri: usize, kind: u16) -> i64 {
    world
        .industry
        .state_levels
        .get(ri)
        .and_then(|v| v.iter().find(|(k, _)| *k == kind))
        .map_or(0, |(_, l)| *l)
}

fn ceil(x: Fixed) -> i64 {
    let f = x.to_int_floor();
    if Fixed::from_int(f) < x { f + 1 } else { f }
}

fn levels_of(world: &GameWorld, ri: usize, kind: u16) -> i64 {
    world.econ.regions[ri]
        .plants
        .iter()
        .find(|p| p.kind == kind)
        .map_or(0, |p| p.levels)
}

impl WarEconomy {
    /// The military good a military building makes (its first method's first output).
    fn good_of(&self, kind: u16) -> Option<u16> {
        self.cat.buildings[kind as usize]
            .methods
            .first()?
            .outputs
            .first()
            .map(|(g, _)| *g)
    }

    /// One country's plan for the month.
    pub fn plan(&self, world: &GameWorld, ci: usize) -> Plan {
        let r = &*self.rules;
        let st = &world.war_economy;
        let m = &world.econ.markets[ci];
        let at_war = super::budget::at_war(world, ci);
        let fixed = st.fixed(ci);
        let regions: Vec<usize> = (0..world.econ.regions.len())
            .filter(|&ri| world.econ.regions[ri].market as usize == ci)
            .collect();
        let mut plan = Plan::default();
        // The goods short this month, and how many levels of their makers would fill them.
        let mut short_levels: Vec<(u16, i64)> = Vec::new();
        let mut all_bought = true;
        let mut idle = true;
        let mut tos: Vec<u16> = r.pairs.iter().map(|p| p.1).collect();
        tos.sort_unstable();
        tos.dedup();
        for &to in &tos {
            let Some(g) = self.good_of(to) else { continue };
            let gi = g as usize;
            let ratio = m.buy_ratio.get(gi).copied().unwrap_or(Fixed::ONE);
            if ratio < Fixed::ONE - Fixed::from_ratio(1, 1000) {
                all_bought = false;
            }
            // The military plants' use, by their levels.
            let (mut lv, mut used) = (0i64, Fixed::ZERO);
            for &ri in &regions {
                for p in world.econ.regions[ri]
                    .plants
                    .iter()
                    .filter(|p| p.kind == to)
                {
                    lv += p.levels;
                    used += p.utilization * p.levels;
                }
            }
            if lv > 0 && used / lv >= r.idle_use {
                idle = false;
            }
            if ratio < r.short_ratio {
                let missing =
                    m.demand.get(gi).copied().unwrap_or(Fixed::ZERO) * (Fixed::ONE - ratio);
                let method = method_in_country(world, ci as u16, to) as usize;
                let per_level = self.cat.buildings[to as usize]
                    .methods
                    .get(method)
                    .and_then(|me| me.outputs.iter().find(|(x, _)| *x == g))
                    .map_or(Fixed::ZERO, |(_, q)| *q);
                if per_level.is_positive() {
                    let n = ceil(missing / per_level).max(0);
                    short_levels.push((to, n));
                }
            }
        }
        // Counted only where something converted: elsewhere the state stays empty (and the
        // world keeps its hash).
        let has = st
            .converted
            .iter()
            .any(|c| world.econ.regions[c.region as usize].market as usize == ci);
        let calm = has && (!at_war || (all_bought && idle));
        plan.calm = if calm {
            st.calm.get(ci).copied().unwrap_or(0).saturating_add(1)
        } else {
            0
        };
        // The levels on their way to each military building already count.
        let going = |to: u16| -> i64 {
            st.batches
                .iter()
                .filter(|b| !b.back && b.to == to)
                .filter(|b| world.econ.regions[b.region as usize].market as usize == ci)
                .map(|b| b.levels)
                .sum()
        };
        // Forward: the rule at war for the short goods, or the share the government fixed.
        let ceiling = fixed.map_or(r.ceiling, |v| Fixed::from_ratio(i64::from(v), 1000));
        for &(from, to) in &r.pairs {
            let mut need = match fixed {
                Some(_) => i64::MAX,
                None if at_war => short_levels
                    .iter()
                    .find(|(t, _)| *t == to)
                    .map_or(0, |(_, n)| (*n - going(to)).max(0)),
                None => 0,
            };
            for &ri in &regions {
                if need <= 0 {
                    break;
                }
                let held = st.held(ri as u32, from, to)
                    + plan
                        .forward
                        .iter()
                        .filter(|x| (x.0, x.1, x.2) == (ri as u32, from, to))
                        .map(|x| x.3)
                        .sum::<i64>();
                let taken: i64 = plan
                    .forward
                    .iter()
                    .filter(|x| (x.0, x.1) == (ri as u32, from))
                    .map(|x| x.3)
                    .sum();
                let here = levels_of(world, ri, from) - taken;
                let free = here - state_owned(world, ri, from);
                let original = here + held;
                let room = (Fixed::from_int(original) * ceiling).to_int_floor() - held;
                let pace = ceil(Fixed::from_int(original) * r.per_month);
                let n = need.min(free).min(room).min(pace);
                if n > 0 {
                    plan.forward.push((ri as u32, from, to, n));
                    need -= n;
                }
            }
        }
        // Back: after months of calm, a share a month of the converted levels; or what is above
        // the share the government fixed.
        for c in st
            .converted
            .iter()
            .filter(|c| world.econ.regions[c.region as usize].market as usize == ci)
        {
            let n = match fixed {
                Some(v) => {
                    let here = levels_of(world, c.region as usize, c.from);
                    let target = (Fixed::from_int(here + c.levels)
                        * Fixed::from_ratio(i64::from(v), 1000))
                    .to_int_floor();
                    (c.levels - target).max(0)
                }
                None if plan.calm >= r.calm_months => ceil(Fixed::from_int(c.levels) * r.per_month),
                None => 0,
            };
            let there = levels_of(world, c.region as usize, c.to);
            let n = n.min(c.levels).min(there);
            if n > 0 {
                plan.back.push((c.region, c.from, c.to, n));
            }
        }
        plan
    }
}

impl System<GameWorld> for WarEconomy {
    type Changes = Changes;

    fn name(&self) -> &'static str {
        "war-economy"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 9 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .write(crate::econ::week::ECON)
            .read(super::state::WAR)
    }

    fn compute(&self, _ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        let n = world.econ.markets.len();
        Changes {
            plans: (0..n).map(|ci| self.plan(world, ci)).collect(),
        }
    }

    fn apply(&self, _ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        let r = &*self.rules;
        let cat = &*self.cat;
        let n = world.econ.markets.len();
        let mut st = std::mem::take(&mut world.war_economy);
        // The batches under way: a month less; those done arrive.
        let mut done = Vec::new();
        for b in &mut st.batches {
            b.months_left = b.months_left.saturating_sub(1);
            if b.months_left == 0 {
                done.push(*b);
            }
        }
        st.batches.retain(|b| b.months_left > 0);
        for b in done {
            let ri = b.region as usize;
            let ci = world.econ.regions[ri].market;
            if b.back {
                world.econ.regions[ri].plant_mut(b.from).levels += b.levels;
            } else {
                let method = method_in_country(world, ci, b.to);
                let p = world.econ.regions[ri].plant_mut(b.to);
                if p.levels == 0 {
                    p.method = method;
                }
                p.levels += b.levels;
                st.add_converted(b.region, b.from, b.to, b.levels);
            }
        }
        if st.calm.len() < n && changes.plans.iter().any(|p| p.calm > 0) {
            st.calm.resize(n, 0);
        }
        for (ci, plan) in changes.plans.into_iter().enumerate() {
            if let Some(c) = st.calm.get_mut(ci) {
                *c = plan.calm;
            }
            // A treasury in the red starts no retooling.
            let can = world.econ.markets[ci].treasury.is_positive();
            let tfp = world.econ.markets[ci].tfp;
            let cost = |to: u16, levels: i64| {
                crate::econ::monthly::level_capital(cat, to as usize, 0, tfp)
                    * r.retool_share
                    * levels
                    / (i64::from(r.months) * 52 / 12).max(1)
            };
            for (ri, from, to, levels) in plan.forward.into_iter().filter(|_| can) {
                let p = world.econ.regions[ri as usize].plant_mut(from);
                let levels = levels.min(p.levels);
                if levels <= 0 {
                    continue;
                }
                p.levels -= levels;
                st.batches.push(Batch {
                    region: ri,
                    from,
                    to,
                    levels,
                    months_left: r.months,
                    back: false,
                    weekly_cost: cost(to, levels),
                });
            }
            for (ri, from, to, levels) in plan.back.into_iter().filter(|_| can) {
                let p = world.econ.regions[ri as usize].plant_mut(to);
                let levels = levels.min(p.levels);
                if levels <= 0 {
                    continue;
                }
                p.levels -= levels;
                st.add_converted(ri, from, to, -levels);
                st.batches.push(Batch {
                    region: ri,
                    from,
                    to,
                    levels,
                    months_left: r.months,
                    back: true,
                    weekly_cost: cost(to, levels),
                });
            }
        }
        // What each market's treasury buys a week for its batches.
        let mut retool = vec![Fixed::ZERO; n];
        for b in &st.batches {
            let ci = world.econ.regions[b.region as usize].market as usize;
            retool[ci] += b.weekly_cost;
        }
        st.retool = if retool.iter().all(|x| *x == Fixed::ZERO) {
            Vec::new()
        } else {
            retool
        };
        world.war_economy = st;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retooling_buys_the_goods_by_their_weights() {
        let rules = WarEconomyRules {
            pairs: vec![],
            months: 6,
            retool_share: Fixed::from_ratio(1, 4),
            retool_goods: vec![(0, 700), (1, 300)],
            short_ratio: Fixed::from_ratio(8, 10),
            per_month: Fixed::from_ratio(1, 10),
            ceiling: Fixed::from_ratio(8, 10),
            idle_use: Fixed::from_ratio(8, 10),
            calm_months: 3,
        };
        let price = [Fixed::from_int(2), Fixed::ONE];
        let o = retool_orders(&rules, Fixed::from_int(100), &price);
        assert_eq!(o, vec![(0, Fixed::from_int(35)), (1, Fixed::from_int(30))]);
        assert!(retool_orders(&rules, Fixed::ZERO, &price).is_empty());
    }

    #[test]
    fn converted_levels_are_counted_by_pair_and_leave_at_zero() {
        let mut st = WarEconomyState::default();
        st.add_converted(3, 10, 20, 5);
        st.add_converted(3, 10, 20, 2);
        assert_eq!(st.held(3, 10, 20), 7);
        st.add_converted(3, 10, 20, -7);
        assert!(st.converted.is_empty());
        assert!(st.is_empty());
    }
}
