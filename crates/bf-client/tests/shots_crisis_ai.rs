//! Print of how the AI reads a crisis (IA13, FN12): the Saar, played, while Germany's demand
//! waits and Germany stands mobilized; the crisis open in the Agendas.
//! `cargo test -p bf-client --release --test shots_crisis_ai -- --ignored`; images in
//! `target/screenshots/crisis/`.

#[path = "common/mobilise_case.rs"]
mod mobilise_case;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::{NodeT, Queryable};
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn crisis_ai() {
    let env = rules_env::rules_env();
    env.set(mobilise_case::RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-crisis-ai-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = mobilise_case::mobilised(&data);
    for (locale, size, name, line, reach) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Alemanha exige",
            "Força alcançável",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Germany demands",
            "Reachable force",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Sarre", "SAA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::J);
        h.run_steps(6);
        h.query_all(egui_kittest::kittest::by().label_contains(line))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .expect("the crisis")
            .click();
        h.run_steps(6);
        h.query_all(egui_kittest::kittest::by().label_contains(reach))
            .next()
            .expect("the AI's reading")
            .scroll_to_me();
        h.run_steps(4);
        shot(&mut h, "crisis", &format!("410-crisis-ai-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
