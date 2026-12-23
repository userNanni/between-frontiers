//! The Budget's war economy line (EG1): on the rule in a new game it shows the pairs of plants
//! with their levels at the source; with a share fixed, levels converted, in conversion and going
//! back, the line shows them, fits from 960 × 540 to 4K in both languages, and its "historical
//! rule" takes it back (`SetWarEconomy`).

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/war_economy_case.rs"]
mod war_economy_case;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn open_budget(locale: &str, name: &str, s: &bf_sim::game::Session) -> (H, std::path::PathBuf) {
    let user =
        std::env::temp_dir().join(format!("bf-wareco-{name}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Guerra", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("USA".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "wareco").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    h.key_press(egui::Key::G);
    h.run_steps(4);
    (h, user)
}

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

#[test]
fn the_war_economy_line_shows_the_conversion_and_fits() {
    let env = rules_env::rules_env();
    env.set(war_economy_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let rule = war_economy_case::rule(&data);
    let conv = war_economy_case::converting(&data);
    let mut failures = Vec::new();
    for (locale, title, pair, left, share, back_rule) in [
        (
            "pt-BR",
            "Economia de guerra",
            "Fábrica de automóveis → Fábrica de blindados",
            "falta",
            "10\u{a0}%",
            "Regra histórica",
        ),
        (
            "en",
            "War economy",
            "Automobile plant → Armour plant",
            "left",
            "10%",
            "Historical rule",
        ),
    ] {
        // On the rule: the pairs with their sources, no share.
        let (h, user) = open_budget(locale, "rule", &rule);
        if !has(&h, title) {
            failures.push(format!("{locale}: no war economy line"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);

        // Fixed: the share, the months left; every size fits.
        let (mut h, user) = open_budget(locale, "fixed", &conv);
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (1600.0, 900.0),
            (3840.0, 2160.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} war economy");
            for part in [pair, left, share] {
                if !has(&h, part) {
                    failures.push(format!("{case}: no \"{part}\""));
                }
            }
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        // Back to the rule: the "rule" of the line, the first below its title, once on screen.
        h.set_size(egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        h.query_all(egui_kittest::kittest::by().label(title))
            .next()
            .expect("the line's title")
            .scroll_to_me();
        h.run_steps(4);
        let top = h
            .query_all(egui_kittest::kittest::by().label(title))
            .next()
            .and_then(|n| n.accesskit_node().bounding_box())
            .map_or(0.0, |b| b.y0);
        if let Some(node) = h
            .query_all(egui_kittest::kittest::by().label(back_rule))
            .filter(|n| {
                n.accesskit_node()
                    .bounding_box()
                    .is_some_and(|b| b.y0 >= top - 24.0)
            })
            .min_by(|a, b| {
                let y = |n: &egui_kittest::Node<'_>| {
                    n.accesskit_node().bounding_box().map_or(f64::MAX, |b| b.y0)
                };
                y(a).total_cmp(&y(b))
            })
        {
            node.click();
        } else {
            failures.push(format!("{locale}: no \"{back_rule}\" by the line"));
        }
        h.run_steps(4);
        if has(&h, war_economy_note(locale)) {
            failures.push(format!(
                "{locale}: back to the rule, the fixed note still shows"
            ));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The start of the note the line shows only with a share fixed.
fn war_economy_note(locale: &str) -> &'static str {
    if locale == "en" {
        "The fixed share holds"
    } else {
        "O fixado vale"
    }
}
