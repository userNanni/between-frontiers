//! The new campaign's form says which starting rule is in force and what it promises, with the
//! other rules folded, and fits the screens in both languages.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use egui_kittest::kittest::Queryable;

#[test]
fn the_new_campaign_shows_the_starting_rule() {
    let env = rules_env::rules_env();
    let mut failures = Vec::new();
    for (rules, locale, texts, fold) in [
        (
            "",
            "pt-BR",
            ["sem pressão histórica", "sem promessa de resultado"],
            "Avançado: ",
        ),
        (
            "",
            "en",
            ["no historical pressure", "no promise of a historical"],
            "Advanced: ",
        ),
        (
            "historical_pressure",
            "pt-BR",
            ["pressão histórica", "tende a seguir a história"],
            "Avançado: ",
        ),
        (
            "historical_pressure",
            "en",
            ["historical pressure", "tends to follow history"],
            "Advanced: ",
        ),
    ] {
        env.set(rules);
        let user = std::env::temp_dir().join(format!(
            "bf-new-campaign-{rules}-{locale}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&user);
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Saves, &ctx);
        h.run_steps(4);
        let has = |h: &egui_kittest::Harness<'_, bf_client::App>, t: &str| {
            nodes(h).iter().any(|n| n.label.contains(t))
        };
        for t in texts {
            if !has(&h, t) {
                failures.push(format!("{locale} {rules:?}: no {t:?}"));
            }
        }
        // The switches stay out of sight until asked for.
        if has(&h, "casus_belli") {
            failures.push(format!("{locale} {rules:?}: the switches are not folded"));
        }
        for click in [false, true] {
            match h
                .query_all(egui_kittest::kittest::by().label_contains(fold))
                .next()
            {
                Some(n) if click => n.click(),
                Some(n) => n.scroll_to_me(),
                None => failures.push(format!("{locale} {rules:?}: no {fold:?}")),
            }
            h.run_steps(4);
        }
        if !rules.is_empty() && !has(&h, "casus_belli") {
            failures.push(format!("{locale} {rules:?}: the switches do not open"));
        }
        for (w, hh) in [(960.0, 540.0), (1280.0, 720.0), (1920.0, 1080.0)] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {rules:?} {w}×{hh} new campaign");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
