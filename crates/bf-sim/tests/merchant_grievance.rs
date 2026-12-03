//! MF5b (switch `merchant_grievance`): the submarines that raid an enemy's trade sink the
//! neutrals' merchant ships, and the tonnage adds to the neutral's grievance against the raider
//! (NB1).

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::war::grievance::{month, month_with, raiders, sunk};
use bf_sim::war::sea::{FleetMission, TaskForce};
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, t: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16
}

/// A year of trade, then Italy's submarines raid Britain's trade; the United States, at peace,
/// lose their trade with Britain.
fn raid(d: &GameData) -> GameWorld {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1926, 1, 10));
    let mut w = s.world().clone();
    let (ita, gbr, usa) = (index(&w, "ITA"), index(&w, "GBR"), index(&w, "USA"));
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
    w
}

#[test]
fn off_no_ship_is_sunk() {
    let off = data("war,crisis,forces,blockade_grievance").rules();
    assert!(off.grievance.as_ref().unwrap().sunk.is_none());
    let on = data("war,crisis,forces,blockade_grievance,merchant_grievance").rules();
    assert!(on.grievance.as_ref().unwrap().sunk.is_some());
}

/// The raiders' submarines sink American ships by the United States' share of Britain's trade,
/// and the tonnage raises the American grievance against Italy above the cut alone.
#[test]
fn the_ships_sunk_add_to_the_grievance() {
    let d = data("war,crisis,forces,blockade_grievance,merchant_grievance");
    let r = d.rules().grievance.unwrap();
    let mil = &d.war.as_ref().unwrap().military;
    let w = raid(&d);
    let (ita, gbr, usa) = (index(&w, "ITA"), index(&w, "GBR"), index(&w, "USA"));
    let subs = raiders(mil, &w);
    let tonnes = sunk(r.sunk.as_ref().unwrap(), mil, &w);
    let mut a = w.clone();
    let mut b = w.clone();
    let (mut cut, mut both) = (Vec::new(), Vec::new());
    for _ in 0..6 {
        a.grievance = month(&r, &a);
        b.grievance = month_with(&r, Some(mil), &b);
        cut.push(a.grievance.of(usa, ita));
        both.push(b.grievance.of(usa, ita));
    }
    println!(
        "Italian submarines raiding: {:?}; American tonnes sunk a month: {:?}",
        subs.get(&(ita, gbr)),
        tonnes.get(&(usa, ita))
    );
    println!("USA against ITA, six months: cut alone {cut:?}; with the ships sunk {both:?}");
    assert!(subs.get(&(ita, gbr)).copied().unwrap_or(0) > 0);
    assert!(tonnes.get(&(usa, ita)).copied().unwrap_or(0) > 0);
    assert!(both[0] > cut[0]);
    assert!(both.iter().zip(&cut).all(|(x, y)| x >= y));
    // Britain is the enemy raided, not a neutral harmed.
    assert_eq!(b.grievance.of(gbr, ita), 0);
}

/// A task force still sailing, or a raid that cuts nothing, sinks nothing.
#[test]
fn no_raid_no_ships_sunk() {
    let d = data("war,crisis,forces,blockade_grievance,merchant_grievance");
    let r = d.rules().grievance.unwrap();
    let mil = &d.war.as_ref().unwrap().military;
    let mut w = raid(&d);
    w.war.fleet_missions[0].sailing = Some((0, 2));
    assert!(sunk(r.sunk.as_ref().unwrap(), mil, &w).is_empty());
    let mut w = raid(&d);
    w.war.sea.blockades.clear();
    assert!(sunk(r.sunk.as_ref().unwrap(), mil, &w).is_empty());
}
