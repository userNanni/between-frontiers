//! A war that ends while the war window is open reads as ended, with its record (the peace's
//! date and terms, how long it lasted, the states held at the end), never as a war of zeros:
//! Poland against Czechoslovakia, with the fronts, from 16 September 1925 to its end on the
//! 22nd, Poland giving it up. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/war_end_case.rs"]
mod war_end_case;

use bf_client::app::Transition;
use bf_client::saves;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn open(s: &bf_sim::game::Session, locale: &str, name: &str) -> (H, std::path::PathBuf) {
    let user =
        std::env::temp_dir().join(format!("bf-war-end-{name}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Paz", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("POL".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "war_end").unwrap(),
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

/// Every size. In the state panel, no text runs into another. The war window lies over the HUD
/// (on the refinement list): as the war window's other tests, only `check`.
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
            failures.extend(no_overlapping_text(h, &c));
        }
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

/// Runs the game until `part` shows, then pauses; false when it never did.
fn run_until(h: &mut H, part: &str) -> bool {
    h.key_press(egui::Key::Space);
    let found = until(h, |h| has(h, part));
    h.key_press(egui::Key::Space);
    h.run_steps(1);
    settle(h);
    found
}

#[test]
fn the_war_that_ended_reads_as_ended() {
    let env = rules_env::rules_env();
    env.set(war_end_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut s = war_end_case::before_peace(&data);
    let mut failures = Vec::new();
    for (locale, ended, parts) in [
        (
            "pt-BR",
            "encerrada",
            [
                "Declarada em",
                "Estados ocupados no fim",
                "O país não está em guerra.",
            ],
        ),
        (
            "en",
            "ended",
            [
                "Declared on",
                "States occupied at the end",
                "The country is not at war.",
            ],
        ),
    ] {
        let (mut h, user) = open(&s, locale, "war");
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        h.run_steps(4);
        if !run_until(&mut h, ended) {
            failures.push(format!("{locale}: the war did not read as ended"));
        }
        for part in parts {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\""));
            }
        }
        sizes(&mut h, &format!("{locale} ended"), false, &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    // Ended by a peace: its terms say who gives each to whom.
    war_end_case::sign_peace(&mut s);
    for (locale, ended, terms) in [
        (
            "pt-BR",
            "encerrada",
            "Reconhecimento e Não agressão (da Tchecoslováquia à Polônia) · \
             Não agressão (da Polônia à Tchecoslováquia)",
        ),
        (
            "en",
            "ended",
            "Recognition and Non-aggression (from Czechoslovakia to Poland) · \
             Non-aggression (from Poland to Czechoslovakia)",
        ),
    ] {
        let (mut h, user) = open(&s, locale, "peace");
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        h.run_steps(4);
        if !run_until(&mut h, ended) {
            failures.push(format!(
                "{locale}: the war did not read as ended by the peace"
            ));
        }
        if !has(&h, terms) {
            failures.push(format!("{locale}: no \"{terms}\""));
        }
        sizes(&mut h, &format!("{locale} peace"), false, &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
