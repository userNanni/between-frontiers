//! The player's orders by the threat (IU2) in the forces' orders: the United Kingdom in March
//! 1926, off (what the government would order, and the button that turns it on) and on since the
//! start. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/threat_lever_case.rs"]
mod threat_lever_case;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn open(s: &bf_sim::game::Session, locale: &str, name: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!(
        "bf-threat-lever-{name}-{locale}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Ameaça", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("GBR".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "threat_lever").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    h.key_press(egui::Key::G);
    h.run_steps(4);
    h.key_press(egui::Key::T);
    h.run_steps(4);
    (h, user)
}

/// Scrolls the forces' tab to `part`; true when it shows.
fn reach(h: &mut H, part: &str) -> bool {
    for _ in 0..40 {
        let found = h
            .query_all(egui_kittest::kittest::by().label_contains(part))
            .next()
            .map(|n| n.scroll_to_me())
            .is_some();
        if found {
            h.run_steps(2);
            return true;
        }
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
        h.run_steps(2);
    }
    false
}

/// A text overlap of two labels in the top HUD row (both rects above y = 130): the country's
/// figures over the tab scrolled under them.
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

/// Back to the top of the tab: a tab scrolled under the window's title reads as an overlap.
fn top(h: &mut H) {
    for _ in 0..40 {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageUp);
        h.run_steps(2);
    }
}

fn sizes(h: &mut H, case: &str, failures: &mut Vec<String>) {
    top(h);
    for (w, hh) in [
        (960.0, 540.0),
        (1280.0, 720.0),
        (1600.0, 900.0),
        (3840.0, 2160.0),
    ] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let c = format!("{case} {w}×{hh}");
        failures.extend(check(h, &c));
        failures.extend(
            no_overlapping_text(h, &c)
                .into_iter()
                .filter(|f| !hud_row(f)),
        );
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn the_orders_by_the_threat_are_a_lever() {
    let env = rules_env::rules_env();
    env.set(threat_lever_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let off = threat_lever_case::ordering(&data, false);
    let on = threat_lever_case::ordering(&data, true);
    let mut failures = Vec::new();
    for (locale, title, off_line, start, on_line, stop) in [
        (
            "pt-BR",
            "Encomendar pela ameaça",
            "Ligado, em janeiro o governo encomendaria",
            "Ligar a encomenda pela ameaça",
            "Em janeiro o governo encomenda navios e aviões",
            "Desligar a encomenda pela ameaça",
        ),
        (
            "en",
            "Order by the threat",
            "On, in January the government would order",
            "Turn on the orders by the threat",
            "In January the government orders ships and aircraft",
            "Turn off the orders by the threat",
        ),
    ] {
        for (s, name, line, button) in [(&off, "off", off_line, start), (&on, "on", on_line, stop)]
        {
            let (mut h, user) = open(s, locale, name);
            if !reach(&mut h, title) {
                failures.push(format!("{locale} {name}: no \"{title}\""));
            }
            for part in [line, button] {
                if !has(&h, part) {
                    failures.push(format!("{locale} {name}: no \"{part}\""));
                }
            }
            sizes(&mut h, &format!("{locale} {name}"), &mut failures);
            let _ = std::fs::remove_dir_all(&user);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Without the switch, the tab has no lever.
#[test]
fn without_the_switch_there_is_no_lever() {
    let env = rules_env::rules_env();
    env.set("war,crisis,forces,ai_budget");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = threat_lever_case::ordering(&data, true);
    let (mut h, user) = open(&s, "pt-BR", "none");
    assert!(reach(&mut h, "Encomendas"), "the orders show");
    for _ in 0..20 {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
        h.run_steps(2);
    }
    assert!(!has(&h, "Encomendar pela ameaça"));
    let _ = std::fs::remove_dir_all(&user);
}
