//! FN21 (switch `revisionist_drive`, with `ai_budget` and `ai_mobilise`): the IA15 drive adds
//! the support of the `revisionism` movement (FN18) times `revisionism_weight`.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    GameData::load_with(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
        rules,
    )
    .unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

const BASE: &str = "ai_budget,ai_mobilise";

#[test]
fn off_there_is_no_revisionism() {
    let on = |r: &str| {
        data(r)
            .rules()
            .ai_mobilise
            .is_some_and(|m| m.revisionism.is_some())
    };
    assert!(!on(BASE));
    assert!(on(&format!("{BASE},revisionist_drive")));
    assert!(data("revisionist_drive").rules().ai_mobilise.is_none());
}

/// Germany in February 1926, its revisionist support set to 100 per mille: with the switch the
/// drive gains 200 (100 × 2000 / 1000), up to 1000; without it, nothing.
#[test]
fn the_support_raises_the_drive() {
    for on in [false, true] {
        let rules = if on {
            format!("{BASE},revisionist_drive")
        } else {
            BASE.to_string()
        };
        let d = data(&rules);
        let r = d.rules();
        let m = r.ai_mobilise.clone().unwrap();
        let (mil, peace) = r.war.clone().unwrap();
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(r.clone()),
        );
        s.sim.run_until(Date::new(1926, 2, 1));
        let mut w = s.world().clone();
        let ger = index(&w, "GER");
        let k = r
            .politics
            .as_ref()
            .unwrap()
            .movements
            .iter()
            .position(|x| x.key == "revisionism")
            .unwrap();
        let fight = r.fight.is_some();
        let base = m.drive(&mil, &peace, &r.catalogue, &w, ger, fight).unwrap();
        w.politics.movements[ger][k].support = 100;
        let raised = m.drive(&mil, &peace, &r.catalogue, &w, ger, fight).unwrap();
        let budget =
            bf_sim::war::mobilise::drive(&m.budget, &mil, &peace, &r.catalogue, &w, ger, fight)
                .unwrap();
        println!("on {on}: drive {base} -> {raised} (budget's {budget})");
        let want = if on { (budget + 200).min(1000) } else { budget };
        assert_eq!(raised, want);
    }
}
