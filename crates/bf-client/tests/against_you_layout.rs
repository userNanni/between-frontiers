//! What another country has against the player's (H5, H6): the overview warns of the popular
//! pressure for war that began, its click opens the Agendas on the historical track, and the
//! agenda and the pressure read in the panel of the country that has them, in the player's and in
//! the draft of a demand. China against Japan (`common/against_case.rs`), both languages.
#![cfg(unix)]

mod common;
use common::layout::*;
#[path = "common/against_case.rs"]
mod against_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use against_case::select;
use bf_client::app::Transition;
use bf_client::screens::{Screen, journal::CRISIS_DEMAND};
use egui_kittest::kittest::{Queryable, by};

type H = egui_kittest::Harness<'static, bf_client::App>;

/// Scrolls to the last text with `part`, until it shows inside the screen.
fn reach(h: &mut H, part: &str) -> bool {
    until(h, |h| {
        if let Some(n) = h.query_all(by().label_contains(part)).last() {
            n.scroll_to_me();
            return true;
        }
        false
    })
}

fn read(h: &mut H, case: &str, parts: &[&str], failures: &mut Vec<String>) {
    for part in parts {
        if !reach(h, part) {
            failures.push(format!("{case}: no \"{part}\""));
        }
    }
    for (w, hh) in [
        (960.0, 540.0),
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (3840.0, 2160.0),
    ] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let case = format!("{case} {w}×{hh}");
        failures.extend(check(h, &case));
        failures.extend(no_overlapping_text(h, &case));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn what_stands_against_the_player_reads() {
    let env = rules_env::rules_env();
    env.set(against_case::RULES);
    let tmp = std::env::temp_dir().join(format!("bf-against-{}", std::process::id()));
    let game = against_case::Game::new(tmp.join("root"));
    let s = game.session();
    let mut failures = Vec::new();
    for (locale, warning, track, theirs, ours, draft, clause) in [
        (
            "pt-BR",
            "Pressão por guerra: Japão",
            "Trilho histórico",
            [
                "AGENDA HISTÓRICA",
                "Esfera continental",
                "Contra você: + 20",
                "O povo deste país cobra guerra contra você: +",
                "Ver nas Agendas",
            ],
            [
                "O QUE CORRE CONTRA VOCÊ",
                "Japão, Esfera continental: + 20",
                "Japão, pressão popular por guerra: +",
            ],
            "O povo deste país cobra guerra contra você: +",
            "O país inteiro (anexação)",
        ),
        (
            "en",
            "Pressure for war: Japan",
            "Historical track",
            [
                "HISTORICAL AGENDA",
                "Continental sphere",
                "Against you: + 20",
                "This country's people demand war against you: +",
                "See in the Agendas",
            ],
            [
                "WHAT STANDS AGAINST YOU",
                "Japan, Continental sphere: + 20",
                "Japan, popular pressure for war: +",
            ],
            "This country's people demand war against you: +",
            "The whole country (annexation)",
        ),
    ] {
        let user = tmp.join(locale);
        let mut h = game.app(&user, locale, egui::vec2(1600.0, 900.0), false);
        h.run_steps(4);
        let save = game.save(&user, &s);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        h.run_steps(4);
        assert!(until(&mut h, |h| h.state().shared.world.is_some()));

        read(
            &mut h,
            &format!("{locale} overview"),
            &[warning],
            &mut failures,
        );
        // The click opens the Agendas with the track's title in view.
        h.query_all(by().label_contains(warning))
            .next()
            .expect("the warning")
            .click();
        h.run_steps(4);
        if !until(&mut h, |h| {
            nodes(h).iter().any(|n| n.label == track && !n.scrolled)
        }) {
            failures.push(format!("{locale}: the click does not show \"{track}\""));
        }
        h.key_press(egui::Key::Escape);
        h.run_steps(4);

        select(&mut h, "JAP");
        read(&mut h, &format!("{locale} Japan"), &theirs, &mut failures);
        select(&mut h, "CHN");
        read(&mut h, &format!("{locale} China"), &ours, &mut failures);

        // The draft of a demand of Japan, with no country selected on the map.
        if let Screen::Game(g) = &mut h.state_mut().screen {
            g.select(None);
            let w = g.journal_window_mut();
            w.picked = Some(CRISIS_DEMAND.into());
            w.crisis_demand.chosen = Some("JAP".into());
        }
        h.run_steps(4);
        // The pressure before the clauses, which hold a long list of states.
        let all = nodes(&h);
        let top = |part: &str| {
            let n = all.iter().find(|n| n.label.contains(part));
            n.map(|n| n.rect.top())
        };
        match (top(draft), top(clause)) {
            (Some(a), Some(b)) if a < b => {}
            places => failures.push(format!("{locale}: pressure and clauses at {places:?}")),
        }
        read(&mut h, &format!("{locale} draft"), &[draft], &mut failures);
        drop(h);
    }
    drop(game);
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
