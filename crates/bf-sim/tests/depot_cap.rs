//! D2, the depot's ceiling (switch `depot_cap`, off; docs/war.pt-BR.md, "O teto do depósito
//! (D2)"): the purchases above the needs stop, good by good, at `stock_mille` of the standing
//! formations' equipment. A depot already over it is not emptied: it wears out week by week.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::Session;
use laplace_schelling::{Date, Fixed};

/// The depot's small arms and the standing formations' at full equipment, France: on the start
/// (after `stock` times the equipment is put in the depot) and on each of `dates`.
fn run(on: bool, stock: i64, dates: &[Date]) -> Vec<(Fixed, Fixed)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = if on {
        "war,forces,depot_cap"
    } else {
        "war,forces"
    };
    let d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let mil = d.war.as_ref().unwrap().military.clone();
    let arms = d.catalogue.good("small_arms").expect("small_arms");
    let mut w = d.new_world();
    let fra = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "FRA")
        .unwrap();
    let read = |c: &bf_sim::war::CountryWar| {
        let depot = c
            .depot
            .iter()
            .find(|(g, _)| *g == arms)
            .map_or(Fixed::ZERO, |e| e.1);
        let kit: Fixed = c
            .formations
            .iter()
            .filter(|f| !f.called_up)
            .flat_map(|f| {
                mil.spec(f.unit, f.generation as usize)
                    .equipment
                    .iter()
                    .filter(|(g, _)| *g == arms)
                    .map(|(_, per)| *per * f.elements)
            })
            .sum();
        (depot, kit)
    };
    let kit = read(&w.war.countries[fra]).1;
    w.war.countries[fra].depot = vec![(arms, kit * stock)];
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    let mut out = vec![read(&s.world().war.countries[fra])];
    for &d in dates {
        s.sim.run_until(d);
        out.push(read(&s.world().war.countries[fra]));
    }
    out
}

#[test]
fn the_depot_stops_at_a_second_set_of_equipment() {
    let dates = [Date::new(1930, 1, 1)];
    let off = run(false, 1, &dates);
    let on = run(true, 1, &dates);
    println!("depot, kit: off {off:?}\non {on:?}");
    assert!(off[1].0 > off[1].1, "off, the depot grows past the kit");
    // The army may shrink a little under a full depot; a hundredth of slack for it.
    assert!(on[1].0 <= on[1].1.mul_ratio(101, 100), "{:?}", on[1]);
}

#[test]
fn a_depot_over_the_ceiling_wears_out_and_does_not_vanish() {
    let dates = [
        Date::new(1925, 2, 1),
        Date::new(1926, 1, 1),
        Date::new(1927, 1, 1),
    ];
    let on = run(true, 5, &dates);
    println!("depot, kit: {on:?}");
    // A month takes less than a twentieth, a year less than a quarter, and it always falls.
    assert!(on[1].0 < on[0].0 && on[1].0 > on[0].0.mul_ratio(95, 100));
    for y in [2, 3] {
        assert!(on[y].0 < on[y - 1].0 && on[y].0 > on[y - 1].0.mul_ratio(75, 100));
    }
}
