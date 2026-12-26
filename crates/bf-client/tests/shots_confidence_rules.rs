//! Prints of the confidence's dead band and pull (`confidence_deadband`, `contagion_pull`) in
//! the money tab: the United States to mid-1930 with both on, the line of what the month's
//! losses counted and the contagion's tip.
//! `cargo test -p bf-client --release --test shots_confidence_rules -- --ignored`; images in
//! `target/screenshots/confidence/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "private_debt,confidence,confidence_deadband,contagion_pull";

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn confidence_rules() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-confrules-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let s = session("USA", Date::new(1930, 7, 1), switches);
    for (locale, size, name, tab, band, contagion) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Moeda e dívida",
            "Faixa morta de",
            "Contágio do mês",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Money and debt",
            "Dead band of",
            "This month's contagion",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Confianca", "USA");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        assert!(click_containing(&mut h, tab), "no tab {tab}");
        h.run_steps(4);
        h.query_all(egui_kittest::kittest::by().label_contains(band))
            .next()
            .expect("the dead band's line")
            .scroll_to_me();
        h.run_steps(4);
        let pulls = if name == "pt" {
            "Quem puxa"
        } else {
            "Who pulls"
        };
        let line = h.query_all(egui_kittest::kittest::by().label_contains(pulls));
        assert!(line.count() > 0, "no source of the contagion");
        shot(
            &mut h,
            "confidence",
            &format!("260-confidence-deadband-{name}"),
        );
        h.query_all(egui_kittest::kittest::by().label_contains(contagion))
            .next()
            .expect("the contagion")
            .hover();
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        shot(
            &mut h,
            "confidence",
            &format!("260b-confidence-pull-tip-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
