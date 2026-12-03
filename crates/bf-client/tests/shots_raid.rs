//! Prints of FN14 on screen: Britain, played, at war with Italy in May 1925, Italy's submarines
//! raiding its trade; the war window's blockade section names them and where.
//! `cargo test -p bf-client --release --test shots_raid -- --ignored`; images in
//! `target/screenshots/war-window/`.

#[path = "common/raid_case.rs"]
mod raid_case;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "war-window";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn raid() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", raid_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-raid-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = raid_case::raided(&data);
    for (locale, size, tag, heading) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Bloqueio contra nós",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Blockade against us",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Corso", "GBR");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        settle(&mut h);
        for _ in 0..200 {
            let found = h
                .query_all(egui_kittest::kittest::by().label_contains(heading))
                .next()
                .map(|n| n.scroll_to_me())
                .is_some();
            if found {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            h.run_steps(1);
        }
        settle(&mut h);
        shot(&mut h, THEME, &format!("404-raid-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
