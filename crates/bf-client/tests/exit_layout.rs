//! FN16: the pacts other countries left read in the agreements screen, and the overview warns
//! when one was with the player's country: Romania, played, after Yugoslavia broke their pact in
//! January 1925 (`common/exit_case.rs`). The click opens the agreements screen, where the ended
//! agreement's line tells the exit, once (UD3). Without the switch, no warning. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/exit_case.rs"]
mod exit_case;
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

fn open(s: &bf_sim::game::Session, locale: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-exit-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Romênia", 7, Date::new(1925, 2, 1)).unwrap();
    save.meta.player = Some("ROM".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "exit").unwrap(),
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

/// Runs frames until `part` shows; true when it did.
fn wait(h: &mut H, part: &str) -> bool {
    for _ in 0..400 {
        if has(h, part) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    false
}

/// The view: with the switch, Yugoslavia's exit, the player's among the partners; seen from
/// Poland, the same exit not its own; off, nothing read.
#[test]
fn the_exits_are_read_with_the_switch() {
    let env = rules_env::rules_env();
    for (player, ours) in [("ROM", true), ("POL", false)] {
        env.set(exit_case::RULES);
        let data = bf_sim::data::GameData::load(&root()).expect("game data");
        let s = exit_case::exit(&data, player);
        let v = bf_client::agreements_view::read(s.world(), player, 1925, false, true)
            .expect("the view");
        let exits = v.exits.expect("read with the switch");
        println!("{player}: {exits:?}");
        let x = exits
            .iter()
            .find(|x| x.by == "YUG" && x.agreement == "rom_yug_alliance")
            .expect("Yugoslavia left the pact");
        assert_eq!(x.ours, ours, "{player}");
        assert!(x.value > 0.0, "valued");
        assert!(x.partners.iter().any(|p| p == "ROM"));
    }
    env.set(exit_case::OFF);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = exit_case::exit(&data, "ROM");
    let v =
        bf_client::agreements_view::read(s.world(), "ROM", 1925, false, false).expect("the view");
    assert!(v.exits.is_none());
}

#[test]
fn the_exit_reads_in_the_overview_and_the_agreements() {
    let env = rules_env::rules_env();
    let mut failures = Vec::new();
    env.set(exit_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = exit_case::exit(&data, "ROM");
    for (locale, warning, section, line) in [
        (
            "pt-BR",
            "Pacto rompido",
            "Encerrados",
            "saiu sem aviso, contra",
        ),
        ("en", "Pact broken", "Ended", "left without notice, against"),
    ] {
        let (mut h, user) = open(&s, locale);
        if !wait(&mut h, warning) {
            failures.push(format!("{locale}: no warning \"{warning}\""));
        }
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (1600.0, 900.0),
            (3840.0, 2160.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let c = format!("{locale} {w}×{hh} partner left");
            failures.extend(check(&h, &c));
            failures.extend(no_overlapping_text(&h, &c));
        }
        h.set_size(egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let clicked = h
            .query_all(egui_kittest::kittest::by().label_contains(warning))
            .next()
            .map(|n| n.click())
            .is_some();
        h.run_steps(6);
        if !clicked || !wait(&mut h, section) || !has(&h, line) {
            failures.push(format!(
                "{locale}: the click did not open the exits (clicked {clicked})"
            ));
        }
        // UD3: told once, on the agreement's line, and not again clause by clause.
        for again in ["Iugoslávia quebrou", "Yugoslavia broke"] {
            if has(&h, again) {
                failures.push(format!("{locale}: the exit again among the breaches"));
            }
        }
        for (w, hh) in [(960.0, 540.0), (1600.0, 900.0), (3840.0, 2160.0)] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let c = format!("{locale} {w}×{hh} agreements exits");
            failures.extend(check(&h, &c));
            failures.extend(no_overlapping_text(&h, &c));
        }
        // A clause's own end reads as a date, not as the data keeps it.
        if has(&h, "1929-08-06") {
            failures.push(format!("{locale}: a date as in the data"));
        }
        let _ = std::fs::remove_dir_all(&user);
    }
    // Off: no warning.
    env.set(exit_case::OFF);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = exit_case::exit(&data, "ROM");
    let (mut h, user) = open(&s, "pt-BR");
    for _ in 0..80 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    if has(&h, "Pacto rompido") {
        failures.push("off: the warning shows".into());
    }
    let _ = std::fs::remove_dir_all(&user);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
