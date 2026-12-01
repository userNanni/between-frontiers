//! Prints of the standard of 1925 in the forces tab (IA10): China, two months in.
//! `cargo test -p bf-client --release --test shots_standard -- --ignored`; images in
//! `target/screenshots/standard/`. Skipped without the local quality file of 1925.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;
#[path = "common/standard_case.rs"]
mod standard_case;

use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn standard_of_1925() {
    if !standard_case::local(&root()) {
        return;
    }
    let env = rules_env::rules_env();
    env.set(standard_case::RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-standard-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = standard_case::china(&data);
    for (locale, size, name) in [
        ("pt-BR", egui::vec2(1600.0, 900.0), "pt"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280"),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Padrão", "CHN");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(4);
        shot(&mut h, "standard", &format!("260-standard-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
