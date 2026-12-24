//! Prints of the trade folder on the government's trade tab, delegated and taken, and of the acts
//! the folders propose in the Agendas.
//! `cargo test -p bf-client --test shots_folder_trade -- --ignored`; images in
//! `target/screenshots/folder/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;
#[path = "common/trade_folder.rs"]
mod trade_folder;

use egui::Key;
use laplace_schelling::calendar::Date;
use shots::*;
use trade_folder::{RULES, set_folder};

const THEME: &str = "folder";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn trade_folder_and_offers() {
    let rules = rules_env::rules_env();
    let user = std::env::temp_dir().join(format!("bf-shots-folder-trade-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let shipped = bf_sim::data::GameData::load(&root())
        .expect("game data")
        .switches;
    rules.set(RULES);
    let mut s = session(
        "USA",
        Date::new(1925, 5, 1),
        shipped.with(RULES).expect("switches"),
    );
    set_folder(&mut s, "USA");
    for (locale, size, tag, take_all, embargo, devalue) in [
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt-1920",
            "Assumir a pasta",
            "Embargo à",
            "Desvalorizar a moeda",
        ),
        (
            "pt-BR",
            egui::vec2(1280.0, 720.0),
            "pt-1280",
            "Assumir a pasta",
            "Embargo à",
            "Desvalorizar a moeda",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Take the folder",
            "Embargo on",
            "Devalue and stay",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Comércio", "USA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(Key::J);
        settle(&mut h);
        shot(&mut h, THEME, &format!("484-offers-{tag}"));
        for (n, name, label) in [("485", "embargo", embargo), ("486", "devalue", devalue)] {
            assert!(click_containing(&mut h, label), "open {name}");
            settle(&mut h);
            shot(&mut h, THEME, &format!("{n}-offer-{name}-{tag}"));
            assert!(click_containing(&mut h, "←"), "back to the agendas");
            settle(&mut h);
        }
        h.key_press(Key::Escape);
        settle(&mut h);
        h.key_press(Key::G);
        settle(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, Key::T);
        settle(&mut h);
        shot(&mut h, THEME, &format!("487-trade-delegated-{tag}"));
        assert!(click_containing(&mut h, take_all), "take the folder");
        settle(&mut h);
        shot(&mut h, THEME, &format!("488-trade-yours-{tag}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
