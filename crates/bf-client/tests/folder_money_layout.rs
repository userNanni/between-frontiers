//! The money folder on the government's money tab (`folder_delegation`): every lever says whose it
//! is and is taken or handed back from its own head, an autonomous bank keeps the rate from the
//! government, no lever speaks of a "historical rule", and the tab fits from 960 × 540 to 4K in
//! both languages. With the switch off the tab is as it was.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;
use rules_env::rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::econ::money::CentralBank;
use bf_sim::game::GameCommand;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

const TAG: &str = "USA";
const RULES: &str = "payments_settle,gold_standard,capital_follows_rate,folder_delegation";

fn campaign(user: &std::path::Path, commands: Vec<GameCommand>) -> saves::Save {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut s = bf_sim::game::Session::new(
        data.new_world(),
        7,
        Date::new(1925, 1, 1),
        1,
        Some(data.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: TAG.into() });
    for c in commands {
        s.submit(c);
    }
    while s.clock().date < Date::new(1925, 2, 3) {
        s.sim.step();
    }
    let mut save = saves::create(&user.join("saves"), "Moeda", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some(TAG.into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "folder").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    save
}

fn open_money(
    locale: &str,
    user: &std::path::Path,
    commands: Vec<GameCommand>,
) -> Harness<'static, bf_client::App> {
    let save = campaign(user, commands);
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

fn user(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("bf-folder-money-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn shows(h: &Harness<'_, bf_client::App>, label: &str) -> bool {
    nodes(h).iter().any(|n| n.label == label)
}

fn says(h: &Harness<'_, bf_client::App>, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

/// Whether a text with `part` is in the part of the tab that shows, without scrolling.
fn in_sight(h: &Harness<'_, bf_client::App>, part: &str) -> bool {
    let screen = h.ctx.content_rect();
    nodes(h)
        .iter()
        .any(|n| n.label.contains(part) && !n.scrolled && screen.contains_rect(n.rect))
}

fn click(h: &mut Harness<'_, bf_client::App>, label: &str) {
    // The lever may be below the fold of the tab.
    h.get_by_label(label).scroll_to_me();
    h.run_steps(8);
    h.get_by_label(label).click();
    h.run_steps(4);
}

const SIZES: [(f32, f32); 5] = [
    (960.0, 540.0),
    (1280.0, 720.0),
    (1600.0, 900.0),
    (1920.0, 1080.0),
    (3840.0, 2160.0),
];

#[test]
fn every_lever_is_taken_and_handed_back_and_the_tab_fits() {
    let env = rules_env();
    env.set(RULES);
    let mut failures = Vec::new();
    for (locale, take, back, take_all, back_all, all_yours, levers, old) in [
        (
            "pt-BR",
            "Assumir",
            "Devolver à pasta",
            "Assumir a pasta",
            "Devolver a pasta",
            "Todas as alavancas do governo nesta aba são suas.",
            [
                "Banco central",
                "Taxa básica",
                "Títulos novos",
                "Abaixo do piso",
                "Controle de capital",
            ],
            "egra histórica",
        ),
        (
            "en",
            "Take over",
            "Hand back",
            "Take the folder",
            "Hand the folder back",
            "Every lever the government has on this tab is yours.",
            [
                "Central bank",
                "Policy rate",
                "New bonds",
                "Below the floor",
                "Capital controls",
            ],
            "istorical rule",
        ),
    ] {
        let dir = user(locale);
        let mut h = open_money(locale, &dir, Vec::new());
        if says(&h, old) {
            failures.push(format!("{locale}: the tab still speaks of \"{old}\""));
        }
        // All with the folder at first.
        for l in levers {
            if !shows(&h, &format!("{take}: {l}")) {
                failures.push(format!("{locale}: {l} cannot be taken"));
            }
        }
        // One lever alone, and back.
        let rate = levers[1];
        click(&mut h, &format!("{take}: {rate}"));
        if !shows(&h, &format!("{back}: {rate}")) || shows(&h, &format!("{back}: {}", levers[0])) {
            failures.push(format!("{locale}: taking the rate took something else"));
        }
        click(&mut h, &format!("{back}: {rate}"));
        if !shows(&h, &format!("{take}: {rate}")) {
            failures.push(format!("{locale}: the rate did not go back"));
        }
        // The whole folder: the tab at its longest, at every size.
        click(&mut h, take_all);
        // Nothing is left for "the folder decides the others".
        if !shows(&h, all_yours) {
            failures.push(format!(
                "{locale}: the strip does not say every lever is the player's"
            ));
        }
        for l in levers {
            if !shows(&h, &format!("{back}: {l}")) {
                failures.push(format!("{locale}: {l} was not taken with the folder"));
            }
        }
        for (w, hh) in SIZES {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} money folder");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        h.set_size(egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        click(&mut h, back_all);
        if shows(&h, back_all) || !shows(&h, &format!("{take}: {rate}")) {
            failures.push(format!("{locale}: the folder did not go back whole"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The bank autonomous by the government's choice, with a rate fixed before: the rate is the
/// bank's, the head says why and what is kept, and it offers no button.
#[test]
fn an_autonomous_bank_keeps_the_rate_from_the_government() {
    let env = rules_env();
    env.set(RULES);
    let dir = user("bank");
    let mut h = open_money(
        "pt-BR",
        &dir,
        vec![
            GameCommand::SetPolicyRate {
                tag: TAG.into(),
                rate: Some(300),
            },
            GameCommand::SetCentralBank {
                tag: TAG.into(),
                bank: CentralBank::Autonomous,
            },
        ],
    );
    assert!(says(&h, "O banco central é autônomo e decide os juros"));
    assert!(says(&h, "fica guardada"));
    for verb in ["Assumir", "Devolver à pasta"] {
        assert!(!shows(&h, &format!("{verb}: Taxa básica")), "{verb}");
    }
    // Handed back to the folder, which in 1925 leaves the bank to the treasury: the rate chosen
    // is the government's again.
    click(&mut h, "Devolver à pasta: Banco central");
    assert!(shows(&h, "Devolver à pasta: Taxa básica"));
    drop(h);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The levers open the tab: at 1280 × 720, before any scrolling, the folder says why the rate and
/// the gold posture stand where they do, and what the player took shows its control. The strip
/// speaks of "the rest" only while the folder still holds some lever.
#[test]
fn the_first_fold_tells_a_delegated_folder_from_the_players() {
    let env = rules_env();
    env.set(RULES);
    let dir = user("fold");
    let mut h = open_money("pt-BR", &dir, Vec::new());
    h.set_size(egui::vec2(1280.0, 720.0));
    h.run_steps(8);
    let rest = "a pasta segue com o resto";
    let mut failures = Vec::new();
    for part in [
        "Assumir: Banco central",
        "O banco responde ao Tesouro até",
        "Assumir: Taxa básica",
        "a pasta sobe os juros quando",
        "Assumir: Abaixo do piso",
        rest,
    ] {
        if !in_sight(&h, part) {
            failures.push(format!("delegated: \"{part}\" is not in the first fold"));
        }
    }
    if says(&h, "Juros do governo") {
        failures.push("delegated: the rate has the player's control".into());
    }
    click(&mut h, "Assumir a pasta");
    for part in [
        "Devolver à pasta: Taxa básica",
        "Juros do governo",
        "Segura a paridade com os juros",
        "A pasta não decide nenhuma destas alavancas",
    ] {
        if !in_sight(&h, part) {
            failures.push(format!("the player's: \"{part}\" is not in the first fold"));
        }
    }
    if says(&h, rest) {
        failures.push("the player's: the folder is said to go on with the rest".into());
    }
    drop(h);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn with_the_switch_off_the_tab_is_as_it_was() {
    let env = rules_env();
    env.set("payments_settle,gold_standard,capital_follows_rate");
    let dir = user("off");
    let h = open_money("pt-BR", &dir, Vec::new());
    assert!(!shows(&h, "Assumir a pasta"));
    assert!(shows(&h, "Histórico"), "the bank's three choices");
    assert!(shows(&h, "Regra de Taylor"));
    drop(h);
    let _ = std::fs::remove_dir_all(&dir);
}
