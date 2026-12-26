//! The opening at rest (`Switches::opening_at_rest`, `docs/confidence.pt-BR.md`, "A abertura em
//! repouso"): the investment fund and the queue of works of 1 January 1925 at the level the weekly
//! and monthly rules themselves hold, instead of a fund that spends all it receives on upkeep and
//! no work under way. Off, 1925 opens with a boom of works no plant was sized for, and its end
//! lowers prices and profits.
//!
//! What holds the fund: each month the planner starts works with everything above what those
//! under way still cost (`monthly::committed`), so the fund `P` rests at the works under way,
//! `P = h N`, with `N` the works paid a week and `h` the weeks of works outstanding. The week
//! takes `UPKEEP_SHARE` of it, and the private debt's service `S` leaves first:
//! `E - S = N + u P`, so `P = h (E - S) / (1 + u h)`. `E` counts the money the central bank
//! creates and lends the banks, which the week hands to the fund (`money::week`).

use laplace_schelling::Fixed;

use super::catalogue::{Catalogue, GoodIx};
use super::construction::MIN_WEEKS;
use super::monthly::level_capital;
use super::setup::START_SAVINGS_WEEKS;
use super::state::{Economy, Project, Region};
use super::week::{CONSTRUCTION_WEEKS, UPKEEP_SHARE, upkeep_share};

/// Half a month: the planner looks once a month, and money comes in every week.
const HALF_MONTH: f64 = 52.0 / 24.0;

/// What the setup needs to open at rest.
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    /// By market (the scenario's order): the private debt's service in a week, as a share of the
    /// year's GDP.
    pub service: Vec<f64>,
    /// What the central bank lends the banks in a year at rest, as a share of GDP.
    pub credit: f64,
}

/// What the works are made of, by value: the building trade's part and the goods bought
/// directly, for a block whose private plants all grow by the same share.
#[derive(Clone, Debug, Default, PartialEq)]
struct Mix {
    /// The building trade's share.
    work: f64,
    /// The goods bought directly and their shares.
    goods: Vec<(GoodIx, f64)>,
}

/// Whether the opening puts works on this kind: private plants, off the farms and the mines,
/// whose room depends on land and deposits.
fn grows(cat: &Catalogue, kind: usize) -> bool {
    let b = &cat.buildings[kind];
    !b.public && !b.informal && !b.traditional && b.farm.is_none() && b.resource.is_none()
}

/// The share of a level's cost that is the building itself.
fn work_share(cat: &Catalogue, kind: usize) -> f64 {
    let made = cat.construction.is_some();
    cat.buildings[kind]
        .construction
        .iter()
        .filter(|(_, _, work)| *work && made)
        .map(|(_, share, _)| *share as f64 / 1000.0)
        .sum()
}

/// The mix of a block with `levels` of each building; `None` without a plant that grows.
fn mix(cat: &Catalogue, levels: &[f64]) -> Option<Mix> {
    let mut out = Mix::default();
    let mut total = 0.0;
    for (ki, &n) in levels.iter().enumerate() {
        if n <= 0.0 || !grows(cat, ki) {
            continue;
        }
        // The productivity is the block's, the same for all of these.
        let value = n * level_capital(cat, ki, 0, Fixed::ONE).to_f64_lossy();
        if value <= 0.0 {
            continue;
        }
        total += value;
        let work = work_share(cat, ki);
        out.work += value * work;
        for &(g, share, w) in &cat.buildings[ki].construction {
            if w && cat.construction.is_some() {
                continue;
            }
            let v = value * share as f64 / 1000.0;
            match out.goods.iter_mut().find(|(x, _)| *x == g) {
                Some((_, p)) => *p += v,
                None => out.goods.push((g, v)),
            }
        }
    }
    if total <= 0.0 {
        return None;
    }
    out.work /= total;
    for (_, v) in &mut out.goods {
        *v /= total;
    }
    Some(out)
}

/// The fund at rest, base prices.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rest {
    pool: f64,
    /// Works paid a week.
    works: f64,
}

/// The fund that receives `inflow` a week, pays `service` of its debts first and spends the share
/// `kept` of itself on upkeep.
fn rest(mix: &Mix, inflow: f64, service: f64, kept: f64) -> Rest {
    let free = (inflow - service).max(0.0);
    let under_way = mix.work * MIN_WEEKS as f64 / 2.0
        + (1.0 - mix.work) * CONSTRUCTION_WEEKS as f64
        + HALF_MONTH;
    let works = free / (1.0 + kept * under_way);
    Rest {
        pool: works * under_way,
        works,
    }
}

/// What the fund at rest orders a week, by good, in units at base prices: the works and the
/// upkeep.
fn orders(cat: &Catalogue, base: &[f64], mix: &Mix, r: Rest) -> Vec<(GoodIx, f64)> {
    let work = cat.construction.map(|g| (g, r.works * mix.work));
    upkeep(cat, r.pool * upkeep_share(cat).to_f64_lossy())
        .chain(mix.goods.iter().map(|&(g, s)| (g, r.works * s)))
        .chain(work)
        .map(|(g, v)| (g, v / base[usize::from(g)]))
        .collect()
}

/// The upkeep basket bought with `money`, by value.
fn upkeep(cat: &Catalogue, money: f64) -> impl Iterator<Item = (GoodIx, f64)> {
    cat.upkeep_basket
        .iter()
        .map(move |&(g, w)| (g, money * w as f64 / 1000.0))
}

impl Opening {
    /// The week's service of the private debt of a market's block with `gdp` a year.
    fn service_of(&self, market: usize, gdp: f64) -> f64 {
        self.service.get(market).copied().unwrap_or(0.0) * gdp
    }

    /// What a block's fund receives a week with the central bank's new money.
    fn received(&self, inflow: f64, gdp: f64) -> f64 {
        inflow + self.credit * gdp / 52.0
    }

    /// Households also spend a hundredth of their savings a week (`week::region_orders`).
    pub fn spend_savings(&self, consumption: &mut [f64], disposable: &[f64]) {
        for (c, d) in consumption.iter_mut().zip(disposable) {
            *c += d * START_SAVINGS_WEEKS / 100.0;
        }
    }

    /// A block's final demand, sized for a fund that spends all of `inflow` on upkeep, turned
    /// into that of the fund at rest.
    #[allow(clippy::too_many_arguments)]
    pub fn demand(
        &self,
        cat: &Catalogue,
        base: &[f64],
        demand: &mut [f64],
        market: usize,
        inflow: f64,
        gdp: f64,
        levels: &[f64],
    ) {
        let Some(mix) = mix(cat, levels) else {
            return;
        };
        let r = rest(
            &mix,
            self.received(inflow, gdp),
            self.service_of(market, gdp),
            upkeep_share(cat).to_f64_lossy(),
        );
        for (g, v) in upkeep(cat, inflow) {
            demand[usize::from(g)] -= v / base[usize::from(g)];
        }
        for (g, q) in orders(cat, base, &mix, r) {
            demand[usize::from(g)] += q;
        }
        for (g, _) in upkeep(cat, 0.0) {
            demand[usize::from(g)] = demand[usize::from(g)].max(0.0);
        }
    }

    /// Writes the opening at rest over the one the setup made. `blocks`: the market, what the
    /// fund receives a week, the year's GDP and the levels of each building.
    pub fn open<'a>(
        &self,
        cat: &Catalogue,
        base: &[f64],
        econ: &mut Economy,
        blocks: impl Iterator<Item = (usize, f64, f64, &'a [f64])>,
    ) {
        let n = econ.markets.len();
        let (mut fund, mut work) = (vec![0.0; n], vec![0.0; n]);
        let mut goods = vec![vec![0.0; cat.goods.len()]; n];
        for (market, inflow, gdp, levels) in blocks {
            let Some(mix) = mix(cat, levels) else {
                fund[market] += inflow.max(0.0) / UPKEEP_SHARE.to_f64_lossy();
                continue;
            };
            let r = rest(
                &mix,
                self.received(inflow, gdp),
                self.service_of(market, gdp),
                upkeep_share(cat).to_f64_lossy(),
            );
            fund[market] += r.pool;
            work[market] += r.works * mix.work;
            for &(g, share) in &mix.goods {
                goods[market][usize::from(g)] +=
                    r.works * share / base[usize::from(g)] * CONSTRUCTION_WEEKS as f64;
            }
        }
        for (mi, m) in econ.markets.iter_mut().enumerate() {
            m.pool = Fixed::from_f64_lossy(fund[mi]);
            m.construction = goods[mi]
                .iter()
                .map(|q| Fixed::from_f64_lossy(*q))
                .collect();
            m.queue = queue(cat, &econ.regions, mi as u16, work[mi]);
        }
    }
}

/// The works under way in a market whose fund at rest pays `works` a week for building work:
/// one level each, spread over the plants already there by their capital, and over the
/// stages of a work, the oldest first. `MIN_WEEKS / 2` weeks of building work in all.
fn queue(cat: &Catalogue, regions: &[Region], market: u16, work: f64) -> Vec<Project> {
    let Some(price) = cat
        .construction
        .map(|g| cat.goods[usize::from(g)].base_price.to_f64_lossy())
        .filter(|p| *p > 0.0)
    else {
        return Vec::new();
    };
    // Each place, its weight (the building work its plants embody) and the points of a level.
    let mut places: Vec<(u32, u16, u8, f64, f64)> = Vec::new();
    for (ri, r) in regions
        .iter()
        .enumerate()
        .filter(|(_, r)| r.market == market)
    {
        for p in &r.plants {
            let ki = usize::from(p.kind);
            if p.levels <= 0 || !grows(cat, ki) {
                continue;
            }
            let points =
                level_capital(cat, ki, 0, r.tfp).to_f64_lossy() * work_share(cat, ki) / price;
            if points > 0.0 {
                places.push((
                    ri as u32,
                    p.kind,
                    p.method,
                    points * p.levels as f64,
                    points,
                ));
            }
        }
    }
    let weight: f64 = places.iter().map(|p| p.3).sum();
    if weight <= 0.0 || work <= 0.0 {
        return Vec::new();
    }
    // At any moment a work is half done on average: twice the points outstanding.
    let total = work / price * MIN_WEEKS as f64;
    let mut out = Vec::new();
    // What does not make a whole level goes on to the next place.
    let mut carried = 0.0;
    for (region, kind, method, w, points) in places {
        carried += total * w / weight;
        while carried >= points {
            carried -= points;
            // The golden ratio's multiples spread the stages evenly over any run of works.
            let stage = ((out.len() + 1) as f64 * 0.618_033_988_749_895).fract();
            let points = Fixed::from_f64_lossy(points);
            out.push(Project {
                region,
                kind,
                method,
                public: false,
                points,
                left: (points * Fixed::from_f64_lossy(stage)).max(Fixed::EPSILON),
            });
        }
    }
    out.sort_by_key(|p| {
        (
            p.left.mul_div(Fixed::from_int(1000), p.points),
            p.region,
            p.kind,
        )
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fund_at_rest_pays_out_what_it_receives() {
        let mix = Mix {
            work: 0.6,
            goods: vec![(0, 0.4)],
        };
        let r = rest(&mix, 100.0, 20.0, UPKEEP_SHARE.to_f64_lossy());
        let out = r.works + r.pool * UPKEEP_SHARE.to_f64_lossy() + 20.0;
        assert!((out - 100.0).abs() < 1e-9, "{out}");
        assert!(r.works > 0.0 && r.pool > r.works);
    }

    #[test]
    fn a_debt_above_the_inflow_leaves_an_empty_fund() {
        let mix = Mix::default();
        assert_eq!(rest(&mix, 10.0, 20.0, 0.03), Rest::default());
    }
}
