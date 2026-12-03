//! FN4 (switch `force_aging`): the forces age. Ships serve 20 years and aircraft 8, then retire;
//! a country without a player orders what retired in the newest generation it can equip.
//! FN5 (switch `warhead_cap`): the player's warhead cap, set by command.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::war::catalogue::Domain;
use laplace_schelling::{Date, Fixed};

fn load(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    d.switches.war = true;
    d
}

fn session(d: &GameData) -> Session {
    Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    )
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

/// In January 1926 the British battleships of the 1906 cohort retire (a twentieth of those of
/// 1925), and Britain, without a player, orders their replacement; off, nothing ages.
#[test]
fn ships_retire_and_the_ai_replaces_them() {
    let d = load("force_aging");
    let mil = &d.war.as_ref().unwrap().military;
    let battleship = mil.unit("battleship").unwrap();
    let mut s = session(&d);
    s.sim.run_until(Date::new(1925, 1, 10));
    let w = s.world();
    let gbr = index(w, "GBR");
    let start = w
        .force_ages
        .of(gbr as u16, battleship)
        .expect("Britain's battleships have their ages");
    let all: Fixed = start.cohorts.iter().map(|(_, e)| *e).sum();
    assert_eq!(start.cohorts.len(), 20);
    assert_eq!(start.cohorts[0].0, 1906);
    s.sim.run_until(Date::new(1926, 1, 10));
    let w = s.world();
    let t = w.force_ages.of(gbr as u16, battleship).unwrap();
    eprintln!("1925: {all:?}; 1926: retired {:?}", t.retired);
    assert!(t.retired.is_positive());
    assert!(t.cohorts.iter().all(|(y, _)| 1926 - *y < 20));
    assert!(
        w.war.countries[gbr]
            .queue
            .iter()
            .any(|o| o.unit == "battleship"),
        "Britain orders the replacement"
    );
    let off = load("");
    let mut s = session(&off);
    s.sim.run_until(Date::new(1926, 1, 10));
    assert!(s.world().force_ages.is_empty());
}

/// FN5: the cap is set and lifted by command, by country.
#[test]
fn the_warhead_cap_is_set_and_lifted() {
    let d = load("warhead_cap");
    let mut s = session(&d);
    s.submit(GameCommand::WarheadCap {
        tag: "USA".into(),
        cap: Some(50),
    });
    s.sim.run_until(Date::new(1925, 1, 10));
    let usa = index(s.world(), "USA") as u16;
    assert_eq!(s.world().warhead_caps, vec![(usa, 50)]);
    s.submit(GameCommand::WarheadCap {
        tag: "USA".into(),
        cap: None,
    });
    s.sim.run_until(Date::new(1925, 1, 20));
    assert!(s.world().warhead_caps.is_empty());
}

/// FN4, the measure: 1925 to 1939, each January after the rule, with and without the switch,
/// for the great powers: battleships (and of them built by 1925), carriers, aircraft, the
/// aircraft's and the tanks' mean generation, and what retired that January.
#[test]
#[ignore = "two runs of 15 years; run in the slot"]
fn aging_1925_to_1939() {
    for rules in ["", "force_aging"] {
        eprintln!("== switches: [{rules}]");
        let d = load(rules);
        let mil = &d.war.as_ref().unwrap().military;
        let battleship = mil.unit("battleship").unwrap();
        let mut s = session(&d);
        for year in 1925..=1939 {
            s.sim.run_until(Date::new(year, 1, 10));
            let w = s.world();
            for tag in ["GBR", "USA", "JAP", "FRA", "ITA", "GER", "SOV"] {
                let Some(ci) = w.countries.iter().position(|(_, c)| c.tag == tag) else {
                    continue;
                };
                let c = &w.war.countries[ci];
                let (mut bb, mut cv, mut air, mut air_gen, mut tanks, mut tank_gen) =
                    (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
                for f in &c.formations {
                    let ty = &mil.types[f.unit as usize];
                    let n = f.elements.to_f64_lossy();
                    let g = f64::from(f.generation);
                    match (ty.domain, ty.key.as_str()) {
                        (Domain::Sea, "battleship") => bb += n,
                        (Domain::Sea, "carrier") => cv += n,
                        (Domain::Air, _) => {
                            air += n;
                            air_gen += n * g;
                        }
                        (Domain::Land, "armor") => {
                            tanks += n;
                            tank_gen += n * g;
                        }
                        _ => {}
                    }
                }
                let of_1925 = w
                    .force_ages
                    .built_by(ci as u16, battleship, 1925)
                    .to_f64_lossy();
                let retired: f64 = w
                    .force_ages
                    .types
                    .iter()
                    .filter(|t| usize::from(t.country) == ci)
                    .map(|t| t.retired.to_f64_lossy())
                    .sum();
                eprintln!(
                    "{year} {tag}: battleships {bb:.1} (built by 1925 {of_1925:.1}) | carriers {cv:.1} | aircraft {air:.0} (gen {:.2}) | armor {tanks:.1} (gen {:.2}) | retired {retired:.1}",
                    if air > 0.0 { air_gen / air } else { 0.0 },
                    if tanks > 0.0 { tank_gen / tanks } else { 0.0 },
                );
            }
        }
    }
}
