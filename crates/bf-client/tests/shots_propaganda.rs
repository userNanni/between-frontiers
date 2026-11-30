//! Prints of the Budget's propaganda line (MD4): Germany with the media and their effects on,
//! 3 per mille of GDP fixed from the start, a year and two months in.
//! `cargo test -p bf-client --release --test shots_propaganda -- --ignored`; images in
//! `target/screenshots/propaganda/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn propaganda_line() {
    let env = rules_env::rules_env();
    env.set("media,media_effects");
    let user = std::env::temp_dir().join(format!("bf-shots-propaganda-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let switches = bf_sim::game::Switches::parse("media,media_effects").expect("switches");
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = switches;
    let mut s = bf_sim::game::Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(data.rules()),
    );
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "GER".into() });
    s.submit(bf_sim::game::GameCommand::SetPropaganda {
        tag: "GER".into(),
        per_million_gdp: Some(3000),
    });
    while s.clock().date < Date::new(1926, 3, 1) {
        s.sim.step();
    }
    for (locale, size, name) in [
        ("pt-BR", egui::vec2(1600.0, 900.0), "pt"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280"),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Propaganda", "GER");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        // A week runs, so the line has the week's spending.
        let tick = |h: &egui_kittest::Harness<'_, bf_client::App>| match &h.state().screen {
            bf_client::screens::Screen::Game(g) => g.snapshot().tick,
            _ => 0,
        };
        let start = tick(&h);
        h.key_press(egui::Key::Space);
        let began = std::time::Instant::now();
        while tick(&h) < start + 9 && began.elapsed().as_secs() < 120 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            h.run_steps(1);
        }
        h.key_press(egui::Key::Space);
        h.run_steps(8);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        // Down to the propaganda line, below the purchases.
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label("Propaganda"))
            .next()
        {
            n.scroll_to_me();
        }
        h.run_steps(4);
        shot(&mut h, "propaganda", &format!("230-propaganda-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
