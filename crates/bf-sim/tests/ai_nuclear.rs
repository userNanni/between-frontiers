//! IA17 (switch `ai_nuclear`): the AI's nuclear ladder by the threat, with a floor of GDP.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use laplace_schelling::Date;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(rules: &str) -> GameData {
    GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"))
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

fn tag(w: &GameWorld, i: u16) -> String {
    w.countries
        .iter()
        .nth(usize::from(i))
        .unwrap()
        .1
        .tag
        .clone()
}

#[test]
fn off_there_is_no_system_and_it_needs_the_war() {
    assert!(data("war,crisis,forces").rules().ai_nuclear.is_none());
    assert!(data("ai_nuclear").rules().ai_nuclear.is_none());
    assert!(
        data("war,crisis,forces,ai_nuclear")
            .rules()
            .ai_nuclear
            .is_some()
    );
}

/// With the programme's rung lowered to 1000, the threatened countries above the floor of GDP
/// open a programme in 1926; Mexico, threatened but below the floor, does not. A rival's tested bomb puts the ones hostile to it on the test's rung.
#[test]
fn the_ladder_climbs_by_the_threat_above_the_floor() {
    use bf_sim::war::nuclear_ai::{NuclearAiSetup, Step, steps};
    let d = data("war,crisis,forces,ai_nuclear");
    let setup = d.rules().ai_nuclear.unwrap();
    let mut s = session(&d);
    s.sim.run_until(Date::new(1926, 1, 5));
    let mut w = s.world().clone();
    let low = NuclearAiSetup {
        rules: bf_sim::war::nuclear_ai::NuclearAiRules {
            threat_programme: 1000,
            ..setup.rules.clone()
        },
        max_share: setup.max_share,
        relations: setup.relations.clone(),
        cat: setup.cat.clone(),
        table: setup.table.clone(),
        mil: setup.mil.clone(),
        umbrella: false,
        ladder: Default::default(),
        fission: None,
        folders: false,
    };
    let rel = bf_sim::relations::measure(&low.relations, &low.cat, &w, low.table.as_deref(), 1926);
    let opened: Vec<String> = steps(&low, &w, &rel)
        .iter()
        .filter_map(|x| match x {
            Step::Programme(c, Some(_)) => Some(tag(&w, *c)),
            _ => None,
        })
        .collect();
    println!("programmes opened at a rung of 1000 in 1926: {opened:?}");
    assert!(!opened.is_empty());
    assert!(!opened.iter().any(|t| t == "MEX"));
    let world_gdp: f64 = w
        .econ
        .markets
        .iter()
        .map(|m| m.gdp_last_year.to_f64_lossy())
        .sum();
    for c in &rel.countries {
        if opened.contains(&tag(&w, c.country)) {
            let g = w.econ.markets[usize::from(c.country)]
                .gdp_last_year
                .to_f64_lossy();
            assert!(c.threat >= 1000 && 1000.0 * g / world_gdp >= 10.0);
        }
    }
    // At the data's rungs no one opens one in 1926.
    let none = steps(&setup, &w, &rel);
    assert!(none.is_empty(), "{none:?}");
    // The United States test: who is hostile to them climbs to the test's rung.
    let usa = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "USA")
        .unwrap() as u16;
    w.war.nuclear.tested = vec![usa];
    let rivals: Vec<String> = steps(&setup, &w, &rel)
        .iter()
        .filter_map(|x| match x {
            Step::Programme(c, Some(_)) => Some(tag(&w, *c)),
            _ => None,
        })
        .collect();
    let mut h: Vec<(i32, String)> = rel
        .pairs
        .iter()
        .filter(|p| p.a == usa || p.b == usa)
        .map(|p| (p.hostility, tag(&w, if p.a == usa { p.b } else { p.a })))
        .collect();
    h.sort();
    h.reverse();
    h.truncate(5);
    println!("programmes after an American test: {rivals:?}; hostile to the USA: {h:?}");
    // At a rivalry of 100 the Soviet Union (119) climbs to the test's rung and opens one.
    let near = NuclearAiSetup {
        rules: bf_sim::war::nuclear_ai::NuclearAiRules {
            rival_hostility: 100,
            ..setup.rules.clone()
        },
        max_share: setup.max_share,
        relations: setup.relations.clone(),
        cat: setup.cat.clone(),
        table: setup.table.clone(),
        mil: setup.mil.clone(),
        umbrella: false,
        ladder: Default::default(),
        fission: None,
        folders: false,
    };
    let sov = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "SOV")
        .unwrap() as u16;
    let steps_near = steps(&near, &w, &rel);
    println!("at a rivalry of 100: {steps_near:?}");
    assert!(steps_near.contains(&Step::Programme(sov, Some(setup.rules.share))));
}

/// A century with the switch: the programmes, tests and shares each January they change.
/// `BF_AI_RULES` adds rules.
#[test]
#[ignore]
fn a_century_of_the_nuclear_ladder() {
    let extra = std::env::var("BF_AI_RULES").unwrap_or_default();
    let rules = format!("war,crisis,forces,ai_nuclear{extra}");
    println!("rules: {rules}");
    let d = data(&rules);
    let mut s = session(&d);
    let years: i32 = std::env::var("BF_YEARS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(100);
    let mut last = String::new();
    for y in 1926..=1925 + years {
        s.sim.run_until(Date::new(y, 1, 20));
        let w = s.world();
        let progs: Vec<String> = w
            .war
            .nuclear
            .programmes
            .iter()
            .map(|p| format!("{} {}", tag(w, p.country), p.share))
            .collect();
        let tested: Vec<String> = w.war.nuclear.tested.iter().map(|&c| tag(w, c)).collect();
        let line = format!("programmes {progs:?}; tested {tested:?}");
        if line != last {
            println!("{y}: {line}");
            last = line;
        }
    }
}
