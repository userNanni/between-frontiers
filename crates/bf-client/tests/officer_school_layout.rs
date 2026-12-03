//! The staff school in the forces tab (FN6): France, played, funds its school with 4 % of the
//! military budget; the tab reads the lever, the cost a week and the pace of the class. Both
//! languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/school_case.rs"]
mod school_case;

use bf_client::app::Transition;
use bf_client::saves;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

#[test]
fn the_forces_tab_reads_the_school() {
    let env = rules_env::rules_env();
    env.set(school_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = school_case::funded(&data);
    let mut failures = Vec::new();
    for (locale, title, pace) in [
        (
            "pt-BR",
            "Escola de estado-maior",
            "a turma do ano sai 2,0× mais depressa",
        ),
        (
            "en",
            "Staff school",
            "the year's class comes out 2.0× as fast",
        ),
    ] {
        let user = std::env::temp_dir().join(format!("bf-school-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Escola", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("FRA".into());
        std::fs::write(
            save.dir.join(saves::WORLD_FILE),
            s.save("test", "school").unwrap(),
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
        h.key_press(egui::Key::T);
        h.run_steps(6);
        for part in [title, pace] {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\""));
            }
        }
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (1600.0, 900.0),
            (3840.0, 2160.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let c = format!("{locale} school {w}×{hh}");
            failures.extend(check(&h, &c));
            failures.extend(no_overlapping_text(&h, &c));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
