//! The standard of 1925 in the forces tab (IA10): China, its army held to the 1925 share, the
//! line that says so and the equipment cells that show the standard; it fits from 960 × 540 to
//! 4K in both languages. Skipped without the local quality file of 1925.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/standard_case.rs"]
mod standard_case;

use bf_client::app::Transition;
use bf_client::saves;
use laplace_schelling::calendar::Date;

#[test]
fn the_standard_of_1925_reads_in_the_forces_tab() {
    if !standard_case::local(&root()) {
        return;
    }
    let env = rules_env::rules_env();
    env.set(standard_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = standard_case::china(&data);
    let mut failures = Vec::new();
    for (locale, line, cell) in [
        ("pt-BR", "Padrão de 1925:", "(padrão "),
        ("en", "Standard of 1925:", "(standard "),
    ] {
        let user =
            std::env::temp_dir().join(format!("bf-standard-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Padrão", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("CHN".into());
        std::fs::write(
            save.dir.join(saves::WORLD_FILE),
            s.save("test", "standard").unwrap(),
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
        h.run_steps(4);
        let labels: Vec<String> = nodes(&h).into_iter().map(|n| n.label).collect();
        if !labels.iter().any(|l| l.starts_with(line)) {
            failures.push(format!("{locale}: no line of the standard"));
        }
        if !labels.iter().any(|l| l.contains(cell)) {
            failures.push(format!("{locale}: no equipment cell with the standard"));
        }
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (1600.0, 900.0),
            (3840.0, 2160.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} standard");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
