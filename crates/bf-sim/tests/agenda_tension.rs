//! Switch `agenda_tension` (GV1, `docs/relations.pt-BR.md`, "A tensão das agendas"), with
//! `history_agendas`: an agenda that rearms against a country raises the hostility between the
//! two over years while its condition holds, and the tension fades after.

use std::path::PathBuf;

use bf_sim::agenda_tension::month;
use bf_sim::data::GameData;
use bf_sim::game::GameWorld;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

const ON: &str = "war,crisis,forces,history_agendas,agenda_tension";

/// Puts Germany under `law`, whatever its group had.
fn law(d: &GameData, w: &mut GameWorld, law: &str) {
    let p = d.politics.as_ref().unwrap();
    let k = p.law(law).unwrap();
    let group = usize::from(p.laws[k].group);
    let ger = usize::from(index(w, "GER"));
    w.politics.laws[ger][group] = Some(k as u16);
}

fn months(d: &GameData, w: &mut GameWorld, n: u32) {
    let setup = d.rules().agenda_tension.unwrap();
    for _ in 0..n {
        w.agenda_tension = month(&setup, w);
    }
}

fn pair(d: &GameData, w: &GameWorld, a: &str, b: &str) -> (i32, i32) {
    let s = d.relations_setup().unwrap();
    let rel = bf_sim::relations::measure(&s, &d.catalogue, w, d.community_table.as_deref(), 1925);
    rel.pair(index(w, a), index(w, b))
        .map_or((0, 0), |p| (p.terms.agenda, p.hostility))
}

#[test]
fn it_needs_the_agendas_and_off_nothing_is_kept() {
    for rules in ["", "agenda_tension", "history_agendas"] {
        let d = data(rules);
        assert!(d.rules().agenda_tension.is_none(), "{rules}");
        assert!(d.new_world().agenda_tension.is_empty(), "{rules}");
    }
    assert!(data(ON).rules().agenda_tension.is_some());
}

/// The Italy and the Soviet Union of 1925 start with their tension; France and Britain watch
/// Germany and the United States hold back, and none of the three makes any.
#[test]
fn only_an_agenda_that_rearms_makes_tension() {
    let d = data(ON);
    let w = d.new_world();
    let t = |a: &str, b: &str| w.agenda_tension.of(index(&w, a), index(&w, b));
    assert_eq!(t("SOV", "POL"), 150);
    assert_eq!(t("GER", "CZE"), 0);
    for (a, b) in [("FRA", "GER"), ("GBR", "GER"), ("USA", "MEX")] {
        assert_eq!(t(a, b), 0, "{a} {b}");
    }
}

/// Germany without free elections: the tension with Czechoslovakia grows over four years to the
/// agenda's weight, and the hostility by as much; with free elections again it halves in two.
#[test]
fn it_rises_over_four_years_and_halves_in_two() {
    let d = data(ON);
    let mut w = d.new_world();
    let (_, before) = pair(&d, &w, "GER", "CZE");
    law(&d, &mut w, "no_free_elections");
    let (_, laws) = pair(&d, &w, "GER", "CZE");
    months(&d, &mut w, 12);
    let (a_year, _) = pair(&d, &w, "GER", "CZE");
    assert!((49..=51).contains(&a_year), "{a_year}");
    months(&d, &mut w, 36);
    let (whole, now) = pair(&d, &w, "GER", "CZE");
    println!("GER-CZE: {before} in 1925, {laws} with the law, {now} four years on");
    assert_eq!(whole, 200);
    assert!(now > laws && now <= laws + 200);
    law(&d, &mut w, "universal_suffrage");
    months(&d, &mut w, 23);
    let (half, _) = pair(&d, &w, "GER", "CZE");
    assert!((98..=100).contains(&half), "{half}");
    months(&d, &mut w, 240);
    assert_eq!(pair(&d, &w, "GER", "CZE").0, 0);
    assert_eq!(w.agenda_tension.of(index(&w, "GER"), index(&w, "CZE")), 0);
}

/// The AI's alliances add the agendas' weight to the hostility: not twice, once the hostility
/// holds the tension.
#[test]
fn the_alliances_do_not_count_it_twice() {
    let rearm = |rules: &str| {
        let d = data(rules);
        let g = d.rules().ai_alliance.unwrap().agendas.clone().unwrap();
        (g.agendas.len(), g.agendas.iter().any(|a| a.rearm))
    };
    let base = "war,crisis,forces,ai_alliance,history_agendas";
    assert_eq!(rearm(base), (8, true));
    let (left, any) = rearm(&format!("{base},agenda_tension"));
    assert!(!any && left > 0, "{left}");
}
