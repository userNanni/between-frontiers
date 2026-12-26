//! GT5, the farm levels that wore out come back (switch `farm_levels_put_back`) or, worked by
//! hand, do not wear out (switch `hand_farms_last`); both off (docs/land-people.pt-BR.md, "A
//! fazenda gasta que volta (GT5)").

use std::path::PathBuf;
use std::sync::Arc;

use bf_sim::data::GameData;
use bf_sim::econ::monthly::put_back;
use bf_sim::econ::yearly::Yearly;
use laplace_schelling::schedule::{System, TickCtx};
use laplace_schelling::{Date, Fixed};

#[test]
fn a_twelfth_of_what_is_missing_comes_back_in_a_month() {
    let plenty = 1_000_000;
    assert_eq!(put_back(120, 1_000, plenty), 10);
    // Rounded up, so that the last levels come back too.
    assert_eq!(put_back(121, 1_000, plenty), 11);
}

#[test]
fn no_more_levels_than_the_idle_peasants_can_work() {
    assert_eq!(put_back(120, 1_000, 3_500), 3);
}

#[test]
fn never_less_than_the_one_level_every_plant_may_ask_for() {
    assert_eq!(put_back(0, 1_000, 0), 1);
    assert_eq!(put_back(-50, 1_000, 1_000_000), 1);
}

/// The levels of `kind` left in a country's first region after ten Januaries of wear on a
/// hundred of them, by the farm's method and with the switch or without it.
fn left_after_ten_years(kind: &str, method: u8, on: bool) -> i64 {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, "").unwrap_or_else(|e| panic!("{e}"));
    let mut w = d.new_world();
    let kind = d.catalogue.building(kind).unwrap() as u16;
    let y = Yearly {
        by_level: false,
        tractor: false,
        bank_borders: None,
        family_hours: false,
        real_loss: false,
        if_sold: false,
        cat: Arc::clone(&d.catalogue),
        tree: None,
        wage_floor: false,
        foreign_contract: false,
        media: None,
        fixed_methods: false,
        loop_fix: false,
        fear_keeps: false,
        dividend: None,
        own_input: false,
        // The methods stay as they are: only the wear is under test.
        gradual: true,
        scarcity: false,
        input_loss: false,
        last_plant_upkeep: false,
        farm_gap: false,
        taxes_climb_back: false,
        taxes_come_down: false,
        hand_farms: on,
    };
    let p = w.econ.regions[0].plant_mut(kind);
    (p.levels, p.method, p.wear) = (100, method, Fixed::ZERO);
    for n in 1..=10 {
        let ctx = TickCtx {
            date: Date::new(1925 + n, 1, 1),
            tick: 1,
            seed: 7,
            stream: 0,
        };
        let c = y.compute(&ctx, &w);
        y.apply(&ctx, c, &mut w);
    }
    w.econ.regions[0].plant_mut(kind).levels
}

#[test]
fn a_farm_worked_by_hand_lasts_and_one_with_machines_wears_out() {
    assert!(left_after_ten_years("grain_farm", 0, false) < 90);
    assert_eq!(left_after_ten_years("grain_farm", 0, true), 100);
    let machines = left_after_ten_years("grain_farm", 1, false);
    assert!(machines < 90);
    assert_eq!(left_after_ten_years("grain_farm", 1, true), machines);
    // A works that is no farm wears out as before.
    assert!(left_after_ten_years("power_plant", 0, true) < 90);
}
