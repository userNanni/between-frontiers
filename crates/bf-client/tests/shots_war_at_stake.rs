//! Prints of who asks what of whom in the war window, and of the forces tab of a country at war
//! whose reserve was sent home: the Soviet Union against Poland.
//! `cargo test -p bf-client --release --test shots_war_at_stake -- --ignored`; images in
//! `target/screenshots/war_at_stake/`.

#[path = "common/shots.rs"]
mod shots;
#[path = "common/war_case.rs"]
mod war_case;

use egui_kittest::kittest::Queryable;
use shots::*;

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn who_asks_what() {
    // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
    unsafe { std::env::set_var("BF_RULES", "forces,crisis,war,fronts") };
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = war_case::demobilized(&data);
    let user = std::env::temp_dir().join(format!("bf-shots-stake-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name, line) in [
        (
            "pt-BR",
            egui::vec2(960.0, 540.0),
            "pt-960",
            "Em guerra, sem",
        ),
        (
            "pt-BR",
            egui::vec2(1280.0, 720.0),
            "pt-1280",
            "Em guerra, sem",
        ),
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt-1920",
            "Em guerra, sem",
        ),
        ("en", egui::vec2(1280.0, 720.0), "en-1280", "At war, not"),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Em jogo", "SOV");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        settle(&mut h);
        shot(&mut h, "war_at_stake", &format!("491-at-stake-{name}"));
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(line))
            .next()
            .expect("the state of the forces")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, "war_at_stake", &format!("492-forces-{name}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
