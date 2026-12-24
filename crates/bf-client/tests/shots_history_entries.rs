//! Prints of the historical entries in the Agendas (H2, `history_entries`): Italy in mid-1928,
//! with the fascist regime's entry and its milestones beside the reference dates.
//! `cargo test -p bf-client --release --test shots_history_entries -- --ignored`; images in
//! `target/screenshots/history_entries/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "history_entries";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn history_entries() {
    let user = std::env::temp_dir().join(format!("bf-shots-entries-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let switches = data.switches.with(RULES).expect("switches");
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let s = session("ITA", Date::new(1928, 6, 4), switches);
    assert!(!s.world().history_entries.is_empty(), "entries on");
    for (locale, size, name, title) in [
        ("pt-BR", egui::vec2(1600.0, 900.0), "pt", "Trilho histórico"),
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt-1920",
            "Trilho histórico",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Historical track",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Trilho", "ITA");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        h.query_all(egui_kittest::kittest::by().label(title))
            .next()
            .expect("the historical track")
            .scroll_to_me();
        settle(&mut h);
        shot(
            &mut h,
            "history_entries",
            &format!("249-history-entries-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
