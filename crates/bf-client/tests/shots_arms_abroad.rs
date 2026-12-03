//! Prints of arms made abroad (AL10): Germany with five fighters above the ban hidden on Soviet
//! territory since January, under a military cooperation clause, in March 1925 (the order's
//! choice of the place, with the evidence a month at home and abroad); then the negotiation
//! table with the Soviet Union, the clause in the picker and on the table.
//! `cargo test -p bf-client --release --test shots_arms_abroad -- --ignored`; images in
//! `target/screenshots/arms/`.

#[path = "common/arms_abroad_case.rs"]
mod arms_abroad_case;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use bf_client::screens::Screen;
use egui_kittest::kittest::{NodeT, Queryable};
use shots::*;

fn press(h: &mut egui_kittest::Harness<'static, bf_client::App>, text: &str, nth: usize) {
    let query = || {
        egui_kittest::kittest::by()
            .label(text)
            .role(egui::accesskit::Role::Button)
    };
    h.query_all(query())
        .nth(nth)
        .unwrap_or_else(|| panic!("button {text}"))
        .scroll_to_me();
    h.run_steps(4);
    h.query_all(query()).nth(nth).unwrap().click();
    h.run_steps(6);
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn arms_abroad() {
    let env = rules_env::rules_env();
    env.set(arms_abroad_case::RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-abroad-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = arms_abroad_case::abroad(&data, true);
    for (locale, size, name, fighters, place, propose, add, clause) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Caças",
            "Em casa:",
            "Propor acordo",
            "Acrescentar cláusula…",
            "Cooperação militar",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Fighters",
            "At home:",
            "Propose an agreement",
            "Add a clause…",
            "Military cooperation",
        ),
    ] {
        let home = user.join(format!("{name}-order"));
        let save = write_campaign(&home, &s, "Lipetsk", "GER");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(4);
        let mut found = false;
        for _ in 0..16 {
            let b = h
                .query_all(egui_kittest::kittest::by().label(fighters))
                .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                .map(|n| n.click())
                .is_some();
            h.run_steps(4);
            if b && h
                .query_all(egui_kittest::kittest::by().label_contains(place))
                .next()
                .is_some()
            {
                found = true;
                break;
            }
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        assert!(found, "{locale}: no choice of the place");
        h.query_all(egui_kittest::kittest::by().label_contains(place))
            .next()
            .unwrap()
            .scroll_to_me();
        h.run_steps(4);
        shot(&mut h, "arms", &format!("390-arms-abroad-{name}"));

        let home = user.join(format!("{name}-table"));
        let save = write_campaign(&home, &s, "Rapallo", "GER");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        let started = std::time::Instant::now();
        while h.state().shared.world.is_none() && started.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        let sov = h
            .state()
            .shared
            .world
            .as_ref()
            .and_then(|w| w.countries.iter().position(|c| c.tag() == "SOV"));
        h.key_press(egui::Key::J);
        h.run_steps(6);
        if let Screen::Game(g) = &mut h.state_mut().screen {
            g.select(sov);
        }
        h.query_all(egui_kittest::kittest::by().label_contains(propose))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .expect("the table")
            .click();
        h.run_steps(6);
        press(&mut h, add, 1);
        h.query_all(egui_kittest::kittest::by().label(clause))
            .next()
            .expect("the clause in the picker")
            .scroll_to_me();
        h.run_steps(4);
        shot(
            &mut h,
            "arms",
            &format!("391-arms-cooperation-picker-{name}"),
        );
        press(&mut h, clause, 0);
        h.run_steps(4);
        shot(
            &mut h,
            "arms",
            &format!("392-arms-cooperation-table-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// AL11 (`commission_territory`): the same order, the breach on Soviet territory out of the
/// commission's sight. Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn commission_blind() {
    let env = rules_env::rules_env();
    env.set(&format!("{},commission_territory", arms_abroad_case::RULES));
    let user = std::env::temp_dir().join(format!("bf-shots-commission-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = arms_abroad_case::abroad(&data, true);
    for (locale, size, name, fighters, line) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Caças",
            "a quebra guardada fora escapa dela",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Fighters",
            "the breach kept abroad escapes it",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Lipetsk", "GER");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(4);
        let mut found = false;
        for _ in 0..16 {
            let b = h
                .query_all(egui_kittest::kittest::by().label(fighters))
                .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                .map(|n| n.click())
                .is_some();
            h.run_steps(4);
            if b && h
                .query_all(egui_kittest::kittest::by().label_contains(line))
                .next()
                .is_some()
            {
                found = true;
                break;
            }
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        assert!(found, "{locale}: no line of the commission");
        h.query_all(egui_kittest::kittest::by().label_contains(line))
            .next()
            .unwrap()
            .scroll_to_me();
        h.run_steps(4);
        shot(&mut h, "arms", &format!("393-commission-blind-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
