//! The grant of the citizen's status (CM3) in the Agendas: Britain's colonies by community, the
//! second step with what the grant does, and a grant waiting for January 2nd. Both languages,
//! 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/status_case.rs"]
mod status_case;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    h.query_all(egui_kittest::kittest::by().label_contains(part))
        .next()
        .is_some()
}

/// Clicks the first button whose label is `label` (or contains it, with `exact` false).
fn button(h: &mut H, label: &str, exact: bool) -> bool {
    let by = if exact {
        egui_kittest::kittest::by().label(label)
    } else {
        egui_kittest::kittest::by().label_contains(label)
    };
    let Some(n) = h
        .query_all(by)
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
    else {
        return false;
    };
    n.click();
    h.run_steps(4);
    true
}

fn open(s: &bf_sim::game::Session, locale: &str, name: &str) -> (H, std::path::PathBuf) {
    let user =
        std::env::temp_dir().join(format!("bf-status-{name}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save =
        saves::create(&user.join("saves"), "Estatuto", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("GBR".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "status").unwrap(),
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
        failures.extend(check(h, &c));
        failures.extend(no_overlapping_text(h, &c));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn the_grant_of_the_status_fits() {
    let env = rules_env::rules_env();
    env.set(status_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = status_case::colonies(&data);
    let (g, _) = status_case::granted(&data);
    let mut failures = Vec::new();
    for (locale, open_decision, grant, effect, granted) in [
        (
            "pt-BR",
            "Conceder o estatuto de cidadão…",
            "Conceder…",
            "Não há volta",
            "Concedido: vale em 2 de janeiro de 1927.",
        ),
        (
            "en",
            "Grant the citizen's status…",
            "Grant…",
            "There is no way back",
            "Granted: takes effect on January 2, 1927.",
        ),
    ] {
        let (mut h, user) = open(&s, locale, "before");
        h.key_press(egui::Key::J);
        h.run_steps(4);
        if !button(&mut h, open_decision, false) {
            failures.push(format!("{locale}: no decision in the Agendas"));
            continue;
        }
        sizes(&mut h, &format!("{locale} status"), &mut failures);
        if !button(&mut h, grant, true) {
            failures.push(format!("{locale}: no community to grant"));
            continue;
        }
        if !has(&h, effect) {
            failures.push(format!("{locale}: no second step"));
        }
        sizes(&mut h, &format!("{locale} status confirm"), &mut failures);
        let _ = std::fs::remove_dir_all(&user);

        let (mut h, user) = open(&g, locale, "after");
        h.key_press(egui::Key::J);
        h.run_steps(4);
        if !button(&mut h, open_decision, false) {
            failures.push(format!("{locale}: no decision after the grant"));
            continue;
        }
        if !has(&h, granted) {
            failures.push(format!("{locale}: the grant waiting does not show"));
        }
        sizes(&mut h, &format!("{locale} status granted"), &mut failures);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
