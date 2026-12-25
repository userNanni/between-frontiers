//! Prints of the strip that opens the pages of the money, defence, trade and works folders, where
//! the window is narrow: all delegated, one lever taken, and all taken, in both languages.
//! `cargo test -p bf-client --test shots_folder_strips -- --ignored`; images in
//! `target/screenshots/folder_strips/`.

#[path = "common/defence_folder.rs"]
mod defence_folder;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use defence_folder::{RULES, TAG, campaign};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{Queryable, by};
use shots::*;

const THEME: &str = "folder_strips";
type H = egui_kittest::Harness<'static, bf_client::App>;

fn settle(h: &mut H) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Clicks the first button with `part`, wherever the page has it, and goes back to the top.
fn click(h: &mut H, part: &str) {
    for n in h.query_all(by().label_contains(part)).take(1) {
        n.scroll_to_me();
    }
    settle(h);
    assert!(click_containing(h, part), "{part}");
    for _ in 0..20 {
        h.key_press_modifiers(Modifiers::SHIFT, Key::PageUp);
        h.run_steps(2);
    }
    settle(h);
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn the_strips_of_the_folders() {
    let rules = rules_env::rules_env();
    rules.set(RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-strips-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = campaign(&data);
    for (locale, take, take_all) in [
        ("pt-BR", "Assumir: ", "Assumir a pasta"),
        ("en", "Take over: ", "Take the folder"),
    ] {
        for (width, size) in [
            (960, egui::vec2(960.0, 540.0)),
            (1280, egui::vec2(1280.0, 720.0)),
        ] {
            let tag = format!("{locale}-{width}");
            let home = user.join(&tag);
            let save = write_campaign(&home, &s, "Pastas", TAG);
            let mut h = harness(home, locale, size);
            open(&mut h, save);
            settle(&mut h);
            h.key_press(Key::G);
            settle(&mut h);
            for (page, modifiers, key) in [
                ("money", Modifiers::NONE, Key::M),
                ("defence", Modifiers::NONE, Key::T),
                ("trade", Modifiers::SHIFT, Key::T),
                ("works", Modifiers::SHIFT, Key::B),
            ] {
                h.key_press_modifiers(modifiers, key);
                settle(&mut h);
                shot(&mut h, THEME, &format!("520-{page}-{tag}-1-delegated"));
                click(&mut h, take);
                shot(&mut h, THEME, &format!("520-{page}-{tag}-2-one"));
                click(&mut h, take_all);
                shot(&mut h, THEME, &format!("520-{page}-{tag}-3-yours"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
