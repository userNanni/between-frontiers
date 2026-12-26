//! `Switches::signed_treaties_enter` (docs/treaties.pt-BR.md, "Assinado antes de 1925"): the
//! treaty signed before the start enters on its date, and only that one.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::treaty::DutyKind;
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

/// The world on `date`, played from the start of 1925.
fn on(d: &GameData, date: Date) -> GameWorld {
    let start = Date::new(1925, 1, 1);
    let mut s = Session::new(d.new_world(), 1925, start, 2, Some(d.rules()));
    s.sim.run_until(date);
    s.world().clone()
}

fn count(w: &GameWorld, key: &str) -> usize {
    w.treaties
        .agreements
        .iter()
        .filter(|a| a.key == key)
        .count()
}

#[test]
fn only_the_nine_power_treaty_was_signed_and_not_yet_in_force() {
    let d = data("treaties_in_force,signed_treaties_enter");
    let setup = d.rules().treaties.unwrap();
    let due: Vec<_> = setup
        .entering
        .iter()
        .map(|(day, a)| (day.as_str(), a.key.as_str()))
        .collect();
    assert_eq!(due, [("1925-08-05", "nine_power_treaty")]);
    // Once: in the step after its date, and in no other.
    assert!(setup.entered(Date::new(1925, 8, 2)).is_empty());
    assert_eq!(setup.entered(Date::new(1925, 9, 2)).len(), 1);
    assert!(setup.entered(Date::new(1925, 10, 2)).is_empty());
}

#[test]
fn it_enters_in_september_and_calls_nobody_to_defend_china() {
    let d = data("treaties_in_force,signed_treaties_enter");
    assert_eq!(
        count(&on(&d, Date::new(1925, 9, 1)), "nine_power_treaty"),
        0
    );
    let w = on(&d, Date::new(1925, 10, 3));
    assert_eq!(count(&w, "nine_power_treaty"), 1);
    let id = w
        .treaties
        .agreements
        .iter()
        .find(|a| a.key == "nine_power_treaty")
        .unwrap()
        .id;
    let duties = w.treaties.duties("JAP", "CHN");
    let of_it: Vec<_> = duties
        .iter()
        .filter(|x| x.agreement == id)
        .map(|x| (x.party.as_str(), x.kind))
        .collect();
    assert_eq!(of_it, [("JAP", DutyKind::NotAttack)]);
    // China gave no such promise.
    assert!(
        w.treaties
            .duties("CHN", "JAP")
            .iter()
            .all(|x| x.agreement != id)
    );
    // Off: it never enters.
    let off = on(
        &data("treaties_in_force,clause_tests"),
        Date::new(1925, 10, 3),
    );
    assert_eq!(count(&off, "nine_power_treaty"), 0);
}
