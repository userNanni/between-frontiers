//! N-IA (switch `ai_deterrence`; docs/ai.pt-BR.md, "O guarda-chuva e o risco de escalada"): the AI
//! reads the ally's umbrella and the risk of a nuclear escalation. Under an ally's tested bomb a
//! country starts no programme (IA17); the AI does not declare (IA13) or enter (FN11) a war whose
//! chance of an escalation over the rules' weeks passes their most.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::treaty::{Agreement, AgreementStatus, Clause, ClauseKind, Side};
use bf_sim::war::Formation;
use laplace_schelling::{Date, Fixed};

const CRISIS: &str = "war,crisis,forces,negotiation,ai_peace,ai_crisis";

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// Puts `n` elements of `key` in `tag`'s forces.
fn give(d: &GameData, w: &mut GameWorld, tag: &str, key: &str, n: i64) {
    let mil = &d.war.as_ref().unwrap().military;
    let ty = mil.unit(key).unwrap();
    let c = usize::from(index(w, tag));
    w.war.countries[c].formations.push(Formation {
        unit: ty,
        generation: u8::from(key == "nuclear_warhead"),
        elements: Fixed::from_int(n),
        colonial: false,
        called_up: false,
        equipment: Vec::new(),
        training: Fixed::ONE,
        raised: true,
    });
}

/// A secure arsenal: warheads on missile submarines, half at sea.
fn arm(d: &GameData, w: &mut GameWorld, tag: &str) {
    give(d, w, tag, "nuclear_warhead", 3000);
    give(d, w, tag, "missile_submarine", 80);
}

#[test]
fn off_nothing_changes() {
    let off = data(CRISIS);
    assert!(off.rules().ai_crisis.unwrap().rules.escalation.is_none());
    let on = data(&format!("{CRISIS},ai_deterrence"));
    assert!(on.rules().ai_crisis.unwrap().rules.escalation.is_some());
    assert!(
        !data("war,crisis,forces,ai_nuclear")
            .rules()
            .ai_nuclear
            .unwrap()
            .umbrella
    );
    assert!(
        data("war,crisis,forces,ai_nuclear,ai_deterrence")
            .rules()
            .ai_nuclear
            .unwrap()
            .umbrella
    );
}

/// The chance over a year between two nuclear sides: 1 − (1 − 5‰)^52, about 229‰; none when one
/// side holds no bomb.
#[test]
fn the_chance_over_a_year() {
    let d = data(CRISIS);
    let mil = &d.war.as_ref().unwrap().military;
    let mut w = d.new_world();
    arm(&d, &mut w, "USA");
    let (usa, sov) = (index(&w, "USA"), index(&w, "SOV"));
    assert_eq!(bf_sim::shadow::escalation_chance(mil, &w, usa, sov, 52), 0);
    arm(&d, &mut w, "SOV");
    let c = bf_sim::shadow::escalation_chance(mil, &w, usa, sov, 52);
    println!("the chance over a year: {c}‰");
    assert!((225..=232).contains(&c), "{c}");
    assert_eq!(bf_sim::shadow::escalation_chance(mil, &w, usa, sov, 0), 0);
}

/// Germany demands the Saar (IA13) and declares when it refuses. Germany holds a secure arsenal;
/// once the crisis opens the Saar gets a small bomb (two warheads on a bomber), enough for both
/// sides to be nuclear: the chance of an escalation (about 229‰ in a year) passes the most
/// (100‰). With the switch Germany backs down; without it, it declares.
#[test]
fn the_risk_stops_the_declaration() {
    let run = |rules: &str| -> (bool, bool) {
        let d = data(rules);
        let mut w = d.new_world();
        arm(&d, &mut w, "GER");
        let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
        let (mut war, mut armed) = (false, false);
        let mut day = Date::new(1925, 1, 1).to_days();
        while Date::from_days(day) < Date::new(1925, 7, 1) {
            day += 7;
            s.sim.run_until(Date::from_days(day));
            let (ger, saa) = (index(s.world(), "GER"), index(s.world(), "SAA"));
            if !armed
                && s.world()
                    .war
                    .conflicts
                    .crises
                    .iter()
                    .any(|k| (k.by, k.target) == (ger, saa))
            {
                let w = s.sim.world_mut();
                give(&d, w, "SAA", "nuclear_warhead", 2);
                give(&d, w, "SAA", "strategic_bomber", 1);
                armed = true;
            }
            war |= s.world().war.conflicts.at_war(ger, saa);
        }
        (armed, war)
    };
    let off = run(CRISIS);
    let on = run(&format!("{CRISIS},ai_deterrence"));
    println!("Germany and a nuclear Saar (crisis armed, war): off {off:?}, on {on:?}");
    assert_eq!(off, (true, true), "without the switch Germany declares");
    assert_eq!(on, (true, false), "with it Germany backs down");
}

/// Under an ally's tested bomb, no programme starts: at a programme's rung lowered to 1000 in
/// 1926, a country that opens one does not once the United States, tested and armed, defends it.
#[test]
fn under_the_umbrella_no_programme() {
    use bf_sim::war::nuclear_ai::{NuclearAiRules, NuclearAiSetup, Step, protector, steps};
    let d = data("war,crisis,forces,ai_nuclear,ai_deterrence");
    let setup = d.rules().ai_nuclear.unwrap();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1926, 1, 5));
    let mut w = s.world().clone();
    let low = NuclearAiSetup {
        rules: NuclearAiRules {
            threat_programme: 1000,
            ..setup.rules.clone()
        },
        max_share: setup.max_share,
        relations: setup.relations.clone(),
        cat: setup.cat.clone(),
        table: setup.table.clone(),
        mil: setup.mil.clone(),
        umbrella: true,
        ladder: Default::default(),
        fission: None,
        folders: false,
    };
    let rel = bf_sim::relations::measure(&low.relations, &low.cat, &w, low.table.as_deref(), 1926);
    let usa = index(&w, "USA");
    let opened: Vec<u16> = steps(&low, &w, &rel)
        .iter()
        .filter_map(|x| match x {
            Step::Programme(c, Some(_)) if *c != usa => Some(*c),
            _ => None,
        })
        .collect();
    let first = *opened.first().expect("a programme at a rung of 1000");
    let tag = w
        .countries
        .iter()
        .nth(usize::from(first))
        .unwrap()
        .1
        .tag
        .clone();
    println!("{tag} opens a programme; then the United States shelter it");
    arm(&d, &mut w, "USA");
    w.war.nuclear.tested = vec![usa];
    let id = w
        .treaties
        .agreements
        .iter()
        .map(|a| a.id)
        .max()
        .unwrap_or(0)
        + 1;
    w.treaties.agreements.push(Agreement {
        id,
        key: "test-umbrella".into(),
        side_a: vec!["USA".into()],
        side_b: vec![tag.clone()],
        signed: 1925,
        term_years: None,
        notice_years: 0,
        kept: vec![Clause {
            kind: ClauseKind::Defence,
            giver: Side::Senior,
            receiver: Side::Junior,
            until: None,
            note: None,
        }],
        status: AgreementStatus::InForce,
    });
    assert_eq!(protector(&low.mil, &w, first), Some(usa));
    let sheltered = steps(&low, &w, &rel);
    assert!(
        !sheltered.contains(&Step::Programme(first, Some(low.rules.share))),
        "{tag} sheltered: {sheltered:?}"
    );
    let bare = NuclearAiSetup {
        umbrella: false,
        ladder: Default::default(),
        fission: None,
        folders: false,
        rules: low.rules.clone(),
        max_share: low.max_share,
        relations: low.relations.clone(),
        cat: low.cat.clone(),
        table: low.table.clone(),
        mil: low.mil.clone(),
    };
    assert!(
        steps(&bare, &w, &rel)
            .iter()
            .any(|x| matches!(x, Step::Programme(c, Some(_)) if *c == first)),
        "without the switch {tag} still opens one"
    );
}

/// The century (`--ignored`): the AI's nuclear ladder and crises with and without the switch;
/// each January the programmes, tests and the wars under way. `BF_AI_RULES` adds rules.
#[test]
#[ignore]
fn a_century_of_deterrence() {
    let extra = std::env::var("BF_AI_RULES").unwrap_or_default();
    let base = format!("{CRISIS},ai_nuclear,ai_join_war,treaties_in_force{extra}");
    let years: i32 = std::env::var("BF_YEARS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(100);
    for rules in [base.clone(), format!("{base},ai_deterrence")] {
        println!("rules: {rules}");
        let d = data(&rules);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        let mut last = String::new();
        let mut wars = std::collections::BTreeSet::new();
        let mut day = Date::new(1925, 1, 1).to_days();
        for y in 1925..1925 + years {
            // Week by week: a war the table ends within the month still shows.
            while Date::from_days(day + 7) <= Date::new(y, 12, 31) {
                day += 7;
                s.sim.run_until(Date::from_days(day));
                let w = s.world();
                for x in &w.war.conflicts.wars {
                    if wars.insert(x.id) {
                        let tag = |i: &u16| {
                            w.countries
                                .iter()
                                .nth(usize::from(*i))
                                .unwrap()
                                .1
                                .tag
                                .clone()
                        };
                        let a: Vec<_> = x.side_a.iter().map(tag).collect();
                        let b: Vec<_> = x.side_b.iter().map(tag).collect();
                        let dt = Date::from_days(day);
                        println!("  {}-{:02} war {a:?} against {b:?}", dt.year, dt.month);
                    }
                }
            }
            s.sim.run_until(Date::new(y, 12, 31));
            let w = s.world();
            let tag = |i: u16| {
                w.countries
                    .iter()
                    .nth(usize::from(i))
                    .unwrap()
                    .1
                    .tag
                    .clone()
            };
            let mut p: Vec<_> = w
                .war
                .nuclear
                .programmes
                .iter()
                .map(|x| format!("{} {}", tag(x.country), x.share))
                .collect();
            p.sort();
            let t: Vec<_> = w.war.nuclear.tested.iter().map(|&i| tag(i)).collect();
            let now = format!("programmes {p:?}, tested {t:?}");
            if now != last {
                println!("  {y} {now}");
                last = now;
            }
        }
    }
}
