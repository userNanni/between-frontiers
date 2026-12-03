//! Prints of the peace of two coalitions (FN9): France, played, receives Czechoslovakia's offer
//! of the peace of both sides; Belgium refuses its part.
//! `cargo test -p bf-client --release --test shots_coalition_peace -- --ignored`; images in
//! `target/screenshots/coalition-peace/`.

#[path = "common/coalition_case.rs"]
mod coalition_case;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "coalition-peace";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn coalition_peace() {
    let env = rules_env::rules_env();
    env.set(coalition_case::RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-coalition-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = coalition_case::offered(&data);
    for (locale, size, name, button, refuses) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Tchecoslováquia propõe",
            "Bélgica recusa",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Czechoslovakia proposes",
            "Belgium refuses",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "França", "FRA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        assert!(click_containing(&mut h, button), "{locale}: the offer");
        settle(&mut h);
        // The members' parts lie below the fold: scrolled to Belgium's refusal.
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label_contains(refuses))
            .next()
        {
            n.scroll_to_me();
        }
        settle(&mut h);
        shot(&mut h, THEME, &format!("431-coalition-peace-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
