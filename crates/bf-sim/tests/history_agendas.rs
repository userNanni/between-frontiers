//! H6 (switch `history_agendas`): the agendas of wave 1 hold while their condition holds and
//! add a named term to the AI's value (IA13, FN11), to the drive to rearm (IA15) and to the
//! choice of the main enemy (IA16). The deviation test of the section "O teste do desvio":
//! Japan with its own oil drops the continental agenda, and the term says why.

use std::path::PathBuf;

use bf_sim::agendas::{dependence, with_term};
use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use laplace_schelling::Fixed;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

const AI: &str =
    "war,crisis,negotiation,ai_peace,ai_crisis,ai_join_war,ai_budget,ai_mobilise,ai_alliance";

#[test]
fn off_no_term_on_every_decision() {
    let on = |r: &str| {
        let rules = data(r).rules();
        [
            rules.ai_crisis.expect("ai_crisis").agendas.is_some(),
            rules.ai_join.expect("ai_join").agendas.is_some(),
            rules.ai_mobilise.expect("ai_mobilise").agendas.is_some(),
            rules.ai_alliance.expect("ai_alliance").agendas.is_some(),
        ]
    };
    assert_eq!(on(AI), [false; 4]);
    assert_eq!(on(&format!("{AI},history_agendas")), [true; 4]);
}

/// The eight countries of wave 1, each agenda named in both languages.
#[test]
fn wave_one_in_both_languages() {
    let d = data("history_agendas");
    let g = d.agendas.as_deref().expect("loaded");
    let w = d.new_world();
    let mut tags: Vec<&str> = g
        .agendas
        .iter()
        .map(|a| {
            w.countries
                .iter()
                .nth(usize::from(a.country))
                .unwrap()
                .1
                .tag
                .as_str()
        })
        .collect();
    tags.sort_unstable();
    assert_eq!(
        tags,
        ["CHN", "FRA", "GBR", "GER", "ITA", "JAP", "SOV", "USA"]
    );
    for a in &g.agendas {
        assert!(!a.name.pt.is_empty() && !a.name.en.is_empty(), "{}", a.key);
        assert!(
            !a.summary.pt.is_empty() && !a.summary.en.is_empty(),
            "{}",
            a.key
        );
    }
}

/// Japan's continental agenda holds while half its oil comes from abroad: the term on China in
/// the demand's value and the drive to rearm. With oil of its own (the deviation), the agenda
/// goes and so does the term.
#[test]
fn japan_with_its_own_oil_drops_the_continental_agenda() {
    let d = data(&format!("{AI},history_agendas"));
    let g = d.agendas.clone().expect("loaded");
    let mut w = d.new_world();
    let (jap, chn) = (index(&w, "JAP"), index(&w, "CHN"));
    let oil = d.catalogue.good("crude_oil").unwrap();
    let k = g
        .agendas
        .iter()
        .position(|a| a.key == "continental_sphere")
        .unwrap();
    let m = &mut w.econ.markets[usize::from(jap)];
    m.demand[usize::from(oil)] = Fixed::from_int(100);
    m.net_import[usize::from(oil)] = Fixed::from_int(80);
    assert_eq!(dependence(&w, usize::from(jap), oil), 800);
    let active = g.active(&w);
    assert!(active[k]);
    assert_eq!(g.pairs(&active).get(&(jap, chn)), Some(&200));
    assert_eq!(g.rearm(&active, jap), 200);
    assert_eq!(g.rearm_of(&w, jap), 200);
    let mobilise = d.rules().ai_mobilise.expect("ai_mobilise");
    assert_eq!(mobilise.agenda(&w, usize::from(jap)), 200);

    // The deviation: its own oil.
    w.econ.markets[usize::from(jap)].net_import[usize::from(oil)] = Fixed::ZERO;
    assert_eq!(dependence(&w, usize::from(jap), oil), 0);
    let active = g.active(&w);
    assert!(!active[k]);
    assert_eq!(g.pairs(&active).get(&(jap, chn)), None);
    assert_eq!(g.rearm_of(&w, jap), 0);
    assert_eq!(mobilise.agenda(&w, usize::from(jap)), 0);
}

/// Germany's revision holds only without free elections: not in 1925.
#[test]
fn an_agenda_waits_for_its_condition() {
    let d = data("history_agendas");
    let g = d.agendas.as_deref().expect("loaded");
    let w = d.new_world();
    let k = g
        .agendas
        .iter()
        .position(|a| a.key == "versailles_revision")
        .unwrap();
    assert!(!g.active(&w)[k]);
}

#[test]
fn a_negative_term_holds_back_but_never_below_zero() {
    assert_eq!(with_term(500, 200), 700);
    assert_eq!(with_term(500, -300), 200);
    assert_eq!(with_term(100, -300), 0);
}

/// The conditions a screen shows are those the agenda is measured by: it holds exactly when all
/// of them do.
#[test]
fn the_readings_agree_with_the_agendas() {
    let d = data("history_agendas");
    let g = d.agendas.as_deref().expect("loaded");
    let w = d.new_world();
    for (a, on) in g.agendas.iter().zip(g.active(&w)) {
        let r = a.readings(&w);
        assert_eq!(r.len(), a.conditions.len(), "{}", a.key);
        assert_eq!(r.iter().all(|x| x.holds), on, "{}", a.key);
    }
}
