//! Prints of the powers' agendas in the Agendas (H6, `history_agendas`): Germany in February
//! 1925, its own agenda not holding (free elections) and the British and French ones aimed at it
//! holding, with the AI that weighs them on and no historical entries.
//! `cargo test -p bf-client --release --test shots_history_agendas -- --ignored`; images in
//! `target/screenshots/history_agendas/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "war,crisis,negotiation,ai_peace,ai_crisis,ai_join_war,history_agendas";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn history_agendas() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let s = session("GER", Date::new(1925, 2, 2), switches);
    let user = std::env::temp_dir().join(format!("bf-shots-agendas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name, title) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "França: Segurança contra a Alemanha",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "France: Security against Germany",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Agendas", "GER");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        h.query_all(egui_kittest::kittest::by().label_contains(title))
            .next()
            .expect("the agendas")
            .scroll_to_me();
        settle(&mut h);
        shot(
            &mut h,
            "history_agendas",
            &format!("253-history-agendas-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
