//! C2 (switch `private_debt`): the banks' lending to the investment fund is kept as a stock the
//! fund pays back to the savers (`econ::private_debt`).

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    GameData::load_with(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
        rules,
    )
    .unwrap_or_else(|e| panic!("{e}"))
}

fn run(rules: &str) -> GameWorld {
    let d = data(rules);
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1925, 4, 1));
    s.world().clone()
}

#[test]
fn off_nothing_is_kept() {
    assert!(data("").rules().private_debt.is_none());
    assert!(data("private_debt").rules().private_debt.is_some());
    assert!(run("").private_debt.is_empty());
}

/// Three months of 1925: the fund owes the savers in every market where the banks lent, and it
/// pays interest and principal each week.
#[test]
fn the_lending_is_owed_and_served() {
    let w = run("private_debt");
    let usa = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "USA")
        .unwrap();
    let debt = &w.private_debt;
    assert_eq!(debt.stock.len(), w.econ.markets.len());
    assert!(debt.stock[usa] > Fixed::ZERO, "{:?}", debt.stock[usa]);
    let (interest, principal, _) = debt.paid[usa];
    assert!(interest > Fixed::ZERO && principal > Fixed::ZERO);
    let owing = debt.stock.iter().filter(|s| **s > Fixed::ZERO).count();
    assert!(
        owing * 2 > debt.stock.len(),
        "{owing} of {}",
        debt.stock.len()
    );
}
