//! The resistance in occupied land (FN7) in the state panel, and the memory of war (FN8) in the
//! country panel's relations: Poland, played, half a year after an ally of Czechoslovakia took
//! Polish land. The state panel of the occupied state reads the occupier, the support, the armed
//! fighters; Poland's panel reads what it remembers against whom, and the memory as a term of
//! hostility. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/occupation_case.rs"]
mod occupation_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use bf_client::screens::Screen;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn open(s: &bf_sim::game::Session, locale: &str, name: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!(
        "bf-occupation-{name}-{locale}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&user);
    let mut save =
        saves::create(&user.join("saves"), "Ocupação", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("POL".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "occupation").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    let started = std::time::Instant::now();
    while h.state().shared.world.is_none() && started.elapsed().as_secs() < 20 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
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

/// Every size: no text cut or out of its panel, none running into another but in the top row
/// of country figures at 960 × 540, which do so before these panels (on the refinement list).
fn sizes(h: &mut H, case: &str, failures: &mut Vec<String>) {
    for (w, hh) in [
        (960.0, 540.0),
        (1280.0, 720.0),
        (1600.0, 900.0),
        (3840.0, 2160.0),
    ] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let c = format!("{case} {w}×{hh}");
        // The top row of country figures at 960 × 540 runs out of its panel with large numbers,
        // before these panels (on the refinement list).
        failures.extend(
            check(h, &c)
                .into_iter()
                .filter(|f| !(w < 1000.0 && f.contains(" out of country-figures"))),
        );
        failures.extend(
            no_overlapping_text(h, &c)
                .into_iter()
                .filter(|f| !(w < 1000.0 && hud_row(f))),
        );
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

/// Waits for `part`, scrolled to it; false when it never shows.
fn find(h: &mut H, part: &str) -> bool {
    for _ in 0..400 {
        let found = match h
            .query_all(egui_kittest::kittest::by().label_contains(part))
            .next()
        {
            Some(n) => {
                n.scroll_to_me();
                true
            }
            None => false,
        };
        if found {
            h.run_steps(4);
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    false
}

#[test]
fn the_resistance_and_the_memory_read_in_the_panels() {
    let env = rules_env::rules_env();
    env.set(occupation_case::RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = occupation_case::resisting(&mut data);
    let state = occupation_case::resisting_state(&s);
    let mut failures = Vec::new();
    for (locale, state_parts, memory_parts) in [
        (
            "pt-BR",
            ["RESISTÊNCIA CONTRA", "Combatentes armados", "pega em armas"],
            [
                "MEMÓRIA DA GUERRA",
                "povo sob o inimigo",
                "memória da guerra",
            ],
        ),
        (
            "en",
            ["RESISTANCE AGAINST", "Armed fighters", "take up arms"],
            ["MEMORY OF WAR", "people under the enemy", "memory of war"],
        ),
    ] {
        // The occupied state.
        let (mut h, user) = open(&s, locale, "state");
        {
            let app = h.state_mut();
            let world = app.shared.world.as_ref().expect("world");
            match &mut app.screen {
                Screen::Game(g) => g.select_state(world, state),
                _ => panic!("not in a campaign"),
            }
        }
        h.run_steps(4);
        for part in state_parts {
            if !find(&mut h, part) {
                failures.push(format!("{locale}: no \"{part}\" in the state panel"));
            }
        }
        sizes(&mut h, &format!("{locale} state"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);

        // Poland's panel: what it remembers.
        let (mut h, user) = open(&s, locale, "country");
        let pol = h
            .state()
            .shared
            .world
            .as_ref()
            .and_then(|w| w.countries.iter().position(|c| c.tag() == "POL"));
        if let Screen::Game(g) = &mut h.state_mut().screen {
            g.select(pol);
        }
        h.hover_at(egui::pos2(800.0, 800.0));
        h.run_steps(4);
        for part in memory_parts {
            if !find(&mut h, part) {
                failures.push(format!("{locale}: no \"{part}\" in the country panel"));
            }
        }
        sizes(&mut h, &format!("{locale} country"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
