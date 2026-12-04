//! C2, private debt as a stock (`econ::private_debt`, switch `private_debt`): what the player's
//! investment fund owes the savers and what it paid last week, read for the money tab.

use bf_sim::econ::private_debt::PrivateDebtRule;
use bf_sim::game::GameWorld;
use laplace_schelling::Fixed;

fn f(x: Fixed) -> f64 {
    x.to_f64_lossy()
}

/// The fund's debt of one country.
#[derive(Clone, Debug, PartialEq)]
pub struct PrivateDebtView {
    /// What the fund owes, local real units.
    pub stock: f64,
    /// Last week: interest and principal paid, and the service left unpaid (added to the stock).
    pub interest: f64,
    pub principal: f64,
    pub arrears: f64,
    /// The loans' rate a year: the government bond's plus the banks' premium, in percent.
    pub rate: f64,
    pub premium: f64,
    /// Weeks to pay a loan back.
    pub term_weeks: i64,
}

/// The view of country `ci`; `None` with the switch off (no rule or an empty state).
pub fn read(
    world: &GameWorld,
    ci: usize,
    rule: Option<&PrivateDebtRule>,
) -> Option<PrivateDebtView> {
    let rule = rule?;
    let st = &world.private_debt;
    if st.is_empty() {
        return None;
    }
    let stock = st.stock.get(ci).copied().unwrap_or(Fixed::ZERO);
    let (interest, principal, arrears) =
        st.paid
            .get(ci)
            .copied()
            .unwrap_or((Fixed::ZERO, Fixed::ZERO, Fixed::ZERO));
    let bond = world
        .econ
        .markets
        .get(ci)
        .map_or(Fixed::ZERO, |m| m.money.bond_rate);
    let premium = bf_sim::econ::money::pct(rule.premium);
    Some(PrivateDebtView {
        stock: f(stock),
        interest: f(interest),
        principal: f(principal),
        arrears: f(arrears),
        rate: f(bond + premium),
        premium: f(premium),
        term_weeks: rule.term_weeks,
    })
}
