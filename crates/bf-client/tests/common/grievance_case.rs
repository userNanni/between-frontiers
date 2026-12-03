//! A neutral's grievance over a blockade to show the relations with (NB1,
//! `tests/grievance_layout.rs`, `tests/shots_grievance.rs`): the United States, played, in
//! January 1926; Britain blockades Germany for a year and cuts the American trade with it (as
//! `bf-sim`'s `tests/blockade_grievance.rs`), then lifts the blockade. The data must be loaded
//! with `RULES`.
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "relations,war,crisis,forces,blockade_grievance";

pub fn grieved(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "USA".into() });
    s.sim.run_until(Date::new(1926, 1, 10));
    let mut w = s.world().clone();
    let ix = |t: &str| w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16;
    let (gbr, ger, usa) = (ix("GBR"), ix("GER"), ix("USA"));
    let rules = d
        .relations
        .as_ref()
        .and_then(|r| r.grievance.clone())
        .expect("grievance rules");
    w.war.sea.blockades = vec![(gbr, ger)];
    w.war.sea.cut = vec![(ger.min(usa), ger.max(usa))];
    for _ in 0..12 {
        w.grievance = bf_sim::war::grievance::month(&rules, &w);
    }
    w.war.sea.blockades.clear();
    w.war.sea.cut.clear();
    assert!(
        w.grievance.of(usa, gbr) > 0,
        "the United States hold a grievance"
    );
    Session::new(w, 1925, Date::new(1926, 1, 10), 2, Some(d.rules()))
}

/// MF5b: the rules for [`sinking`], for `BF_RULES`.
pub const RULES_SUNK: &str = "relations,war,crisis,forces,blockade_grievance,merchant_grievance";

/// MF5b: the United States, played, in January 1926; Italy's submarines raid Britain's trade and
/// cut the American trade with it (as `bf-sim`'s `tests/merchant_grievance.rs`), for six months
/// of grievance; the raid goes on, so the month's ships sunk read on screen.
pub fn sinking(d: &bf_sim::data::GameData) -> Session {
    use bf_sim::war::sea::{FleetMission, TaskForce};
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "USA".into() });
    s.sim.run_until(Date::new(1926, 1, 10));
    let mut w = s.world().clone();
    let ix = |t: &str| w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16;
    let (ita, gbr, usa) = (ix("ITA"), ix("GBR"), ix("USA"));
    let rules = d.rules().grievance.expect("grievance rules");
    assert!(rules.sunk.is_some(), "the ships sunk are on");
    let mil = d.rules().war.expect("the war rules").0;
    w.war.fleet_missions = vec![TaskForce {
        country: ita,
        id: 0,
        share: vec![("submarine".into(), 1000)],
        mission: FleetMission::AttackTrade {
            zone: 0,
            enemy: gbr,
        },
        at: Some(0),
        sailing: None,
    }];
    w.war.sea.blockades = vec![(ita, gbr)];
    w.war.sea.cut = vec![(gbr.min(usa), gbr.max(usa))];
    for _ in 0..6 {
        w.grievance = bf_sim::war::grievance::month_with(&rules, Some(&mil), &w);
    }
    assert!(
        w.grievance.of(usa, ita) > 0,
        "the United States hold a grievance against Italy"
    );
    Session::new(w, 1925, Date::new(1926, 1, 10), 2, Some(d.rules()))
}
