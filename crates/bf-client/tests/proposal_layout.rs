//! FN15: the overview warns of a proposal waiting for the player's answer at the table, with the
//! way to it: Poland, played, with Germany's proposal (`common/proposal_case.rs`). The click opens
//! the proposal in the journal. Without the switch `ai_agreements`, no warning. Both languages,
//! 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/proposal_case.rs"]
mod proposal_case;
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

fn open(s: &bf_sim::game::Session, locale: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-proposal-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Polônia", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("POL".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "proposal").unwrap(),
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

/// Runs frames until `part` shows; true when it did.
fn wait(h: &mut H, part: &str) -> bool {
    for _ in 0..400 {
        if has(h, part) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    false
}

#[test]
fn the_proposal_reads_in_the_overview() {
    let env = rules_env::rules_env();
    env.set(proposal_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = proposal_case::asked(&data);
    let mut failures = Vec::new();
    for (locale, warning, confirm, mutual) in [
        ("pt-BR", "A Alemanha propõe", "Recusar", "Recíproca"),
        ("en", "Germany proposes", "Refuse", "Mutual:"),
    ] {
        let (mut h, user) = open(&s, locale);
        if !wait(&mut h, warning) {
            failures.push(format!("{locale}: no warning \"{warning}\""));
        }
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (1600.0, 900.0),
            (3840.0, 2160.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let c = format!("{locale} {w}×{hh} proposal");
            failures.extend(check(&h, &c));
            failures.extend(no_overlapping_text(&h, &c));
        }
        h.set_size(egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        // The click opens the proposal in the journal.
        let clicked = h
            .query_all(egui_kittest::kittest::by().label_contains(warning))
            .next()
            .map(|n| n.click())
            .is_some();
        h.run_steps(6);
        if !clicked || !wait(&mut h, confirm) {
            let seen: Vec<String> = nodes(&h)
                .iter()
                .filter(|n| n.label.contains("ropo"))
                .map(|n| n.label.clone())
                .collect();
            failures.push(format!(
                "{locale}: the click did not open the proposal (clicked {clicked}; {seen:?})"
            ));
        }
        // The non-aggression binds both: it reads in both columns, and no "1 years".
        let both = nodes(&h)
            .iter()
            .filter(|n| n.label.contains(mutual))
            .count();
        if both != 2 {
            failures.push(format!("{locale}: a mutual clause in {both} columns"));
        }
        // Whole labels: the bar on top reads "47.1 years".
        if nodes(&h)
            .iter()
            .any(|n| n.label == "1 years" || n.label == "1 anos")
        {
            failures.push(format!("{locale}: one year in the plural"));
        }
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Without the switch, no warning of the proposal (none is made).
#[test]
fn without_the_switch_no_warning() {
    let env = rules_env::rules_env();
    env.set("war,crisis,forces,negotiation,ai_alliance");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut s = bf_sim::game::Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(data.rules()),
    );
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "POL".into() });
    s.sim.run_until(Date::new(1925, 1, 15));
    let (mut h, user) = open(&s, "pt-BR");
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    assert!(has(&h, "Acompanhamento"));
    assert!(!has(&h, "Alemanha propõe"));
    let _ = std::fs::remove_dir_all(&user);
}
