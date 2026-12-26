//! `Switches::annuity_steps` (docs/treaties.pt-BR.md, "Os degraus da anuidade"): the payments the
//! Dawes plan fixed for the years ahead change on their date, unless an agreement changed them.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::treaty::Ledger;
use bf_sim::treaty_system::TreatySetup;
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

/// The yearly payment of the treaty's lines, in millions of gold marks of the whole treaty: 92 %
/// of it is in the ledger.
fn millions(l: &Ledger) -> f64 {
    let paid: Fixed = l
        .debts
        .iter()
        .filter(|d| d.treaty == "dawes_plan")
        .map(|d| d.annuity)
        .sum();
    paid.to_f64_lossy() / 0.92 / 0.358423 * 1.504632 / 12.85 / 1e6
}

fn near(got: f64, want: f64) {
    assert!((got - want).abs() < 0.01, "{got} against {want}");
}

/// Runs the monthly steps of `setup` on `l` up to `to`, from January 1925.
fn months(setup: &TreatySetup, l: &mut Ledger, to: (i32, u8)) {
    for year in 1925..=to.0 {
        for month in 1..=12 {
            if (year, month) <= to {
                for s in setup.stepped(Date::new(year, month, 2)) {
                    l.step_annuity(&s);
                }
            }
        }
    }
}

#[test]
fn the_payment_rises_to_the_standard_year() {
    let d = data("annuity_steps");
    let setup = d.rules().treaties.unwrap();
    let start = d.new_world().econ.ledger;
    for (to, want) in [
        ((1925, 8), 1000.0),
        ((1925, 9), 1220.0),
        ((1926, 9), 1200.0),
        ((1927, 9), 1750.0),
        ((1928, 8), 1750.0),
        ((1928, 9), 2500.0),
        ((1933, 12), 2500.0),
    ] {
        let mut l = start.clone();
        months(&setup, &mut l, to);
        near(millions(&l), want);
        // The British debt has no schedule.
        let british = |l: &Ledger| l.debts.iter().find(|d| d.treaty != "dawes_plan").cloned();
        assert_eq!(british(&l), british(&start));
    }
}

#[test]
fn a_line_an_agreement_changed_leaves_the_schedule() {
    let d = data("annuity_steps");
    let setup = d.rules().treaties.unwrap();
    let mut l = d.new_world().econ.ledger;
    months(&setup, &mut l, (1926, 12));
    let agreed = Fixed::from_int(1_000_000);
    l.debts[0].annuity = agreed;
    // A moratorium keeps the payment, so it keeps the schedule.
    l.debts[1].suspended_until = 1927;
    let before = l.debts[1].annuity;
    for (y, m) in [(1927, 9), (1928, 9)] {
        for s in setup.stepped(Date::new(y, m, 2)) {
            l.step_annuity(&s);
        }
    }
    assert_eq!(l.debts[0].annuity, agreed);
    assert!(l.debts[1].annuity > before * 2);
}

#[test]
fn it_steps_in_play_and_only_with_the_switch() {
    let on = |rules: &str, date: Date| -> GameWorld {
        let d = data(rules);
        let start = Date::new(1925, 1, 1);
        let mut s = Session::new(d.new_world(), 1925, start, 2, Some(d.rules()));
        s.sim.run_until(date);
        s.world().clone()
    };
    let steps = |rules, date| millions(&on(rules, date).econ.ledger);
    near(steps("annuity_steps", Date::new(1925, 9, 1)), 1000.0);
    near(steps("annuity_steps", Date::new(1925, 9, 4)), 1220.0);
    near(steps("clause_tests", Date::new(1925, 9, 4)), 1000.0);
}
