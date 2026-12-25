//! Prints of what stands against the player (H5, H6): China in February 1925, Japan's agenda and
//! its people's pressure for war (`common/against_case.rs`), in the overview with Japan's panel,
//! in China's own panel, in the Agendas and in the draft of a demand.
//! `cargo test -p bf-client --test shots_against_you -- --ignored`; images in
//! `target/screenshots/against_you/`.
#![cfg(unix)]

#[path = "common/against_case.rs"]
mod against_case;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use against_case::select;
use bf_client::screens::{Screen, journal::CRISIS_DEMAND};
use egui_kittest::kittest::{Queryable, by};
use shots::{open, shot};

const THEME: &str = "against_you";
type H = egui_kittest::Harness<'static, bf_client::App>;

fn settle(h: &mut H) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Scrolls to the last text with `part`, when there is one.
fn to(h: &mut H, part: &str) {
    if let Some(n) = h.query_all(by().label_contains(part)).last() {
        n.scroll_to_me();
    }
    settle(h);
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn against_you() {
    let env = rules_env::rules_env();
    env.set(against_case::RULES);
    let tmp = std::env::temp_dir().join(format!("bf-shots-against-{}", std::process::id()));
    let game = against_case::Game::new(tmp.join("root"));
    let s = game.session();
    for (locale, link, warning, draft) in [
        (
            "pt-BR",
            "Ver nas Agendas",
            "Pressão por guerra",
            "O povo deste país cobra guerra",
        ),
        (
            "en",
            "See in the Agendas",
            "Pressure for war",
            "country's people demand war",
        ),
    ] {
        for (width, size) in [
            (960, egui::vec2(960.0, 540.0)),
            (1280, egui::vec2(1280.0, 720.0)),
            (1920, egui::vec2(1920.0, 1080.0)),
        ] {
            let tag = format!("{locale}-{width}");
            let user = tmp.join(&tag);
            let mut h = game.app(&user, locale, size, true);
            h.set_render_cursor(false);
            let save = game.save(&user, &s);
            open(&mut h, save);
            settle(&mut h);
            for (n, country) in [("1-japan", "JAP"), ("2-china", "CHN")] {
                select(&mut h, country);
                to(&mut h, link);
                shot(&mut h, THEME, &format!("{n}-{tag}"));
            }
            if let Some(n) = h.query_all(by().label_contains(warning)).next() {
                n.click();
            } else {
                h.key_press(egui::Key::J);
            }
            settle(&mut h);
            shot(&mut h, THEME, &format!("3-agendas-{tag}"));
            if let Screen::Game(g) = &mut h.state_mut().screen {
                g.select(None);
                let w = g.journal_window_mut();
                w.picked = Some(CRISIS_DEMAND.into());
                w.crisis_demand.chosen = Some("JAP".into());
            }
            settle(&mut h);
            to(&mut h, draft);
            shot(&mut h, THEME, &format!("4-demand-{tag}"));
        }
    }
    drop(game);
    let _ = std::fs::remove_dir_all(&tmp);
}
