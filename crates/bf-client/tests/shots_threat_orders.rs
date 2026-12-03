//! Prints of the AI's orders of ships and aircraft by the threat ratio (FN17) in the country
//! panel's relations: the United Kingdom, an AI, seen by France in March 1926.
//! `cargo test -p bf-client --release --test shots_threat_orders -- --ignored`; images in
//! `target/screenshots/relations/`.

#[path = "common/shots.rs"]
mod shots;
#[path = "common/threat_orders_case.rs"]
mod threat_orders_case;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "relations";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn threat_orders_in_the_relations() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", threat_orders_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-threat-orders-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = threat_orders_case::ordering(&data);
    for (locale, size, tag, line, source) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "dá a razão de ameaça de",
            "Fonte:",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "it gives a threat ratio of",
            "Source:",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Encomendas", "FRA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        // The United Kingdom's panel, as a click on it opens it.
        let started = std::time::Instant::now();
        while h.state().shared.world.is_none() && started.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        let gbr = h
            .state()
            .shared
            .world
            .as_ref()
            .and_then(|w| w.countries.iter().position(|c| c.tag() == "GBR"));
        if let bf_client::screens::Screen::Game(g) = &mut h.state_mut().screen {
            g.select(gbr);
        }
        h.hover_at(egui::pos2(size.x / 2.0, size.y - 100.0));
        settle(&mut h);
        for _ in 0..400 {
            if let Some(n) = h
                .query_all(egui_kittest::kittest::by().label_contains(source))
                .last()
            {
                n.scroll_to_me();
            }
            if h.query_all(egui_kittest::kittest::by().label_contains(line))
                .next()
                .is_some()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        h.query_all(egui_kittest::kittest::by().label_contains(line))
            .next()
            .expect("the orders' note")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("421-threat-orders-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
