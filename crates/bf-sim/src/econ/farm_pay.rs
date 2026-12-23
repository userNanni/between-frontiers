//! What the land pays (`game::Switches::farm_wage_picks_method`, off; GT1,
//! docs/land-people.pt-BR.md, "O salário do campo (GT1)"): the average weekly pay of those who
//! work the land in each country, followed over a year. A farm weighs its methods with it instead
//! of the country's average pay, which counts the towns: a tractor saves the hands of the field,
//! not those of the factory.
//!
//! It changes no pay: only what the choice of a method, for a farm that switches and for a new
//! level alike, reads as the price of a hand.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::catalogue::{Building, Catalogue};
use super::monthly::WAGE_READING_HANDS;
use super::public::CLASS_OF;
use super::{Economy, prof, week};

/// Months over which the reading follows the pay: a year, so that one harvest or one month of
/// high prices does not choose the machines of the next twenty years.
const PAY_MONTHS: i64 = 12;

/// Average weekly pay of a hand on the land, by market. Empty with the switch off, and until
/// the first week has paid someone.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmPay {
    pub markets: Vec<Fixed>,
}

impl FarmPay {
    pub fn is_empty(&self) -> bool {
        self.markets.is_empty()
    }

    /// The wage a plant of `b` in market `mi` weighs its methods with: the land's on a farm,
    /// `wage`, the country's, everywhere else and while the switch is off.
    pub fn wage_for(&self, b: &Building, mi: usize, wage: Fixed) -> Fixed {
        match b.farm {
            Some(_) => self.markets.get(mi).copied().unwrap_or(wage),
            None => wage,
        }
    }

    /// A month: each reading takes a step to `now` ([`pay`]), and starts at it.
    pub fn follow(&mut self, now: Vec<Fixed>) {
        if self.markets.len() != now.len() {
            self.markets = now;
            return;
        }
        for (kept, now) in self.markets.iter_mut().zip(now) {
            *kept += (now - *kept) / PAY_MONTHS;
        }
    }
}

impl HashState for FarmPay {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.markets.len());
        for w in &self.markets {
            w.hash_state(h);
        }
    }
}

/// Last week's average pay of the peasants and the farm workers in jobs, by market. What the
/// peasants without a farm sold from their own plots is taken out: it is in their income, and no
/// farm paid it. In India and China it is a tenth of the reading in 1925 and a quarter in 1955. A market
/// with too few of them for an average to mean something ([`WAGE_READING_HANDS`]) reads
/// `national`, its [`super::monthly::market_wages`].
pub fn pay(cat: &Catalogue, econ: &Economy, mut national: Vec<Fixed>) -> Vec<Fixed> {
    let mut earned = vec![(Fixed::ZERO, 0i64); econ.markets.len()];
    for r in &econ.regions {
        let m = &econ.markets[usize::from(r.market)];
        let e = &mut earned[usize::from(r.market)];
        if let Some(g) = cat.grain.map(usize::from) {
            let sold = week::peasant_surplus(m, week::subsistence_food(cat, r, m));
            let tax = m.budget.tax_rates[CLASS_OF[prof::PEASANT]] * m.laws.of(r).tax_collection;
            e.0 -= sold * m.sell_ratio[g] * m.price[g] * (Fixed::ONE - tax);
            // GT2: a farm also pays its family in food.
            e.0 += week::own_table(cat, r, m).food * m.price[g];
        }
        for p in [prof::PEASANT, prof::FARM_LABORER] {
            let p = &r.pops[p];
            if p.employed > 0 {
                e.0 += p.income;
                e.1 += p.employed;
            }
        }
    }
    for (w, (income, hands)) in national.iter_mut().zip(earned) {
        if hands >= WAGE_READING_HANDS && income > Fixed::ZERO {
            *w = income / hands;
        }
    }
    national
}
