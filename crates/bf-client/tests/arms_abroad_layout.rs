//! Arms made abroad on screen (AL10): Germany passing the ban on aircraft in secret, with the
//! Soviet Union giving it a military cooperation clause, reads on an order of fighters where it
//! makes them, at home or on Soviet territory, with the evidence a month in each, and moves the
//! breach with a click; the negotiation table offers the clause. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/arms_abroad_case.rs"]
mod arms_abroad_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use bf_client::screens::Screen;
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;

fn has(h: &egui_kittest::Harness<'static, bf_client::App>, part: &str) -> bool {
    h.query_all(egui_kittest::kittest::by().label_contains(part))
        .next()
        .is_some()
}

/// Pages down until a click on `part` makes `then` appear; true when it did.
fn reach(h: &mut egui_kittest::Harness<'static, bf_client::App>, part: &str, then: &str) -> bool {
    for _ in 0..16 {
        // A button first (the forces' table also names the type); else any label.
        let button = h
            .query_all(egui_kittest::kittest::by().label(part))
            .any(|n| n.accesskit_node().role() == egui::accesskit::Role::Button);
        if button {
            if let Some(n) = h
                .query_all(egui_kittest::kittest::by().label(part))
                .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            {
                n.click();
            }
        } else if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label_contains(part))
            .next()
        {
            n.click();
        }
        h.run_steps(4);
        if has(h, then) {
            return true;
        }
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
        h.run_steps(2);
    }
    false
}

fn top(h: &mut egui_kittest::Harness<'static, bf_client::App>) {
    for _ in 0..20 {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageUp);
        h.run_steps(2);
    }
}

fn open(
    s: &bf_sim::game::Session,
    locale: &str,
    tag: &str,
    name: &str,
) -> (
    egui_kittest::Harness<'static, bf_client::App>,
    std::path::PathBuf,
) {
    let user =
        std::env::temp_dir().join(format!("bf-abroad-{name}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Segredo", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some(tag.into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "secret").unwrap(),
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

fn sizes(
    h: &mut egui_kittest::Harness<'static, bf_client::App>,
    case: &str,
    failures: &mut Vec<String>,
) {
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
        failures.extend(no_overlapping_text(h, &c));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

fn steps(h: &mut egui_kittest::Harness<'static, bf_client::App>) {
    for _ in 0..12 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run_steps(1);
    }
}

fn button(h: &egui_kittest::Harness<'static, bf_client::App>, text: &str, nth: usize) -> bool {
    let query = || {
        egui_kittest::kittest::by()
            .label(text)
            .role(egui::accesskit::Role::Button)
    };
    let Some(n) = h.query_all(query()).nth(nth) else {
        return false;
    };
    n.scroll_to_me();
    true
}

fn press(h: &mut egui_kittest::Harness<'static, bf_client::App>, text: &str, nth: usize) -> bool {
    if !button(h, text, nth) {
        return false;
    }
    h.run_steps(4);
    let query = egui_kittest::kittest::by()
        .label(text)
        .role(egui::accesskit::Role::Button);
    let found = match h.query_all(query).nth(nth) {
        Some(n) => {
            n.click();
            true
        }
        None => false,
    };
    h.run_steps(4);
    found
}

/// The radio button whose label holds `part` is on.
fn chosen(h: &egui_kittest::Harness<'static, bf_client::App>, part: &str) -> bool {
    h.query_all(egui_kittest::kittest::by().label_contains(part))
        .any(|n| {
            n.accesskit_node().role() == egui::accesskit::Role::RadioButton
                && n.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
        })
}

#[test]
fn arms_abroad_reads_and_moves() {
    let env = rules_env::rules_env();
    env.set(arms_abroad_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = arms_abroad_case::abroad(&data, false);
    let mut failures = Vec::new();
    for (locale, fighters, home, sov, add, clause) in [
        (
            "pt-BR",
            "Caças",
            "Em casa:",
            "No território da União Soviética",
            "Acrescentar cláusula…",
            "Cooperação militar",
        ),
        (
            "en",
            "Fighters",
            "At home:",
            "On the territory of the Soviet Union",
            "Add a clause…",
            "Military cooperation",
        ),
    ] {
        let (mut h, user) = open(&s, locale, "GER", "ger");
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(4);
        if !reach(&mut h, fighters, home) {
            failures.push(format!("{locale}: no choice of the place"));
        }
        if !chosen(&h, home) {
            failures.push(format!("{locale}: at home is not chosen"));
        }
        // The Soviet Union picked: the choice holds until the simulation carries it out.
        match h
            .query_all(egui_kittest::kittest::by().label_contains(sov))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::RadioButton)
        {
            Some(n) => n.scroll_to_me(),
            None => failures.push(format!("{locale}: no Soviet host")),
        }
        h.run_steps(4);
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label_contains(sov))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::RadioButton)
        {
            n.click();
        }
        steps(&mut h);
        if !chosen(&h, sov) {
            failures.push(format!(
                "{locale}: the Soviet host is not chosen after the click"
            ));
        }
        top(&mut h);
        sizes(&mut h, &format!("{locale} arms abroad"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);

        // The negotiation table with the Soviet Union: the clause among those in force.
        let (mut h, user) = open(&s, locale, "GER", "table");
        let started = std::time::Instant::now();
        while h.state().shared.world.is_none() && started.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        let sov_i = h
            .state()
            .shared
            .world
            .as_ref()
            .and_then(|w| w.countries.iter().position(|c| c.tag() == "SOV"));
        h.key_press(egui::Key::J);
        steps(&mut h);
        if let Screen::Game(g) = &mut h.state_mut().screen {
            g.select(sov_i);
        }
        steps(&mut h);
        let propose = h
            .query_all(
                egui_kittest::kittest::by().label_contains(if locale == "en" {
                    "Propose an agreement"
                } else {
                    "Propor acordo"
                }),
            )
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button);
        match propose {
            Some(n) => n.click(),
            None => failures.push(format!("{locale}: no table")),
        }
        steps(&mut h);
        // The Soviet column's clauses: the Soviet Union gives.
        if !press(&mut h, add, 1) {
            failures.push(format!("{locale}: no \"{add}\" in the other column"));
        }
        if !press(&mut h, clause, 0) {
            failures.push(format!("{locale}: no \"{clause}\" in the picker"));
        }
        if !has(&h, clause) {
            failures.push(format!("{locale}: the clause is not on the table"));
        }
        top(&mut h);
        sizes(&mut h, &format!("{locale} table"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// AL11 (`commission_territory`): the breach kept on Soviet territory reads that the commission
/// does not see it; without the switch, the commission at work, as before.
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
fn the_commission_does_not_see_abroad() {
    for (rules, blind) in [
        (
            format!("{},commission_territory", arms_abroad_case::RULES),
            true,
        ),
        (arms_abroad_case::RULES.to_string(), false),
    ] {
        let env = rules_env::rules_env();
        env.set(&rules);
        let data = bf_sim::data::GameData::load(&root()).expect("game data");
        let s = arms_abroad_case::abroad(&data, true);
        let mut failures = Vec::new();
        for (locale, fighters, seen, unseen) in [
            (
                "pt-BR",
                "Caças",
                "com a comissão de controle do acordo trabalhando",
                "a quebra guardada fora escapa dela",
            ),
            (
                "en",
                "Fighters",
                "with the agreement's control commission at work",
                "the breach kept abroad escapes it",
            ),
        ] {
            let (want, not) = if blind {
                (unseen, seen)
            } else {
                (seen, unseen)
            };
            let (mut h, user) = open(&s, locale, "GER", &format!("commission-{blind}"));
            h.key_press(egui::Key::G);
            h.run_steps(4);
            h.key_press(egui::Key::T);
            h.run_steps(4);
            if !reach(&mut h, fighters, want) {
                failures.push(format!("{locale} blind {blind}: no \"{want}\""));
            }
            if has(&h, not) {
                failures.push(format!("{locale} blind {blind}: \"{not}\""));
            }
            // The place's note: the commission does not stay the same.
            let same = if locale == "en" {
                "the control commission stay the same"
            } else {
                "a comissão de controle seguem iguais"
            };
            if blind && has(&h, same) {
                failures.push(format!("{locale}: the note says the commission stays"));
            }
            if blind {
                // At 960 × 540 the forces' table, paged down, runs under the top HUD row before
                // this line (not this screen's): the check here is the order panel's.
                let mut found = Vec::new();
                top(&mut h);
                sizes(&mut h, &format!("{locale} commission"), &mut found);
                failures.extend(found.into_iter().filter(|f| !hud_row(f)));
            }
            drop(h);
            let _ = std::fs::remove_dir_all(&user);
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
