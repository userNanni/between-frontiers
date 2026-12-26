//! Prints of the capital rules (`capital_by_gap`, `host_share_risk`) in the money tab's foreign
//! capital: Argentina with `foreign_flow,capital_brake` and both on, seven years in, and the
//! premium for a taking of foreign plants written into the world two years before. `cargo test
//! -p bf-client --release --test shots_capital_rules -- --ignored`; images in
//! `target/screenshots/capital_rules/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "foreign_flow,capital_brake,capital_by_gap,host_share_risk";

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn capital_rules_lines() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-capital-rules-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let mut s = session("ARG", Date::new(1932, 1, 1), switches);
    let world = s.sim.world_mut();
    let arg = {
        let mut all = world.countries.iter();
        all.position(|(_, c)| c.tag.to_string() == "ARG")
            .expect("ARG")
    };
    world
        .foreign
        .expropriations
        .push(bf_sim::foreign_stakes::Expropriation {
            host: arg as u16,
            year: 1930,
            share: laplace_schelling::Fixed::from_ratio(60, 100),
        });
    for (locale, size, name, tab, heading, gap, risk, takings) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Moeda e dívida",
            "CAPITAL ESTRANGEIRO",
            "Saída pela diferença de retorno",
            "Risco pela parte de fora",
            "Expropriações passadas",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Money and debt",
            "FOREIGN CAPITAL",
            "Outflow by the gap in return",
            "Risk of the foreign share",
            "Past expropriations",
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
        for line in [gap, risk, takings] {
            assert!(
                h.query_all(egui_kittest::kittest::by().label_contains(line))
                    .next()
                    .is_some(),
                "no line {line}"
            );
        }
        shot(
            &mut h,
            "capital_rules",
            &format!("261-capital-rules-{name}"),
        );
        h.query_all(egui_kittest::kittest::by().label_contains(risk))
            .next()
            .expect("the risk line")
            .hover();
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        shot(
            &mut h,
            "capital_rules",
            &format!("261b-capital-share-risk-tip-{name}"),
        );
        h.query_all(egui_kittest::kittest::by().label_contains(takings))
            .next()
            .expect("the past expropriations line")
            .hover();
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        shot(
            &mut h,
            "capital_rules",
            &format!("261c-capital-takings-tip-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
