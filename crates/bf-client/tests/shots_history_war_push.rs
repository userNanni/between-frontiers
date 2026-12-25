//! Prints of the popular pressure for war in the Agendas (H5, `history_war_push`): China in
//! February 1925, Japan's open entry with a war milestone against it. The data has no war
//! milestone without a page source, so the print runs on a copy of `data/` whose Japanese
//! entry of 1925 (`peace_preservation`) carries one against China; the names on screen are that
//! entry's.
//! `cargo test -p bf-client --release --test shots_history_war_push -- --ignored`; images in
//! `target/screenshots/history_war_push/`.
//! Unix only: the game root links the real assets (`std::os::unix::fs::symlink`).
#![cfg(unix)]

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use std::path::Path;

use bf_client::App;
use bf_client::paths::Paths;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "war,crisis,negotiation,ai_peace,ai_crisis,ai_join_war,\
                     casus_belli,history_entries,history_pressure,history_war_push";

fn settle(h: &mut Harness<'_, App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// A game root with the real assets and a copy of `data/` with the war milestone.
fn game_root(dir: &Path) {
    copy_dir(&root().join("data"), &dir.join("data"));
    std::os::unix::fs::symlink(
        root().join("assets").canonicalize().unwrap(),
        dir.join("assets"),
    )
    .unwrap();
    let file = dir.join("data/history/entries.ron");
    let text = std::fs::read_to_string(&file).unwrap();
    let milestone = r#"source: "Peace Preservation Law of 22 April 1925")"#;
    assert!(text.contains(milestone), "the Japanese milestone");
    let text = text.replace(
        milestone,
        r#"source: "Peace Preservation Law of 22 April 1925", casus_belli: Some("CHN"))"#,
    );
    std::fs::write(file, text).unwrap();
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn history_war_push() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let tmp = std::env::temp_dir().join(format!("bf-shots-warpush-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let game = tmp.join("root");
    game_root(&game);
    // SAFETY: the client's entries come from `BF_ROOT`; the rules lock is held.
    unsafe { std::env::set_var("BF_ROOT", &game) };
    let data = bf_sim::data::GameData::load_with(&game, RULES).expect("game data");
    let mut s = bf_sim::game::Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(data.rules()),
    );
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "CHN".into() });
    while s.clock().date < Date::new(1925, 2, 2) {
        s.sim.step();
    }
    let rules = data.rules();
    let push = rules
        .ai_crisis
        .as_ref()
        .and_then(|c| c.push.as_deref())
        .expect("the popular pressure");
    let v = bf_client::history_view::read(
        s.world(),
        rules.politics.as_deref(),
        Some(push),
        None,
        "CHN",
        s.clock().date,
    )
    .expect("view");
    assert!(
        v.war_push
            .iter()
            .any(|p| p.by == "JAP" && p.against == "CHN" && p.share > 0.0),
        "Japan pushed to war against China: {:?}",
        v.war_push
    );
    for (locale, size, name, title, from) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "PRESSÃO POPULAR POR GUERRA",
            "Vem da entrada \"Lei de Preservação da Paz\", pelo marco \"Polícia política\"",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "POPULAR PRESSURE FOR WAR",
            "From the entry \"Peace Preservation Law\", for the milestone \"Political police\"",
        ),
    ] {
        let home = tmp.join(name);
        let save = write_campaign(&home, &s, "Pressão", "CHN");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(
            home.join("settings.ron"),
            format!("(locale: \"{locale}\", ui_scale: 100, map_labels: true, autosave: Off)"),
        )
        .unwrap();
        let paths = Paths::new(&game, home.clone(), home.clone());
        let mut h = Harness::builder()
            .with_size(size)
            .wgpu()
            .build_eframe(move |cc| App::new(cc, paths));
        h.set_render_cursor(false);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        h.query_all(egui_kittest::kittest::by().label(title))
            .next()
            .expect("the popular pressure")
            .scroll_to_me();
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(from))
            .next()
            .expect("where the pressure comes from");
        shot(
            &mut h,
            "history_war_push",
            &format!("252-history-war-push-{name}"),
        );
    }
    unsafe { std::env::remove_var("BF_ROOT") };
    let _ = std::fs::remove_dir_all(&tmp);
}
