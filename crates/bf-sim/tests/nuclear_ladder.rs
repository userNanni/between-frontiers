//! The widened nuclear ladder of the AI (the owner's EN1 to EN4, 2026-12-24; docs/ai.pt-BR.md, "De
//! onde nasce a bomba"): where a programme may come from, one mounted world for each part.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use bf_sim::data::GameData;
use bf_sim::delegation::Motive;
use bf_sim::game::{GameWorld, Session};
use bf_sim::relations::Relations;
use bf_sim::research::Stage;
use bf_sim::treaty::{Agreement, AgreementStatus, Clause, ClauseKind, Proposal, Side};
use bf_sim::war::Formation;
use bf_sim::war::crisis::War;
use bf_sim::war::nuclear_ai::{NuclearAiSetup, Step, steps};
use laplace_schelling::{Date, Fixed};

const BASE: &str = "war,crisis,forces,ai_nuclear,ai_deterrence";
const ALL: &str = "nuclear_needs_fission,nuclear_from_war,nuclear_from_powers,nuclear_doubt,nuclear_test_when_ready";

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn setup(extra: &str) -> Arc<NuclearAiSetup> {
    data(&format!("{BASE},{extra}")).rules().ai_nuclear.unwrap()
}

/// January 1926, everyone calm: no country hostile to another and none threatened.
fn calm() -> (GameWorld, Relations) {
    static WORLD: OnceLock<(GameWorld, Relations)> = OnceLock::new();
    WORLD
        .get_or_init(|| {
            let d = data(BASE);
            let mut s = Session::new(
                d.new_world(),
                1925,
                Date::new(1925, 1, 1),
                2,
                Some(d.rules()),
            );
            s.sim.run_until(Date::new(1926, 1, 5));
            let w = s.world().clone();
            let n = d.rules().ai_nuclear.unwrap();
            let mut rel =
                bf_sim::relations::measure(&n.relations, &n.cat, &w, n.table.as_deref(), 1926);
            for c in &mut rel.countries {
                c.threat = 0;
            }
            for p in &mut rel.pairs {
                p.hostility = 0;
                p.terms.rivalry = 0;
            }
            (w, rel)
        })
        .clone()
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

fn know(w: &mut GameWorld, s: &NuclearAiSetup, tag: &str) {
    let c = usize::from(index(w, tag));
    w.research.stage[c][s.fission.expect("fission in the tree")] = Stage::Science;
}

fn hostile(w: &GameWorld, rel: &mut Relations, a: &str, b: &str, hostility: i32) {
    let (a, b) = (index(w, a), index(w, b));
    let p = rel
        .pairs
        .iter_mut()
        .find(|p| (p.a, p.b) == (a.min(b), a.max(b)))
        .expect("the pair is measured");
    p.hostility = hostility;
}

fn warhead(w: &mut GameWorld, s: &NuclearAiSetup, tag: &str) {
    let c = usize::from(index(w, tag));
    w.war.countries[c].formations.push(Formation {
        unit: s.mil.unit("nuclear_warhead").unwrap(),
        generation: 1,
        elements: Fixed::from_int(3),
        colonial: false,
        called_up: false,
        equipment: Vec::new(),
        training: Fixed::ONE,
        raised: true,
    });
}

fn defends(w: &mut GameWorld, giver: &str, receiver: &str) {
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
        key: "test-defence".into(),
        side_a: vec![giver.into()],
        side_b: vec![receiver.into()],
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
}

fn opens(s: &NuclearAiSetup, w: &GameWorld, rel: &Relations, tag: &str) -> bool {
    let c = index(w, tag);
    steps(s, w, rel)
        .iter()
        .any(|x| matches!(x, Step::Programme(k, Some(_)) if *k == c))
}

fn tests(s: &NuclearAiSetup, w: &GameWorld, rel: &Relations, tag: &str) -> bool {
    steps(s, w, rel).contains(&Step::Test(index(w, tag)))
}

fn at_war(w: &mut GameWorld, a: &str, b: &str) {
    let (a, b) = (index(w, a), index(w, b));
    w.war.conflicts.wars.push(War {
        id: 9000,
        side_a: vec![a],
        side_b: vec![b],
        crisis: 9000,
        demand: Proposal {
            side_a: Vec::new(),
            side_b: Vec::new(),
            clauses: Vec::new(),
            term_years: None,
            notice_years: 0,
        },
        since: (1925, 9, 1),
    });
}

/// EN1 and EN2: a war between two great powers opens a programme in each that understands fission,
/// and in none that does not; a war with a small country opens none.
#[test]
fn a_war_between_powers_opens_a_programme_with_the_science() {
    let (on, off) = (setup(ALL), setup(""));
    let (mut w, rel) = calm();
    for t in ["USA", "GER"] {
        assert!(
            rel.countries
                .iter()
                .any(|c| c.country == index(&w, t) && c.great_power)
        );
    }
    know(&mut w, &on, "USA");
    assert!(steps(&on, &w, &rel).is_empty(), "calm: no one opens one");
    let mut small = w.clone();
    at_war(&mut small, "USA", "MEX");
    assert!(
        steps(&on, &small, &rel).is_empty(),
        "a small enemy opens none"
    );
    at_war(&mut w, "USA", "GER");
    assert!(opens(&on, &w, &rel, "USA"));
    assert!(!opens(&on, &w, &rel, "GER"), "Germany lacks the science");
    assert!(steps(&off, &w, &rel).is_empty(), "off, a war opens none");
}

/// The war between powers reaches the player's defence folder as an offer, only with EN1's switch
/// and the folders both on.
#[test]
fn the_folder_offers_a_programme_for_that_war_only_with_its_switch() {
    let (mut w, rel) = calm();
    at_war(&mut w, "USA", "GER");
    let usa = index(&w, "USA");
    w.player = w.countries.iter().nth(usize::from(usa)).map(|(id, _)| id);
    let of_usa = |rules: &str| {
        let s = setup(rules);
        steps(&s, &w, &rel)
            .into_iter()
            .filter(|x| matches!(x, Step::Programme(c, _) | Step::Test(c) | Step::Offer(c, ..) if *c == usa))
            .collect::<Vec<_>>()
    };
    let share = setup("").rules.share;
    assert_eq!(
        of_usa("nuclear_from_war,folder_delegation"),
        [Step::Offer(usa, share, Motive::PowersWar)]
    );
    assert!(of_usa("folder_delegation").is_empty());
    assert!(of_usa("nuclear_from_war").is_empty());
}

/// EN2 alone: a threatened country waits for its science of fission.
#[test]
fn the_threat_waits_for_the_science() {
    let (on, off) = (setup("nuclear_needs_fission"), setup(""));
    let (mut w, mut rel) = calm();
    let sov = index(&w, "SOV");
    rel.countries
        .iter_mut()
        .find(|c| c.country == sov)
        .unwrap()
        .threat = 1600;
    assert!(opens(&off, &w, &rel, "SOV"));
    assert!(!opens(&on, &w, &rel, "SOV"));
    know(&mut w, &on, "SOV");
    assert!(opens(&on, &w, &rel, "SOV"));
}

/// EN1: a power's tested bomb opens one in another power at `power_hostility`, not below it, not
/// between two bound by a promise of defence, and not in a country that is no great power.
#[test]
fn a_bomb_of_another_power_calls_for_ones_own() {
    let (on, off) = (setup(ALL), setup(""));
    let (mut w, mut rel) = calm();
    know(&mut w, &on, "SOV");
    know(&mut w, &on, "POL");
    w.war.nuclear.tested = vec![index(&w, "USA")];
    hostile(&w, &mut rel, "USA", "SOV", on.rules.power_hostility - 1);
    assert!(!opens(&on, &w, &rel, "SOV"), "below the powers' hostility");
    hostile(&w, &mut rel, "USA", "SOV", on.rules.power_hostility);
    assert!(opens(&on, &w, &rel, "SOV"));
    assert!(!opens(&off, &w, &rel, "SOV"), "off, only a rival's");
    assert!(!opens(&on, &w, &rel, "POL"), "no great power");
    let mut bound = w.clone();
    defends(&mut bound, "SOV", "USA");
    assert!(
        !opens(&on, &bound, &rel, "SOV"),
        "an ally's bomb is no threat"
    );
}

/// EN3: who holds a warhead tests it with no threat at all; off, it keeps it untested.
#[test]
fn who_holds_a_warhead_tests_it() {
    let (on, off) = (setup("nuclear_test_when_ready"), setup(""));
    let (mut w, rel) = calm();
    warhead(&mut w, &on, "SOV");
    assert!(tests(&on, &w, &rel, "SOV"));
    assert!(!tests(&off, &w, &rel, "SOV"));
}

/// EN4: under an ally's tested bomb a great power still opens its own and tests; a small country
/// under the same bomb does neither.
#[test]
fn a_great_power_doubts_its_protector() {
    let (on, off) = (
        setup("nuclear_doubt,nuclear_test_when_ready"),
        setup("nuclear_test_when_ready"),
    );
    let (mut w, mut rel) = calm();
    for t in ["GBR", "POL"] {
        let c = index(&w, t);
        rel.countries
            .iter_mut()
            .find(|x| x.country == c)
            .unwrap()
            .threat = 1600;
        defends(&mut w, "USA", t);
        assert!(
            opens(&on, &w, &rel, t),
            "{t}: the protector has not tested yet"
        );
    }
    warhead(&mut w, &on, "USA");
    w.war.nuclear.tested = vec![index(&w, "USA")];
    assert!(opens(&on, &w, &rel, "GBR"));
    assert!(!opens(&off, &w, &rel, "GBR"));
    assert!(!opens(&on, &w, &rel, "POL"));
    warhead(&mut w, &on, "GBR");
    warhead(&mut w, &on, "POL");
    assert!(tests(&on, &w, &rel, "GBR"));
    assert!(!tests(&on, &w, &rel, "POL"));
}
