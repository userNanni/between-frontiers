//! The state firms in the reading screens: a weapon core plant (a state firm, U2) put in one of
//! Brazil's states shows as the state's in the economy window's buildings and in the state's
//! figures; the methods tab shows the government's choice of method switched off.

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

mod common;
use common::layout::root;

#[test]
fn a_state_firm_reads_as_the_states() {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let rules = data.rules();
    let mut s = Session::new(
        data.new_world(),
        7,
        Date::new(1925, 1, 1),
        1,
        Some(rules.clone()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "BRA".into() });
    s.sim.step();
    let cat = &rules.catalogue;
    let kind = cat
        .building("weapon_core_plant")
        .expect("weapon core plant") as u16;
    assert!(cat.buildings[usize::from(kind)].state_firm);
    let ci = s
        .world()
        .countries
        .iter()
        .position(|(_, c)| c.tag == "BRA")
        .unwrap();
    let region = s
        .world()
        .econ
        .regions
        .iter()
        .position(|r| usize::from(r.market) == ci)
        .unwrap();
    let state = s.world().econ.regions[region].state;
    {
        let p = s.sim.world_mut().econ.regions[region].plant_mut(kind);
        p.levels = 2;
    }
    let date = s.clock().date;
    let b = bf_client::buildings_view::read(s.world(), "BRA", cat, date).unwrap();
    assert_eq!(
        b.state_levels(),
        (2, 0),
        "the state's levels in the buildings"
    );
    let row = b.kinds.iter().find(|k| k.kind == kind).unwrap();
    assert!(row.state_firm);
    let states = bf_client::state_view::read(s.world(), cat, date, &rules.switches).unwrap();
    assert_eq!(
        states.states[usize::from(state) - 1].state_levels(),
        2,
        "the state's levels in its state"
    );
}

/// EW1: the empty places show only with one of the rules on, each rule with its own lines.
#[test]
fn empty_places_show_with_their_rule() {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let rules = data.rules();
    let mut s = Session::new(
        data.new_world(),
        7,
        Date::new(1925, 1, 1),
        1,
        Some(rules.clone()),
    );
    while s.clock().date < Date::new(1925, 2, 3) {
        s.sim.step();
    }
    let read = |list: &str| {
        let switches = bf_sim::game::Switches::parse(list).expect("switches");
        bf_client::state_view::read(s.world(), &rules.catalogue, s.clock().date, &switches)
            .unwrap()
            .states
    };
    assert!(read("").iter().all(|f| f.scarcity.is_none()));
    let wage = read("wage_by_scarcity");
    let pull = read("migration_to_vacancy");
    let mut seen = 0;
    for (a, b) in wage.iter().zip(&pull) {
        let (Some(a), Some(b)) = (&a.scarcity, &b.scarcity) else {
            assert_eq!(a.scarcity, b.scarcity);
            continue;
        };
        seen += 1;
        assert_eq!((a.places, a.filled), (b.places, b.filled));
        assert!(a.pull.is_none() && b.wage.is_none());
        let short = (a.places - a.filled) as f64 / a.places.max(1) as f64;
        let want = 1.0 + 10.0 * short;
        assert!((b.pull.unwrap() - want).abs() < 0.02, "{b:?}");
        if let Some(w) = a.wage {
            assert!((w.factor - want).abs() < 0.02, "{a:?}");
            assert!(w.paid.0 >= w.plain.0 && w.paid.1 <= 0.95 + 1e-9, "{a:?}");
        }
    }
    assert!(seen > 100, "{seen} states with plants");
}
