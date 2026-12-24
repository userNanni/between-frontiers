//! The blockade grievance (NB1) in the country panel's relations: the United States, a neutral
//! that lost its trade with Germany to Britain's blockade, read the grievance as a term of their
//! hostility with Britain and as a line of its own, "Estados Unidos contra o Reino Unido". Both
//! languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/grievance_case.rs"]
mod grievance_case;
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

#[test]
fn the_grievance_reads_in_the_relations() {
    let env = rules_env::rules_env();
    env.set(grievance_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = grievance_case::grieved(&data);
    let mut failures = Vec::new();
    for (locale, term, line, source) in [
        (
            "pt-BR",
            "agravo pelo bloqueio",
            "Estados Unidos contra o Reino Unido",
            "Fonte:",
        ),
        (
            "en",
            "blockade grievance",
            "United States against the United Kingdom",
            "Source:",
        ),
    ] {
        let user =
            std::env::temp_dir().join(format!("bf-grievance-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Agravo", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("USA".into());
        std::fs::write(
            save.dir.join(saves::WORLD_FILE),
            s.save("test", "grievance").unwrap(),
        )
        .unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        h.run_steps(4);
        // The country panel, from the banner.
        let banner = egui::pos2(54.0, 42.0);
        h.hover_at(banner);
        h.run_steps(1);
        h.drag_at(banner);
        h.run_steps(1);
        h.drop_at(banner);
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
            let case = format!("{locale} {w}×{hh} grievance");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// MF5b: Italy's submarines raid Britain's trade and sink American ships; the line of the
/// grievance against Italy reads this month's tonnage and what it adds.
#[test]
fn the_ships_sunk_read_in_the_relations() {
    let env = rules_env::rules_env();
    env.set(grievance_case::RULES_SUNK);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = grievance_case::sinking(&data);
    let mut failures = Vec::new();
    for (locale, term, line, source) in [
        (
            "pt-BR",
            "Navios mercantes afundados pelos submarinos neste mês",
            "Estados Unidos contra a Itália",
            "Fonte:",
        ),
        (
            "en",
            "Merchant ships sunk by submarines this month",
            "United States against Italy",
            "Source:",
        ),
    ] {
        let user = std::env::temp_dir().join(format!("bf-sunk-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Agravo", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("USA".into());
        std::fs::write(
            save.dir.join(saves::WORLD_FILE),
            s.save("test", "grievance").unwrap(),
        )
        .unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        h.run_steps(4);
        // The country panel, from the banner.
        let banner = egui::pos2(54.0, 42.0);
        h.hover_at(banner);
        h.run_steps(1);
        h.drag_at(banner);
        h.run_steps(1);
        h.drop_at(banner);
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
            let case = format!("{locale} {w}×{hh} ships sunk");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
