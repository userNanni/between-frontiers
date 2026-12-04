//! Prints of the money tab's foreign capital and the capital brake: Argentina with
//! `foreign_flow,capital_brake` on, seven years in. `cargo test -p bf-client --release --test
//! shots_foreign_capital -- --ignored`; images in `target/screenshots/foreign_capital/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn foreign_capital_section() {
    let env = rules_env::rules_env();
    env.set("foreign_flow,capital_brake");
    let user =
        std::env::temp_dir().join(format!("bf-shots-foreign-capital-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let switches = bf_sim::game::Switches::parse("foreign_flow,capital_brake").expect("switches");
    let s = session("ARG", Date::new(1932, 1, 1), switches);
    for (locale, size, name, tab, heading) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Moeda e dívida",
            "CAPITAL ESTRANGEIRO",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Money and debt",
            "FOREIGN CAPITAL",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Capital", "ARG");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        assert!(click_containing(&mut h, tab), "no tab {tab}");
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label(heading))
            .next()
        {
            n.scroll_to_me();
        }
        h.run_steps(4);
        assert!(
            h.query_all(egui_kittest::kittest::by().label(heading))
                .next()
                .is_some(),
            "no section {heading}"
        );
        shot(
            &mut h,
            "foreign_capital",
            &format!("244-foreign-capital-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
