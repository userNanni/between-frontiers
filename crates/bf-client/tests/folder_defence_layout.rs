//! The defence folder on the government's forces tab (`folder_delegation`): the military share and
//! the orders of January say whose they are and are taken or handed back, the folder's moves come
//! with why, the budget's tab links to the share instead of setting it, the nuclear programme is
//! signed or refused in the Agendas, and all fit from 960 × 540 to 4K in both languages.

mod common;
use common::layout::*;
#[path = "common/defence_folder.rs"]
mod defence_folder;
#[path = "common/rules_env.rs"]
mod rules_env;
use defence_folder::{RULES, TAG, campaign};
use rules_env::rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use egui::Key;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn open(s: &bf_sim::game::Session, locale: &str, user: &std::path::Path) -> H {
    let start = Date::new(1925, 1, 1);
    let mut save = saves::create(&user.join("saves"), "Defesa", 7, start).unwrap();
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
    settle(&mut h);
    h
}

fn key(h: &mut H, key: Key) {
    h.key_press(key);
    h.run_steps(4);
}

fn user(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("bf-folder-defence-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn shows(h: &H, label: &str) -> bool {
    nodes(h).iter().any(|n| n.label == label)
}

fn says(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn click(h: &mut H, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run_steps(8);
    h.get_by_label(label).click();
    h.run_steps(4);
    settle(h);
}

/// Back to the top of the tab: a tab scrolled under the window's title reads as an overlap.
fn top(h: &mut H) {
    for _ in 0..40 {
        h.key_press_modifiers(egui::Modifiers::SHIFT, Key::PageUp);
        h.run_steps(2);
    }
}

fn fits(h: &mut H, what: &str, failures: &mut Vec<String>) {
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
fn the_defence_levers_are_taken_and_handed_back_and_the_moves_say_why() {
    let env = rules_env();
    env.set(RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = campaign(&data);
    let mut failures = Vec::new();
    for (locale, take, back, take_all, back_all, levers, moves, link, iu2) in [
        (
            "pt-BR",
            "Assumir",
            "Devolver à pasta",
            "Assumir a pasta",
            "Devolver a pasta",
            [
                "Parte militar das compras",
                "Encomendas de janeiro",
                "Meses de serviço",
            ],
            ["parte militar das compras: de", "As potências hostis"],
            "Abrir Forças",
            "a encomenda pela ameaça",
        ),
        (
            "en",
            "Take over",
            "Hand back",
            "Take the folder",
            "Hand the folder back",
            [
                "Military share of purchases",
                "Orders of January",
                "Months of service",
            ],
            ["military share of purchases: from", "The hostile powers"],
            "Open Forces",
            "the orders by the threat",
        ),
    ] {
        let dir = user(locale);
        let mut h = open(&s, locale, &dir);
        key(&mut h, Key::G);
        // The budget's tab goes to the share instead of setting it.
        if !shows(&h, link) {
            failures.push(format!("{locale}: the budget's tab has no \"{link}\""));
            continue;
        }
        click(&mut h, link);
        top(&mut h);
        for t in moves {
            if !says(&h, t) {
                failures.push(format!("{locale}: the folder's moves do not say \"{t}\""));
            }
        }
        if says(&h, iu2) {
            failures.push(format!("{locale}: two controls for the orders of January"));
        }
        for l in levers {
            if !shows(&h, &format!("{take}: {l}")) {
                failures.push(format!("{locale}: {l} cannot be taken"));
            }
        }
        if failures.is_empty() {
            let [share, orders, _] = levers;
            click(&mut h, &format!("{take}: {orders}"));
            if !shows(&h, &format!("{back}: {orders}")) || shows(&h, &format!("{back}: {share}")) {
                failures.push(format!("{locale}: taking the orders took something else"));
            }
            click(&mut h, &format!("{back}: {orders}"));
            click(&mut h, take_all);
            for l in levers {
                if !shows(&h, &format!("{back}: {l}")) {
                    failures.push(format!("{locale}: {l} was not taken with the folder"));
                }
            }
            top(&mut h);
            fits(&mut h, &format!("{locale} defence folder"), &mut failures);
            click(&mut h, back_all);
            for l in levers {
                if !shows(&h, &format!("{take}: {l}")) {
                    failures.push(format!("{locale}: {l} did not go back with the folder"));
                }
            }
            top(&mut h);
            fits(&mut h, &format!("{locale} delegated"), &mut failures);
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_nuclear_programme_and_a_law_are_signed_or_refused_in_the_agendas() {
    let env = rules_env();
    env.set(RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = campaign(&data);
    let mut failures = Vec::new();
    for (locale, title, says_too, answer) in [
        (
            "pt-BR",
            "Começar um programa nuclear",
            ["Um país hostil testou", "0,2", "Pasta da Defesa"],
            "Assinar",
        ),
        (
            "pt-BR",
            "Mudar a lei de serviço militar: Serviço seletivo",
            ["43\u{a0}% do máximo", "por sorteio", "Pasta da Defesa"],
            "Recusar",
        ),
        (
            "en",
            "Start a nuclear programme",
            ["A hostile country tested", "0.2", "Defence folder"],
            "Refuse",
        ),
        (
            "en",
            "Change the conscription law: Selective service",
            ["43% of the most", "by lot", "Defence folder"],
            "Sign",
        ),
    ] {
        let dir = user(&format!("offer-{locale}-{answer}"));
        let mut h = open(&s, locale, &dir);
        key(&mut h, Key::J);
        if !shows(&h, title) {
            failures.push(format!("{locale}: \"{title}\" is not among the offers"));
            continue;
        }
        click(&mut h, title);
        for t in says_too {
            if !says(&h, t) {
                failures.push(format!("{locale}: the page does not say \"{t}\""));
            }
        }
        fits(&mut h, &format!("{locale} offer {answer}"), &mut failures);
        click(&mut h, answer);
        if shows(&h, title) {
            failures.push(format!("{locale}: answered, \"{title}\" is still offered"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn with_the_switch_off_the_budget_and_the_forces_are_as_they_were() {
    let env = rules_env();
    env.set("war,crisis,forces,ai_budget,threat_orders,ai_nuclear,ai_mobilise,reserve_cohorts");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = campaign(&data);
    let dir = user("off");
    let mut h = open(&s, "pt-BR", &dir);
    key(&mut h, Key::G);
    assert!(shows(&h, "Parte militar das compras") && !shows(&h, "Abrir Forças"));
    key(&mut h, Key::T);
    assert!(says(&h, "Ligar a encomenda pela ameaça"));
    assert!(!shows(&h, "Assumir a pasta") && !says(&h, "Encomendas de janeiro"));
    drop(h);
    let _ = std::fs::remove_dir_all(&dir);
}
