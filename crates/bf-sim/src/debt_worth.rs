//! What a debt between governments is worth to its creditor
//! (`game::Switches::debt_worth_by_flow`, docs/treaties.pt-BR.md, "Quanto vale a dívida"): the
//! payments the ledger will make on it, year by year, brought to today.
//!
//! The forecast follows the rules the game itself applies, with no guess of its own:
//! - `treaty::Ledger::service_week`: a line pays its yearly payment until its principal or its
//!   years end, whichever comes first;
//! - `treaty::annuity_steps`: the payments a treaty already fixed for later years count;
//! - `econ::money`, the default: in a year whose foreign-currency service passes the share of
//!   revenue the game allows, half of every line is written off, and again the next year while it still passes.
//!
//! Not foreseen: growth, inflation, new loans, and the defaults by an empty treasury or by
//! crushing interest. The debtor's revenue stays as it is today.

use laplace_schelling::Fixed;

use crate::econ::money::{AMORTIZATION, DEFAULT_LIMIT, HAIRCUT};
use crate::treaty::DebtTerms;

/// One line of the ledger, as the forecast starts from it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub principal: Fixed,
    pub rate: Fixed,
    pub annuity: Fixed,
    pub arrears: Fixed,
    pub years: u16,
    /// Years without service from today, inside `years`.
    pub paused: u16,
    /// (years from today, yearly payment from then on).
    pub steps: Vec<(u16, Fixed)>,
}

impl Line {
    /// The line after a revision, as `treaty_exec::queue` writes it: the principal only falls,
    /// and a new payment leaves the treaty's schedule.
    pub fn revised(&self, terms: &DebtTerms) -> Line {
        Line {
            principal: self.principal.min(terms.principal.max(Fixed::ZERO)),
            rate: terms.rate,
            annuity: terms.annuity,
            arrears: self.arrears,
            years: terms.years,
            paused: if terms.grace_years > 0 {
                terms.grace_years
            } else {
                self.paused
            },
            steps: if terms.annuity == self.annuity {
                self.steps.clone()
            } else {
                Vec::new()
            },
        }
    }
}

/// What the default limit reads of a debtor, reference units a year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Purse {
    pub revenue: Fixed,
    /// Service of its market debt in foreign currency: interest and the amortization the limit
    /// counts.
    pub market_service: Fixed,
}

impl Purse {
    /// Of a market: its money over its real exchange rate, the unit of the ledger.
    pub fn of(m: &crate::econ::Market) -> Purse {
        let ex = m.money.real_exchange().max(Fixed::EPSILON);
        let parity = crate::econ::money::INDEX_BASE;
        let service = m
            .money
            .debt_fx_local()
            .mul_div(m.money.cost_fx + AMORTIZATION, Fixed::from_int(100));
        Purse {
            revenue: (m.budget.revenue_avg * 52).mul_div(parity, ex),
            market_service: service.mul_div(parity, ex),
        }
    }
}

/// Today's worth, at `discount` a year, of what each of `lines` will pay. They are every line of
/// one debtor: the default limit looks at them together. Without `purse`, no default is foreseen.
pub fn worth(lines: &[Line], purse: Option<Purse>, discount: Fixed) -> Vec<Fixed> {
    let mut lines = lines.to_vec();
    let mut out = vec![Fixed::ZERO; lines.len()];
    let step = Fixed::ONE + discount.max(Fixed::ZERO);
    let mut factor = Fixed::ONE;
    let mut market = purse.map(|p| p.market_service).unwrap_or_default();
    let years = lines.iter().map(|l| l.years).max().unwrap_or(0);
    for y in 0..years {
        factor = factor.mul_div(Fixed::ONE, step);
        for l in &mut lines {
            if let Some((_, a)) = l.steps.iter().rev().find(|(from, _)| *from <= y) {
                l.annuity = *a;
            }
        }
        // (interest, what is due of the schedule) of each line this year.
        let due = |l: &Line| {
            if y < l.paused || y >= l.years {
                return (Fixed::ZERO, Fixed::ZERO);
            }
            let interest = l.principal * l.rate;
            (
                interest,
                l.annuity.max(interest).min(l.principal + interest),
            )
        };
        if let Some(p) = purse.filter(|p| p.revenue > Fixed::ZERO) {
            let service: Fixed = lines
                .iter()
                .map(|l| {
                    let late = if y < l.paused || y >= l.years {
                        Fixed::ZERO
                    } else {
                        l.arrears
                    };
                    due(l).1 + late
                })
                .sum();
            let share = (market + service).mul_div(Fixed::from_int(100), p.revenue);
            if share > DEFAULT_LIMIT {
                for l in &mut lines {
                    l.principal -= l.principal * HAIRCUT;
                    l.arrears -= l.arrears * HAIRCUT;
                }
                market -= market * HAIRCUT;
            }
        }
        for (l, total) in lines.iter_mut().zip(&mut out) {
            let (interest, scheduled) = due(l);
            if y < l.paused || y >= l.years {
                continue;
            }
            *total += (scheduled + l.arrears) * factor;
            l.arrears = Fixed::ZERO;
            l.principal = (l.principal - (scheduled - interest)).max(Fixed::ZERO);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(x: i64) -> Fixed {
        Fixed::from_int(x)
    }

    fn line(principal: i64, annuity: i64, years: u16) -> Line {
        Line {
            principal: f(principal),
            annuity: f(annuity),
            years,
            ..Line::default()
        }
    }

    fn one(l: &Line, purse: Option<Purse>, discount: Fixed) -> Fixed {
        worth(std::slice::from_ref(l), purse, discount)[0]
    }

    fn purse(revenue: i64) -> Option<Purse> {
        Some(Purse {
            revenue: f(revenue),
            market_service: Fixed::ZERO,
        })
    }

    #[test]
    fn a_line_pays_until_its_principal_or_its_years_end() {
        // 1,000 at 100 a year ends in ten years, whatever the term.
        assert_eq!(one(&line(1000, 100, 50), None, Fixed::ZERO), f(1000));
        assert_eq!(one(&line(1000, 100, 4), None, Fixed::ZERO), f(400));
        // Forgiving the principal takes the worth away, with the same payment.
        assert_eq!(one(&line(100, 100, 50), None, Fixed::ZERO), f(100));
    }

    #[test]
    fn the_payments_already_fixed_and_the_pause_count() {
        let mut l = line(1000, 100, 3);
        l.steps = vec![(1, f(200)), (2, f(300))];
        assert_eq!(one(&l, None, Fixed::ZERO), f(600));
        l.paused = 1;
        assert_eq!(one(&l, None, Fixed::ZERO), f(500));
    }

    #[test]
    fn the_default_limit_is_a_step() {
        // Service of 29 % of the revenue: paid in full. Of 31 %: halved on the first year.
        let l = line(1000, 100, 50);
        assert_eq!(one(&l, purse(345), Fixed::ZERO), f(1000));
        let cut = one(&l, purse(322), Fixed::ZERO);
        assert!(cut < f(600), "{cut:?}");
    }

    #[test]
    fn relief_pays_the_creditor_only_past_the_limit() {
        let rate = Fixed::from_ratio(5, 100);
        let l = line(1000, 100, 20);
        let mut lower = l.clone();
        lower.annuity = f(60);
        // Far from the limit the lower payment is a loss; past it, a gain.
        assert!(one(&lower, purse(1000), rate) < one(&l, purse(1000), rate));
        assert!(one(&lower, purse(250), rate) > one(&l, purse(250), rate));
    }

    #[test]
    fn a_revision_never_raises_the_principal_and_leaves_the_schedule() {
        let mut l = line(1000, 100, 20);
        l.steps = vec![(1, f(200))];
        let mut t = DebtTerms {
            principal: f(5000),
            rate: Fixed::ZERO,
            annuity: f(100),
            years: 30,
            currency: Default::default(),
            deferrable: Fixed::ZERO,
            transfer_cap: None,
            pledge: None,
            contingent: Fixed::ZERO,
            grace_years: 1,
        };
        let pause = l.revised(&t);
        assert_eq!((pause.principal, pause.paused), (f(1000), 1));
        assert_eq!(pause.steps, l.steps);
        t.annuity = f(80);
        assert!(l.revised(&t).steps.is_empty());
    }
}
