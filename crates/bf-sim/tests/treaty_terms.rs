//! `Switches::treaty_terms` (docs/treaties.pt-BR.md, "O prazo previsto"): the agreements of 1925
//! end on the date already fixed or promised when the game starts, and only those.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn has(w: &GameWorld, key: &str) -> bool {
    w.treaties.agreements.iter().any(|a| a.key == key)
}

/// What is left in the list after the ends due by `date`.
fn after(w: &mut GameWorld, date: Date) {
    for id in w.treaties.lapsed(&date.to_string()) {
        w.treaties.end(id, date.year);
    }
}

#[test]
fn an_agreement_ends_on_the_date_foreseen_in_1925_and_not_on_the_one_of_history() {
    let mut w = data("treaties_in_force,treaty_terms").new_world();
    let start = w.treaties.agreements.len();
    after(&mut w, Date::new(1925, 1, 2));
    assert_eq!(
        w.treaties.agreements.len(),
        start,
        "nothing on the first month"
    );
    after(&mut w, Date::new(1925, 2, 2));
    assert!(!has(&w, "nicaragua_occupation"));
    assert!(has(&w, "ruhr_occupation"));
    after(&mut w, Date::new(1925, 9, 2));
    assert!(!has(&w, "ruhr_occupation"));
    // History left the Rhineland in 1930; the treaty gave fifteen years.
    after(&mut w, Date::new(1935, 1, 2));
    assert!(has(&w, "rhineland_occupation"));
    after(&mut w, Date::new(1935, 2, 2));
    assert!(!has(&w, "rhineland_occupation"));
    assert!(has(&w, "saar_french_customs"));
    after(&mut w, Date::new(1935, 3, 2));
    assert!(!has(&w, "saar_french_customs"));
    // No end was foreseen for the others: Lausanne loses only its tariff clause.
    after(&mut w, Date::new(2025, 1, 2));
    for key in [
        "treaty_of_darin",
        "treaty_of_lausanne",
        "treaty_of_versailles",
    ] {
        assert!(has(&w, key), "{key}");
    }
    assert_eq!(w.treaties.agreements.len(), start - 4);
    assert_eq!(w.treaties.ended.len(), 4);
    assert!(w.treaties.breaches.is_empty(), "an end is not a breach");
}

#[test]
fn the_monthly_step_ends_them_only_with_the_switch() {
    for (rules, left) in [
        ("treaties_in_force,clause_tests", true),
        ("treaties_in_force,treaty_terms", false),
    ] {
        let d = data(rules);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        s.sim.run_until(Date::new(1925, 2, 3));
        assert_eq!(has(s.world(), "nicaragua_occupation"), left, "{rules}");
    }
}
