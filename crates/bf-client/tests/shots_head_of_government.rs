//! Prints of the head of government in the country panel (`characters`), February 1925: Italy,
//! with Mussolini in office and the hover open, and France, whose head is not in the characters'
//! file. `cargo test -p bf-client --test shots_head_of_government -- --ignored`; images in
//! `target/screenshots/head/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "characters";

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn head_of_government() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-head-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (tag, number) in [("ITA", 494), ("FRA", 495)] {
        let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
        let s = session(tag, Date::new(1925, 2, 2), switches);
        for (locale, size, name) in [
            ("pt-BR", egui::vec2(960.0, 540.0), "pt-960"),
            ("pt-BR", egui::vec2(1280.0, 720.0), "pt-1280"),
            ("pt-BR", egui::vec2(1920.0, 1080.0), "pt-1920"),
            ("en", egui::vec2(1280.0, 720.0), "en-1280"),
            ("en", egui::vec2(1920.0, 1080.0), "en-1920"),
        ] {
            let home = user.join(format!("{tag}-{name}"));
            let save = write_campaign(&home, &s, "Chefe", tag);
            let mut h = harness(home, locale, size);
            open(&mut h, save);
            h.key_press(egui::Key::C);
            wait(&mut h);
            if tag == "ITA" {
                let row = || egui_kittest::kittest::by().label_contains("Mussolini");
                let n = h.query_all(row()).next().expect("Mussolini in the panel");
                n.scroll_to_me();
                wait(&mut h);
                h.query_all(row()).next().expect("the row").hover();
                wait(&mut h);
            } else {
                // The rows around where the head would be, in the small panel too.
                let below = if locale == "en" {
                    "Colonies"
                } else {
                    "Colônias"
                };
                let row = egui_kittest::kittest::by().label_contains(below);
                let n = h.query_all(row).last().expect("the row below");
                n.scroll_to_me();
                wait(&mut h);
            }
            shot(&mut h, "head", &format!("{number}-head-{tag}-{name}"));
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

fn wait(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}
