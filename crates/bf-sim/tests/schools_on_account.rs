//! A poor state's schools (`docs/population.pt-BR.md`, "A escola que nunca começa"; switch
//! `schools_on_account`): a school the month's education share cannot pay whole starts on the next
//! months' shares, one at a time.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::public::{
    EDUCATION, HOUSING, PublicKinds, SCHOOL_MONTHS, level_points, public_works,
};
use bf_sim::econ::state::Project;
use bf_sim::econ::{Unlocks, plant_tfp};
use bf_sim::game::{GameCommand, GameWorld, Session};
use laplace_schelling::{Date, Fixed};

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

/// Houses Portugal starts in a month with a school's price in the treasury, split evenly between
/// education and housing, with `going_up` whole schools still to be paid.
fn houses(data: &GameData, going_up: usize, on_account: bool) -> usize {
    let mut w = data.new_world();
    let rules = data.rules();
    let cat = &rules.catalogue;
    let kinds = PublicKinds::new(cat);
    let (school, cg) = (kinds.school.unwrap(), kinds.construction.unwrap());
    let mi = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "POR")
        .unwrap();
    let ri = w
        .econ
        .regions
        .iter()
        .position(|r| r.market as usize == mi && !r.colony)
        .unwrap();
    let tfp = plant_tfp(
        &w.econ.regions[ri],
        &w.econ.markets[mi],
        &cat.buildings[school],
    );
    let points = level_points(cat, school, cg, tfp);
    let m = &mut w.econ.markets[mi];
    m.queue.clear();
    m.budget.priority.fill(0);
    m.budget.priority[EDUCATION] = 1;
    m.budget.priority[HOUSING] = 1;
    m.budget.revenue_avg = Fixed::ZERO;
    m.gdp_last_year = Fixed::ZERO;
    m.treasury = points * m.price[cg as usize];
    for _ in 0..going_up {
        m.queue.push(Project {
            region: ri as u32,
            kind: school as u16,
            method: 0,
            public: true,
            points,
            left: points,
        });
    }
    let unlocks = Unlocks::by_year(cat, 1925);
    public_works(
        cat, &w.econ, &unlocks, None, false, None, false, None, on_account,
    )
    .iter()
    .filter(|p| {
        Some(p.kind as usize) == kinds.housing
            && w.econ.regions[p.region as usize].market as usize == mi
    })
    .count()
}

/// What is left to pay of the school holds back the schools alone: the houses of the month are
/// those of a country with no school going up.
#[test]
fn the_school_does_not_hold_back_the_houses() {
    let data = GameData::load(&root()).unwrap();
    let free = houses(&data, 0, true);
    assert!(free > 0);
    assert_eq!(houses(&data, 1, true), free);
    // Off, any promised work holds back every category.
    assert_eq!(houses(&data, 1, false), 0);
    // Several going up were each paid whole by a month's share: promised like any other work.
    assert_eq!(houses(&data, 2, true), 0);
}

/// Orders a factory of the state in a poor country and returns the month of the order and the
/// months it took. `order`: months after January 1925; `None`: the first month with a school going
/// up.
fn state_factory(tag: &str, on_account: bool, order: Option<i32>) -> (i32, i32) {
    let mut d = GameData::load(&root()).unwrap();
    d.switches.state_industry = true;
    d.switches.construction_loop_fix = true;
    d.switches.schools_on_account = on_account;
    let kind = d
        .catalogue
        .buildings
        .iter()
        .position(|b| b.key == "trade_center")
        .unwrap() as u16;
    let school = PublicKinds::new(&d.catalogue).school.unwrap();
    let day = |month: i32| Date::new(1925 + month / 12, (month % 12 + 1) as u8, 2);
    let start = Date::new(1925, 1, 1);
    let mut s = Session::new(d.new_world(), 1925, start, 2, Some(d.rules()));
    s.sim.step();
    let w = s.world();
    let ci = w.countries.iter().position(|(_, c)| c.tag == tag).unwrap();
    let ri = w
        .econ
        .regions
        .iter()
        .position(|r| {
            usize::from(r.market) == ci && r.plants.iter().any(|p| p.kind == kind && p.levels > 0)
        })
        .unwrap();
    let ordered = (1..=120)
        .find(|&month| {
            s.sim.run_until(day(month));
            order.map_or_else(
                || {
                    s.world().econ.markets[ci]
                        .queue
                        .iter()
                        .any(|p| p.public && p.kind as usize == school)
                },
                |order| order == month,
            )
        })
        .expect("no school going up in ten years");
    s.submit(GameCommand::AddWork {
        tag: tag.into(),
        region: ri as u32,
        kind,
    });
    let took = (1..=60)
        .find(|&month| {
            s.sim.run_until(day(ordered + month));
            s.world().industry.state_level(ri, kind) > 0
        })
        .expect("the state's factory was never built");
    (ordered, took)
}

/// The school on account shares the treasury with the factory the state ordered, and must not hold
/// it back: the order goes straight to the queue.
#[test]
fn the_states_factory_does_not_wait_for_the_school() {
    let (ordered, on) = state_factory("POR", true, None);
    let (_, off) = state_factory("POR", false, Some(ordered));
    eprintln!(
        "state factory in Portugal, ordered {ordered} months into the game: {off} months without the switch, {on} with it"
    );
    assert!(on <= off + 1, "{off} -> {on} months");
}
