//! Prints of the Budget's war economy line (EG1): the United States on the rule in January
//! 1925, and in September 1925 with a share fixed, levels converted, in conversion and going
//! back, and its pairs of plants. `cargo test -p bf-client --release --test shots_war_economy -- --ignored`; images in
//! `target/screenshots/war_economy/`.

#[path = "common/shots.rs"]
mod shots;
#[path = "common/war_economy_case.rs"]
mod war_economy_case;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "war_economy";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn war_economy() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", war_economy_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-wareco-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let rule = war_economy_case::rule(&data);
    let conv = war_economy_case::converting(&data);
    for (locale, size, tag, title, note) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Economia de guerra",
            "Os níveis em conversão ficam parados",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "War economy",
            "Levels in conversion stand idle",
        ),
    ] {
        for (name, s, n) in [("rule", &rule, 360), ("fixed", &conv, 361)] {
            let home = user.join(format!("{name}-{tag}"));
            let save = write_campaign(&home, s, "Economia de guerra", "USA");
            let mut h = harness(home, locale, size);
            open(&mut h, save);
            settle(&mut h);
            h.key_press(egui::Key::G);
            settle(&mut h);
            h.query_all(egui_kittest::kittest::by().label(title))
                .next()
                .expect("the line's title")
                .scroll_to_me();
            settle(&mut h);
            shot(&mut h, THEME, &format!("{n}-war-economy-{name}-{tag}"));
            if name == "fixed" {
                // The pairs, down to their note.
                h.query_all(egui_kittest::kittest::by().label_contains(note))
                    .next()
                    .expect("the pairs' note")
                    .scroll_to_me();
                settle(&mut h);
                shot(&mut h, THEME, &format!("362-war-economy-pairs-{tag}"));
            }
        }
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
