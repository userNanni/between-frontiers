//! The government's folders listed on the budget's tab (`folder_delegation`): who decides in each,
//! the way to its page, and all of it fitting from 960 × 540 to 4K in both languages.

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

fn user(name: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join(format!("bf-folders-overview-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn shows(h: &H, label: &str) -> bool {
    nodes(h).iter().any(|n| n.label == label)
}

fn click(h: &mut H, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run_steps(8);
    h.get_by_label(label).click();
    h.run_steps(4);
    settle(h);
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
fn the_budget_lists_the_folders_and_opens_each_page() {
    let env = rules_env();
    env.set(RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = campaign(&data);
    let mut failures = Vec::new();
    for (locale, open_word, take_all, all_theirs, all_yours, treasury, folders, focus) in [
        (
            "pt-BR",
            "Abrir",
            "Assumir a pasta",
            "a pasta decide tudo",
            "tudo com você",
            "Pasta da Fazenda",
            [
                "Pasta da Moeda",
                "Pasta do Comércio",
                "Pasta da Defesa",
                "Pasta das Obras",
                "Pasta da Pesquisa",
            ],
            "Assumir: Foco da pesquisa",
        ),
        (
            "en",
            "Open",
            "Take the folder",
            "the folder decides everything",
            "all yours",
            "Treasury folder",
            [
                "Money folder",
                "Trade folder",
                "Defence folder",
                "Works folder",
                "Research folder",
            ],
            "Take over: Research focus",
        ),
    ] {
        let dir = user(locale);
        let mut h = open(&s, locale, &dir);
        key(&mut h, Key::G);
        settle(&mut h);
        let [_, _, _, works, research] = folders;
        // The treasury's levers are on this tab: listed, with nothing to open.
        if !shows(&h, &format!("{treasury}: {all_theirs}"))
            || shows(&h, &format!("{open_word}: {treasury}"))
        {
            failures.push(format!(
                "{locale}: the treasury is not listed as on this tab"
            ));
        }
        for f in folders {
            if !shows(&h, &format!("{f}: {all_theirs}")) {
                failures.push(format!("{locale}: {f} is not listed as deciding"));
            }
        }
        // Beside the levers, under the accounts, with one way to the works.
        let half = 800.0;
        for n in nodes(&h) {
            if folders
                .iter()
                .any(|f| n.label.starts_with(&format!("{f}: ")))
                && n.rect.left() > half
            {
                failures.push(format!("{locale}: \"{}\" in the levers' column", n.label));
            }
        }
        if shows(&h, "Abrir Obras") || shows(&h, "Open Works") {
            failures.push(format!("{locale}: a second link to the works"));
        }
        fits(
            &mut h,
            &format!("{locale} folders delegated"),
            &mut failures,
        );
        // The works' page: taken there, and the list says so.
        click(&mut h, &format!("{open_word}: {works}"));
        click(&mut h, take_all);
        key(&mut h, Key::B);
        settle(&mut h);
        if !shows(&h, &format!("{works}: {all_yours}")) {
            failures.push(format!("{locale}: the works taken are not said to be"));
        }
        // The technology tree is another window: it takes this one's place.
        click(&mut h, &format!("{open_word}: {research}"));
        if !shows(&h, focus) || shows(&h, &format!("{open_word}: {works}")) {
            failures.push(format!("{locale}: the research did not open in its place"));
        }
        // Its sheet leaves the country's figures in sight, on a screen with room for both.
        for (w, hh) in [(1280.0, 720.0), (1600.0, 900.0)] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let all = nodes(&h);
            let rect = |name: &str| all.iter().find(|n| n.label == name).map(|n| n.rect);
            match (rect("research-panel"), rect("country-figures")) {
                (Some(sheet), Some(figures)) if sheet.top() >= figures.bottom() => {}
                (sheet, figures) => failures.push(format!(
                    "{locale} {w}×{hh}: the research at {sheet:?} over the figures at {figures:?}"
                )),
            }
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn with_the_switch_off_the_budget_lists_no_folder() {
    let env = rules_env();
    env.set("war,crisis,forces,ai_budget,ai_mobilise,reserve_cohorts");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = campaign(&data);
    let dir = user("off");
    let mut h = open(&s, "pt-BR", &dir);
    key(&mut h, Key::G);
    settle(&mut h);
    assert!(nodes(&h).iter().all(|n| !n.label.contains("Pasta d")));
    drop(h);
    let _ = std::fs::remove_dir_all(&dir);
}
