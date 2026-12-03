//! The series the confidence system will read (`docs/confidence.pt-BR.md`, "O que pode ser
//! adiantado barato"; fatia C1 of `docs/history-rails.pt-BR.md`), kept from 1925 so that the
//! calibration has a history when the system comes in (C3). A record only: nothing in the
//! simulation reads it and the world's hash leaves it out, so a world runs the same with it.
//!
//! - By month and market, the last [`MONTHS`] months ([`ConfidenceMonth`]): a [`Reading`] on
//!   the month's investment day (the 8th).
//! - By year and market ([`ConfidenceYear`]): the reading of January's investment day and the
//!   levels the investment closed for their losses over the year that ended.
//!
//! The reading: the profit of the plants' last week and the levels running at a loss, the central
//! bank's credit to the investment fund and the fund's cash, the government bond's and the central
//! bank's rates, the utilization of the plants and the price level, unemployment, and the
//! reserves of gold and currency (zero while `payments_settle` is off).

use laplace_schelling::{Date, Fixed};
use serde::{Deserialize, Serialize};

use super::Economy;
use super::payments::ReservesState;

/// Months kept per market.
pub const MONTHS: usize = 24;

/// What the confidence system will read of one market at one date.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reading {
    /// Value added minus wages of every plant in the plants' last week, local real units.
    pub profit: Fixed,
    /// Levels of the plants that lost money in their last week.
    pub losing_levels: i64,
    /// The central bank's loans to the banks, which went to the investment fund
    /// (`Money::credit`), and the fund's cash (`Market::pool`).
    pub credit: Fixed,
    pub pool: Fixed,
    /// The government bond's rate and the central bank's rate, as `Money` keeps them.
    pub bond_rate: Fixed,
    pub policy_rate: Fixed,
    /// The share of their capacity the plants run, weighted by levels, 0–1.
    pub utilization: Fixed,
    /// The consumer price level (`Money::price_level`).
    pub price_level: Fixed,
    /// The idle share of the workforce, 0–1 (`gold::unemployment`).
    pub unemployment: Fixed,
    /// Gold and currency in reserve (`payments::Reserve::total`).
    pub reserves: Fixed,
}

/// One market's reading on one month's investment day.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfidenceMonth {
    pub year: i32,
    pub month: u8,
    pub market: u16,
    pub reading: Reading,
}

/// One market's year: the reading of the January investment day that closed it and the levels closed for
/// their losses during it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfidenceYear {
    pub year: i32,
    pub market: u16,
    pub reading: Reading,
    pub closed_levels: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfidenceSeries {
    /// Levels closed for their losses since 1 January, by market.
    pub closed: Vec<i64>,
    pub months: Vec<ConfidenceMonth>,
    pub years: Vec<ConfidenceYear>,
}

impl ConfidenceSeries {
    /// `levels` of a plant in market `market` closed for its losses.
    pub fn closed(&mut self, market: u16, levels: i64) {
        let m = usize::from(market);
        if self.closed.len() <= m {
            self.closed.resize(m + 1, 0);
        }
        self.closed[m] += levels;
    }

    /// The month's reading of every market; on a January, the year that ended as well (none
    /// on the run's first reading, which has no year behind it).
    pub fn month(&mut self, date: Date, econ: &Economy, reserves: &ReservesState) {
        let readings = read(econ, reserves);
        let n = readings.len();
        if date.month == 1 && !self.months.is_empty() {
            for (mi, r) in readings.iter().enumerate() {
                self.years.push(ConfidenceYear {
                    year: date.year - 1,
                    market: mi as u16,
                    reading: r.clone(),
                    closed_levels: self.closed.get(mi).copied().unwrap_or(0),
                });
            }
            self.closed.iter_mut().for_each(|c| *c = 0);
        }
        self.months.extend(
            readings
                .into_iter()
                .enumerate()
                .map(|(mi, reading)| ConfidenceMonth {
                    year: date.year,
                    month: date.month,
                    market: mi as u16,
                    reading,
                }),
        );
        let keep = MONTHS * n;
        if self.months.len() > keep {
            self.months.drain(..self.months.len() - keep);
        }
    }
}

/// The reading of every market now.
pub fn read(econ: &Economy, reserves: &ReservesState) -> Vec<Reading> {
    let n = econ.markets.len();
    let mut out = vec![Reading::default(); n];
    let mut levels = vec![0i64; n];
    for r in &econ.regions {
        let Some(o) = out.get_mut(usize::from(r.market)) else {
            continue;
        };
        for p in &r.plants {
            o.profit += p.profit;
            if p.profit < Fixed::ZERO {
                o.losing_levels += p.levels;
            }
            o.utilization += p.utilization * p.levels;
            levels[usize::from(r.market)] += p.levels;
        }
    }
    let idle = super::gold::unemployment(&econ.regions, n);
    for (mi, (o, m)) in out.iter_mut().zip(&econ.markets).enumerate() {
        if levels[mi] > 0 {
            o.utilization = o.utilization / levels[mi];
        }
        o.credit = m.money.credit;
        o.pool = m.pool;
        o.bond_rate = m.money.bond_rate;
        o.policy_rate = m.money.policy_rate;
        o.price_level = m.money.price_level;
        o.unemployment = idle.get(mi).copied().unwrap_or(Fixed::ZERO);
        o.reserves = reserves.markets.get(mi).map_or(Fixed::ZERO, |r| r.total());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn econ() -> Economy {
        let mut e = Economy::default();
        e.markets.push(super::super::Market::empty(0));
        e
    }

    #[test]
    fn a_january_closes_the_year_and_the_months_keep_two_years() {
        let e = econ();
        let reserves = ReservesState::default();
        let mut s = ConfidenceSeries::default();
        s.month(Date::new(1925, 1, 8), &e, &reserves);
        assert!(
            s.years.is_empty(),
            "the run's first day has no year behind it"
        );
        s.closed(0, 3);
        s.closed(0, 2);
        for m in 2..=12 {
            s.month(Date::new(1925, m, 8), &e, &reserves);
        }
        s.month(Date::new(1926, 1, 8), &e, &reserves);
        assert_eq!(s.years.len(), 1);
        assert_eq!((s.years[0].year, s.years[0].closed_levels), (1925, 5));
        assert_eq!(s.closed, vec![0]);
        for m in 2..=12 {
            s.month(Date::new(1926, m, 8), &e, &reserves);
        }
        s.month(Date::new(1927, 1, 8), &e, &reserves);
        assert_eq!(s.months.len(), MONTHS);
        assert_eq!((s.months[0].year, s.months[0].month), (1925, 2));
        assert_eq!(s.years[1].closed_levels, 0);
    }
}
