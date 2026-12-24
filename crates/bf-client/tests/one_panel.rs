//! One panel for each action (P1): the nuclear test and the end of the programme are given in the
//! forces tab only, and the Agendas' entry leads there; the war window's lines lead to the panel
//! of an occupied state and to the forces tab. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/aging_case.rs"]
mod aging_case;
#[path = "common/occupation_case.rs"]
mod occupation_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use bf_client::screens::Screen;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn open(s: &bf_sim::game::Session, locale: &str, tag: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!(
        "bf-one-panel-{tag}-{locale}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Painel", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some(tag.into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "one panel").unwrap(),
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

/// Waits for `part`, scrolled to it; false when it never shows.
fn find(h: &mut H, part: &str) -> bool {
    let shown = until(h, |h| {
        h.query_all(egui_kittest::kittest::by().label_contains(part))
            .next()
            .is_some()
    });
    if let Some(n) = h
        .query_all(egui_kittest::kittest::by().label_contains(part))
        .next()
    {
        n.scroll_to_me();
    }
    h.run_steps(4);
    shown
}

/// Clicks the first node whose label contains `text`.
fn press(h: &mut H, text: &str) -> bool {
    if !find(h, text) {
        return false;
    }
    // The entry's card is a button with the title as its label.
    let Some(n) = h
        .query_all(
            egui_kittest::kittest::by()
                .label_contains(text)
                .role(egui::accesskit::Role::Button),
        )
        .next()
    else {
        return false;
    };
    n.click();
    h.run_steps(4);
    true
}

/// Every size; the windows lie over the HUD (on the refinement list): only `check`, without the
/// lines scrolled under it.
fn sizes(h: &mut H, case: &str, failures: &mut Vec<String>) {
    for (w, hh) in [
        (960.0, 540.0),
        (1280.0, 720.0),
        (1600.0, 900.0),
        (3840.0, 2160.0),
    ] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let c = format!("{case} {w}×{hh}");
        failures.extend(check(h, &c).into_iter().filter(|f| {
            !(f.contains(" cut to ")
                || f.contains(" out of country-")
                || f.contains(" out of time "))
        }));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

fn count(h: &H, label: &str) -> usize {
    h.query_all(egui_kittest::kittest::by().label(label))
        .count()
}

fn selected_state(h: &H) -> Option<usize> {
    match &h.state().screen {
        Screen::Game(g) => g.selected_state(),
        _ => panic!("not in a campaign"),
    }
}

#[test]
fn the_agendas_lead_to_the_nuclear_programme_in_the_forces() {
    let env = rules_env::rules_env();
    env.set(aging_case::RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.enable_crisis();
    let s = aging_case::untested_warheads(&data);
    let mut failures = Vec::new();
    for (locale, title, said, controls, open_forces) in [
        (
            "pt-BR",
            "Programa nuclear",
            "O teste e o fim do programa se decidem",
            ["Testar a arma…", "Encerrar o programa…"],
            "Abrir as forças",
        ),
        (
            "en",
            "Nuclear programme",
            "The test and the end of the programme are decided",
            ["Test the weapon…", "End the programme…"],
            "Open the forces",
        ),
    ] {
        let (mut h, user) = open(&s, locale, "USA");
        h.key_press(egui::Key::J);
        h.run_steps(4);
        if !press(&mut h, title) {
            failures.push(format!("{locale}: no \"{title}\" in the Agendas"));
        }
        if !find(&mut h, said) {
            failures.push(format!("{locale}: the entry does not say \"{said}\""));
        }
        for control in controls {
            if count(&h, control) > 0 {
                failures.push(format!("{locale}: \"{control}\" in the Agendas"));
            }
        }
        sizes(&mut h, &format!("{locale} agendas"), &mut failures);
        if !press(&mut h, open_forces) {
            failures.push(format!("{locale}: no \"{open_forces}\""));
        }
        for control in controls {
            if !until(&mut h, |h| count(h, control) == 1) {
                failures.push(format!("{locale}: no \"{control}\" in the forces"));
            }
        }
        h.run_steps(4);
        // It opens on the programme, not on the top of the tab.
        let screen = h.ctx.content_rect();
        let seen = nodes(&h).iter().any(|n| {
            n.label.eq_ignore_ascii_case(title) && !n.scrolled && screen.contains_rect(n.rect)
        });
        if !seen {
            failures.push(format!("{locale}: the programme is out of sight"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_war_leads_to_the_occupied_state_and_to_the_forces() {
    let env = rules_env::rules_env();
    env.set(occupation_case::RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = occupation_case::resisting(&mut data);
    let held: Vec<usize> = {
        let w = s.world();
        let me = w.countries.iter().position(|(_, c)| c.tag == "POL");
        let me = me.expect("Poland") as u16;
        let control = w.war.fighting.control.iter();
        control
            .filter(|(r, by)| *by != me && w.econ.regions[*r as usize].market == me)
            .map(|(r, _)| usize::from(w.econ.regions[*r as usize].state) - 1)
            .collect()
    };
    let mut failures = Vec::new();
    for (locale, open_forces, lost, orders) in [
        (
            "pt-BR",
            "Abrir as forças",
            "NOSSOS, OCUPADOS PELO INIMIGO",
            "Nova encomenda",
        ),
        (
            "en",
            "Open the forces",
            "OURS, HELD BY THE ENEMY",
            "New order",
        ),
    ] {
        let (mut h, user) = open(&s, locale, "POL");
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        h.run_steps(4);
        if !find(&mut h, open_forces) {
            failures.push(format!("{locale}: no \"{open_forces}\" in the war"));
        }
        let names: Vec<String> = {
            let shared = &h.state().shared;
            let world = shared.world.as_ref().expect("world");
            let name = |i: &usize| bf_client::text::state_name(&shared.i18n, &world.states[*i].def);
            held.iter().map(name).collect()
        };
        sizes(&mut h, &format!("{locale} war"), &mut failures);
        assert_eq!(selected_state(&h), None);
        let name = names
            .iter()
            .find(|n| count(&h, n) > 0)
            .unwrap_or_else(|| panic!("{locale}: none of {names:?} in the war"))
            .clone();
        // The table scrolls sideways, so its cells do not scroll the page: the caption does, up
        // from the button below it, and leaves the table in sight.
        find(&mut h, open_forces);
        if !find(&mut h, lost) {
            failures.push(format!("{locale}: no \"{lost}\""));
        }
        h.query_all(egui_kittest::kittest::by().label(&name))
            .next()
            .expect("the state's name")
            .click();
        h.run_steps(4);
        if !selected_state(&h).is_some_and(|i| held.contains(&i)) {
            failures.push(format!("{locale}: \"{name}\" does not open its panel"));
        }
        if count(&h, open_forces) > 0 {
            failures.push(format!("{locale}: the war stays over the state's panel"));
        }

        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        h.run_steps(4);
        if !press(&mut h, open_forces) || !find(&mut h, orders) {
            failures.push(format!("{locale}: the button does not lead to the forces"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
