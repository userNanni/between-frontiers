//! The peace dividend (the owner's DP1; switch `peace_dividend`): only a recent fall of the
//! military spending makes a dividend, and the taxes give up at most what its taxes' part pays.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::public::{
    DividendRule, dividend_taxes, follow_military, military_room, military_weight, peace_dividend,
};
use laplace_schelling::Fixed;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn only_a_recent_fall_pays_a_dividend_and_the_taxes_give_up_no_more() {
    let data = GameData::load(&root()).unwrap();
    let rules = data.rules();
    let cat = &rules.catalogue;
    let w = data.new_world();
    let usa = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "USA")
        .expect("USA");
    let mut m = w.econ.markets[usa].clone();
    let weight = military_weight(cat) as u16;
    // On the rule's share, the reference is the week's room: no dividend.
    m.levers.military = Some(weight);
    let mut reference = Fixed::ZERO;
    follow_military(&m, cat, &mut reference);
    assert_eq!(reference, military_room(&m, cat));
    assert_eq!(peace_dividend(&m, cat, reference), Fixed::ZERO);
    // The share halves: the dividend is the fall of the room.
    m.levers.military = Some(weight / 2);
    let fall = reference - military_room(&m, cat);
    assert!(fall > Fixed::ZERO);
    assert_eq!(peace_dividend(&m, cat, reference), fall);
    // Three years on, the reference has followed the lower room: the fall is old, and the
    // dividend has all but gone (each week a 52nd of the gap: (51/52)^156 ≈ 5 %).
    for _ in 0..156 {
        follow_military(&m, cat, &mut reference);
    }
    assert!(peace_dividend(&m, cat, reference) < fall.mul_ratio(6, 100));
    // A rise of the share makes none.
    m.levers.military = Some(weight);
    assert_eq!(peace_dividend(&m, cat, reference), Fixed::ZERO);
    // The taxes: with a fresh fall, the rates are cut by the taxes' part over the revenue, so the
    // revenue given up is at most that part.
    let rule = DividendRule {
        works_market: 333,
        works_state: 667,
    };
    m.levers.military = Some(weight);
    let mut reference = Fixed::ZERO;
    follow_military(&m, cat, &mut reference);
    m.levers.military = Some(0);
    let taxes = peace_dividend(&m, cat, reference).mul_ratio(1000 - rule.works_share(&m), 1000);
    assert!(taxes > Fixed::ZERO);
    let before = m.budget.tax_rates;
    dividend_taxes(&mut m, cat, &rule, reference);
    let revenue = m.budget.revenue_avg;
    assert!(
        m.budget.tax_rates.iter().zip(&before).any(|(a, b)| a < b),
        "a rate falls"
    );
    for (b, a) in before.iter().zip(m.budget.tax_rates.iter()) {
        // The revenue given up, (b − a) / b of it, is at most the taxes' part.
        let given_up = i128::from((*b - *a).raw()) * i128::from(revenue.raw());
        assert!(given_up <= i128::from(taxes.raw()) * i128::from(b.raw()));
    }
}
