//! The share market (`game::Switches::share_market`, off; `docs/confidence.pt-BR.md`, "A bolsa").
//!
//! One price per market, once a month, with no draw and no date:
//!
//! - **value**: the plants' profit on its two-year trend, which the confidence already keeps. A
//!   price that follows it is no bubble;
//! - **hope**: buyers expect the price to go on as it did over the last twelve months, and the
//!   hope weighs more the longer ago the last crisis was (the confidence's memory);
//! - **credit**: a rise draws loans against shares, up to a cap. Near it there are no new buyers;
//! - **the turn**: hope below the cost of the loan sells, and who owes must sell more.
//!
//! No money is made or lost by the price itself. What acts on the economy is the loss
//! ([`Losses`]), which the confidence counts with its own: the investors' whole fall, the banks'
//! loans the shares no longer cover, and the households' part who hold shares. The fall counted is
//! the one beyond the value's, since the confidence already counts the fall of the profit; a price
//! that rises, even less than the profit, is no loss.

use laplace_schelling::{Fixed, HashState, StateHasher};
use serde::{Deserialize, Serialize};

/// Parts per million: a month's gain is too small for `Fixed`'s three decimals.
pub const ONE: i64 = 1_000_000;

/// `data/economy/shares.ron`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareRule {
    /// The push on a month's price of a point of hope above the cost of the loan, per mille.
    pub hope_push: i64,
    /// The pull of the price back to its value each month, per mille of the gap.
    pub pull: i64,
    /// Months of the hope's memory of the price.
    pub hope_months: i64,
    /// The most a buyer borrows, per mille of the price.
    pub credit_cap: i64,
    /// The loans a rise draws and a fall pays back, per mille of the rise or fall.
    pub credit_draw: i64,
    /// Who sells in a fall without owing anything, per mille of the push.
    pub free_sellers: i64,
    /// The largest move of a month, per mille.
    pub max_move: i64,
    /// A fall from the top of this size is a crisis for the memory, per mille.
    pub crash: i64,
    /// Years of profit in a price at its value.
    pub years_of_profit: i64,
    /// The rise of 1924, per mille of the year, by country tag; none: zero.
    pub start: Vec<(String, i64)>,
    /// Families that hold shares, per mille, by country tag; none: zero.
    pub holders: Vec<(String, i64)>,
}

impl ShareRule {
    fn of(list: &[(String, i64)], tag: &str) -> i64 {
        list.iter().find(|(t, _)| t == tag).map_or(0, |&(_, v)| v)
    }
}

/// One market's shares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketShares {
    /// The price over its value, parts per million (one million: at the value).
    pub price: i64,
    /// The gain of a month the buyers expect, parts per million.
    pub hope: i64,
    /// The loans against shares, parts per million of the price.
    pub loan: i64,
    /// The price against its last top, parts per million (one million: at the top).
    pub from_top: i64,
    /// The last month's change of the price, the value's included, parts per million. For the
    /// screen: no rule reads it.
    pub change: i64,
}

impl Default for MarketShares {
    fn default() -> Self {
        Self {
            price: ONE,
            hope: 0,
            loan: 0,
            from_top: ONE,
            change: 0,
        }
    }
}

/// Every market's shares; empty while the switch is off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharesState {
    pub markets: Vec<MarketShares>,
}

impl SharesState {
    pub fn is_empty(&self) -> bool {
        self.markets.is_empty()
    }
}

impl HashState for SharesState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.markets.len());
        for m in &self.markets {
            for v in [m.price, m.hope, m.loan, m.from_top, m.change] {
                h.write_i64(v);
            }
        }
    }
}

/// What a market measured this month.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inputs {
    /// The trend of the plants' weekly profit last month and now.
    pub value_before: Fixed,
    pub value: Fixed,
    /// The central bank's rate, in points a year (`Money::policy_rate`).
    pub rate: Fixed,
    /// Years since the last crisis over those years and the memory's half-life, per mille
    /// (`confidence::ceiling`).
    pub memory: i64,
    /// The private debt the banks hold.
    pub debt: Fixed,
    /// Families that hold shares, per mille.
    pub holders: i64,
    /// The push of the mood on the month's price (`econ::mood::push`), parts per million; zero
    /// while its switch is off.
    pub mood: i64,
}

/// What a month's fall takes from the three confidences, per mille, and whether it is a crisis
/// for the memory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Losses {
    pub investor: i32,
    pub bank: i32,
    pub household: i32,
    pub crash: bool,
}

/// The shares of a market on the first month: at their value, with the rise of 1924 as the hope.
pub fn start(rule: &ShareRule, tag: &str) -> MarketShares {
    MarketShares {
        hope: ShareRule::of(&rule.start, tag) * 1000 / 12,
        ..Default::default()
    }
}

/// The families of `tag` that hold shares, per mille.
pub fn holders(rule: &ShareRule, tag: &str) -> i64 {
    ShareRule::of(&rule.holders, tag)
}

/// A month's cost of a loan at `rate`, points a year, in parts per million: a point is a
/// hundredth, ten thousand parts.
pub fn month_cost(rate: Fixed) -> i64 {
    rate.raw() * 10_000 / Fixed::SCALE / 12
}

/// `a · b / ONE`, in 128 bits.
pub fn part(a: i64, b: i64) -> i64 {
    (i128::from(a) * i128::from(b) / i128::from(ONE)) as i64
}

/// One month of one market.
pub fn step(rule: &ShareRule, s: MarketShares, x: &Inputs) -> (MarketShares, Losses) {
    let most = rule.max_move * 1000;
    let cap = (rule.credit_cap * 1000).max(1);
    // The value's own change.
    let dv = if x.value_before > Fixed::ZERO && x.value > Fixed::ZERO {
        let (a, b) = (i128::from(x.value_before.raw()), i128::from(x.value.raw()));
        ((b - a) * i128::from(ONE) / a).clamp(i128::from(-most), i128::from(most)) as i64
    } else {
        0
    };
    // The hope against the month's cost of the loan.
    let edge = s.hope - month_cost(x.rate);
    // Buyers weigh the memory of the last crisis and need room to borrow; sellers are those who
    // owe and a few others.
    let act = |push: i64| {
        if push > 0 {
            part(push * x.memory / 1000, ONE - (s.loan * 1000 / cap) * 1000)
        } else {
            part(push, rule.free_sellers * 1000 + s.loan)
        }
    };
    let push = act(edge * rule.hope_push / 1000) + act(x.mood);
    // Back to the value: 2(p − 1)/(p + 1), close to the logarithm of p.
    let gap =
        (i128::from(2 * (s.price - ONE)) * i128::from(ONE) / i128::from(s.price + ONE)) as i64;
    let change = (dv + push - gap * rule.pull / 1000).clamp(-most, most);
    let price = (i128::from(s.price) * i128::from(ONE + change) / i128::from(ONE + dv))
        .clamp(i128::from(ONE / 100), i128::from(ONE * 100)) as i64;
    let room = if change > 0 { cap - s.loan } else { s.loan };
    let loan = (s.loan + part(change * rule.credit_draw / 1000, room)).clamp(0, cap);
    let from_top = part(s.from_top, ONE + change).min(ONE);
    let crash = from_top <= ONE - rule.crash * 1000;

    // The fall beyond the value's own. A price that rises less than the profit takes nothing from
    // who holds it.
    let fall = (dv - change).min(-change).clamp(0, ONE);
    // Loans are made at the cap: a fall deeper than the buyer's own part leaves the rest open.
    let open = part(s.loan, (fall - (ONE - cap)).max(0)) * ONE / cap;
    let worth = i128::from(x.value.raw().max(0))
        * i128::from(52 * rule.years_of_profit)
        * i128::from(s.price)
        / i128::from(ONE);
    let lent = worth * i128::from(s.loan) / i128::from(ONE);
    let held = i128::from(x.debt.raw().max(0)) + lent;
    let bank = if held > 0 {
        (worth * i128::from(open) / i128::from(ONE) * 1000 / held) as i32
    } else {
        0
    };
    (
        MarketShares {
            price,
            hope: s.hope + (change - s.hope) / rule.hope_months.max(1),
            loan,
            from_top: if crash { ONE } else { from_top },
            change,
        },
        Losses {
            investor: (fall / 1000) as i32,
            bank,
            household: (fall / 1000 * x.holders / 1000) as i32,
            crash,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule() -> ShareRule {
        ron::from_str(include_str!("../../../../data/economy/shares.ron")).unwrap()
    }

    /// Runs `months` with the profit growing by `growth` per mille a year, and gives every month.
    fn run(
        start: MarketShares,
        months: usize,
        growth: i64,
        rate: Fixed,
    ) -> Vec<(MarketShares, Losses)> {
        let r = rule();
        let mut s = start;
        let mut last = 1921 - 1925;
        let mut value = Fixed::from_int(1_000_000);
        (0..months)
            .map(|m| {
                let before = value;
                value += value * growth / 12_000;
                let years = (m as i64 / 12) - last;
                let x = Inputs {
                    value_before: before,
                    value,
                    rate,
                    memory: 1000 * years / (years + 15),
                    debt: Fixed::from_int(1_000_000_000),
                    holders: 110,
                    mood: 0,
                };
                let (n, l) = step(&r, s, &x);
                if l.crash {
                    last = m as i64 / 12;
                }
                s = n;
                (n, l)
            })
            .collect()
    }

    fn two_percent() -> Fixed {
        Fixed::from_int(2)
    }

    #[test]
    fn a_flat_market_stays_at_its_value() {
        for (s, l) in run(MarketShares::default(), 1200, 0, Fixed::ZERO) {
            assert_eq!((s.price, l), (ONE, Losses::default()));
        }
    }

    /// Hope alone, with no news of the profit, makes a rise that turns by itself, and the fall is
    /// faster than the rise.
    #[test]
    fn a_bubble_rises_and_bursts_on_its_own() {
        let hot = MarketShares {
            hope: 300_000 / 12,
            ..Default::default()
        };
        let all = run(hot, 1200, 40, two_percent());
        let top = (0..240).max_by_key(|&i| all[i].0.price).unwrap();
        assert!(all[top].0.price > ONE * 11 / 10, "{:?}", all[top]);
        let end = &all[all.len() - 1].0;
        assert!(end.price < all[top].0.price);
        assert!(all.iter().any(|(_, l)| l.investor > 0));
        for (s, l) in &all {
            assert!((0..=900_000).contains(&s.loan) && s.price > 0);
            assert!(l.investor <= 400 && l.household <= l.investor);
        }
    }

    /// A dearer loan lowers the top.
    #[test]
    fn dear_money_holds_the_bubble() {
        let hot = MarketShares {
            hope: 300_000 / 12,
            ..Default::default()
        };
        let top = |rate| {
            run(hot, 240, 40, rate)
                .iter()
                .map(|(s, _)| s.price)
                .max()
                .unwrap()
        };
        assert!(top(Fixed::from_int(12)) < top(two_percent()));
    }

    /// A dear price that rises less than the profit goes back to its value without a loss.
    #[test]
    fn a_price_that_still_rises_takes_nothing() {
        let x = Inputs {
            value_before: Fixed::from_int(1000),
            value: Fixed::from_int(1010),
            holders: 110,
            ..Default::default()
        };
        let dear = MarketShares {
            price: ONE * 12 / 10,
            ..Default::default()
        };
        let (s, l) = step(&rule(), dear, &x);
        assert!(s.change > 0 && s.price < dear.price, "{s:?}");
        assert_eq!(l, Losses::default());
    }

    /// The banks lose only when the fall is deeper than the buyers' own part.
    #[test]
    fn the_banks_lose_what_the_shares_no_longer_cover() {
        let r = rule();
        let x = Inputs {
            value_before: Fixed::from_int(1000),
            value: Fixed::from_int(1000),
            debt: Fixed::from_int(1000),
            holders: 110,
            ..Default::default()
        };
        let owing = |hope| MarketShares {
            price: 2 * ONE,
            hope,
            loan: 900_000,
            ..Default::default()
        };
        let (_, small) = step(&r, owing(-10_000), &x);
        let (_, deep) = step(&r, owing(-80_000), &x);
        assert!(small.investor > 0 && small.bank == 0, "{small:?}");
        assert!(deep.investor > 100 && deep.bank > 0, "{deep:?}");
        assert!(deep.household > 0 && deep.household < deep.investor);
    }

    /// The extremes of the state and of the money do not overflow.
    #[test]
    fn the_extremes_hold() {
        let r = rule();
        for price in [ONE / 100, ONE, ONE * 100] {
            for hope in [-400_000, 0, 400_000] {
                for loan in [0, 900_000] {
                    for (a, b) in [(1, 1 << 52), (1 << 52, 1), (0, 0), (-5, 7)] {
                        let s = MarketShares {
                            price,
                            hope,
                            loan,
                            ..Default::default()
                        };
                        let x = Inputs {
                            value_before: Fixed::from_raw(a),
                            value: Fixed::from_raw(b),
                            rate: Fixed::from_int(20),
                            memory: 1000,
                            debt: Fixed::ZERO,
                            holders: 1000,
                            mood: 0,
                        };
                        let (n, l) = step(&r, s, &x);
                        assert!((0..=1000).contains(&l.bank), "{l:?}");
                        assert!((ONE / 100..=ONE * 100).contains(&n.price));
                    }
                }
            }
        }
    }
}
