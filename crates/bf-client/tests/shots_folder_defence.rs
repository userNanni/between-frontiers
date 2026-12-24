//! Prints of the defence folder on the government's forces tab, delegated and taken, the orders'
//! head, the link in the budget's tab, and the nuclear programme it proposes in the Agendas.
//! `cargo test -p bf-client --test shots_folder_defence -- --ignored`; images in
//! `target/screenshots/folder/`.

#[path = "common/defence_folder.rs"]
mod defence_folder;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use defence_folder::{RULES, TAG, campaign};
use egui::Key;
use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "folder";
type H = egui_kittest::Harness<'static, bf_client::App>;

fn settle(h: &mut H) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Scrolls the page to the first text with `part`, if it shows.
fn reach(h: &mut H, part: &str) {
    for n in h
        .query_all(egui_kittest::kittest::by().label_contains(part))
        .take(1)
    {
        n.scroll_to_me();
    }
    settle(h);
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn defence_folder_and_offer() {
    let rules = rules_env::rules_env();
    // The same campaign without the folders, for the prints of before.
    let before = std::env::var("BF_SHOTS_BEFORE").is_ok();
    let off = RULES.replace(",folder_delegation", "");
    rules.set(if before { &off } else { RULES });
    let user = std::env::temp_dir().join(format!("bf-shots-folder-defence-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = campaign(&data);
    for (locale, size, tag, take_all, share, orders, offer) in [
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt-1920",
            "Assumir a pasta",
            "Parte militar das compras",
            "Encomendas",
            "Começar um programa",
        ),
        (
            "pt-BR",
            egui::vec2(1280.0, 720.0),
            "pt-1280",
            "Assumir a pasta",
            "Parte militar das compras",
            "Encomendas",
            "Começar um programa",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Take the folder",
            "Military share of purchases",
            "Orders",
            "Start a nuclear",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Defesa", TAG);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(Key::G);
        settle(&mut h);
        reach(&mut h, share);
        shot(&mut h, THEME, &format!("490-budget-{tag}"));
        h.key_press(Key::T);
        settle(&mut h);
        shot(&mut h, THEME, &format!("491-forces-{tag}"));
        reach(&mut h, orders);
        shot(&mut h, THEME, &format!("492-orders-{tag}"));
        if before {
            continue;
        }
        reach(&mut h, take_all);
        assert!(click_containing(&mut h, take_all), "take the folder");
        settle(&mut h);
        shot(&mut h, THEME, &format!("493-forces-yours-{tag}"));
        h.key_press(Key::Escape);
        settle(&mut h);
        h.key_press(Key::J);
        settle(&mut h);
        assert!(click_containing(&mut h, offer), "open the offer");
        settle(&mut h);
        shot(&mut h, THEME, &format!("494-offer-{tag}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
