//! Prints of a war that ended while the war window was open: Poland against Czechoslovakia, with
//! the fronts, from 16 September 1925 to its end on the 22nd, Poland giving it up;
//! then the same end by a signed peace, with its terms.
//! `cargo test -p bf-client --release --test shots_war_end -- --ignored`; images in
//! `target/screenshots/war-window/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;
#[path = "common/war_end_case.rs"]
mod war_end_case;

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
fn war_end() {
    let env = rules_env::rules_env();
    env.set(war_end_case::RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-war-end-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut s = war_end_case::before_peace(&data);
    let (small, large) = (egui::vec2(1280.0, 720.0), egui::vec2(1600.0, 900.0));
    for (locale, size, name, ended, peace) in [
        ("pt-BR", large, "pt", "encerrada", false),
        ("en", small, "en-1280", "ended", false),
        ("pt-BR", small, "pt-1280-peace", "encerrada", true),
        ("en", large, "en-peace", "ended", true),
    ] {
        if peace
            && s.world()
                .treaties
                .table
                .closed
                .iter()
                .all(|c| c.id != 9_000)
        {
            war_end_case::sign_peace(&mut s);
        }
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Paz", "POL");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        settle(&mut h);
        h.key_press(egui::Key::Space);
        let mut found = false;
        for _ in 0..2400 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            h.run_steps(1);
            if h.query_all(egui_kittest::kittest::by().label_contains(ended))
                .next()
                .is_some()
            {
                found = true;
                break;
            }
        }
        h.key_press(egui::Key::Space);
        settle(&mut h);
        assert!(found, "{locale}: the war's end");
        shot(&mut h, THEME, &format!("403-war-ended-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
