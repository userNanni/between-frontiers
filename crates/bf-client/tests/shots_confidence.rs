//! Prints of the money tab's confidence (C3, with the month's reading of C1): the United States
//! with `private_debt`, `confidence` and `banking_law` on, to mid-1930.
//! `cargo test -p bf-client --release --test shots_confidence -- --ignored`; images in
//! `target/screenshots/confidence/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn confidence_section() {
    let env = rules_env::rules_env();
    env.set("private_debt,confidence,banking_law");
    let user = std::env::temp_dir().join(format!("bf-shots-confidence-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let switches =
        bf_sim::game::Switches::parse("private_debt,confidence,banking_law").expect("switches");
    let s = session("USA", Date::new(1930, 7, 1), switches);
    for (locale, size, name, tab, heading, last, profit, investors) in [
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt",
            "Moeda e dívida",
            "Confiança",
            "Reservas",
            "Lucro das fábricas na semana",
            "Investidores",
        ),
        (
            "pt-BR",
            egui::vec2(1280.0, 720.0),
            "pt-1280",
            "Moeda e dívida",
            "Confiança",
            "Reservas",
            "Lucro das fábricas na semana",
            "Investidores",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Money and debt",
            "Confidence",
            "Reserves",
            "Plants' profit in the week",
            "Investors",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Confianca", "USA");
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
        shot(&mut h, "confidence", &format!("241-confidence-{name}"));
        // Down to the month's reading, the section's end.
        if let Some(n) = h.query_all(egui_kittest::kittest::by().label(last)).next() {
            n.scroll_to_me();
        }
        h.run_steps(4);
        shot(
            &mut h,
            "confidence",
            &format!("242-confidence-reading-{name}"),
        );
        // The first line of the reading and the investors' meter, on hover.
        for (k, label) in [profit, investors].into_iter().enumerate() {
            let line = h.get_by_label(label);
            line.scroll_to_me();
            h.run_steps(4);
            h.get_by_label(label).hover();
            for _ in 0..40 {
                std::thread::sleep(std::time::Duration::from_millis(25));
                h.run_steps(1);
            }
            shot(
                &mut h,
                "confidence",
                &format!("242-confidence-tip-{k}-{name}"),
            );
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// A fear just above the rule's panic (−600): the investors' level is set to −550 in the world, as
/// no date gives it. Portuguese at 1280 × 720 and 1920 × 1080, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn a_fear_short_of_panic() {
    let env = rules_env::rules_env();
    env.set("private_debt,confidence,banking_law");
    let user = std::env::temp_dir().join(format!("bf-shots-fear-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let switches =
        bf_sim::game::Switches::parse("private_debt,confidence,banking_law").expect("switches");
    let mut s = session("USA", Date::new(1926, 7, 10), switches);
    let w = s.sim.world_mut();
    let usa = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "USA")
        .expect("the United States");
    // The households in fear past the 1st of January, which moves the movement for the insurance.
    while s.clock().date < Date::new(1927, 1, 10) {
        s.sim.world_mut().confidence.markets[usa].household = -900;
        s.sim.step();
    }
    let market = &mut s.sim.world_mut().confidence.markets[usa];
    (market.investor, market.household) = (-550, -550);
    for (locale, size, name, tab, investors, movement) in [
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt",
            "Moeda e dívida",
            "Investidores",
            "Movimento pela garantia",
        ),
        (
            "pt-BR",
            egui::vec2(1280.0, 720.0),
            "pt-1280",
            "Moeda e dívida",
            "Investidores",
            "Movimento pela garantia",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Money and debt",
            "Investors",
            "Movement for the guarantee",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Medo", "USA");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        assert!(click_containing(&mut h, tab), "no tab {tab}");
        h.get_by_label(investors).scroll_to_me();
        h.run_steps(8);
        shot(&mut h, "confidence", &format!("243-confidence-fear-{name}"));
        h.get_by_label(movement).scroll_to_me();
        h.run_steps(8);
        h.get_by_label(movement).hover();
        for _ in 0..40 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        shot(&mut h, "confidence", &format!("244-movement-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
