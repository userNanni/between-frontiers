//! The public works' weights and the migration law are each set in one place, the works and the
//! laws tabs; the budget says where they stand and leads there (UD2, docs/ui-refinement.pt-BR.md).
//! The three tabs fit from 960 × 540 to 4K in both languages.

mod common;
use common::layout::*;

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::game::GameCommand;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

const TAG: &str = "FRA";

fn open_budget(locale: &str, user: &std::path::Path) -> Harness<'static, bf_client::App> {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut s = bf_sim::game::Session::new(
        data.new_world(),
        7,
        Date::new(1925, 1, 1),
        1,
        Some(data.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: TAG.into() });
    while s.clock().date < Date::new(1925, 2, 3) {
        s.sim.step();
    }
    let mut save = saves::create(&user.join("saves"), "Links", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some(TAG.into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "links").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.to_path_buf(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    h.key_press(egui::Key::G);
    h.run_steps(4);
    h.key_press(egui::Key::B);
    h.run_steps(4);
    h
}

fn says(h: &Harness<'_, bf_client::App>, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

/// Whether one of the options to choose between is `label`.
fn option(h: &Harness<'_, bf_client::App>, label: &str) -> bool {
    h.query_by_role_and_label(egui::accesskit::Role::RadioButton, label)
        .is_some()
}

fn click(h: &mut Harness<'_, bf_client::App>, label: &str) {
    let button = egui::accesskit::Role::Button;
    h.get_by_role_and_label(button, label).scroll_to_me();
    h.run_steps(8);
    h.get_by_role_and_label(button, label).click();
    h.run_steps(4);
}

fn fits(h: &mut Harness<'_, bf_client::App>, case: &str, failures: &mut Vec<String>) {
    for (w, hh) in [
        (960.0, 540.0),
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (3840.0, 2160.0),
    ] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let case = format!("{case} {w}×{hh}");
        failures.extend(check(h, &case));
        failures.extend(no_overlapping_text(h, &case));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn the_budget_leads_to_the_works_weights_and_the_migration_law() {
    let mut failures = Vec::new();
    for (locale, weight, line, restricted, works, laws) in [
        (
            "pt-BR",
            "Moradia urbana (",
            "Mudança de moradia dentro do país",
            "Restrita",
            "Abrir Obras",
            "Abrir Leis",
        ),
        (
            "en",
            "Urban housing (",
            "Moving house within the country",
            "Restricted",
            "Open Works",
            "Open Laws",
        ),
    ] {
        let user =
            std::env::temp_dir().join(format!("bf-gov-links-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut h = open_budget(locale, &user);
        if says(&h, weight) || option(&h, restricted) {
            failures.push(format!(
                "{locale}: the budget still sets what other tabs do"
            ));
        }
        fits(&mut h, &format!("{locale} budget"), &mut failures);
        click(&mut h, works);
        if !says(&h, weight) {
            failures.push(format!("{locale}: the works tab has no weights"));
        }
        fits(&mut h, &format!("{locale} works"), &mut failures);
        h.key_press(egui::Key::B);
        h.run_steps(4);
        click(&mut h, laws);
        if !option(&h, restricted) {
            failures.push(format!(
                "{locale}: the link does not open the migration law"
            ));
        }
        fits(&mut h, &format!("{locale} laws"), &mut failures);
        let radio = egui::accesskit::Role::RadioButton;
        h.get_by_role_and_label(radio, restricted).scroll_to_me();
        h.run_steps(8);
        h.get_by_role_and_label(radio, restricted).click();
        h.run_steps(4);
        h.key_press(egui::Key::B);
        h.run_steps(4);
        if !says(&h, &format!("{line}: {restricted}")) {
            failures.push(format!(
                "{locale}: the budget does not say the law just chosen"
            ));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
