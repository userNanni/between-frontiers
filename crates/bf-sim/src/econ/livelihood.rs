//! Who lost a living (`game::Switches::lost_living`, off; DEP1, docs/depression.pt-BR.md,
//! "A regra"): in the towns, the people laid off and not yet hired again, by state; in the
//! countryside, how far the real income of those who live off the land fell below its own trend.
//!
//! The labour market gives a jobless labourer street work the month he loses his job, so nobody
//! counts as unemployed. The stock here remembers him until the state's plants hire again or,
//! slowly, until the street is what he does. With `lost_living` only politics reads it: it changes
//! no job, wage or purchase. With `game::Switches::laid_off_wait` the labour market keeps the same
//! stock and reads it itself: whoever is in it does no street work (`econ::monthly`).

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::prof::P;
use super::{Catalogue, Market, Region, milli, prof, workers};

/// Share of the laid off who, each month, no longer look for the old job: about a year and a
/// half to halve. Design value.
const SETTLES_PER_MONTH: Fixed = milli(40);
/// Months over which the trend of the farm income follows the income: five years, so that a bad
/// harvest barely moves it and a lasting fall is resented for years. Design value.
const TREND_MONTHS: i64 = 60;

/// A state's lost livings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Livelihood {
    /// Workers laid off by the state's plants and not hired since.
    pub laid_off: i64,
    /// Trend of the real weekly income per head of the peasants and the farm workers.
    pub trend: Fixed,
    /// How far this month's income is below the trend, 0–1.
    pub fall: Fixed,
}

/// By region. Empty with `lost_living` and `laid_off_wait` off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LivelihoodState {
    pub regions: Vec<Livelihood>,
}

impl LivelihoodState {
    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    pub fn of(&self, region: usize) -> Option<&Livelihood> {
        self.regions.get(region)
    }
}

impl HashState for LivelihoodState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.regions.len());
        for l in &self.regions {
            h.write_i64(l.laid_off);
            l.trend.hash_state(h);
            l.fall.hash_state(h);
        }
    }
}

/// The trades that live off a wage the plants pay. The peasants and the farm workers live off
/// the land, and the state's servants, soldiers and clergy off its payroll.
pub const WAGE_TRADES: [usize; 6] = [
    prof::LABORER,
    prof::SKILLED,
    prof::CLERK,
    prof::ENGINEER,
    prof::PROFESSIONAL,
    prof::MANAGER,
];

/// Workers of the wage trades: those a plant employs, and those none does (idle or on the
/// street).
pub fn hands(cat: &Catalogue, r: &Region) -> (i64, i64) {
    let mut street = [0i64; P];
    if let Some(k) = cat.informal {
        let levels: i64 = r
            .plants
            .iter()
            .filter(|p| p.kind == k)
            .map(|p| p.levels)
            .sum();
        for (pi, n) in &cat.buildings[usize::from(k)].methods[0].jobs {
            street[usize::from(*pi)] += *n * levels;
        }
    }
    let (mut hired, mut without) = (0, 0);
    for p in WAGE_TRADES {
        let pop = &r.pops[p];
        let in_plants = (pop.employed - street[p]).max(0);
        hired += in_plants;
        without += (workers(pop.size) - in_plants).max(0);
    }
    (hired, without)
}

/// A month of the towns: `before` and `after` are the [`hands`] around the month's labour market.
/// Jobs lost count only as far as more people are left without one: a call-up or a move to
/// another state is not a lay-off. Jobs won take from the stock first.
pub fn laid_off(stock: i64, before: (i64, i64), after: (i64, i64)) -> i64 {
    let settled = -(Fixed::from_int(-stock) * SETTLES_PER_MONTH).to_int_floor();
    let lost = (before.0 - after.0).min(after.1 - before.1).max(0);
    let hired = (after.0 - before.0).max(0);
    (stock - settled + lost - hired).clamp(0, after.1)
}

/// Real weekly income per head of those who live off the land, `None` with nobody there.
/// `own_food`: the value at base prices of the food the state's people grow for themselves, by
/// head (`week::own_food_value`), zero while it does not count as income.
fn farm_income(r: &Region, m: &Market, own_food: Fixed) -> Option<Fixed> {
    let (mut income, mut people) = (Fixed::ZERO, 0i64);
    for p in [prof::PEASANT, prof::FARM_LABORER] {
        income += r.pops[p].income;
        people += r.pops[p].size.max(0);
    }
    (people > 0 && m.money.price_level > Fixed::ZERO).then(|| {
        (income / people).mul_div(super::money::INDEX_BASE, m.money.price_level) + own_food
    })
}

/// A month of the countryside: the fall below the trend, then the trend takes a step.
/// `own_food`: as in [`farm_income`].
pub fn land(l: &mut Livelihood, r: &Region, m: &Market, own_food: Fixed) {
    let Some(now) = farm_income(r, m, own_food) else {
        l.fall = Fixed::ZERO;
        return;
    };
    if l.trend <= Fixed::ZERO {
        l.trend = now;
    }
    l.fall = if l.trend > Fixed::ZERO {
        (Fixed::ONE - now / l.trend).clamp(Fixed::ZERO, Fixed::ONE)
    } else {
        Fixed::ZERO
    };
    l.trend += (now - l.trend) / TREND_MONTHS;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_laid_off_stay_counted_until_hired_again() {
        // A thousand jobs lost, a thousand more people without one.
        let s = laid_off(0, (10_000, 500), (9_000, 1_500));
        assert_eq!(s, 1_000);
        // Nothing moves: a few settle on the street.
        let s = laid_off(s, (9_000, 1_500), (9_000, 1_500));
        assert_eq!(s, 960);
        // Six hundred places open.
        let s = laid_off(s, (9_000, 1_500), (9_600, 900));
        assert!((315..=325).contains(&s), "{s}");
        assert_eq!(laid_off(s, (9_600, 900), (10_500, 0)), 0);
    }

    #[test]
    fn a_call_up_is_not_a_lay_off() {
        // The men left the state's trades with their jobs: nobody more is without one.
        assert_eq!(laid_off(0, (10_000, 500), (9_000, 500)), 0);
    }

    #[test]
    fn the_last_laid_off_settles_too() {
        let mut s = 30;
        for _ in 0..120 {
            s = laid_off(s, (100, 30), (100, 30));
        }
        assert_eq!(s, 0);
    }
}
