//! How fast the farms take up the tractor (`game::Switches::tractor_pace_by_gain`, off; TR1,
//! docs/trades-1925.pt-BR.md, "O ritmo da troca para o trator").
//! A farm still changes only where the tractor earns more; what the rule bounds is how many
//! levels of a country cross in a month (`econ::quota`), by a switch or as a new level alike.
//!
//! The share of a country's levels with a tractor looks for the logit that the year and the price
//! of the machine against the land's pay give it, in the equation of Olmstead and Rhode (2001).

use std::sync::Arc;

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};

use super::quota::{LEVEL, PPB, Quota, logistic_month};
use super::state::Region;
use super::week::ECON;
use super::{Catalogue, Economy};
use crate::game::GameWorld;

/// ln 2, parts per billion.
const LN2: i128 = 693_147_181;

/// Share of the US farms with a tractor in 1925 (Olmstead and Rhode, "Reshaping the Landscape",
/// 2001, table 1).
pub const US_1925: f64 = 0.074;
/// Its logit, parts per billion.
const US_1925_LOGIT: i128 = -2_526_809_000;
/// The logit falls by 1.77 for a unit of the log of the tractor's cost over the farm wage, in
/// thousandths (table 5 of the same paper, reduced form).
const COST: i128 = 1770;
/// What time alone adds to the logit since 1925, by months after January 1925, in parts per
/// billion: the year effects of the same equation less that of 1925, which the share of 1925
/// already holds. Straight between the years of the table, and still after its last one, 1959.
const YEARS: [(i128, i128); 7] = [
    (0, 0),
    (60, 1_034_300_000),
    (180, 1_165_500_000),
    (240, -37_900_000),
    (300, 1_415_700_000),
    (348, 1_709_600_000),
    (408, 2_477_700_000),
];
/// The fastest the logit moves, a year, in thousandths: the Middle Atlantic from 1920 to 1925,
/// the fastest of 63 regions and intervals of the census.
const FASTEST: i128 = 280;
/// Months over which the reading of the cost follows the prices, as the land's pay does.
const COST_MONTHS: i64 = 12;

/// A country's pace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Country {
    /// Levels that may still cross.
    pub quota: Quota,
    /// Price of a lot of machinery over the land's weekly pay, in millionths, followed over a
    /// year, and that of 1925.
    pub cost: i64,
    pub cost_1925: i64,
}

/// The pace of each market. Empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tractors {
    pub countries: Vec<Country>,
}

impl Tractors {
    pub fn is_empty(&self) -> bool {
        self.countries.is_empty()
    }

    /// Whole levels that may cross now, by market.
    pub fn open(&self, markets: usize) -> Vec<i64> {
        (0..markets)
            .map(|mi| self.countries.get(mi).map_or(0, |c| c.quota.open()))
            .collect()
    }

    /// Takes the levels that crossed, by market.
    pub fn spend(&mut self, crossed: &[i64]) {
        for (c, n) in self.countries.iter_mut().zip(crossed) {
            c.quota.spend(*n);
        }
    }
}

impl HashState for Tractors {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.countries.len());
        for c in &self.countries {
            h.write_i64(c.quota.0);
            h.write_i64(c.cost);
            h.write_i64(c.cost_1925);
        }
    }
}

/// The methods that work the land with a tractor, by building: those of a crop farm that burn
/// fuel (wheat, maize, rice and sugar beet). None at all with the rule off.
pub struct Methods(Vec<Vec<bool>>);

impl Methods {
    pub fn new(cat: &Catalogue, on: bool) -> Self {
        let Some(fuel) = cat.good("fuel").filter(|_| on) else {
            return Self(Vec::new());
        };
        let crop = |f: u8| crate::resources::on_cropland(crate::resources::FARMS[usize::from(f)]);
        Self(
            cat.buildings
                .iter()
                .map(|b| {
                    let crop = b.farm.is_some_and(crop);
                    b.methods
                        .iter()
                        .map(|m| crop && m.inputs.iter().any(|(g, _)| *g == fuel))
                        .collect()
                })
                .collect(),
        )
    }

    pub fn uses(&self, kind: u16, method: u8) -> bool {
        self.0
            .get(usize::from(kind))
            .is_some_and(|k| k.get(usize::from(method)) == Some(&true))
    }

    /// Whether the rule is about buildings of `kind`: some method of theirs has a tractor.
    pub fn covers(&self, kind: u16) -> bool {
        self.0
            .get(usize::from(kind))
            .is_some_and(|k| k.contains(&true))
    }

    /// Whether a level that goes from one method to the other takes up the tractor.
    pub fn crosses(&self, kind: u16, from: u8, to: u8) -> bool {
        self.uses(kind, to) && !self.uses(kind, from)
    }
}

/// Levels of a plant that change method at once, the others staying (`paid_switches`).
#[derive(Clone, Copy, Debug)]
pub struct Moved {
    pub region: u32,
    pub kind: u16,
    pub from: u8,
    pub to: u8,
    pub levels: i64,
}

/// The levels take their new method, each on the plant of its own.
pub fn change(regions: &mut [Region], moved: &[Moved]) {
    for m in moved {
        let r = &mut regions[m.region as usize];
        let n = r.leave_method(m.kind, m.from, m.levels);
        if n > 0 {
            r.plant_with(m.kind, m.to).levels += n;
            r.drop_empty_twins(m.kind);
        }
    }
}

/// Levels of the crops the rule covers and those with a tractor, by market, the works on their
/// way and the machines ordered included.
pub fn count(cat: &Catalogue, world: &GameWorld) -> Vec<(i64, i64)> {
    let econ = &world.econ;
    let mut out = vec![(0, 0); econ.markets.len()];
    let tractor = Methods::new(cat, true);
    let mut add = |mi: u16, kind: u16, method: u8, n: i64| {
        if tractor.covers(kind) {
            let e: &mut (i64, i64) = &mut out[usize::from(mi)];
            e.0 += n;
            if tractor.uses(kind, method) {
                e.1 += n;
            }
        }
    };
    for r in &econ.regions {
        for p in &r.plants {
            add(r.market, p.kind, p.method, p.levels);
        }
    }
    for q in econ.markets.iter().flat_map(|m| &m.queue) {
        add(econ.regions[q.region as usize].market, q.kind, q.method, 1);
    }
    for o in &world.switching.orders {
        if tractor.crosses(o.kind, o.from, o.to) {
            out[usize::from(econ.regions[o.region as usize].market)].1 += o.levels - o.done;
        }
    }
    out
}

/// ln of `x` (parts per billion, above zero), in parts per billion.
fn ln(x: i128) -> i128 {
    let (mut x, mut k) = (x.max(1), 0);
    while x >= 2 * PPB {
        x /= 2;
        k += 1;
    }
    while x < PPB {
        x *= 2;
        k -= 1;
    }
    // 2 · (y + y³/3 + y⁵/5 + …), with y = (x − 1) / (x + 1) at most a third.
    let y = (x - PPB) * PPB / (x + PPB);
    let (mut power, mut sum, mut n) = (y, 0, 1);
    while power > 0 {
        sum += power / n;
        power = power * y / PPB * y / PPB;
        n += 2;
    }
    2 * sum + k * LN2
}

/// The share whose logit is `z`, both in parts per billion.
fn logistic(z: i128) -> i128 {
    let e = crate::war::target::exp_neg(z.unsigned_abs()) as i128;
    let low = e * PPB / (PPB + e);
    if z < 0 { low } else { PPB - low }
}

/// What time alone adds to the logit `months` after January 1925 ([`YEARS`]).
fn time_term(months: i128) -> i128 {
    for w in YEARS.windows(2) {
        let ((a, x), (b, y)) = (w[0], w[1]);
        if months <= b {
            return x + (y - x) * (months - a) / (b - a);
        }
    }
    YEARS[YEARS.len() - 1].1
}

/// The logit a country looks for `months` after January 1925, with the machine at `cost` against
/// the land's pay: the US share of 1925 at the US cost of then, `us`.
fn sought(cost: i64, us: i64, months: i128) -> i128 {
    let ratio = i128::from(cost.max(1)) * PPB / i128::from(us.max(1));
    US_1925_LOGIT + time_term(months) - COST * ln(ratio.max(1)) / 1000
}

/// A month's quota. `z` is the logit it looks for ([`sought`]) and `first` that of 1925,
/// which a country without tractors reaches in a year at the soonest.
fn month(quota: Quota, levels: i64, with: i64, z: i128, first: i128) -> Quota {
    let all = i128::from(levels) * i128::from(LEVEL);
    let s = i128::from(with) * PPB / i128::from(levels.max(1));
    let first = logistic(first);
    let mut add = logistic_month(levels, FASTEST, s.max(first));
    if s < first {
        add = add.max((all * first / PPB / 12) as i64);
    }
    let missing = all * logistic(z) / PPB - i128::from(with) * i128::from(LEVEL);
    quota.grow(add).at_most(missing.max(0) as i64)
}

/// The first of each month: the quotas grow. Before the switches and the new works of the month.
pub struct TractorPace {
    pub cat: Arc<Catalogue>,
    /// `Switches::small_market_wage_floor`.
    pub wage_floor: bool,
}

impl System<GameWorld> for TractorPace {
    type Changes = Option<Vec<Country>>;
    fn name(&self) -> &'static str {
        "economy-tractor-pace"
    }
    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }
    fn access(&self) -> Access {
        Access::new().read(ECON).write(ECON)
    }
    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Option<Vec<Country>> {
        // The first day of a game: the incomes are still the scenario's, and no farm was paid.
        if ctx.tick == 0 {
            return None;
        }
        let counts = count(&self.cat, world);
        let mut out = world.tractors.countries.clone();
        out.resize(counts.len(), Country::default());
        let first_year = ctx.date.year <= 1925;
        let now = costs(&self.cat, world, self.wage_floor);
        for (c, now) in out.iter_mut().zip(now) {
            c.cost = if c.cost == 0 {
                now
            } else {
                c.cost + (now - c.cost) / COST_MONTHS
            };
            if first_year || c.cost_1925 == 0 {
                c.cost_1925 = c.cost;
            }
        }
        let us = world
            .countries
            .iter()
            .position(|(_, c)| c.tag == "USA")
            .and_then(|mi| out.get(mi))
            .map(|c| c.cost_1925);
        let months = i128::from(ctx.date.year - 1925) * 12 + i128::from(ctx.date.month) - 1;
        for (c, &(levels, with)) in out.iter_mut().zip(&counts) {
            let us = us.unwrap_or(c.cost_1925);
            let (z, first) = (sought(c.cost, us, months), sought(c.cost_1925, us, 0));
            c.quota = month(c.quota, levels, with, z, first);
        }
        Some(out)
    }
    fn apply(&self, _ctx: &TickCtx, changes: Option<Vec<Country>>, world: &mut GameWorld) {
        if let Some(countries) = changes {
            world.tractors.countries = countries;
        }
    }
}

/// Last week's price of a lot of machinery over the land's weekly pay (`econ::farm_pay`, or the
/// country's average without it), by market, in millionths.
fn costs(cat: &Catalogue, world: &GameWorld, wage_floor: bool) -> Vec<i64> {
    let econ: &Economy = &world.econ;
    let wages = super::monthly::market_wages(econ, wage_floor);
    let machine = cat.good("machinery").map(usize::from);
    econ.markets
        .iter()
        .zip(wages)
        .enumerate()
        .map(|(mi, (m, wage))| {
            let pay = world.farm_pay.markets.get(mi).copied().unwrap_or(wage);
            let price = machine.map_or(Fixed::ZERO, |g| m.price[g]);
            // A thousandth, the least a `Fixed` tells from nothing, where nobody is paid.
            let cost = i128::from(price.raw()) * 1_000_000 / i128::from(pay.raw().max(1));
            cost.clamp(1, i128::from(i64::MAX / 1000)) as i64
        })
        .collect()
}

/// The tractors of 1925 ([`US_1925`] of the levels of each crop) in the states of a country, for
/// the seed. The harvest stays: a level with a tractor stands for as many worked by hand as reap
/// the same, so there are fewer of them (as `setup::electrify` does with the factories).
#[derive(Default)]
pub struct Tractors1925 {
    /// Levels due to a tractor and levels by hand due to go, by building: the fractions pass
    /// from state to state, so the country's share is the source's.
    due: std::collections::BTreeMap<u16, (f64, f64)>,
}

impl Tractors1925 {
    /// Places those of the next state, once its farms have their final size: the seed thins the
    /// plants of a crowded state rounding down, which would drop most tractors.
    pub fn place(&mut self, cat: &Catalogue, r: &mut Region) {
        let tractor = Methods::new(cat, true);
        for (kind, b) in cat.buildings.iter().enumerate() {
            let kind = kind as u16;
            let Some(me) = (0..b.methods.len())
                .find(|&me| tractor.uses(kind, me as u8) && b.methods[me].available_from <= 1925)
            else {
                continue;
            };
            let by_hand = r.levels_of(kind);
            if by_hand <= 0 {
                continue;
            }
            let reaps = |me: usize| b.methods[me].outputs[0].1.to_f64_lossy();
            let worth = reaps(me) / reaps(0);
            let (due, gone) = self.due.entry(kind).or_default();
            *due += US_1925 * by_hand as f64 / (US_1925 * worth + 1.0 - US_1925);
            let new = (due.round() as i64).clamp(0, by_hand);
            *due -= new as f64;
            *gone += new as f64 * worth;
            let left = (gone.round() as i64).clamp(0, by_hand);
            *gone -= left as f64;
            if new > 0 {
                r.leave_method(kind, 0, left);
                r.plant_with(kind, me as u8).levels += new;
                r.drop_empty_twins(kind);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: f64 = PPB as f64;

    #[test]
    fn the_logarithm_and_the_logistic_agree_with_the_floats() {
        for x in [0.0004, 0.03, 0.5, 0.999, 1.0, 1.7, 2.0, 15.0, 4321.0] {
            let got = ln((x * B) as i128) as f64 / B;
            assert!((got - f64::ln(x)).abs() < 1e-5, "ln {x}: {got}");
        }
        for z in [-9.0, -2.526_809, -0.3, 0.0, 0.7, 6.0] {
            let got = logistic((z * B) as i128) as f64 / B;
            assert!(
                (got - 1.0 / (1.0 + f64::exp(-z))).abs() < 1e-7,
                "{z}: {got}"
            );
        }
        let us = logistic(US_1925_LOGIT) as f64 / B;
        assert!((us - US_1925).abs() < 1e-6, "{us}");
    }

    /// The logit of the share of a country of 6,000 levels where whoever may cross does, a month
    /// at a time, less that of 1925.
    fn gained(cost: i64, us: i64, years: i64) -> f64 {
        let (mut quota, mut with) = (Quota::default(), 444);
        for t in 0..years * 12 {
            let (z, first) = (sought(cost, us, t.into()), sought(us, us, 0));
            quota = month(quota, 6000, with, z, first);
            with += quota.open();
            quota.spend(quota.open());
        }
        let logit = |s: f64| (s / (1.0 - s)).ln();
        logit(with as f64 / 6000.0) - logit(0.074)
    }

    /// The year effects of the table (1.1831 in 1925, 2.2174 in 1930, 2.3486 in 1940, 1.1452 in
    /// 1945, 2.5988 in 1950, 2.8927 in 1954, 3.6608 in 1959), counted from 1925.
    #[test]
    fn time_adds_what_the_table_says() {
        let of = |year: i128| time_term((year - 1925) * 12) as f64 / B;
        for (year, effect) in [
            (1925, 1.1831),
            (1930, 2.2174),
            (1940, 2.3486),
            (1945, 1.1452),
            (1950, 2.5988),
            (1954, 2.8927),
            (1959, 3.6608),
            (2025, 3.6608),
        ] {
            assert!((of(year) - (effect - 1.1831)).abs() < 1e-9, "{year}");
        }
        assert!((of(1935) - (of(1930) + of(1940)) / 2.0).abs() < 1e-9);
    }

    /// At a steady cost the share gains what time adds, and what 1945 takes back is not undone;
    /// dear hands speed it up to the fastest pace and no more; cheap ones stop it.
    #[test]
    fn the_gain_sets_the_pace() {
        let us = 200_000_000;
        for (years, logit) in [(5, 1.034), (15, 1.166), (20, 1.166), (34, 2.478)] {
            let got = gained(us, us, years);
            assert!((got - logit).abs() < 0.06, "{years}: {got}");
        }
        let fast = gained(us / 20, us, 10);
        assert!((2.6..2.9).contains(&fast), "{fast}");
        assert_eq!(gained(us * 20, us, 10), 0.0);
        // The poor country looks for far less than the US.
        assert!(logistic(sought(us * 15, us, 0)) < PPB / 1000);
    }
}
