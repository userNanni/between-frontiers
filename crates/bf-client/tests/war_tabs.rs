//! The war window with the fronts drawn (switch `fronts`), the Soviet Union at war with Poland and
//! its allies: the posture is given in the "Frentes" tab only, for all the fronts against an enemy
//! or for one; the "Guerra" tab shows it and leads there. Both fit from 960 × 540 to 4K, in both
//! languages.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
use rules_env::rules_env;
#[path = "common/war_case.rs"]
mod war_case;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

const RULES: &str = "forces,crisis,war,fronts";

type App = egui_kittest::Harness<'static, bf_client::App>;

fn count(h: &App, label: &str) -> usize {
    h.query_all(egui_kittest::kittest::by().label(label))
        .count()
}

fn click(h: &mut App, label: &str, nth: usize) {
    let found = |h: &App, scroll: bool| {
        let n = h
            .query_all(egui_kittest::kittest::by().label(label))
            .nth(nth)
            .unwrap_or_else(|| panic!("no {label}"));
        if scroll {
            n.scroll_to_me();
        } else {
            n.click();
        }
    };
    // A click reaches only what is in sight.
    found(h, true);
    h.run_steps(6);
    found(h, false);
    h.run_steps(4);
}

/// Steps until the simulation's thread has answered, or gives up.
fn until(h: &mut App, ok: impl Fn(&App) -> bool) -> bool {
    for _ in 0..200 {
        if ok(h) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    false
}

#[test]
fn the_posture_is_given_in_the_fronts_tab_and_read_in_the_war_tab() {
    let env = rules_env();
    env.set(RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let s = war_case::at_war(&data);
    let date = s.clock().date;
    let world = s.save("test", "war tabs").unwrap();
    let mut failures = Vec::new();
    for (locale, against, link, orders, general, hold, attack, attacking, war_tab) in [
        (
            "pt-BR",
            "contra a Polônia",
            "Mudar em Frentes",
            "Postura contra cada inimigo",
            "Ordem geral",
            "Segurar",
            "Atacar",
            "Atacando",
            "Guerra",
        ),
        (
            "en",
            "against Poland",
            "Change in Fronts",
            "Posture against each enemy",
            "General order",
            "Hold",
            "Attack",
            "Attacking",
            "War",
        ),
    ] {
        let user =
            std::env::temp_dir().join(format!("bf-war-tabs-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Tabs", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("SOV".into());
        save.meta.date = date;
        std::fs::write(save.dir.join(saves::WORLD_FILE), &world).unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 1400.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        h.run_steps(4);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        assert!(until(&mut h, |h| count(h, link) > 0), "{locale}: no {link}");
        if !nodes(&h).iter().any(|n| n.label.contains(against)) {
            failures.push(format!("{locale}: the title lacks \"{against}\""));
        }
        if count(&h, attack) > 0 {
            failures.push(format!("{locale}: the war tab still gives the posture"));
        }
        let enemies = count(&h, link);
        sizes(&mut h, &format!("{locale} war"), &mut failures);

        click(&mut h, link, 0);
        if count(&h, orders) == 0 {
            failures.push(format!("{locale}: the link does not lead to the fronts"));
        }
        // One order for each enemy, and one for each front.
        if count(&h, attack) <= enemies {
            failures.push(format!(
                "{locale}: {} orders for {enemies} enemies and their fronts",
                count(&h, attack)
            ));
        }
        sizes(&mut h, &format!("{locale} fronts"), &mut failures);

        // The last front ordered apart from the general order against its enemy says so there: one
        // of the two postures always differs from it.
        let apart = |h: &App| nodes(h).iter().any(|n| n.label.contains(general));
        let mut said = false;
        for label in [attack, hold] {
            let last = count(&h, label) - 1;
            click(&mut h, label, last);
            if !until(&mut h, apart) {
                continue;
            }
            said = true;
            // The general order keeps its mark, and a click on it takes the front back.
            let marked = if label == attack { hold } else { attack };
            for enemy in 0..enemies {
                click(&mut h, marked, enemy);
            }
            if !until(&mut h, |h| !apart(h)) {
                failures.push(format!(
                    "{locale}: the general order leaves the front apart"
                ));
            }
        }
        if !said {
            failures.push(format!(
                "{locale}: no \"{general}\" for the front set apart"
            ));
        }

        // The first is for every front against the first enemy; the war tab then says it.
        click(&mut h, attack, 0);
        // The window's title has the tab's name too, before it.
        click(&mut h, war_tab, 1);
        if !until(&mut h, |h| count(h, attacking) > 0) {
            failures.push(format!("{locale}: the war tab does not read the order"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn sizes(h: &mut App, name: &str, failures: &mut Vec<String>) {
    for (w, hh) in [
        (960.0, 540.0),
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (3840.0, 2160.0),
        (1600.0, 1400.0),
    ] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let case = format!("{name} {w}×{hh}");
        failures.extend(check(h, &case));
        failures.extend(no_overlapping_text(h, &case));
    }
}
