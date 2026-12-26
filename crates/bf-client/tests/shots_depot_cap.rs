//! Print of the depot against its ceiling (D2, `depot_cap`) in the forces tab: France after two
//! years, its purchases stopped at the ceilings they reached.
//! `cargo test -p bf-client --release --test shots_depot_cap -- --ignored`; images in
//! `target/screenshots/forces/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "forces";
const RULES: &str = "war,forces,reserve_cohorts,depot_cap";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn depot_against_its_ceiling() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let user = std::env::temp_dir().join(format!("bf-shots-depot-cap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = switches;
    let rules = data.rules();
    let mut s = bf_sim::game::Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(rules.clone()),
    );
    while s.clock().date < Date::new(1927, 1, 1) {
        s.sim.step();
    }
    let tag = "FRA".to_string();
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: tag.clone() });
    s.sim.step();
    for (locale, size, name, title, week, unspent) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "DEPÓSITO CONTRA O TETO",
            " por semana",
            "Sem gastar por causa do teto",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "DEPOT AGAINST ITS CEILING",
            " a week",
            "Unspent at the ceiling",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Deposito", &tag);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(title))
            .next()
            .expect("the depot section")
            .scroll_to_me();
        settle(&mut h);
        assert!(
            h.query_all(egui_kittest::kittest::by().label_contains(week))
                .next()
                .is_some(),
            "no good says what its depot gains in a week"
        );
        assert!(
            h.query_all(egui_kittest::kittest::by().label_contains(unspent))
                .next()
                .is_some(),
            "no line for the money the ceilings keep"
        );
        shot(&mut h, THEME, &format!("264-depot-cap-{name}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
