//! Print of the colony's account (FN20, FN20b) in the war window's expedition: Britain, played,
//! with Malaya in revolt.
//! `cargo test -p bf-client --release --test shots_colony_account -- --ignored`; images in
//! `target/screenshots/war-window/`.

#[path = "common/colonial_case.rs"]
mod colonial_case;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "war-window";
const RULES: &str = "forces,crisis,war,colonial_cost,colonial_value";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn colony_account() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-colony-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.enable_crisis();
    let (s, _) = colonial_case::malaya(&data);
    for (locale, size, tag, line) in [
        ("pt-BR", egui::vec2(1600.0, 900.0), "pt", "um governo da IA"),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "an AI government",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Malaia", "GBR");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        settle(&mut h);
        for _ in 0..400 {
            if h.query_all(egui_kittest::kittest::by().label_contains(line))
                .next()
                .is_some()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        h.query_all(egui_kittest::kittest::by().label_contains(line))
            .next()
            .expect("the account's verdict")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("424-colony-account-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
