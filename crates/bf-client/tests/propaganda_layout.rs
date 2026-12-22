//! The Budget's propaganda line (MD4): without the media's effects it says it would do nothing
//! and stays off; with them and a share fixed, the line shows it and fits from 960 × 540 to 4K in
//! both languages, and its "historical rule" takes it back (`SetPropaganda`).

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
use rules_env::rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

fn campaign(user: &std::path::Path, tag: &str, fixed: Option<u16>) -> saves::Save {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let rules = data.rules();
    let mut s =
        bf_sim::game::Session::new(data.new_world(), 7, Date::new(1925, 1, 1), 1, Some(rules));
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: tag.into() });
    if fixed.is_some() {
        s.submit(bf_sim::game::GameCommand::SetPropaganda {
            tag: tag.into(),
            per_million_gdp: fixed,
        });
    }
    while s.clock().date < Date::new(1925, 2, 3) {
        s.sim.step();
    }
    let mut save =
        saves::create(&user.join("saves"), "Propaganda", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some(tag.into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "propaganda").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    save
}

fn open_budget(
    locale: &str,
    user: &std::path::Path,
    save: saves::Save,
) -> egui_kittest::Harness<'static, bf_client::App> {
    let mut h = app(user.to_path_buf(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    h.key_press(egui::Key::G);
    h.run_steps(4);
    h
}

#[test]
fn the_propaganda_line_says_when_it_acts_and_fits() {
    let env = rules_env();
    let mut failures = Vec::new();
    for (locale, off, rule) in [
        ("pt-BR", "Nesta partida a mídia não age", "Regra histórica"),
        ("en", "In this game the media do not act", "Historical rule"),
    ] {
        // Without the media: the line says why and stays off.
        env.set("");
        let user =
            std::env::temp_dir().join(format!("bf-prop-off-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let save = campaign(&user, "GER", None);
        let h = open_budget(locale, &user, save);
        if !nodes(&h).iter().any(|n| n.label.starts_with(off)) {
            failures.push(format!("{locale}: no note that the media do not act"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);

        // With them, 3 per mille fixed: the stepper shows the share; the tab fits.
        env.set("media,media_effects");
        let user = std::env::temp_dir().join(format!("bf-prop-on-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let save = campaign(&user, "GER", Some(3000));
        let mut h = open_budget(locale, &user, save);
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (1600.0, 900.0),
            (3840.0, 2160.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} propaganda");
            if !nodes(&h).iter().any(|n| n.label.contains('‰')) {
                failures.push(format!("{case}: the fixed share is not shown"));
            }
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        // Back to the rule: the line's "rule" (the last of the tab), once on screen.
        h.set_size(egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let in_sight = |h: &egui_kittest::Harness<'static, bf_client::App>| {
            nodes(h)
                .iter()
                .rfind(|n| n.label == rule)
                .is_some_and(|n| !n.scrolled)
        };
        for _ in 0..12 {
            if in_sight(&h) {
                break;
            }
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        if !in_sight(&h) {
            failures.push(format!("{locale}: the line's rule never comes into view"));
        }
        let n = h.query_all(egui_kittest::kittest::by().label(rule)).count();
        if let Some(node) = h
            .query_all(egui_kittest::kittest::by().label(rule))
            .nth(n.saturating_sub(1))
        {
            node.click();
        }
        h.run_steps(4);
        if nodes(&h).iter().any(|n| n.label.contains('‰')) {
            failures.push(format!("{locale}: back to the rule, the share still shows"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
