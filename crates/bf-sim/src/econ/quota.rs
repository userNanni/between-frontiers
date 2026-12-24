//! How many levels may change method in a month, for a rule that spreads a new method over the
//! years instead of all at once. `econ::tractor` keeps one for each country; another kind of
//! building can keep its own, by state or by country.
//!
//! In millionths of a level: `Fixed` has three decimals, and a small country's month would round
//! to nothing.

use serde::{Deserialize, Serialize};

/// One, in the unit of the shares and logits.
pub const PPB: i128 = 1_000_000_000;
/// A level, in the unit of the quotas.
pub const LEVEL: i64 = 1_000_000;

/// Levels that may still change method, in millionths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Quota(pub i64);

impl Quota {
    /// After a month that opens `add`. What is not used waits a year at most, for a state looks
    /// at its methods once a year, or until it makes the first whole level.
    pub fn grow(self, add: i64) -> Self {
        Self((self.0 + add).min((12 * add).max(LEVEL)))
    }

    pub fn at_most(self, most: i64) -> Self {
        Self(self.0.min(most))
    }

    /// Whole levels that may change now.
    pub fn open(self) -> i64 {
        self.0 / LEVEL
    }

    pub fn spend(&mut self, levels: i64) {
        self.0 -= levels * LEVEL;
    }
}

/// What a month of the logistic curve opens: `levels`, of which the share `s` (parts per billion)
/// has the new method, with the logit of the share growing `rate` thousandths a year.
pub fn logistic_month(levels: i64, rate: i128, s: i128) -> i64 {
    (i128::from(levels) * i128::from(LEVEL) * rate / 12_000 * s / PPB * (PPB - s) / PPB) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quota_waits_a_year_at_most() {
        let mut q = Quota::default();
        for _ in 0..60 {
            q = q.grow(LEVEL / 2);
        }
        assert_eq!(q.open(), 6);
        q.spend(6);
        assert_eq!(q, Quota::default());
        // One whose year is less than a level still saves up for one.
        for _ in 0..600 {
            q = q.grow(LEVEL / 100);
        }
        assert_eq!(q.open(), 1);
    }

    /// From 7.4 % at 0.11 a year: 29 % in 15 years, 56 % in 25 and 77 % in 34.
    #[test]
    fn the_month_follows_the_logistic_curve() {
        for (years, share) in [(15, 0.294), (25, 0.556), (34, 0.771)] {
            let (mut q, mut with) = (Quota::default(), 444);
            for _ in 0..years * 12 {
                q = q.grow(logistic_month(6000, 110, i128::from(with) * PPB / 6000));
                with += q.open();
                q.spend(q.open());
            }
            let got = with as f64 / 6000.0;
            assert!((got - share).abs() < 0.01, "{years}: {got}");
        }
    }
}
