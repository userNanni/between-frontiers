//! Prints of the starting rule in the Agendas (H8, `historical_pressure`): Germany in early 1929,
//! with H2 to H7 on together, the rule named above the track.
//! `cargo test -p bf-client --release --test shots_historical_pressure -- --ignored`; images in
//! `target/screenshots/historical_pressure/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "historical_pressure";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn historical_pressure() {
    let user = std::env::temp_dir().join(format!("bf-shots-hpressure-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let switches = data.switches.with(RULES).expect("switches");
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let s = session("GER", Date::new(1929, 2, 4), switches);
    assert!(!s.world().history_entries.is_empty(), "entries on");
    let ger = s
        .world()
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GER")
        .expect("GER");
    assert!(
        s.world()
            .history_pressure
            .factors
            .get(ger)
            .is_some_and(|f| f.iter().any(|&x| x > 0)),
        "history pushes GER's movements"
    );
    for (locale, size, name, title) in [
        ("pt-BR", egui::vec2(1600.0, 900.0), "pt", "Trilho histórico"),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Historical track",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Trilho", "GER");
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
            "historical_pressure",
            &format!("256-historical-pressure-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
