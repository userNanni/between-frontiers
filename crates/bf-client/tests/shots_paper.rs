//! Prints of the HUD and of each window of the campaign, all on paper: Italy in July 1926, in
//! Portuguese at 1280 × 720 and 1920 × 1080 and in English at 1280 × 720.
//! `cargo test -p bf-client --release --test shots_paper -- --ignored`; images in
//! `target/screenshots/paper/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui::Key;
use laplace_schelling::calendar::Date;
use shots::*;

const TAG: &str = "ITA";

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn hud_and_windows() {
    let env = rules_env::rules_env();
    let rules = bf_sim::data::GameData::profile(&root().join("data"), "rd1").expect("rd1");
    env.set(&rules);
    let switches = bf_sim::data::GameData::switches_in(&root().join("data")).expect("switches");
    let s = session(TAG, Date::new(1926, 7, 1), switches);
    let user = std::env::temp_dir().join(format!("bf-shots-paper-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let settle = |h: &mut egui_kittest::Harness<'_, bf_client::App>| {
        // The pointer off everything, or a tip covers the page.
        h.event(egui::Event::PointerGone);
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
    };
    for (locale, size, name) in [
        ("pt-BR", egui::vec2(1280.0, 720.0), "pt-1280"),
        ("pt-BR", egui::vec2(1920.0, 1080.0), "pt-1920"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280"),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Papel", TAG);
        let mut h = harness(home, locale, size);
        settle(&mut h);
        shot(&mut h, "paper", &format!("470-menu-{name}"));
        open(&mut h, save);
        settle(&mut h);
        shot(&mut h, "paper", &format!("471-hud-{name}"));
        for (n, key, window) in [
            (472, Key::G, "government"),
            (473, Key::N, "economy"),
            (474, Key::J, "journal"),
            (475, Key::Y, "population"),
            (476, Key::R, "research"),
            (477, Key::C, "country"),
            (478, Key::K, "war"),
            (479, Key::I, "influence"),
            (480, Key::F8, "hud-edit"),
            (481, Key::F1, "keys"),
        ] {
            h.key_press(key);
            h.run_steps(4);
            settle(&mut h);
            shot(&mut h, "paper", &format!("{n}-{window}-{name}"));
            h.key_press(Key::Escape);
            h.run_steps(4);
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
