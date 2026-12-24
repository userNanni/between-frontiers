//! Prints of the money folder on the government's money tab: all with the folder, all taken by the
//! player, the rate held by an autonomous bank, and the tab with the switch off.
//! `cargo test -p bf-client --test shots_folder_money -- --ignored`; images in
//! `target/screenshots/folder/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use bf_sim::econ::money::CentralBank;
use bf_sim::game::GameCommand;
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "folder";
const BASE: &str = "payments_settle,gold_standard,capital_follows_rate";
const RULES: &str = "payments_settle,gold_standard,capital_follows_rate,folder_delegation";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn page(h: &mut egui_kittest::Harness<'_, bf_client::App>, n: usize) {
    for _ in 0..n {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
        h.run_steps(2);
    }
    settle(h);
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn money_folder() {
    let rules = rules_env::rules_env();
    let user = std::env::temp_dir().join(format!("bf-shots-folder-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let shipped = bf_sim::data::GameData::load(&root())
        .expect("game data")
        .switches;
    let day = Date::new(1926, 2, 1);
    let on = session("USA", day, shipped.with(RULES).expect("switches"));
    let off = session("USA", day, shipped.with(BASE).expect("switches"));
    let mut bank = session("USA", day, shipped.with(RULES).expect("switches"));
    bank.submit(GameCommand::SetPolicyRate {
        tag: "USA".into(),
        rate: Some(30),
    });
    bank.submit(GameCommand::SetCentralBank {
        tag: "USA".into(),
        bank: CentralBank::Autonomous,
    });
    bank.sim.run_until(Date::new(1926, 3, 1));
    for (locale, size, tag, take_all) in [
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt-1920",
            "Assumir a pasta",
        ),
        (
            "pt-BR",
            egui::vec2(1280.0, 720.0),
            "pt-1280",
            "Assumir a pasta",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Take the folder",
        ),
    ] {
        for (n, name, rule, s) in [
            ("480", "off", BASE, &off),
            ("481", "delegated", RULES, &on),
            ("483", "bank", RULES, &bank),
        ] {
            rules.set(rule);
            let home = user.join(format!("{name}-{tag}"));
            let save = write_campaign(&home, s, "Moeda", "USA");
            let mut h = harness(home, locale, size);
            open(&mut h, save);
            settle(&mut h);
            h.key_press(egui::Key::G);
            settle(&mut h);
            h.key_press(egui::Key::M);
            settle(&mut h);
            shot(&mut h, THEME, &format!("{n}-money-{name}-{tag}"));
            page(&mut h, 1);
            shot(&mut h, THEME, &format!("{n}-money-{name}-2-{tag}"));
            if name == "delegated" {
                for _ in 0..12 {
                    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageUp);
                    h.run_steps(2);
                }
                assert!(click_containing(&mut h, take_all), "take the folder");
                settle(&mut h);
                shot(&mut h, THEME, &format!("482-money-yours-{tag}"));
                page(&mut h, 1);
                shot(&mut h, THEME, &format!("482-money-yours-2-{tag}"));
                page(&mut h, 8);
                shot(&mut h, THEME, &format!("482-money-yours-3-{tag}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
