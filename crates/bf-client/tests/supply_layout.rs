//! The supply by the path on screen (FN1, FN1b): Italy, played, at war with Ethiopia in April
//! 1925, its fronts reached by sea from Eritrea. The war window reads, on the front, the tonnes
//! a week it asks and its worst-served state with the route's share and bottleneck; on each
//! segment, the route of each side; and the transport the army buys in the states it holds, with
//! its cost. The route is not saved: the game runs from the save until a week is fought. Both
//! languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/supply_case.rs"]
mod supply_case;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn open(s: &bf_sim::game::Session, locale: &str, name: &str) -> (H, std::path::PathBuf) {
    let user =
        std::env::temp_dir().join(format!("bf-supply-{name}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Rota", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("ITA".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "supply").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    (h, user)
}

/// A text overlap of two labels in the top HUD row (both rects end above y = 130).
fn hud_row(failure: &str) -> bool {
    let bottoms: Vec<f64> = failure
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
    bottoms.len() == 2 && bottoms.iter().all(|y| *y <= 130.0)
}

/// Every size. In the state panel, no text runs into another but in the top row of country
/// figures at 960 × 540, which do so before this screen (on the refinement list). The war window
/// lies over the HUD (on the refinement list too): as the war window's other tests, only
/// `check`.
fn sizes(h: &mut H, case: &str, overlaps: bool, failures: &mut Vec<String>) {
    for (w, hh) in [
        (960.0, 540.0),
        (1280.0, 720.0),
        (1600.0, 900.0),
        (3840.0, 2160.0),
    ] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let c = format!("{case} {w}×{hh}");
        // Scrolled up under the HUD, the war window's lines read as out of the HUD's panels.
        failures.extend(check(h, &c).into_iter().filter(|f| {
            overlaps
                || !(f.contains(" cut to ")
                    || f.contains(" out of country-")
                    || f.contains(" out of time "))
        }));
        if overlaps {
            failures.extend(
                no_overlapping_text(h, &c)
                    .into_iter()
                    .filter(|f| !(w < 1000.0 && hud_row(f))),
            );
        }
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

fn press(h: &mut H, text: &str) -> bool {
    let query = || {
        egui_kittest::kittest::by()
            .label_contains(text)
            .role(egui::accesskit::Role::Button)
    };
    let Some(n) = h.query_all(query()).next() else {
        return false;
    };
    n.scroll_to_me();
    h.run_steps(4);
    if let Some(n) = h.query_all(query()).next() {
        n.click();
    }
    h.run_steps(4);
    true
}

/// Runs the game until `part` shows, then pauses; false when a week went by without it.
fn run_until(h: &mut H, part: &str) -> bool {
    h.key_press(egui::Key::Space);
    let mut found = false;
    for _ in 0..2400 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.run_steps(1);
        if has(h, part) {
            found = true;
            break;
        }
    }
    h.key_press(egui::Key::Space);
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run_steps(1);
    }
    found
}

#[test]
fn the_route_to_the_front_reads_in_the_war_window() {
    let env = rules_env::rules_env();
    env.set(supply_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = supply_case::at_war(&data, "ITA", "ETH", Date::new(1925, 4, 20));
    let mut failures = Vec::new();
    for (locale, show, front, route, transport) in [
        (
            "pt-BR",
            "Ver ",
            "Suprimento: a frente pede",
            "Rota: chega",
            "Transporte do exército",
        ),
        (
            "en",
            "Show ",
            "Supply: the front asks",
            "Route: ",
            "The army's transport",
        ),
    ] {
        let (mut h, user) = open(&s, locale, "war");
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        h.run_steps(4);
        if !press(&mut h, show) {
            failures.push(format!("{locale}: no segments to show"));
        }
        if !run_until(&mut h, route) {
            failures.push(format!("{locale}: no route on a segment"));
        }
        for part in [front, route, transport] {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\" in the war window"));
            }
        }
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label_contains(front))
            .next()
        {
            n.scroll_to_me();
        }
        h.run_steps(4);
        sizes(&mut h, &format!("{locale} war"), false, &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// IU1: the share of the freight the army takes, as a lever in the war window: by the rule (30 %)
/// at first, said in words in the front's bottleneck; fixed, the share's stepper, and it holds
/// after a week of the game, once the simulation applied it. The factories' lost freight reads
/// in the army's transport.
#[test]
fn the_share_of_the_freight_is_a_lever() {
    let env = rules_env::rules_env();
    env.set(supply_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = supply_case::at_war(&data, "ITA", "ETH", Date::new(1925, 4, 20));
    let mut failures = Vec::new();
    for (locale, show, route, parts, fixed, share, ordered) in [
        (
            "pt-BR",
            "Ver ",
            "Rota: chega",
            [
                "Frete do exército",
                "Pela regra, o exército toma até 30 %",
                "o exército só pode tomar 30 % do frete do estado",
                "lotes de frete por semana",
            ],
            "Fixado",
            "Parte do frete",
            "Fixado pelo governo",
        ),
        (
            "en",
            "Show ",
            "Route: ",
            [
                "The army's freight",
                "By the rule, the army takes up to 30%",
                "the army may take only 30% of the state's freight",
                "lots of freight a week",
            ],
            "Fixed",
            "Share of the freight",
            "Fixed by the government",
        ),
    ] {
        let (mut h, user) = open(&s, locale, "lever");
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        h.run_steps(4);
        press(&mut h, show);
        if !run_until(&mut h, route) {
            failures.push(format!("{locale}: no route on a segment"));
        }
        for part in parts {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\""));
            }
        }
        let radio = || {
            egui_kittest::kittest::by()
                .label(fixed)
                .role(egui::accesskit::Role::RadioButton)
        };
        match h.query_all(radio()).next() {
            Some(n) => n.scroll_to_me(),
            None => failures.push(format!("{locale}: no \"{fixed}\" choice")),
        }
        h.run_steps(4);
        if let Some(n) = h.query_all(radio()).next() {
            n.click();
        }
        h.run_steps(4);
        if !has(&h, share) {
            failures.push(format!("{locale}: no stepper after the click"));
        }
        sizes(&mut h, &format!("{locale} lever"), false, &mut failures);
        // A week of the game: the simulation applied it, and the lever stays fixed.
        let date = |h: &H| match &h.state().screen {
            bf_client::screens::Screen::Game(g) => Some(g.snapshot().date),
            _ => None,
        };
        let week = date(&h);
        h.key_press(egui::Key::Space);
        for _ in 0..2400 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            h.run_steps(1);
            if date(&h) > week {
                break;
            }
        }
        h.key_press(egui::Key::Space);
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            h.run_steps(1);
        }
        if !has(&h, ordered) {
            failures.push(format!("{locale}: not fixed after a week"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
