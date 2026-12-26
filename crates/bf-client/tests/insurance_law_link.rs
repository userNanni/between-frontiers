//! The confidence section says whether the state insures deposits, and a link beside it leads to
//! the law that sets it (C3a, docs/ui-refinement.pt-BR.md). While the law is not in force, the line
//! below has the support of the movement that asks for it. The two tabs fit from 960 × 540 to 4K in both languages.

mod common;
#[path = "common/rules_env.rs"]
mod rules_env;
use common::layout::*;

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::game::{GameCommand, Session};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

const TAG: &str = "USA";

const START: Date = Date::new(1925, 1, 1);

/// A campaign with the rules `BF_RULES` gives, the country in it and the support of the movement
/// for the insurance, per mille. The households are put in fear, for the screen, until the 1st of
/// January has moved the movements.
fn campaign() -> (Session, usize, u16) {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut s = Session::new(data.new_world(), 7, START, 1, Some(data.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: TAG.into() });
    let mine = |c: &bf_sim::game::CountryState| c.tag == TAG;
    let me = s.world().countries.iter().position(|(_, c)| mine(c));
    let me = me.expect("the country");
    while s.clock().date < Date::new(1926, 1, 5) {
        // Empty until the first reading.
        if let Some(m) = s.sim.world_mut().confidence.markets.get_mut(me) {
            m.household = -900;
        }
        s.sim.step();
    }
    let r = data.rules();
    let kinds = &r.politics.as_ref().expect("politics").movements;
    let kind = kinds.iter().position(|k| k.key == "deposit_guarantee");
    let kind = kind.expect("the movement") as u16;
    let mut active = s.world().politics.active_movements(me);
    let support = active
        .find(|(k, _)| *k == kind)
        .map_or(0, |(_, m)| m.support);
    drop(active);
    (s, me, support)
}

/// The campaign `s` open on the money tab.
fn open(s: &Session, locale: &str, user: &std::path::Path) -> Harness<'static, bf_client::App> {
    let mut save = saves::create(&user.join("saves"), "Insurance", 7, START).unwrap();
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
    let (mut s, me, support) = campaign();
    assert!(support > 0, "the fear raises the movement");
    // The figure is painted, and the tree of the screen has only the line's name: what the line
    // reads is held to the simulation here, and the print 244 of `shots_confidence.rs` shows it.
    let live = bf_client::laws_view::Live::read(s.world(), Some(TAG));
    let laws = bf_client::laws_view::Catalogue::shared().expect("the laws");
    let view = laws
        .country(TAG, live.as_ref())
        .expect("the country's laws");
    let fear = bf_sim::politics::indicator_index("bank_fear").expect("the indicator");
    let read = view.movement_for("deposit_insurance", fear);
    assert_eq!(read.map(|(_, _, x)| x), Some(support));
    for (locale, state, link, law, movement) in [
        (
            "pt-BR",
            "Seguro de depósitos",
            "Ver a lei do seguro",
            "Depósitos sem garantia",
            "Movimento pela garantia",
        ),
        (
            "en",
            "Deposit insurance",
            "See the insurance law",
            "Uninsured deposits",
            "Movement for the guarantee",
        ),
    ] {
        let user =
            std::env::temp_dir().join(format!("bf-insurance-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut h = open(&s, locale, &user);
        if !says(&h, movement) {
            failures.push(format!("{locale}: no {movement:?}"));
        }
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
    // With the deposits insured, nobody asks for the law.
    let user = std::env::temp_dir().join(format!("bf-insurance-on-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    s.sim.world_mut().confidence.markets[me].insured = true;
    let h = open(&s, "pt-BR", &user);
    if !says(&h, "Ver a lei do seguro") || says(&h, "Movimento pela garantia") {
        failures.push("insured: the movement is still on the money tab".into());
    }
    drop(h);
    let _ = std::fs::remove_dir_all(&user);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
