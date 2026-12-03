//! Prints of the civil war (FN2): Spain, played, a week into the war with Nationalist Spain, its
//! entry open in the Agendas.
//! `cargo test -p bf-client --release --test shots_civil_war -- --ignored`; images in
//! `target/screenshots/civil-war/`.

#[path = "common/civil_case.rs"]
mod civil_case;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::{NodeT, Queryable};
use shots::*;

const THEME: &str = "civil-war";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn civil_war() {
    let env = rules_env::rules_env();
    env.set(civil_case::RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-civil-war-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = civil_case::rising(&mut data);
    for (locale, size, name, title) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Guerra civil em Espanha",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Civil war in Spain",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Espanha", "ESP");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        let find = |h: &egui_kittest::Harness<'_, bf_client::App>| {
            h.query_all(egui_kittest::kittest::by().label_contains(title))
                .any(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        };
        assert!(find(&h), "{locale}: the civil war in the Agendas");
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label_contains(title))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        {
            n.scroll_to_me();
        }
        settle(&mut h);
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label_contains(title))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        {
            n.click();
        }
        settle(&mut h);
        shot(&mut h, THEME, &format!("430-civil-war-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
