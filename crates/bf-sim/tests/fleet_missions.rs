//! The player's task forces at sea (switch `fleet_missions`, off; docs/war.pt-BR.md, "Comando da
//! frota pelo jogador"; the owner's MF1 to MF6): a share of each type of ship with a mission,
//! weeks of voyage to a new zone, the escort, the bombardment of the coast and the attack on
//! trade by submarines; the ships no task force takes, and the AI, follow the natural rule.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::war::sea::{FleetMission, FleetOrder, mission_of, port_zones};
use laplace_schelling::Date;

fn data(on: bool) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load_with(&root, if on { "fleet_missions" } else { "" })
        .unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    d.switches.war = true;
    d
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// Britain, played, demands Italy whole and declares; then gives its navy a mission.
fn at_war(d: &GameData, mission: Option<FleetOrder>) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "GBR".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: "GBR".into(),
        target: "ITA".into(),
        demand: Proposal {
            side_a: vec!["GBR".into()],
            side_b: vec!["ITA".into()],
            clauses: vec![Clause {
                kind: ClauseKind::Union,
                giver: Side::Junior,
                receiver: Side::Senior,
                until: None,
                note: None,
            }],
            term_years: None,
            notice_years: 0,
        },
        weeks: None,
    });
    s.sim.run_until(Date::new(1925, 3, 20));
    let id = s.world().war.conflicts.crises[0].id;
    s.submit(GameCommand::Declare {
        tag: "GBR".into(),
        crisis: id,
        war: true,
    });
    if let Some(m) = mission {
        s.submit(GameCommand::SetFleetMission {
            tag: "GBR".into(),
            force: 0,
            share: whole(d),
            mission: m,
        });
    }
    s.sim.run_until(Date::new(1925, 4, 7));
    s
}

/// The whole navy as one task force: every sea type at 1,000 per mille.
fn whole(d: &GameData) -> Vec<(String, u16)> {
    let mil = d.rules().war.unwrap().0;
    mil.types
        .iter()
        .filter(|t| t.domain == bf_sim::war::catalogue::Domain::Sea)
        .map(|t| (t.key.clone(), 1000))
        .collect()
}

fn fleet(w: &GameWorld, tag: &str) -> Option<bf_sim::war::sea::Fleet> {
    let c = index(w, tag);
    w.war.sea.fleets.iter().find(|f| f.country == c).cloned()
}

/// In port, the navy takes no station: no battle and no control; held at a zone, it stands
/// there; the natural rule is the default and taking the mission off brings it back.
#[test]
fn the_navy_takes_the_mission_given() {
    let d = data(true);
    let natural = at_war(&d, None);
    let nat = fleet(natural.world(), "GBR").expect("the natural station");
    let w = natural.world();
    assert_eq!(mission_of(w, index(w, "GBR")), FleetMission::Natural);

    let port = at_war(&d, Some(FleetOrder::InPort));
    assert!(fleet(port.world(), "GBR").is_none(), "in port, no station");

    // MF2: a far zone takes weeks; on the way the task force takes no station.
    let w = natural.world();
    let graph = d.seas.as_ref().unwrap();
    let home = port_zones(graph, w, index(w, "GBR"));
    let far = (1..=graph.file.zones.len() as u16)
        .rev()
        .find(|z| !home.contains(z) && *z != nat.zone)
        .unwrap();
    let mut held = at_war(&d, Some(FleetOrder::Control { zone: far }));
    let t = held.world().war.fleet_missions[0].clone();
    assert!(t.sailing.is_some_and(|(z, _)| z == far), "{t:?}");
    assert!(
        fleet(held.world(), "GBR").is_none(),
        "no station on the way"
    );
    let weeks = u64::from(t.sailing.unwrap().1);
    let start = Date::new(1925, 4, 7).to_days();
    held.sim
        .run_until(Date::from_days(start + (weeks * 7 + 7) as i64));
    let f = fleet(held.world(), "GBR").expect("arrived");
    assert_eq!(f.zone, far);
    assert_eq!(f.against, None);

    let mut back = at_war(&d, Some(FleetOrder::InPort));
    back.submit(GameCommand::SetFleetMission {
        tag: "GBR".into(),
        force: 0,
        share: Vec::new(),
        mission: FleetOrder::Natural,
    });
    back.sim.run_until(Date::new(1925, 4, 8));
    assert!(back.world().war.fleet_missions.is_empty());
}

/// MF1: a task force takes its share; the ships left follow the natural rule. Half the
/// battleships in port, the other half and the rest at the natural station.
#[test]
fn a_task_force_takes_its_share_and_the_rest_stays_natural() {
    let d = data(true);
    let natural = at_war(&d, None);
    let all = fleet(natural.world(), "GBR").unwrap();
    let mut s = at_war(&d, None);
    s.submit(GameCommand::SetFleetMission {
        tag: "GBR".into(),
        force: 1,
        share: vec![("battleship".into(), 500)],
        mission: FleetOrder::InPort,
    });
    s.sim.run_until(Date::new(1925, 4, 21));
    let w = s.world();
    let c = index(w, "GBR");
    let left: Vec<_> = w.war.sea.fleets.iter().filter(|f| f.country == c).collect();
    assert_eq!(left.len(), 1, "the task force in port takes no station");
    assert!(
        left[0].ships < all.ships,
        "{} of {}",
        left[0].ships,
        all.ships
    );
}

/// MF5: Italy's submarines raiding Britain's gateway cut British pairs without surface control,
/// while they are left after the escort.
#[test]
fn submarines_raiding_cut_pairs_without_control() {
    let d = data(true);
    let natural = at_war(&d, None);
    let w = natural.world();
    let gbr = index(w, "GBR");
    let gate = fleet(w, "GBR").unwrap().zone;
    let cut_before = w
        .war
        .sea
        .cut
        .iter()
        .filter(|(a, b)| *a == gbr || *b == gbr)
        .count();
    let mut s = at_war(&d, None);
    s.submit(GameCommand::SetFleetMission {
        tag: "ITA".into(),
        force: 0,
        share: vec![("submarine".into(), 1000)],
        mission: FleetOrder::AttackTrade {
            zone: gate,
            enemy: "GBR".into(),
        },
    });
    s.sim.run_until(Date::new(1925, 6, 2));
    let w = s.world();
    let ita = index(w, "ITA");
    let raider = w
        .war
        .fleet_missions
        .iter()
        .find(|t| t.country == ita)
        .unwrap();
    assert_eq!(raider.mission.zone(), Some(gate));
    let cut_after = w
        .war
        .sea
        .cut
        .iter()
        .filter(|(a, b)| *a == gbr || *b == gbr)
        .count();
    let blockaders: Vec<_> = w
        .war
        .sea
        .blockades
        .iter()
        .filter(|(_, b)| *b == gbr)
        .collect();
    // The boats are left after the British at the gateway, and they cut British pairs that the
    // surface, British there, does not.
    assert!(cut_after > cut_before, "{cut_after} > {cut_before}");
    assert!(blockaders.iter().any(|(a, _)| *a == ita));
    assert!(
        blockaders.iter().all(|(a, _)| *a != gbr),
        "no one blockades itself"
    );
}

/// Off, a mission given is kept and the navy follows the natural rule, as before.
#[test]
fn off_the_natural_rule_holds() {
    let (off, on) = (data(false), data(true));
    let a = at_war(&off, None);
    let b = at_war(&off, Some(FleetOrder::InPort));
    assert!(b.world().war.bombard.is_empty());
    assert_eq!(fleet(a.world(), "GBR"), fleet(b.world(), "GBR"));
    let c = at_war(&on, None);
    assert_eq!(fleet(a.world(), "GBR"), fleet(c.world(), "GBR"));
}

/// MF4: the whole British navy bombarding an Italian coastal state from the zone of its port:
/// once there and holding the zone, its guns join that state's land segments.
#[test]
fn a_bombarding_force_adds_fire_to_the_coast() {
    let d = data(true);
    let natural = at_war(&d, None);
    let w = natural.world();
    let graph = d.seas.as_ref().unwrap();
    let ita = index(w, "ITA");
    let (state, zone) = w
        .econ
        .regions
        .iter()
        .filter(|r| r.market == ita && !r.colony)
        .find_map(|r| graph.ports_of(r.state).first().map(|(z, _)| (r.state, *z)))
        .expect("an Italian port");
    let mut s = at_war(&d, Some(FleetOrder::Bombard { zone, state }));
    s.sim.run_until(Date::new(1925, 7, 7));
    let w = s.world();
    let gbr = index(w, "GBR");
    assert_eq!(w.war.sea.holder(zone), Some(gbr), "Britain holds the zone");
    let fire = w
        .war
        .bombard
        .iter()
        .find(|(c, st, _)| *c == gbr && *st == state)
        .map(|x| x.2)
        .expect("the bombardment");
    assert!(fire.is_positive());
}
