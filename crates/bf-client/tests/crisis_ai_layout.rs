//! How the AI reads a crisis, on screen (IA13, FN12): the Saar, played, while Germany's demand
//! waits, Germany mobilized. The crisis in the Agendas reads the reachable force of Germany over
//! the Saar, the marks at which the AI declares and mobilizes, and that Germany's forces stand
//! mobilized. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/mobilise_case.rs"]
mod mobilise_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn open(s: &bf_sim::game::Session, locale: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-crisis-ai-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Sarre", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("SAA".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "saar").unwrap(),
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

#[test]
fn the_crisis_reads_how_the_ai_weighs_it() {
    let env = rules_env::rules_env();
    env.set(mobilise_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = mobilise_case::mobilised(&data);
    let mut failures = Vec::new();
    for (locale, line, reach, marks, mobilised) in [
        (
            "pt-BR",
            "Alemanha exige",
            "Força alcançável da Alemanha sobre",
            "e as partes que ela joga mobilizam",
            "As forças da Alemanha estão mobilizadas",
        ),
        (
            "en",
            "Germany demands",
            "Reachable force of Germany over",
            "and the parties it plays mobilize",
            "The forces of Germany are mobilized",
        ),
    ] {
        let (mut h, user) = open(&s, locale);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        match h
            .query_all(egui_kittest::kittest::by().label_contains(line))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        {
            Some(n) => n.click(),
            None => failures.push(format!("{locale}: no crisis in the Agendas")),
        }
        h.run_steps(6);
        for part in [reach, marks, mobilised] {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\""));
            }
        }
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label_contains(reach))
            .next()
        {
            n.scroll_to_me();
        }
        h.run_steps(4);
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (1600.0, 900.0),
            (3840.0, 2160.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let c = format!("{locale} crisis {w}×{hh}");
            failures.extend(check(&h, &c));
            failures.extend(no_overlapping_text(&h, &c));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
