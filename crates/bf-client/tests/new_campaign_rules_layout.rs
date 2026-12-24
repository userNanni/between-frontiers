//! The new campaign's form offers the starting rule, begins on the one of the game's files and
//! says what it promises, with the other rules folded; the saved campaign's panel says the rule
//! it started with. Both fit the screens in both languages.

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
            ["Sem pressão histórica", "sem promessa de resultado"],
            "Avançado: ",
        ),
        (
            "",
            "en",
            ["No historical pressure", "no promise of a historical"],
            "Advanced: ",
        ),
        (
            "historical_pressure",
            "pt-BR",
            ["Pressão histórica", "tende a seguir a história"],
            "Avançado: ",
        ),
        (
            "historical_pressure",
            "en",
            ["Historical pressure", "tends to follow history"],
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

/// The choice changes what the form promises and names the parts the files keep on; the saved
/// campaign's panel says its rule, and an old one the files'.
#[test]
fn the_choice_and_the_saved_rule_read_and_fit() {
    use bf_client::saves;
    use egui_kittest::kittest::NodeT;
    let env = rules_env::rules_env();
    // The rule on and, on its own, the characters: chosen off, these stay.
    env.set("historical_pressure,characters");
    let mut failures = Vec::new();
    for (locale, off, kept, panel) in [
        (
            "pt-BR",
            "Sem pressão histórica",
            "ligados só: personagens",
            [
                "regra dos arquivos do jogo",
                "sem pressão histórica",
                "pressão histórica",
            ],
        ),
        (
            "en",
            "No historical pressure",
            "only these are on: characters",
            [
                "the game files' rule",
                "no historical pressure",
                "historical pressure",
            ],
        ),
    ] {
        let user = std::env::temp_dir().join(format!("bf-choice-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Saves, &ctx);
        h.run_steps(4);
        h.query_all(egui_kittest::kittest::by().label_contains(off))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::RadioButton)
            .expect("the option")
            .click();
        h.run_steps(4);
        if !nodes(&h).iter().any(|n| n.label.contains(kept)) {
            failures.push(format!("{locale}: no {kept:?}"));
        }
        fits(&mut h, &format!("{locale} chosen off"), &mut failures);

        for (rule, text) in [None, Some(false), Some(true)].into_iter().zip(panel) {
            let dir = user.join("saves");
            let _ = std::fs::remove_dir_all(&dir);
            let start = laplace_schelling::calendar::Date::new(1925, 1, 1);
            saves::create_with(&dir, "Regra", 7, start, rule).unwrap();
            h.state_mut().apply(Transition::Saves, &ctx);
            h.run_steps(4);
            if !nodes(&h).iter().any(|n| n.label == text) {
                failures.push(format!("{locale} {rule:?}: no {text:?}"));
            }
            fits(&mut h, &format!("{locale} {rule:?} panel"), &mut failures);
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn fits(h: &mut egui_kittest::Harness<'_, bf_client::App>, case: &str, failures: &mut Vec<String>) {
    for (w, hh) in [(1280.0, 720.0), (1920.0, 1080.0)] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let case = format!("{case} {w}×{hh}");
        failures.extend(check(h, &case));
        failures.extend(no_overlapping_text(h, &case));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}
