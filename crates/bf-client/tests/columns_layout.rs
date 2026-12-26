//! The money tab with the confidence in two columns under the accounts, and the forces tab with
//! the army in peace in lines of name and value, and the laws tab with the army each conscription
//! law asks for: from 960 × 540 to 4K, in both languages.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::game::{GameCommand, Session, Switches};
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

const RULES: &str = "private_debt,confidence,forces,ai_budget,reserve_cohorts,\
                     peace_army_by_class,peace_army_budget";

#[test]
fn the_confidence_and_the_army_in_peace_read_in_columns() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = Switches::parse(RULES).expect("switches");
    let mut s = Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(data.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "ITA".into() });
    // The size in peace, which the budget line needs, is first measured in the first week of a January.
    while s.clock().date < Date::new(1926, 1, 20) {
        s.sim.step();
    }
    let world = s.save("test", "columns").unwrap();
    // The army in peace the law that is not in force asks for, as the simulation reads it.
    let rules = data.rules();
    let (mil, peace) = rules.war.clone().expect("war data");
    let politics = rules.politics.clone().expect("politics");
    let mut countries = s.world().countries.iter();
    let me = countries.position(|(_, c)| c.tag == "ITA").expect("Italy");
    let of = |key: &str| {
        let law = politics.laws.iter().find(|l| l.key == key).expect("law");
        let taken = law.effects[0].1;
        bf_sim::war::by_class_ahead(s.world(), &mil, &peace, me, taken, None, 5).expect("a reading")
    };
    let (volunteers, universal) = (of("volunteer_army"), of("universal_service"));
    assert_ne!(volunteers.target, universal.target);
    let mut failures = Vec::new();
    for (locale, investors, effects, ceiling, pays) in [
        (
            "pt-BR",
            "Investidores",
            "Efeitos em vigor",
            "TETO DO ORÇAMENTO, EM TERRA",
            "Homens que o orçamento paga",
        ),
        (
            "en",
            "Investors",
            "Effects in force",
            "BUDGET CEILING, ON LAND",
            "Men the budget pays for",
        ),
    ] {
        let user = std::env::temp_dir().join(format!("bf-columns-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Colunas", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("ITA".into());
        std::fs::write(save.dir.join(saves::WORLD_FILE), &world).unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1280.0, 720.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        settle(&mut h);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        for (key, wanted) in [
            (egui::Key::M, [investors, effects]),
            (egui::Key::T, [ceiling, pays]),
        ] {
            h.key_press(key);
            settle(&mut h);
            for (w, hh) in SIZES {
                h.set_size(egui::vec2(w, hh));
                h.run_steps(4);
                let case = format!("{locale} {w}×{hh} {}", wanted[0]);
                match h
                    .query_all(egui_kittest::kittest::by().label(wanted[0]))
                    .next()
                {
                    Some(n) => n.scroll_to_me(),
                    None => {
                        failures.push(format!("{case}: not on the tab"));
                        continue;
                    }
                }
                h.run_steps(6);
                let all = nodes(&h);
                let at = |label: &str| all.iter().find(|n| n.label == label).map(|n| n.rect);
                match (key, at(wanted[0]), at(wanted[1])) {
                    // Side by side: the effects start past the middle of the levels, a line above.
                    (egui::Key::M, Some(a), Some(b)) => {
                        if b.left() < a.center().x || (b.top() - a.top()).abs() > 40.0 {
                            failures.push(format!("{case}: {a:?} and {b:?} not side by side"));
                        }
                    }
                    (_, Some(_), Some(_)) => {}
                    (_, a, b) => failures.push(format!("{case}: {a:?} {b:?}")),
                }
                failures.extend(check(&h, &case));
                failures.extend(no_overlapping_text(&h, &case));
            }
            h.set_size(egui::vec2(1280.0, 720.0));
            h.run_steps(4);
        }
        h.key_press(egui::Key::L);
        settle(&mut h);
        let (group, law, later) = if locale == "en" {
            ("Conscription: ", "Volunteer army", "In 5 Januaries")
        } else {
            ("Serviço militar: ", "Exército voluntário", "Em 5 janeiros")
        };
        for name in [group, law] {
            let by = || {
                let by = egui_kittest::kittest::by().role(egui::accesskit::Role::Button);
                if name == law {
                    by.label(name)
                } else {
                    by.label_contains(name)
                }
            };
            match h.query_all(by()).next() {
                Some(n) => n.scroll_to_me(),
                None => failures.push(format!("{locale}: no {name}")),
            }
            h.run_steps(6);
            if let Some(n) = h.query_all(by()).next() {
                n.click();
            }
            settle(&mut h);
        }
        let lang = if locale == "en" {
            bf_i18n::Locale::En
        } else {
            bf_i18n::Locale::PtBr
        };
        let i18n = bf_i18n::I18n::load(&root().join("assets/i18n"), lang).unwrap();
        for (w, hh) in SIZES {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} {law}");
            match h.query_all(egui_kittest::kittest::by().label(later)).next() {
                Some(n) => n.scroll_to_me(),
                None => {
                    failures.push(format!("{case}: no {later:?}"));
                    continue;
                }
            }
            h.run_steps(6);
            let all = nodes(&h);
            for men in [volunteers.target, volunteers.sizes[0], volunteers.sizes[4]] {
                let men = i18n.int(men);
                if !all.iter().any(|n| n.label == men) {
                    failures.push(format!("{case}: no {men}"));
                }
            }
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
