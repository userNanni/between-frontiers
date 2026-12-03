//! IU3: the overview warns when the rival of a crisis stands mobilized and the player does not,
//! with the way to mobilize: Yugoslavia, played, under Italy's demand, Italy mobilized
//! (`common/rival_case.rs`). The click opens the forces' agenda with the mobilization asked.
//! Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/rival_case.rs"]
mod rival_case;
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
    let user = std::env::temp_dir().join(format!("bf-rival-mob-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save =
        saves::create(&user.join("saves"), "Iugoslávia", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("YUG".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "rival").unwrap(),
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
fn the_rival_mobilized_reads_in_the_overview() {
    let env = rules_env::rules_env();
    env.set(rival_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = rival_case::rival(&data);
    let mut failures = Vec::new();
    for (locale, warning, confirm) in [
        ("pt-BR", "mobilizou na crise", "Confirmar"),
        ("en", "mobilized in the crisis", "Confirm"),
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
            let c = format!("{locale} {w}×{hh} rival mobilized");
            failures.extend(check(&h, &c));
            failures.extend(no_overlapping_text(&h, &c));
        }
        h.set_size(egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        // The click opens the forces' agenda with the mobilization asked.
        let clicked = h
            .query_all(egui_kittest::kittest::by().label_contains(warning))
            .next()
            .map(|n| n.click())
            .is_some();
        h.run_steps(6);
        if !clicked || !wait(&mut h, confirm) {
            let seen: Vec<String> = nodes(&h)
                .iter()
                .filter(|n| {
                    n.label.contains("eserv")
                        || n.label.contains("orça")
                        || n.label.contains("orces")
                        || n.label.contains("obiliz")
                })
                .map(|n| n.label.clone())
                .collect();
            failures.push(format!(
                "{locale}: the click did not ask to mobilize (clicked {clicked}; {seen:?})"
            ));
        }
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
