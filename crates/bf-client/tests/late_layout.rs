//! The late deaths of the fallout (N11). In peace, the state panel of the Polish state Germany's
//! warhead hit in 1925 reads, in January 1927, the productivity lost, the deaths committed there
//! and Poland's late dead so far. At war, the war window reads each side's committed and late
//! dead under the fallout, and each state's committed. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/late_case.rs"]
mod late_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use bf_client::screens::Screen;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn open(s: &bf_sim::game::Session, locale: &str, name: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-late-{name}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(
        &user.join("saves"),
        "Precipitação",
        7,
        Date::new(1925, 1, 1),
    )
    .unwrap();
    save.meta.player = Some("GER".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "late").unwrap(),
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
        failures.extend(
            check(h, &c).into_iter().filter(|f| {
                overlaps || !(f.contains(" cut to ") || f.contains(" out of country-"))
            }),
        );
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

#[test]
fn the_late_deaths_read_in_the_state_panel_and_the_war_window() {
    let env = rules_env::rules_env();
    env.set(late_case::RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    let peace = late_case::struck(&mut data, Date::new(1927, 1, 20));
    let hit = late_case::hit_state(&peace);
    let war = late_case::at_war_with_late(&mut data);
    let mut failures = Vec::new();
    for (locale, committed_here, theirs, state_line) in [
        (
            "pt-BR",
            "mortes comprometidas aqui",
            "Terra deles:",
            "mortes comprometidas",
        ),
        (
            "en",
            "deaths committed here",
            "Their land:",
            "deaths committed",
        ),
    ] {
        // In peace: the state hit.
        let (mut h, user) = open(&peace, locale, "peace");
        {
            let app = h.state_mut();
            let world = app.shared.world.as_ref().expect("world");
            match &mut app.screen {
                Screen::Game(g) => g.select_state(world, hit),
                _ => panic!("not in a campaign"),
            }
        }
        h.run_steps(4);
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label_contains(committed_here))
            .next()
        {
            n.scroll_to_me();
        } else {
            failures.push(format!(
                "{locale}: no \"{committed_here}\" in the state panel"
            ));
        }
        h.run_steps(4);
        sizes(&mut h, &format!("{locale} state"), true, &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);

        // At war: the war window.
        let (mut h, user) = open(&war, locale, "war");
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        h.run_steps(4);
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label_contains(theirs))
            .next()
        {
            n.scroll_to_me();
        }
        h.run_steps(4);
        for part in [theirs, state_line] {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\" in the war window"));
            }
        }
        sizes(&mut h, &format!("{locale} war"), false, &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
