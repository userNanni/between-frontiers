//! Prints of the player's orders by the threat (IU2) in the forces' orders: the United Kingdom
//! in March 1926, off and on.
//! `cargo test -p bf-client --release --test shots_threat_lever -- --ignored`; images in
//! `target/screenshots/forces/`.

#[path = "common/shots.rs"]
mod shots;
#[path = "common/threat_lever_case.rs"]
mod threat_lever_case;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "forces";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720; off, then on.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn threat_lever() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", threat_lever_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-threat-lever-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    for on in [false, true] {
        let s = threat_lever_case::ordering(&data, on);
        for (locale, size, tag, title) in [
            (
                "pt-BR",
                egui::vec2(1600.0, 900.0),
                "pt",
                "Encomendar pela ameaça",
            ),
            (
                "en",
                egui::vec2(1280.0, 720.0),
                "en-1280",
                "Order by the threat",
            ),
        ] {
            let state = if on { "on" } else { "off" };
            let home = user.join(format!("{tag}-{state}"));
            let save = write_campaign(&home, &s, "Ameaça", "GBR");
            let mut h = harness(home, locale, size);
            open(&mut h, save);
            settle(&mut h);
            h.key_press(egui::Key::G);
            h.run_steps(4);
            h.key_press(egui::Key::T);
            settle(&mut h);
            for _ in 0..40 {
                let found = h
                    .query_all(egui_kittest::kittest::by().label_contains(title))
                    .next()
                    .map(|n| n.scroll_to_me())
                    .is_some();
                if found {
                    break;
                }
                h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
                h.run_steps(2);
            }
            settle(&mut h);
            shot(&mut h, THEME, &format!("422-threat-lever-{state}-{tag}"));
        }
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
