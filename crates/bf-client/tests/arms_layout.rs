//! The treaty caps by type (AL1–AL6) on screen: Germany in 1925 under Versailles, an order of
//! fighters cut to the ban with the second step of passing it open, and the Agendas' agreements
//! with the denunciation of the arms limits asked; both fit from 960 × 540 to 4K in both
//! languages.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

const SIZES_CHECKED: [(f32, f32); 4] = [
    (960.0, 540.0),
    (1280.0, 720.0),
    (1600.0, 900.0),
    (3840.0, 2160.0),
];

fn click(h: &mut egui_kittest::Harness<'static, bf_client::App>, part: &str) -> bool {
    let found = match h
        .query_all(egui_kittest::kittest::by().label_contains(part))
        .next()
    {
        Some(n) => {
            n.click();
            true
        }
        None => false,
    };
    h.run_steps(4);
    found
}

/// Pages down until a click on `part` makes `then` appear; true when it did.
fn reach(h: &mut egui_kittest::Harness<'static, bf_client::App>, part: &str, then: &str) -> bool {
    for _ in 0..16 {
        click(h, part);
        if h.query_all(egui_kittest::kittest::by().label_contains(then))
            .next()
            .is_some()
        {
            return true;
        }
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
        h.run_steps(2);
    }
    false
}

/// Pages back to the top: what scrolled above the window is not on screen.
fn top(h: &mut egui_kittest::Harness<'static, bf_client::App>) {
    for _ in 0..20 {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageUp);
        h.run_steps(2);
    }
}

#[test]
fn the_arms_caps_fit() {
    let env = rules_env::rules_env();
    env.set("arms_by_type");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut s = bf_sim::game::Session::new(
        data.new_world(),
        7,
        Date::new(1925, 1, 1),
        1,
        Some(data.rules()),
    );
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "GER".into() });
    while s.clock().date < Date::new(1925, 2, 3) {
        s.sim.step();
    }
    let mut failures = Vec::new();
    for (locale, fighters, cut, pass, sure_pass, agreements, denounce, sure) in [
        (
            "pt-BR",
            "Caças",
            "A encomenda será cortada no teto",
            "Passar do teto…",
            "Passar do teto",
            "Acordos do país",
            "Denunciar os limites de armas…",
            "Denunciar os limites",
        ),
        (
            "en",
            "Fighters",
            "The order will be cut to the cap",
            "Pass the cap…",
            "Pass the cap",
            "The country's agreements",
            "Denounce the arms limits…",
            "Denounce the limits",
        ),
    ] {
        let user = std::env::temp_dir().join(format!("bf-arms-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Armas", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("GER".into());
        std::fs::write(
            save.dir.join(saves::WORLD_FILE),
            s.save("test", "arms").unwrap(),
        )
        .unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        h.run_steps(4);

        // The order of fighters: cut to the ban; the second step of passing it.
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(4);
        if !reach(&mut h, fighters, cut) {
            failures.push(format!("{locale}: no cut of the order to the cap"));
        }
        if !reach(&mut h, pass, sure_pass) {
            failures.push(format!("{locale}: no second step of passing the cap"));
        }
        top(&mut h);
        for (w, hh) in SIZES_CHECKED {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} arms order");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        h.set_size(egui::vec2(1600.0, 900.0));
        h.run_steps(4);

        // The Agendas: the agreements, the denunciation of the arms limits asked.
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        for _ in 0..10 {
            click(&mut h, agreements);
            if h.query_all(egui_kittest::kittest::by().label(agreements))
                .next()
                .is_some()
            {
                break;
            }
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        if !reach(&mut h, denounce, sure) {
            failures.push(format!(
                "{locale}: no second step of denouncing the arms limits"
            ));
        }
        top(&mut h);
        for (w, hh) in SIZES_CHECKED {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} arms denounce");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
