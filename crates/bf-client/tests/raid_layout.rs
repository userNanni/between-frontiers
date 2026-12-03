//! FN14 on screen: the war window says which enemy navy is against the player and how (a
//! blockade at its gateway, or submarines raiding its trade where its routes pass): Britain,
//! played, at war with Italy in May 1925, Italy's submarines raiding (`common/raid_case.rs`).
//! Without the switch `ai_fleet`, nothing of it. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/raid_case.rs"]
mod raid_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn open(s: &bf_sim::game::Session, locale: &str, name: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-raid-{name}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Corso", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("GBR".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "raid").unwrap(),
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

/// Scrolls the war window to `part`; true when it shows.
fn reach(h: &mut H, part: &str) -> bool {
    for _ in 0..200 {
        let found = h
            .query_all(egui_kittest::kittest::by().label_contains(part))
            .next()
            .map(|n| n.scroll_to_me())
            .is_some();
        if found {
            h.run_steps(2);
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.run_steps(1);
    }
    false
}

#[test]
fn the_raid_on_our_trade_reads_in_the_war() {
    let env = rules_env::rules_env();
    env.set(raid_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = raid_case::raided(&data);
    let mut failures = Vec::new();
    for (locale, raid) in [
        ("pt-BR", "ataca o nosso comércio"),
        ("en", "raids our trade"),
    ] {
        let (mut h, user) = open(&s, locale, "on");
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        h.run_steps(4);
        if !reach(&mut h, raid) {
            failures.push(format!("{locale}: no \"{raid}\""));
        }
        sizes(&mut h, &format!("{locale} raid"), false, &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Without the switch, the war window says nothing of the enemy navies.
#[test]
fn without_the_switch_nothing_of_it() {
    let env = rules_env::rules_env();
    env.set("war,crisis");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = raid_case::raided(&data);
    let (mut h, user) = open(&s, "pt-BR", "off");
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
    h.run_steps(4);
    assert!(reach(&mut h, "Nossas baixas"), "the war window");
    for _ in 0..30 {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
        h.run_steps(2);
    }
    assert!(!has(&h, "ataca o nosso comércio"));
    assert!(!has(&h, "bloqueia a nossa porta"));
    drop(h);
    let _ = std::fs::remove_dir_all(&user);
}
