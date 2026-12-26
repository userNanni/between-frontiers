//! The confidence section says whether the state insures deposits, and a link beside it leads to
//! the law that sets it (C3a, docs/ui-refinement.pt-BR.md). The two tabs fit from 960 × 540 to 4K in both languages.

mod common;
#[path = "common/rules_env.rs"]
mod rules_env;
use common::layout::*;

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::game::GameCommand;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

const TAG: &str = "USA";

/// A campaign with the rules `BF_RULES` gives, open on the money tab.
fn open(locale: &str, user: &std::path::Path) -> Harness<'static, bf_client::App> {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let start = Date::new(1925, 1, 1);
    let mut s = bf_sim::game::Session::new(data.new_world(), 7, start, 1, Some(data.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: TAG.into() });
    while s.clock().date < Date::new(1925, 2, 3) {
        s.sim.step();
    }
    let mut save = saves::create(&user.join("saves"), "Insurance", 7, start).unwrap();
    save.meta.player = Some(TAG.into());
    let world = s.save("test", "insurance").unwrap();
    std::fs::write(save.dir.join(saves::WORLD_FILE), world).unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.to_path_buf(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    h.key_press(egui::Key::G);
    h.run_steps(4);
    h.key_press(egui::Key::M);
    h.run_steps(4);
    h
}

fn says(h: &Harness<'_, bf_client::App>, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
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

/// The laws' catalogue is read once per process: the case without `banking_law`, which has no link,
/// is in `mood_layout.rs`.
#[test]
fn the_deposit_insurance_leads_to_its_law() {
    let env = rules_env::rules_env();
    env.set("private_debt,confidence,banking_law");
    let button = egui::accesskit::Role::Button;
    let mut failures = Vec::new();
    for (locale, state, link, law) in [
        (
            "pt-BR",
            "Seguro de depósitos",
            "Ver a lei do seguro",
            "Depósitos sem garantia",
        ),
        (
            "en",
            "Deposit insurance",
            "See the insurance law",
            "Uninsured deposits",
        ),
    ] {
        let user =
            std::env::temp_dir().join(format!("bf-insurance-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut h = open(locale, &user);
        if !says(&h, state) || says(&h, law) {
            failures.push(format!(
                "{locale}: not the money tab's state of the insurance"
            ));
        }
        fits(&mut h, &format!("{locale} money"), &mut failures);
        h.get_by_role_and_label(button, link).scroll_to_me();
        h.run_steps(8);
        h.get_by_role_and_label(button, link).click();
        h.run_steps(4);
        if !says(&h, law) {
            failures.push(format!("{locale}: the link does not open the banking laws"));
        }
        fits(&mut h, &format!("{locale} laws"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
