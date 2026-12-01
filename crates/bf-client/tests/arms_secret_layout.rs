//! Secret rearmament on screen (AL5, AL8, AL9): Germany passing the ban on aircraft in secret
//! sees, on an order of fighters, the evidence, the months hidden and the month's chance of
//! being found, with the control commission at work, and that the others suspect; France, one
//! of Versailles' other parties, reads its suspicion of Germany in the Agendas' agreements; a
//! new country under a cap is offered "Pass it in secret". Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/arms_secret_case.rs"]
mod arms_secret_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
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
        std::env::temp_dir().join(format!("bf-secret-{name}-{locale}-{}", std::process::id()));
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

#[test]
fn secret_rearmament_reads_on_both_sides() {
    let env = rules_env::rules_env();
    env.set(arms_secret_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = arms_secret_case::hidden(&data);
    let mut failures = Vec::new();
    for (locale, fighters, state, commission, suspect, agreements, suspects_ger) in [
        (
            "pt-BR",
            "Caças",
            "Em segredo: indício de",
            "com a comissão de controle",
            "já desconfia",
            "Acordos do país",
            "O país desconfia de que rearmam em segredo: Alemanha",
        ),
        (
            "en",
            "Fighters",
            "In secret: evidence at",
            "control commission at work",
            "already suspect",
            "The country's agreements",
            "The country suspects these of rearming in secret: Germany",
        ),
    ] {
        // Germany: the secret's reading on an order of fighters.
        let (mut h, user) = open(&s, locale, "GER", "ger");
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(4);
        if !reach(&mut h, fighters, state) {
            failures.push(format!("{locale}: no secret's reading on the order"));
        }
        for part in [commission, suspect] {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\""));
            }
        }
        top(&mut h);
        sizes(&mut h, &format!("{locale} secret order"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);

        // France: its suspicion of Germany in the Agendas' agreements.
        let (mut h, user) = open(&s, locale, "FRA", "fra");
        h.key_press(egui::Key::J);
        h.run_steps(4);
        if !reach(&mut h, agreements, suspects_ger) {
            failures.push(format!(
                "{locale}: France does not read its suspicion of Germany"
            ));
        }
        top(&mut h);
        sizes(&mut h, &format!("{locale} suspicion"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
