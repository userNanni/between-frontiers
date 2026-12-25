//! Prints of the treasury folder on the budget's tab: delegated in peace, with the cap opened by a
//! war, and taken, in both languages; with `BF_SHOTS_BEFORE`, the same tab with the switch off.
//! `cargo test -p bf-client --test shots_folder_treasury -- --ignored`; images in
//! `target/screenshots/folder_treasury/`.

#[path = "common/defence_folder.rs"]
mod defence_folder;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use bf_sim::delegation::{FolderMove, Lever, Motive};
use defence_folder::{RULES, TAG, campaign};
use egui::Key;
use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "folder_treasury";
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
fn the_treasury_folder() {
    let rules = rules_env::rules_env();
    let before = std::env::var("BF_SHOTS_BEFORE").is_ok();
    let mut names = format!("{RULES},media,media_effects");
    if before {
        names = names.replace(",folder_delegation", "");
    }
    rules.set(&names);
    let user = std::env::temp_dir().join(format!("bf-shots-treasury-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let peace = campaign(&data);
    let mut war = campaign(&data);
    let w = war.sim.world_mut();
    let ci = w.countries.iter().position(|(_, c)| c.tag == TAG).unwrap();
    w.levers
        .set(&mut w.econ.markets, ci, |l| l.deficit_cap = Some(100));
    w.delegation.log.push(FolderMove {
        lever: Lever::DeficitCap,
        subject: 0,
        from: 50,
        to: 100,
        motive: Motive::WarTime,
        year: 1926,
        month: 1,
    });
    for (locale, take_all, cap, list) in [
        (
            "pt-BR",
            "Assumir a pasta",
            "Teto de déficit",
            "Pasta da Pesquisa",
        ),
        ("en", "Take the folder", "Deficit cap", "Research folder"),
    ] {
        for (width, size) in [
            (1920, egui::vec2(1920.0, 1080.0)),
            (1280, egui::vec2(1280.0, 720.0)),
        ] {
            for (case, s) in [("peace", &peace), ("war", &war)] {
                if before && case == "war" {
                    continue;
                }
                let tag = format!("{locale}-{width}");
                let home = user.join(format!("{tag}-{case}"));
                let save = write_campaign(&home, s, "Fazenda", TAG);
                let mut h = harness(home, locale, size);
                open(&mut h, save);
                settle(&mut h);
                h.key_press(Key::G);
                settle(&mut h);
                shot(&mut h, THEME, &format!("510-{case}-{tag}"));
                reach(&mut h, cap);
                shot(&mut h, THEME, &format!("511-{case}-cap-{tag}"));
                if before || case == "peace" {
                    continue;
                }
                reach(&mut h, list);
                shot(&mut h, THEME, &format!("512-{case}-list-{tag}"));
                reach(&mut h, take_all);
                assert!(click_containing(&mut h, take_all));
                settle(&mut h);
                shot(&mut h, THEME, &format!("513-{case}-yours-{tag}"));
                h.query_all_by_label(cap).last().unwrap().scroll_to_me();
                settle(&mut h);
                shot(&mut h, THEME, &format!("514-{case}-yours-cap-{tag}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
