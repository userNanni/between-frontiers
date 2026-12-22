//! A poor state's schools (`docs/population.pt-BR.md`, "A escola que nunca começa"; switch
//! `schools_on_account`): a school the month's education share cannot pay whole starts on the next
//! months' shares, one at a time.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::public::{EDUCATION, PublicKinds, SCHOOL_MONTHS, level_points, public_works};
use bf_sim::econ::{Unlocks, plant_tfp};
use bf_sim::game::GameWorld;
use laplace_schelling::Fixed;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Schools Portugal starts with a budget all for education that pays `1 / months` of a school,
/// and the world after they join its queue.
fn schools(data: &GameData, w: &mut GameWorld, months: i64, on_account: bool) -> usize {
    let rules = data.rules();
    let cat = &rules.catalogue;
    let kinds = PublicKinds::new(cat);
    let school = kinds.school.unwrap();
    let mi = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "POR")
        .unwrap();
    let r = w
        .econ
        .regions
        .iter()
        .find(|r| r.market as usize == mi && !r.colony)
        .unwrap();
    let cg = kinds.construction.unwrap();
    let tfp = plant_tfp(r, &w.econ.markets[mi], &cat.buildings[school]);
    let cost = level_points(cat, school, cg, tfp) * w.econ.markets[mi].price[cg as usize];
    let m = &mut w.econ.markets[mi];
    m.budget.priority.fill(0);
    m.budget.priority[EDUCATION] = 1;
    // No borrowing: what is above the reserve and the promised works is the month's budget.
    m.budget.revenue_avg = Fixed::ZERO;
    m.gdp_last_year = Fixed::ZERO;
    let promised: Fixed = m
        .queue
        .iter()
        .filter(|p| p.public)
        .map(|p| p.left * m.price[cg as usize])
        .sum();
    m.treasury = promised + cost / months;
    let unlocks = Unlocks::by_year(cat, 1925);
    let new = public_works(
        cat, &w.econ, &unlocks, None, false, None, false, None, on_account,
    );
    let new: Vec<_> = new
        .into_iter()
        .filter(|p| {
            p.kind as usize == school && w.econ.regions[p.region as usize].market as usize == mi
        })
        .collect();
    let n = new.len();
    w.econ.markets[mi].queue.extend(new);
    n
}

#[test]
fn a_school_dearer_than_the_month_starts_on_account_and_one_at_a_time() {
    let data = GameData::load(&root()).unwrap();
    let mut w = data.new_world();
    for m in &mut w.econ.markets {
        m.queue.clear();
    }
    // Eight months of the share: never without the switch, one with it, and no second one while
    // the first goes up.
    assert_eq!(schools(&data, &mut w, 8, false), 0);
    assert_eq!(schools(&data, &mut w, 8, true), 1);
    assert_eq!(schools(&data, &mut w, 8, true), 0);
}

#[test]
fn a_school_too_dear_for_the_country_waits() {
    let data = GameData::load(&root()).unwrap();
    let mut w = data.new_world();
    for m in &mut w.econ.markets {
        m.queue.clear();
    }
    assert_eq!(schools(&data, &mut w, SCHOOL_MONTHS * 4, true), 0);
}
