//! The works folder on the government's works tab and the research folder on the technology tree
//! (`folder_delegation`): each lever says whose it is and is taken or handed back, a focus already
//! found out is said to be, and all fit from 960 × 540 to 4K in both languages.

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
use bf_sim::game::GameCommand;
use bf_sim::research::Stage;
use egui::Key;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

/// The technology tree covers the figures of the top bar.
const TREE: Option<&str> = Some("research-panel");

type H = egui_kittest::Harness<'static, bf_client::App>;

fn open(s: &bf_sim::game::Session, locale: &str, user: &std::path::Path) -> H {
    let start = Date::new(1925, 1, 1);
    let mut save = saves::create(&user.join("saves"), "Pastas", 7, start).unwrap();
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

/// The government's works tab, by its keys: the outliner and the figures also say "Works".
fn works(h: &mut H) {
    key(h, Key::G);
    h.key_press_modifiers(egui::Modifiers::SHIFT, Key::B);
    h.run_steps(4);
    settle(h);
}

fn user(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("bf-folder-works-{name}-{}", std::process::id()));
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

/// Presses the switch on the left of `label`: the switch itself has no name.
fn flip(h: &mut H, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run_steps(8);
    let pos = h.get_by_label(label).rect().left_center() - egui::vec2(24.0, 0.0);
    h.event(egui::Event::PointerMoved(pos));
    h.run_steps(1);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
    }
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

/// Fits at every size; the texts are checked on `sheet` when the window lies over the HUD.
fn fits(h: &mut H, what: &str, sheet: Option<&str>, failures: &mut Vec<String>) {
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
        failures.extend(match sheet {
            Some(name) => no_overlapping_text_on(h, name, &case),
            None => no_overlapping_text(h, &case),
        });
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn the_works_levers_are_taken_and_handed_back() {
    let env = rules_env();
    env.set(RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = campaign(&data);
    let mut failures = Vec::new();
    for (locale, take, back, take_all, back_all, [order, weights], [segmented, only_mine]) in [
        (
            "pt-BR",
            "Assumir",
            "Devolver à pasta",
            "Assumir a pasta",
            "Devolver a pasta",
            ["Ordem das obras", "Pesos das obras novas"],
            [
                "Ordem de chegada (regra)",
                "Só a minha lista (a regra não propõe obra nova)",
            ],
        ),
        (
            "en",
            "Take over",
            "Hand back",
            "Take the folder",
            "Hand the folder back",
            ["Order of the works", "Weights of new works"],
            [
                "Order of arrival (rule)",
                "Only my list (the rule proposes no new work)",
            ],
        ),
    ] {
        let dir = user(locale);
        let mut h = open(&s, locale, &dir);
        works(&mut h);
        if shows(&h, segmented) {
            failures.push(format!("{locale}: two controls for the order"));
        }
        // "Only my list" sits under the head that says whose the weights are, and takes them.
        let y = |h: &H, l: &str| h.get_by_label(l).rect().center().y;
        let (head, mine) = (y(&h, &format!("{take}: {weights}")), y(&h, only_mine));
        if !(0.0..80.0).contains(&(mine - head)) {
            failures.push(format!(
                "{locale}: \"{only_mine}\" at {mine}, the head at {head}"
            ));
        }
        flip(&mut h, only_mine);
        if !shows(&h, &format!("{back}: {weights}")) {
            failures.push(format!(
                "{locale}: \"{only_mine}\" did not take the weights"
            ));
        }
        flip(&mut h, only_mine);
        click(&mut h, &format!("{back}: {weights}"));
        // Taken at the rule's own weights, they are the player's all the same.
        click(&mut h, &format!("{take}: {weights}"));
        if !shows(&h, &format!("{back}: {weights}")) || !shows(&h, &format!("{take}: {order}")) {
            failures.push(format!("{locale}: taking the weights took something else"));
        }
        click(&mut h, take_all);
        for l in [order, weights] {
            if !shows(&h, &format!("{back}: {l}")) {
                failures.push(format!("{locale}: {l} was not taken with the folder"));
            }
        }
        top(&mut h);
        fits(
            &mut h,
            &format!("{locale} works taken"),
            None,
            &mut failures,
        );
        click(&mut h, back_all);
        for l in [order, weights] {
            if !shows(&h, &format!("{take}: {l}")) {
                failures.push(format!("{locale}: {l} did not go back with the folder"));
            }
        }
        top(&mut h);
        fits(
            &mut h,
            &format!("{locale} works delegated"),
            None,
            &mut failures,
        );
        drop(h);
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_focus_is_taken_and_handed_back_and_says_when_it_is_found_out() {
    let env = rules_env();
    env.set(RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut s = campaign(&data);
    // A focus the player chose, already found out.
    let ci = s
        .world()
        .countries
        .iter()
        .position(|(_, c)| c.tag == TAG)
        .unwrap();
    let known = s.world().research.stage[ci]
        .iter()
        .position(|t| *t != Stage::Unknown)
        .expect("France knows something in 1926") as u16;
    s.submit(GameCommand::SetResearch {
        tag: TAG.into(),
        tech: Some(known),
    });
    let mut failures = Vec::new();
    for (locale, take, back, done) in [
        (
            "pt-BR",
            "Assumir: Foco da pesquisa",
            "Devolver à pasta: Foco da pesquisa",
            "Foco concluído",
        ),
        (
            "en",
            "Take over: Research focus",
            "Hand back: Research focus",
            "Focus completed",
        ),
    ] {
        let dir = user(&format!("focus-{locale}"));
        let mut h = open(&s, locale, &dir);
        key(&mut h, Key::R);
        if !shows(&h, back) || !says(&h, done) {
            failures.push(format!("{locale}: a focus found out is not said to be"));
        }
        fits(
            &mut h,
            &format!("{locale} focus taken"),
            TREE,
            &mut failures,
        );
        click(&mut h, back);
        if !shows(&h, take) || says(&h, done) {
            failures.push(format!("{locale}: the focus did not go back"));
        }
        fits(
            &mut h,
            &format!("{locale} focus delegated"),
            TREE,
            &mut failures,
        );
        click(&mut h, take);
        if !shows(&h, back) {
            failures.push(format!("{locale}: the focus was not taken"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn with_the_switch_off_the_works_and_the_tree_are_as_they_were() {
    let env = rules_env();
    env.set("war,crisis,forces,ai_budget,ai_mobilise,reserve_cohorts");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = campaign(&data);
    let dir = user("off");
    let mut h = open(&s, "pt-BR", &dir);
    key(&mut h, Key::R);
    assert!(!says(&h, "Assumir") && !says(&h, "Pasta da Pesquisa"));
    key(&mut h, Key::Escape);
    works(&mut h);
    assert!(shows(&h, "Ordem de chegada (regra)") && !shows(&h, "Assumir a pasta"));
    drop(h);
    let _ = std::fs::remove_dir_all(&dir);
}
