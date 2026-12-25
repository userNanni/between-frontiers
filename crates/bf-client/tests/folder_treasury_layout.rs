//! The treasury folder on the government's budget tab (`folder_delegation`): each lever says whose
//! it is and is taken or handed back, a cap the folder opened for a war is not the player's to step
//! until taken, the moves say what they cost, and all fit from 960 × 540 to 4K in both languages.

mod common;
use common::layout::*;
#[path = "common/defence_folder.rs"]
mod defence_folder;
#[path = "common/rules_env.rs"]
mod rules_env;
use bf_sim::delegation::{FolderMove, Lever, Motive};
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
    let mut save = saves::create(&user.join("saves"), "Fazenda", 7, start).unwrap();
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
    let dir =
        std::env::temp_dir().join(format!("bf-folder-treasury-{name}-{}", std::process::id()));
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

/// France at war since January, with the cap the folder opened.
fn at_war(d: &bf_sim::data::GameData) -> bf_sim::game::Session {
    let mut s = campaign(d);
    let w = s.sim.world_mut();
    let ci = w.countries.iter().position(|(_, c)| c.tag == TAG).unwrap();
    w.levers
        .set(&mut w.econ.markets, ci, |l| l.deficit_cap = Some(100));
    w.delegation.log.push(FolderMove {
        lever: Lever::DeficitCap,
        subject: 0,
        from: 50,
        to: 100,
        motive: Motive::WarTime,
        year: 1926,
        month: 1,
    });
    s
}

const MEDIA: &str = ",media,media_effects";

#[test]
fn the_treasury_levers_are_taken_and_handed_back_and_the_moves_say_their_cost() {
    let env = rules_env();
    env.set(&format!("{RULES}{MEDIA}"));
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = at_war(&data);
    let mut failures = Vec::new();
    for (locale, take, back, take_all, back_all, levers, says_too, step) in [
        (
            "pt-BR",
            "Assumir",
            "Devolver à pasta",
            "Assumir a pasta",
            "Devolver a pasta",
            [
                "Folha do Estado",
                "Salário público",
                "Reserva do Tesouro",
                "Teto de déficit",
                "Compras do Estado",
                "Propaganda",
            ],
            [
                "pago com dívida. O país está em guerra.",
                "ainda segue o calendário",
                "até uma revolta colonial",
                "também paga compras civis",
            ],
            "Fixado, % do PIB por ano",
        ),
        (
            "en",
            "Take over",
            "Hand back",
            "Take the folder",
            "Hand the folder back",
            [
                "State payroll",
                "Public pay",
                "Treasury reserve",
                "Deficit cap",
                "State purchases",
                "Propaganda",
            ],
            [
                "paid with debt. The country is at war.",
                "still follows the calendar",
                "even a colonial revolt",
                "also pays for civilian purchases",
            ],
            "Fixed, % of GDP a year",
        ),
    ] {
        let dir = user(locale);
        let mut h = open(&s, locale, &dir);
        key(&mut h, Key::G);
        settle(&mut h);
        for t in says_too {
            if !says(&h, t) {
                failures.push(format!("{locale}: the tab does not say \"{t}\""));
            }
        }
        for l in levers {
            if !shows(&h, &format!("{take}: {l}")) {
                failures.push(format!("{locale}: {l} cannot be taken"));
            }
        }
        // The folder's cap is shown and has no steps.
        if shows(&h, step) {
            failures.push(format!("{locale}: the folder's cap has the player's steps"));
        }
        if failures.is_empty() {
            top(&mut h);
            fits(&mut h, &format!("{locale} delegated"), &mut failures);
            let [payroll, _, _, cap, ..] = levers;
            click(&mut h, &format!("{take}: {cap}"));
            if !shows(&h, &format!("{back}: {cap}"))
                || !shows(&h, step)
                || shows(&h, &format!("{back}: {payroll}"))
            {
                failures.push(format!("{locale}: taking the cap did not take it alone"));
            }
            // The strip with its longest line and both buttons.
            top(&mut h);
            fits(&mut h, &format!("{locale} cap taken"), &mut failures);
            click(&mut h, &format!("{back}: {cap}"));
            if !shows(&h, &format!("{take}: {cap}")) || shows(&h, step) {
                failures.push(format!("{locale}: the cap did not go back"));
            }
            click(&mut h, take_all);
            for l in levers {
                if !shows(&h, &format!("{back}: {l}")) {
                    failures.push(format!("{locale}: {l} was not taken with the folder"));
                }
            }
            top(&mut h);
            fits(&mut h, &format!("{locale} taken"), &mut failures);
            click(&mut h, back_all);
            for l in levers {
                if !shows(&h, &format!("{take}: {l}")) {
                    failures.push(format!("{locale}: {l} did not go back with the folder"));
                }
            }
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// With the levels of mobilization the cap opens from level 1, not at any war, and the lever says
/// so.
#[test]
fn with_the_levels_of_mobilization_the_cap_opens_from_level_1() {
    let env = rules_env();
    env.set(&format!("{RULES}{MEDIA},mobilization_levels"));
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = at_war(&data);
    let mut failures = Vec::new();
    for (locale, level, any_war) in [
        (
            "pt-BR",
            "só do nível 1 de mobilização em diante",
            "até uma revolta colonial",
        ),
        (
            "en",
            "only from level 1 of mobilization",
            "even a colonial revolt",
        ),
    ] {
        let dir = user(&format!("levels-{locale}"));
        let mut h = open(&s, locale, &dir);
        key(&mut h, Key::G);
        settle(&mut h);
        if !says(&h, level) || says(&h, any_war) {
            failures.push(format!("{locale}: the cap still opens at any war"));
        }
        top(&mut h);
        fits(&mut h, &format!("{locale} levels"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn with_the_switch_off_the_budget_keeps_the_rule_and_the_fixed_value() {
    let env = rules_env();
    let rules = RULES.replace(",folder_delegation", "");
    env.set(&format!("{rules}{MEDIA}"));
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = campaign(&data);
    let dir = user("off");
    let mut h = open(&s, "pt-BR", &dir);
    key(&mut h, Key::G);
    settle(&mut h);
    assert!(says(&h, "Regra histórica: alvo de") && says(&h, "até o governo fixar um valor"));
    assert!(!says(&h, "Pasta da Fazenda") && !says(&h, "Assumir"));
    drop(h);
    let _ = std::fs::remove_dir_all(&dir);
}
