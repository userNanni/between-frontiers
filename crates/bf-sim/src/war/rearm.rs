//! Who pays for a fast rearmament in peace (GV4, `docs/ai.pt-BR.md`, "A distância até a meta";
//! switch `peace_budget_gap`, with `peace_budget_pace`).
//!
//! The peace budget rises by the larger of `peace_step` and `gap_share` of the gap to its
//! target. What `peace_step` gives comes from the state's other purchases, as before; what goes
//! beyond it comes from new money: taxes first, debt for the rest. The taxes of a year are set in
//! January, so within the year the debt carries what the last January's taxes do not. The deficit
//! cap that carries it rises with the threat, from the rule's to the war's; with neither tax nor
//! credit left, the budget rises by `peace_step` alone.

use laplace_schelling::{Fixed, HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::budget::AiBudgetRule;
use crate::econ::levers::Levers;
use crate::econ::money::{DEFICIT_TARGET, deficit_room_with};
use crate::econ::public::{self, ADJUST_CEILING, MAX_TAX};
use crate::econ::state::{Market, TAX_CLASSES};

const MILLION: i128 = 1_000_000;

/// One country's rearmament, per million.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fund {
    /// The military budget the other purchases do not pay, a share of GDP.
    pub extra: u32,
    /// What January's surcharge brings in, a share of the revenue from taxes.
    pub tax: u32,
}

/// (country, its fund), sorted; only countries with one. Empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rearmament {
    pub countries: Vec<(u16, Fund)>,
}

impl Rearmament {
    pub fn is_empty(&self) -> bool {
        self.countries.is_empty()
    }

    pub fn of(&self, country: u16) -> Fund {
        self.countries
            .binary_search_by_key(&country, |c| c.0)
            .map_or(Fund::default(), |i| self.countries[i].1)
    }

    pub fn set(&mut self, country: u16, fund: Fund) {
        match self.countries.binary_search_by_key(&country, |c| c.0) {
            Ok(i) if fund == Fund::default() => {
                self.countries.remove(i);
            }
            Ok(i) => self.countries[i].1 = fund,
            Err(_) if fund == Fund::default() => {}
            Err(i) => self.countries.insert(i, (country, fund)),
        }
    }
}

impl HashState for Rearmament {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.countries.len());
        for (c, f) in &self.countries {
            h.write_u16(*c);
            h.write_u32(f.extra);
            h.write_u32(f.tax);
        }
    }
}

/// `part` per million of `x`.
fn of_million(x: Fixed, part: u32) -> i128 {
    i128::from(x.raw()) * i128::from(part) / MILLION
}

/// `part` over `whole` per million, to the nearest.
fn per_million(part: i128, whole: i128) -> u32 {
    if whole <= 0 {
        return 0;
    }
    ((part.max(0) * MILLION + whole / 2) / whole).min(i128::from(u32::MAX)) as u32
}

/// The weekly revenue that comes from taxes on income and consumption, smoothed: last week's
/// share of them in the smoothed revenue.
fn taxed(m: &Market) -> Fixed {
    let b = &m.budget;
    if b.revenue <= Fixed::ZERO {
        return Fixed::ZERO;
    }
    let firms = i128::from(b.revenue_firms.raw().clamp(0, b.revenue.raw()));
    let whole = i128::from(b.revenue.raw());
    Fixed::from_raw((i128::from(b.revenue_avg.raw()) * (whole - firms) / whole) as i64)
}

/// A peace plan with its money found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paid {
    /// The military budget, a week's money.
    pub budget: Fixed,
    pub fund: Fund,
    /// The deficit cap that carries the debt's part; `None`, the rule's.
    pub deficit_cap: Option<u16>,
}

/// The money for a plan from `now` to `fast`, of which `basic` is what `peace_step` allows (both
/// the same when the budget falls), in a week's money.
pub fn pay(
    rule: &AiBudgetRule,
    m: &Market,
    gdp_week: Fixed,
    threat: u32,
    fund: Fund,
    (now, basic, fast): (Fixed, Fixed, Fixed),
) -> Paid {
    let raw = |x: Fixed| i128::from(x.raw());
    // The budget can also shrink between two plans (the goods budget it is a share of falls):
    // taxes and debt never pay more than all of it.
    let had = of_million(gdp_week, fund.extra).min(raw(now).max(0));
    let gain = raw(fast) - raw(basic);
    let wanted = if fast < now {
        // What falls first is what the taxes and the debt pay.
        (had - (raw(now) - raw(fast))).max(0)
    } else {
        had + gain.max(0)
    };
    // The debt: the room between the rule's deficit and the threat's, under the lenders' brakes.
    let mut l: Levers = m.levers;
    l.deficit_cap = None;
    let rule_room = raw(deficit_room_with(m, &l));
    let rule_cap = raw(DEFICIT_TARGET);
    let full = i128::from(rule.threat_full.max(1));
    let above =
        (i128::from(rule.war_deficit) - rule_cap).max(0) * i128::from(threat).min(full) / full;
    let credit = rule_room * above / rule_cap;
    let taxes = of_million(taxed(m), fund.tax);
    let paid = wanted.min(taxes + credit);
    let budget = if gain > 0 {
        raw(basic) + gain.min((paid - had).max(0))
    } else {
        raw(fast)
    };
    let debt = (paid - taxes).max(0);
    let deficit_cap = (debt > 0 && rule_room > 0)
        .then(|| (rule_cap + ((debt * rule_cap + rule_room - 1) / rule_room).min(above)) as u16);
    Paid {
        budget: Fixed::from_raw(budget as i64),
        fund: Fund {
            extra: per_million(paid, raw(gdp_week)),
            tax: fund.tax,
        },
        deficit_cap,
    }
}

/// January: the surcharge on the year's taxes that pays the fund, within the ceiling of the
/// rule's fiscal correction and the ceilings of the law (what these cut goes to consumption, as
/// always). Reads the rates the yearly rule has just set. A country whose rates were fixed by
/// hand has none.
pub fn january(m: &mut Market, year: i32, fund: Fund) -> Fund {
    let none = Fund { tax: 0, ..fund };
    let b = &m.budget;
    let taxes = i128::from(taxed(m).raw());
    // Without last year's surcharge.
    let base = taxes - taxes * i128::from(fund.tax) / MILLION;
    if !b.tax_auto || fund.extra == 0 || base <= 0 || b.adjust <= Fixed::ZERO {
        return none;
    }
    let need = of_million(m.gdp_last_year / 52, fund.extra);
    let most = i128::from(ADJUST_CEILING.raw()) * 1000 / i128::from(b.adjust.raw()) - 1000;
    let k = (need * 1000 / base).min(most);
    if k <= 0 {
        return none;
    }
    let caps = m.laws.effects[0].tax_caps;
    let with = |k: i128| {
        let rates = public::historical_rates(year).map(|r| {
            let r = i128::from((r * b.adjust).raw()) * (1000 + k) / 1000;
            Fixed::from_raw(r as i64).min(MAX_TAX)
        });
        public::capped_rates(caps, rates)
    };
    let (before, before_indirect) = with(0);
    let (after, after_indirect) = with(k);
    let sum = |r: &[Fixed; TAX_CLASSES]| r.iter().map(|x| i128::from(x.raw())).sum::<i128>();
    let (s0, s1) = (sum(&before), sum(&after));
    // The revenue at the rates before and after, from last week's split of income and consumption.
    let indirect = i128::from(b.revenue_indirect.raw()).max(0);
    let income = (i128::from((b.revenue - b.revenue_firms).raw()) - indirect).max(0);
    let mean = s0 / TAX_CLASSES as i128;
    let (i0, i1) = (
        i128::from(before_indirect.raw()),
        i128::from(after_indirect.raw()),
    );
    let new_income = if s0 > 0 { income * s1 / s0 } else { income };
    let new_indirect = if i0 > 0 {
        indirect * i1 / i0
    } else if mean > 0 {
        // The first tax on consumption is worth what the ceilings cut from the income's.
        indirect + income * i1 / mean
    } else {
        indirect
    };
    let (old, new) = (income + indirect, new_income + new_indirect);
    for c in 0..TAX_CLASSES {
        let r = &mut m.budget.tax_rates[c];
        // On the rates in force, which the peace dividend may have lowered.
        *r = if before[c] > Fixed::ZERO {
            r.mul_div(after[c], before[c])
        } else {
            after[c]
        };
    }
    m.budget.indirect_rate = after_indirect;
    Fund {
        tax: per_million(new - old, new),
        ..fund
    }
}
