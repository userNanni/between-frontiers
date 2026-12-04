//! Prints of the money tab's private debt (C2): the United States with `private_debt` on, two
//! years in. `cargo test -p bf-client --release --test shots_private_debt -- --ignored`; images
//! in `target/screenshots/private_debt/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn private_debt_section() {
    let env = rules_env::rules_env();
    env.set("private_debt");
    let user = std::env::temp_dir().join(format!("bf-shots-private-debt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let switches = bf_sim::game::Switches::parse("private_debt").expect("switches");
    let s = session("USA", Date::new(1927, 1, 1), switches);
    for (locale, size, name, tab, heading) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Moeda e dívida",
            "Dívida privada",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Money and debt",
            "Private debt",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Divida", "USA");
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
        shot(&mut h, "private_debt", &format!("240-private-debt-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
