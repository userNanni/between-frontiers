//! Prints of the treaty caps by type (AL1–AL6): Germany in 1925 under Versailles (no tanks), an
//! order of tanks cut to the cap and the second step of passing it; then the Agendas' agreements
//! with the denunciation of the arms limits asked.
//! `cargo test -p bf-client --release --test shots_arms -- --ignored`; images in
//! `target/screenshots/arms/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn arms_caps() {
    let env = rules_env::rules_env();
    env.set("arms_by_type,arms_secret");
    let user = std::env::temp_dir().join(format!("bf-shots-arms-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    // The switches of `data/rules.ron` with the caps by type (`BF_RULES`, read by the load).
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    assert!(data.switches.arms_by_type && data.switches.forces);
    let mut s = bf_sim::game::Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(data.rules()),
    );
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "GER".into() });
    while s.clock().date < Date::new(1925, 3, 1) {
        s.sim.step();
    }
    for (locale, size, name, armour, pass, agreements, denounce) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Caças",
            "Passar do teto…",
            "Acordos do país",
            "Denunciar os limites de armas…",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Fighters",
            "Pass the cap…",
            "The country's agreements",
            "Denounce the arms limits…",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Armas", "GER");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        // The forces tab, an order of tanks.
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(4);
        for _ in 0..6 {
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        click_containing(&mut h, armour);
        for _ in 0..2 {
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        shot(&mut h, "arms", &format!("240-arms-order-{name}"));
        click_containing(&mut h, pass);
        for _ in 0..2 {
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        shot(&mut h, "arms", &format!("241-arms-pass-{name}"));
        // Back, then the secret's second step (AL5).
        let (keep, secret) = if locale == "en" {
            ("Keep", "Pass it in secret…")
        } else {
            ("Manter", "Passar em segredo…")
        };
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label(keep))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        {
            n.click();
        }
        h.run_steps(4);
        click_containing(&mut h, secret);
        for _ in 0..2 {
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        shot(&mut h, "arms", &format!("245-arms-secret-ask-{name}"));
        // The Agendas: the agreements, the denunciation of the arms limits asked.
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        // The agreements' button, once on screen: the screen's title is the same words alone.
        for _ in 0..10 {
            click_containing(&mut h, agreements);
            if h.query_all(egui_kittest::kittest::by().label(agreements))
                .next()
                .is_some()
            {
                break;
            }
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        // Down until a click on it opens its second step (a click reaches only what is on
        // screen).
        let sure = if locale == "en" {
            "Denounce the limits"
        } else {
            "Denunciar os limites"
        };
        let mut found = false;
        for _ in 0..16 {
            click_containing(&mut h, denounce);
            if h.query_all(egui_kittest::kittest::by().label(sure))
                .next()
                .is_some()
            {
                found = true;
                break;
            }
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        if !found {
            shot(&mut h, "arms", &format!("242-arms-denounce-missing-{name}"));
        }
        assert!(
            found,
            "{locale}: no denunciation of the arms limits on screen"
        );
        shot(&mut h, "arms", &format!("242-arms-denounce-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}

#[path = "common/arms_secret_case.rs"]
mod arms_secret_case;

/// Secret rearmament (AL5, AL8, AL9): Germany with five fighters above the ban hidden since
/// January, in April 1925 (the order's secret reading); then France's suspicion of Germany in
/// the Agendas' agreements.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn arms_secret() {
    let env = rules_env::rules_env();
    env.set(arms_secret_case::RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-secret-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = arms_secret_case::hidden(&data);
    for (locale, size, name, fighters, state, agreements, suspects) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Caças",
            "Em segredo: indício de",
            "Acordos do país",
            "O país desconfia",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Fighters",
            "In secret: evidence at",
            "The country's agreements",
            "The country suspects",
        ),
    ] {
        let reach =
            |h: &mut egui_kittest::Harness<'static, bf_client::App>, part: &str, then: &str| {
                for _ in 0..16 {
                    // A button first (the forces' table also names the type); else any label.
                    let button = h
                        .query_all(egui_kittest::kittest::by().label(part))
                        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                        .map(|n| n.click())
                        .is_some();
                    if button {
                        h.run_steps(4);
                    } else {
                        click_containing(h, part);
                    }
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
            };
        let home = user.join(format!("{name}-ger"));
        let save = write_campaign(&home, &s, "Segredo", "GER");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(4);
        assert!(
            reach(&mut h, fighters, state),
            "{locale}: no secret's reading"
        );
        for _ in 0..2 {
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        shot(&mut h, "arms", &format!("243-arms-secret-{name}"));

        let home = user.join(format!("{name}-fra"));
        let save = write_campaign(&home, &s, "Segredo", "FRA");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        assert!(
            reach(&mut h, agreements, suspects),
            "{locale}: no suspicion"
        );
        shot(&mut h, "arms", &format!("244-arms-suspicion-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
