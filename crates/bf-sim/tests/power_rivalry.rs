//! Switches `power_rivalry` (GF1, `docs/relations.pt-BR.md`, "A rivalidade entre potências") and
//! `rival_race` (GV2, `docs/ai.pt-BR.md`, "O rival hostil").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::relations::Relations;
use bf_sim::rivalry::{Rivalry, RivalryRules, january, month};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

const ON: &str = "war,crisis,forces,power_rivalry";

fn rules(d: &GameData) -> RivalryRules {
    d.rules().rivalry.as_ref().unwrap().rules
}

fn measure(d: &GameData, w: &GameWorld) -> Relations {
    let s = d.relations_setup().unwrap();
    bf_sim::relations::measure(&s, &d.catalogue, w, d.community_table.as_deref(), 1925)
}

/// The measures of 1925 with the United States and the Soviet Union as two near powers of opposed
/// regimes and nothing between them: the test is of the rule, not of the data.
fn opposed(d: &GameData, w: &GameWorld) -> (Relations, u16, u16) {
    let (a, b) = (index(w, "USA"), index(w, "SOV"));
    let (a, b) = (a.min(b), a.max(b));
    let mut rel = measure(d, w);
    for c in rel
        .countries
        .iter_mut()
        .filter(|c| [a, b].contains(&c.country))
    {
        (c.cinc, c.great_power) = (100, true);
    }
    let p = rel.pairs.iter_mut().find(|p| (p.a, p.b) == (a, b)).unwrap();
    (p.terms.regime, p.terms.agreement, p.terms.common_enemy) = (800, 0, 0);
    (rel, a, b)
}

#[test]
fn off_nothing_is_kept() {
    let d = data("war,crisis,forces");
    assert!(d.rules().rivalry.is_none());
    assert!(d.new_world().rivalry.is_empty());
}

/// Without a shock no rivalry is born, whatever the regimes; with one it takes ten years, goes on
/// after the window closes, and falls at the same pace once the regimes come near.
#[test]
fn it_takes_a_shock_and_ten_years() {
    let d = data(ON);
    let w = d.new_world();
    let r = rules(&d);
    let (mut rel, a, b) = opposed(&d, &w);
    let calm = (1926..1946).fold(Rivalry::default(), |s, y| january(&r, s, &rel, y));
    assert_eq!(calm.of(a, b), 0);
    let mut s = Rivalry {
        shock: Some(1945),
        ..calm
    };
    for y in 1946..1951 {
        s = january(&r, s, &rel, y);
    }
    assert_eq!(s.of(b, a), 500);
    for y in 1951..1960 {
        s = january(&r, s, &rel, y);
    }
    assert_eq!(s.of(a, b), 1000);
    // The window is closed and the rivalry holds with the condition.
    s = january(&r, s, &rel, 1970);
    assert_eq!(s.of(a, b), 1000);
    let p = rel.pairs.iter_mut().find(|p| (p.a, p.b) == (a, b)).unwrap();
    p.terms.regime = r.regime;
    s = january(&r, s, &rel, 1971);
    assert_eq!(s.of(a, b), 900);
    for y in 1972..1981 {
        s = january(&r, s, &rel, y);
    }
    assert_eq!(s.of(a, b), 0);
}

/// An agreement, a common enemy or a rival left behind each keep the rivalry from growing.
#[test]
fn each_condition_holds_it_back() {
    let d = data(ON);
    let w = d.new_world();
    let r = rules(&d);
    let (rel, a, b) = opposed(&d, &w);
    let after = |change: &dyn Fn(&mut Relations)| {
        let mut rel = rel.clone();
        change(&mut rel);
        let s = Rivalry {
            shock: Some(1945),
            ..Default::default()
        };
        january(&r, s, &rel, 1946).of(a, b)
    };
    let pair = |rel: &mut Relations, f: &dyn Fn(&mut bf_sim::relations::Terms)| {
        f(&mut rel
            .pairs
            .iter_mut()
            .find(|p| (p.a, p.b) == (a, b))
            .unwrap()
            .terms);
    };
    assert_eq!(after(&|_| {}), 100);
    assert_eq!(after(&|rel| pair(rel, &|t| t.agreement = 1000)), 0);
    assert_eq!(after(&|rel| pair(rel, &|t| t.common_enemy = 1000)), 0);
    let behind = |rel: &mut Relations| {
        rel.countries
            .iter_mut()
            .find(|c| c.country == a)
            .unwrap()
            .cinc = 49;
    };
    assert_eq!(after(&behind), 0);
}

/// The two shocks: a war between great powers that ends, and a great power that loses more than
/// half of its power in a year. A war against a small country is none.
#[test]
fn a_war_that_ends_and_a_power_that_falls_are_shocks() {
    let d = data(ON);
    let mut w = d.new_world();
    let r = rules(&d);
    let (rel, a, b) = opposed(&d, &w);
    let first = january(&r, Rivalry::default(), &rel, 1926);
    assert_eq!(first.shock, None);
    w.rivalry = first.clone();
    let small = index(&w, "LUX");
    w.rivalry.wars = vec![(a.min(b), a.max(b))];
    assert_eq!(month(&w, 1930).shock, Some(1930));
    assert!(!first.powers.iter().any(|p| p.0 == small));
    w.rivalry.wars.clear();
    assert_eq!(month(&w, 1930).shock, None);
    let mut fallen = rel.clone();
    fallen
        .countries
        .iter_mut()
        .find(|c| c.country == a)
        .unwrap()
        .cinc = 49;
    assert_eq!(january(&r, first, &fallen, 1927).shock, Some(1927));
}

/// The rivalry enters the hostility by its weight.
#[test]
fn it_adds_to_the_hostility() {
    let d = data(ON);
    let mut w = d.new_world();
    let (a, b) = (index(&w, "USA"), index(&w, "SOV"));
    let before = measure(&d, &w).hostility(a, b);
    w.rivalry.pairs = vec![(a.min(b), a.max(b), 1000)];
    let after = measure(&d, &w).hostility(a, b);
    println!("USA-SOV: {before} without rivalry, {after} with it whole");
    assert_eq!(after - before, 250);
}

/// GV2: the budget of a power whose rival is hostile is at least what the rival amounts to; off,
/// the plans are the threat's.
#[test]
fn a_hostile_rival_of_its_size_raises_the_budget() {
    let run = |rules: &str| {
        let d = data(rules);
        let mut w = d.new_world();
        let (a, b) = (index(&w, "USA"), index(&w, "SOV"));
        w.rivalry.pairs = vec![(a.min(b), a.max(b), 1000)];
        let rel = measure(&d, &w);
        let race = rel.countries.iter().find(|c| c.country == b).unwrap().race;
        let r = d.rules();
        let (mil, peace) = r.war.clone().unwrap();
        let rule = r.ai_budget.clone().unwrap().rule.clone();
        let plans = bf_sim::war::budget::plans_from(
            &rule,
            &mil,
            &peace,
            &d.catalogue,
            false,
            &w,
            &rel,
            false,
        );
        let p = plans.into_iter().find(|p| p.country == b).unwrap();
        (race, p.threat, rule.threat_full, p.target)
    };
    let base = "war,crisis,forces,ai_budget,peace_budget_pace";
    let (race, off, full, low) = run(base);
    let (_, on, _, high) = run(&format!("{base},rival_race"));
    println!("SOV: race {race}, threat {off} -> {on}, target {low:?} -> {high:?}");
    assert!(race > 0);
    assert_eq!(on, off.max(race * full / 1000));
    assert!(high >= low);
}
