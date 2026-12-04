//! Private debt as a stock (`Switches::private_debt`; fatia C2 of `docs/history-rails.pt-BR.md`,
//! `docs/confidence.pt-BR.md`, "Dívida privada"). What the banks lend each week out of the idle
//! savings to the investment fund (`money::week`, `BANK_LENDING`) was a flow that left no trace;
//! with the rule on it is a loan the fund owes the savers:
//!
//! - the stock grows by the week's lending;
//! - the fund pays a week of interest at the government bond's rate plus a bank premium, and a
//!   week of principal (the stock over the term), back to the households that lent, in
//!   proportion to their savings; what the fund cannot pay is added to the stock (arrears);
//! - the stock is nominal: inflation erodes its real value and deflation (down to the floor of
//!   `money`) raises it, as Fisher's debt deflation asks.
//!
//! Off, nothing is kept and the week runs as before. The confidence (C3) will read the stock
//! (fragility, private default when a level financed with it closes); this slice only keeps it.

use std::sync::Arc;

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::money::{INFLATION_FLOOR, weekly};
use super::state::Economy;

/// `data/economy/private_debt.ron`. DESIGN VALUES, to calibrate with the confidence (C3).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrivateDebtRule {
    /// The banks' premium over the government bond's rate, in tenths of a point (`money::pct`).
    pub premium: i64,
    /// Weeks to pay a loan back: the principal of a week is the stock over this.
    pub term_weeks: i64,
    /// The stock on the start date (DV1); `None`: none, the stock starts at zero.
    #[serde(default)]
    pub start: Option<StartDebt>,
}

/// The private debt of 1925 (the owner's DV1), a DESIGN VALUE by income per capita: the anchor
/// country's corporate debt as a share of its GDP, from a free source, and every other country
/// that share times its income per capita over the anchor's, never below `floor` of it and never
/// above it. No free source gives the debt of the other countries in 1925.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartDebt {
    /// The anchor country's tag.
    pub anchor: String,
    /// The anchor's debt, per mille of its GDP.
    pub share: i64,
    /// The least a country holds, per mille of the anchor's share.
    pub floor: i64,
}

impl StartDebt {
    /// The start's stock, per mille of GDP, of a country with income per capita `gdppc`
    /// against the anchor's `anchor_gdppc`.
    pub fn share_of(&self, gdppc: u32, anchor_gdppc: u32) -> i64 {
        let ratio = (i64::from(gdppc) * 1000 / i64::from(anchor_gdppc.max(1)))
            .clamp(self.floor.clamp(0, 1000), 1000);
        self.share * ratio / 1000
    }

    /// The stock of each market on the start date: its share of `gdp` (the year's GDP, by market,
    /// local units). `gdppc`: each country's income per capita (the scenario's, metropole).
    pub fn stocks(&self, tags: &[&str], gdppc: &[u32], gdp: &[Fixed]) -> Vec<Fixed> {
        let anchor = tags
            .iter()
            .position(|t| *t == self.anchor)
            .and_then(|i| gdppc.get(i).copied())
            .unwrap_or(1);
        gdp.iter()
            .enumerate()
            .map(|(i, g)| {
                let s = self.share_of(gdppc.get(i).copied().unwrap_or(0), anchor);
                (*g).max(Fixed::ZERO).mul_ratio(s, 1000)
            })
            .collect()
    }
}

/// The stock of each market, local real units.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivateDebtState {
    /// By market: what the investment fund owes the savers.
    pub stock: Vec<Fixed>,
    /// By market, the last week: interest and principal paid, and service left unpaid
    /// (arrears added to the stock). A record for the screen and the confidence.
    pub paid: Vec<(Fixed, Fixed, Fixed)>,
}

impl PrivateDebtState {
    pub fn is_empty(&self) -> bool {
        self.stock.is_empty()
    }
}

impl HashState for PrivateDebtState {
    fn hash_state(&self, h: &mut StateHasher) {
        self.stock.hash_state(h);
        for (i, p, a) in &self.paid {
            i.hash_state(h);
            p.hash_state(h);
            a.hash_state(h);
        }
    }
}

/// One week, after the money step: `lent` is what each market's banks lent the fund this week.
pub fn week(
    rule: &Arc<PrivateDebtRule>,
    state: &mut PrivateDebtState,
    econ: &mut Economy,
    lent: &[Fixed],
) {
    let n = econ.markets.len();
    state.stock.resize(n, Fixed::ZERO);
    state
        .paid
        .resize(n, (Fixed::ZERO, Fixed::ZERO, Fixed::ZERO));
    let mut back = vec![Fixed::ZERO; n];
    for (mi, m) in econ.markets.iter_mut().enumerate() {
        let stock = &mut state.stock[mi];
        *stock += lent.get(mi).copied().unwrap_or(Fixed::ZERO);
        // Nominal: inflation erodes the real stock, deflation raises it.
        let erosion = m.money.inflation.max(INFLATION_FLOOR);
        *stock -= weekly(*stock, erosion);
        if *stock <= Fixed::ZERO {
            *stock = Fixed::ZERO;
            state.paid[mi] = (Fixed::ZERO, Fixed::ZERO, Fixed::ZERO);
            continue;
        }
        let rate = m.money.bond_rate + super::money::pct(rule.premium);
        let interest = weekly(*stock, rate);
        let principal = *stock / rule.term_weeks.max(1);
        let cash = m.pool.max(Fixed::ZERO);
        let paid_interest = interest.min(cash);
        let paid_principal = principal.min(cash - paid_interest);
        let arrears = interest - paid_interest;
        m.pool -= paid_interest + paid_principal;
        *stock += arrears - paid_principal;
        back[mi] = paid_interest + paid_principal;
        state.paid[mi] = (paid_interest, paid_principal, arrears);
    }
    // Back to the savers, in proportion to their savings.
    let mut savings = vec![Fixed::ZERO; n];
    for r in &econ.regions {
        if let Some(s) = savings.get_mut(usize::from(r.market)) {
            for p in &r.pops {
                *s += p.savings.max(Fixed::ZERO);
            }
        }
    }
    for r in &mut econ.regions {
        let mi = usize::from(r.market);
        let (Some(&total), Some(&amount)) = (savings.get(mi), back.get(mi)) else {
            continue;
        };
        if total <= Fixed::ZERO || amount <= Fixed::ZERO {
            continue;
        }
        for p in &mut r.pops {
            p.savings += amount.mul_div(p.savings.max(Fixed::ZERO), total);
        }
    }
    // Savers without savings (none in practice): the service stays with the fund.
    for (mi, m) in econ.markets.iter_mut().enumerate() {
        if savings[mi] <= Fixed::ZERO {
            m.pool += back[mi];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::econ::Market;

    fn rule() -> Arc<PrivateDebtRule> {
        Arc::new(PrivateDebtRule {
            premium: 20,
            term_weeks: 520,
            start: None,
        })
    }

    fn econ(pool: i64) -> Economy {
        let mut e = Economy::default();
        let mut m = Market::empty(0);
        m.pool = Fixed::from_int(pool);
        m.money.bond_rate = super::super::money::pct(50);
        e.markets.push(m);
        e
    }

    #[test]
    fn the_lending_becomes_a_stock_that_pays_interest_and_principal() {
        let mut e = econ(1_000);
        let mut s = PrivateDebtState::default();
        week(&rule(), &mut s, &mut e, &[Fixed::from_int(5_200)]);
        // 5,200 at 5 % + 2 points: a week of 7 % is 7; the principal is 5,200 / 520 = 10.
        let (interest, principal, arrears) = s.paid[0];
        assert_eq!(interest, Fixed::from_int(7));
        assert_eq!(principal, Fixed::from_int(10));
        assert_eq!(arrears, Fixed::ZERO);
        assert_eq!(s.stock[0], Fixed::from_int(5_190));
        // No pop holds savings here: the service the fund paid stays with it.
        assert_eq!(e.markets[0].pool, Fixed::from_int(1_000));
    }

    #[test]
    fn a_fund_without_cash_falls_into_arrears() {
        let mut e = econ(0);
        let mut s = PrivateDebtState::default();
        week(&rule(), &mut s, &mut e, &[Fixed::from_int(5_200)]);
        assert_eq!(s.paid[0], (Fixed::ZERO, Fixed::ZERO, Fixed::from_int(7)));
        assert_eq!(s.stock[0], Fixed::from_int(5_207));
    }

    #[test]
    fn the_start_stock_follows_income_between_the_floor_and_the_anchor() {
        let s = StartDebt {
            anchor: "USA".into(),
            share: 780,
            floor: 100,
        };
        let stocks = s.stocks(
            &["USA", "GBR", "RAJ", "LUX"],
            &[10_000, 8_000, 500, 20_000],
            &[Fixed::from_int(1_000); 4],
        );
        assert_eq!(stocks[0], Fixed::from_int(780));
        // 0.8 of the anchor's income: 0.8 of its share.
        assert_eq!(stocks[1], Fixed::from_int(624));
        // Below the floor: a tenth of the anchor's share.
        assert_eq!(stocks[2], Fixed::from_int(78));
        // Richer than the anchor: the anchor's share.
        assert_eq!(stocks[3], Fixed::from_int(780));
    }

    #[test]
    fn deflation_raises_the_real_stock() {
        let mut e = econ(1_000);
        e.markets[0].money.inflation = Fixed::from_int(-10);
        let mut s = PrivateDebtState::default();
        week(&rule(), &mut s, &mut e, &[Fixed::from_int(5_200)]);
        assert!(s.stock[0] > Fixed::from_int(5_190), "{:?}", s.stock[0]);
    }
}
