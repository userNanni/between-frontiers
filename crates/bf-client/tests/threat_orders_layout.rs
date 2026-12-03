//! The AI's orders of ships and aircraft by the threat ratio (FN17) in the country panel's
//! relations: the United Kingdom, an AI, seen by France in March 1926: the share of the year's
//! room it orders and the threat ratio behind it. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/threat_orders_case.rs"]
mod threat_orders_case;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

/// A text overlap of two labels in the top HUD row (both rects above y = 130).
fn hud_row(failure: &str) -> bool {
    let tops: Vec<f64> = failure
        .split("[[")
        .skip(1)
        .filter_map(|r| r.split(']').nth(1))
        .filter_map(|r| {
            r.trim_start_matches([' ', '-', '['])
                .split_whitespace()
                .nth(1)
        })
        .filter_map(|y| y.parse().ok())
        .collect();
    tops.len() == 2 && tops.iter().all(|y| *y <= 130.0)
}

#[test]
fn the_orders_read_in_the_relations() {
    let env = rules_env::rules_env();
    env.set(threat_orders_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = threat_orders_case::ordering(&data);
    let mut failures = Vec::new();
    for (locale, term, line, source) in [
        (
            "pt-BR",
            "da sobra do ano",
            "dá a razão de ameaça de",
            "Fonte:",
        ),
        (
            "en",
            "of the year's room",
            "it gives a threat ratio of",
            "Source:",
        ),
    ] {
        let user =
            std::env::temp_dir().join(format!("bf-threat-orders-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Encomendas", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("FRA".into());
        std::fs::write(
            save.dir.join(saves::WORLD_FILE),
            s.save("test", "threat_orders").unwrap(),
        )
        .unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        h.run_steps(4);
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
        h.hover_at(egui::pos2(800.0, 800.0));
        for _ in 0..200 {
            if let Some(n) = h
                .query_all(egui_kittest::kittest::by().label_contains(source))
                .last()
            {
                n.scroll_to_me();
            }
            if has(&h, line) {
                break;
            }
            h.run_steps(1);
        }
        for part in [term, line] {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\""));
            }
        }
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (1600.0, 900.0),
            (3840.0, 2160.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} threat orders");
            failures.extend(check(&h, &case));
            // The country figures at the top run into each other at 960 × 540 with large
            // numbers, before this screen (the refinement list has it): the check here is the
            // panel's.
            failures.extend(
                no_overlapping_text(&h, &case)
                    .into_iter()
                    .filter(|f| !(w < 1000.0 && hud_row(f))),
            );
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
