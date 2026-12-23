//! Prints of the government window, one for each tab, over the `rd1` profile with the mood of the
//! share market: Italy in July 1926, in Portuguese at 1280 × 720 and 1920 × 1080 and in English at
//! 1280 × 720. `cargo test -p bf-client --release --test shots_folder -- --ignored`; images in
//! `target/screenshots/folder/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const TAG: &str = "ITA";

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn the_folder_tabs() {
    let env = rules_env::rules_env();
    let rules = bf_sim::data::GameData::profile(&root().join("data"), "rd1").expect("rd1");
    let rules = format!("{rules},share_market,market_mood");
    env.set(&rules);
    // The switches of the game, `data/rules.ron` with the profile on top, not the profile alone.
    let switches = bf_sim::data::GameData::switches_in(&root().join("data")).expect("switches");
    let s = session(TAG, Date::new(1926, 7, 1), switches);
    let user = std::env::temp_dir().join(format!("bf-shots-folder-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let pt = [
        "Orçamento",
        "Obras",
        "Moeda e dívida",
        "Dívidas entre governos",
        "Comércio",
        "Leis",
        "Forças",
    ];
    let en = [
        "Budget",
        "Works",
        "Money and debt",
        "Debts between governments",
        "Trade",
        "Laws",
        "Forces",
    ];
    let names = [
        "budget", "works", "money", "debts", "trade", "laws", "forces",
    ];
    for (locale, size, name, tabs) in [
        ("pt-BR", egui::vec2(1280.0, 720.0), "pt-1280", pt),
        ("pt-BR", egui::vec2(1920.0, 1080.0), "pt-1920", pt),
        ("en", egui::vec2(1280.0, 720.0), "en-1280", en),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Pasta", TAG);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        for (k, (label, tab)) in tabs.iter().zip(names).enumerate() {
            // The tabs come before the page, whose headings may repeat a label.
            h.get_all_by_label(label).next().expect(label).click();
            h.run_steps(8);
            // The pointer off the tab, or its tip covers the page.
            h.event(egui::Event::PointerGone);
            for _ in 0..20 {
                std::thread::sleep(std::time::Duration::from_millis(25));
                h.run_steps(1);
            }
            shot(&mut h, "folder", &format!("{}-{tab}-{name}", 440 + k));
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
