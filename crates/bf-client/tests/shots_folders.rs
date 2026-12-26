//! Prints of the government's folders: the months of service and the law the defence folder
//! proposes, the works and the research folders, and the list on the budget's tab; with
//! `BF_SHOTS_BEFORE`, the same screens with the switch off.
//! `cargo test -p bf-client --test shots_folders -- --ignored`; images in
//! `target/screenshots/folders/`.

#[path = "common/defence_folder.rs"]
mod defence_folder;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use bf_sim::game::GameCommand;
use bf_sim::research::Stage;
use defence_folder::{RULES, TAG, campaign};
use egui::Key;
use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "folders";
type H = egui_kittest::Harness<'static, bf_client::App>;

fn settle(h: &mut H) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn key(h: &mut H, key: Key) {
    h.key_press(key);
    settle(h);
}

/// Scrolls the page to the first text with `part`, if it shows.
fn reach(h: &mut H, part: &str) {
    for n in h
        .query_all(egui_kittest::kittest::by().label_contains(part))
        .take(1)
    {
        n.scroll_to_me();
    }
    settle(h);
}

fn click(h: &mut H, part: &str) {
    reach(h, part);
    assert!(click_containing(h, part), "{part}");
    settle(h);
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn the_folders_and_their_list() {
    let rules = rules_env::rules_env();
    let before = std::env::var("BF_SHOTS_BEFORE").is_ok();
    let off = RULES.replace(",folder_delegation", "");
    rules.set(if before { &off } else { RULES });
    let user = std::env::temp_dir().join(format!("bf-shots-folders-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut s = campaign(&data);
    let sizes = [
        ("pt-1920", egui::vec2(1920.0, 1080.0)),
        ("pt-1280", egui::vec2(1280.0, 720.0)),
    ];
    for (tag, size) in sizes {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Pastas", TAG);
        let mut h = harness(home, "pt-BR", size);
        open(&mut h, save);
        settle(&mut h);
        key(&mut h, Key::G);
        shot(&mut h, THEME, &format!("500-budget-top-{tag}"));
        reach(
            &mut h,
            if before {
                "Abrir Obras"
            } else {
                "Pasta da Pesquisa"
            },
        );
        shot(&mut h, THEME, &format!("500-budget-{tag}"));
        key(&mut h, Key::T);
        reach(&mut h, "Meses de serviço");
        shot(&mut h, THEME, &format!("501-forces-{tag}"));
        h.key_press_modifiers(egui::Modifiers::SHIFT, Key::B);
        settle(&mut h);
        shot(&mut h, THEME, &format!("502-works-{tag}"));
        reach(&mut h, "Só a minha lista");
        shot(&mut h, THEME, &format!("502-works-weights-{tag}"));
        if !before {
            click(&mut h, "Assumir a pasta");
            shot(&mut h, THEME, &format!("503-works-yours-{tag}"));
            key(&mut h, Key::B);
            reach(&mut h, "Pasta da Pesquisa");
            shot(&mut h, THEME, &format!("504-budget-works-yours-{tag}"));
        }
        key(&mut h, Key::Escape);
        key(&mut h, Key::R);
        shot(&mut h, THEME, &format!("505-research-{tag}"));
        key(&mut h, Key::R);
        if !before {
            key(&mut h, Key::J);
            click(&mut h, "Mudar a lei de serviço militar");
            shot(&mut h, THEME, &format!("506-law-offer-{tag}"));
        }
    }
    if !before {
        // A focus of the player's, already found out.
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
        for (tag, size) in sizes {
            let home = user.join(format!("{tag}-focus"));
            let save = write_campaign(&home, &s, "Pastas", TAG);
            let mut h = harness(home, "pt-BR", size);
            open(&mut h, save);
            settle(&mut h);
            key(&mut h, Key::R);
            shot(&mut h, THEME, &format!("507-focus-done-{tag}"));
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
