//! The trade folder on the government's trade tab and the acts the folders propose in the Agendas
//! (`folder_delegation`): the tariff by good and the points by partner say whose they are and are
//! taken or handed back, the folder's moves come with why, an offer is signed or refused on its
//! page, and both fit from 960 × 540 to 4K in both languages.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/trade_folder.rs"]
mod trade_folder;
use rules_env::rules_env;
use trade_folder::{RULES, set_folder};

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::game::GameCommand;
use egui::Key;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

const TAG: &str = "USA";

fn open(locale: &str, user: &std::path::Path) -> Harness<'static, bf_client::App> {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let start = Date::new(1925, 1, 1);
    let mut s = bf_sim::game::Session::new(data.new_world(), 7, start, 1, Some(data.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: TAG.into() });
    s.sim.run_until(Date::new(1925, 4, 15));
    set_folder(&mut s, TAG);
    let mut save = saves::create(&user.join("saves"), "Comércio", 7, start).unwrap();
    save.meta.player = Some(TAG.into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "folder").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.to_path_buf(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    h
}

fn key(h: &mut Harness<'_, bf_client::App>, key: Key) {
    h.key_press(key);
    h.run_steps(4);
}

/// The government's trade tab.
fn trade(h: &mut Harness<'_, bf_client::App>) {
    key(h, Key::G);
    h.key_press_modifiers(egui::Modifiers::SHIFT, Key::T);
    h.run_steps(4);
}

fn user(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("bf-folder-trade-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn shows(h: &Harness<'_, bf_client::App>, label: &str) -> bool {
    nodes(h).iter().any(|n| n.label == label)
}

fn says(h: &Harness<'_, bf_client::App>, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn click(h: &mut Harness<'_, bf_client::App>, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run_steps(8);
    h.get_by_label(label).click();
    h.run_steps(4);
}

fn fits(h: &mut Harness<'_, bf_client::App>, what: &str, failures: &mut Vec<String>) {
    for (w, hh) in [
        (960.0, 540.0),
        (1280.0, 720.0),
        (1600.0, 900.0),
        (1920.0, 1080.0),
        (3840.0, 2160.0),
    ] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let case = format!("{w}×{hh} {what}");
        failures.extend(check(h, &case));
        failures.extend(no_overlapping_text(h, &case));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn the_trade_levers_are_taken_and_handed_back_and_the_moves_say_why() {
    let env = rules_env();
    env.set(RULES);
    let mut failures = Vec::new();
    for (locale, take, back, take_all, back_all, levers, moved) in [
        (
            "pt-BR",
            "Assumir",
            "Devolver à pasta",
            "Assumir a pasta",
            "Devolver a pasta",
            ["Tarifa por bem", "Pontos por parceiro"],
            "A hostilidade com a Itália chegou a 214 de 1.000.",
        ),
        (
            "en",
            "Take over",
            "Hand back",
            "Take the folder",
            "Hand the folder back",
            ["Tariff by good", "Points by partner"],
            "214 of 1,000",
        ),
    ] {
        let dir = user(locale);
        let mut h = open(locale, &dir);
        trade(&mut h);
        if !says(&h, moved) {
            failures.push(format!(
                "{locale}: the folder's moves do not say \"{moved}\""
            ));
        }
        for l in levers {
            if !shows(&h, &format!("{take}: {l}")) {
                failures.push(format!("{locale}: {l} cannot be taken"));
            }
        }
        if failures.is_empty() {
            let [goods, partners] = levers;
            click(&mut h, &format!("{take}: {partners}"));
            if !shows(&h, &format!("{back}: {partners}")) || shows(&h, &format!("{back}: {goods}"))
            {
                failures.push(format!("{locale}: taking the points took something else"));
            }
            click(&mut h, &format!("{back}: {partners}"));
            click(&mut h, take_all);
            for l in levers {
                if !shows(&h, &format!("{back}: {l}")) {
                    failures.push(format!("{locale}: {l} was not taken with the folder"));
                }
            }
            fits(&mut h, &format!("{locale} trade folder"), &mut failures);
            click(&mut h, back_all);
            if !shows(&h, &format!("{take}: {goods}")) || shows(&h, back_all) {
                failures.push(format!("{locale}: the folder did not go back whole"));
            }
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn an_offer_is_read_signed_or_refused_in_the_agendas() {
    let env = rules_env();
    env.set(RULES);
    let mut failures = Vec::new();
    for (locale, embargo, devalue, why, sign, refuse) in [
        (
            "pt-BR",
            "Embargo à Alemanha",
            "Desvalorizar a moeda e ficar no ouro",
            "Há uma crise aberta com a Alemanha.",
            "Assinar",
            "Recusar",
        ),
        (
            "en",
            "Embargo on Germany",
            "Devalue and stay on gold",
            "crisis",
            "Sign",
            "Refuse",
        ),
    ] {
        let dir = user(&format!("offer-{locale}"));
        let mut h = open(locale, &dir);
        key(&mut h, Key::J);
        for t in [embargo, devalue] {
            if !shows(&h, t) {
                failures.push(format!("{locale}: \"{t}\" is not among the offers"));
            }
        }
        if failures.is_empty() {
            fits(&mut h, &format!("{locale} offers"), &mut failures);
            click(&mut h, embargo);
            for t in [why, sign, refuse] {
                if !says(&h, t) {
                    failures.push(format!("{locale}: the page does not say \"{t}\""));
                }
            }
            fits(&mut h, &format!("{locale} embargo offer"), &mut failures);
            click(&mut h, refuse);
            h.run_steps(20);
            if shows(&h, embargo) || !shows(&h, devalue) {
                failures.push(format!(
                    "{locale}: refusing one offer did not leave the other"
                ));
            }
            click(&mut h, devalue);
            fits(
                &mut h,
                &format!("{locale} devaluation offer"),
                &mut failures,
            );
            click(&mut h, sign);
            h.run_steps(20);
            if shows(&h, devalue) {
                failures.push(format!("{locale}: the signed devaluation is still offered"));
            }
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn with_the_switch_off_the_tab_and_the_agendas_are_as_they_were() {
    let env = rules_env();
    env.set("payments_settle,gold_standard,trade_by_pair,ai_currency,ai_economic_pressure");
    let dir = user("off");
    let mut h = open("pt-BR", &dir);
    key(&mut h, Key::J);
    assert!(!says(&h, "Propostas das pastas"));
    key(&mut h, Key::Escape);
    trade(&mut h);
    assert!(says(&h, "Pontos"), "the trade tab is open");
    assert!(!shows(&h, "Assumir a pasta") && !says(&h, "O que a pasta mudou"));
    drop(h);
    let _ = std::fs::remove_dir_all(&dir);
}
