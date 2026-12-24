//! Prints of one panel for each action (P1): the nuclear programme in the Agendas and in the
//! forces tab, where its button leads, and the war window with the links to both.
//! `cargo test -p bf-client --release --test shots_one_panel -- --ignored`; images in
//! `target/screenshots/one-panel/`.

#[path = "common/aging_case.rs"]
mod aging_case;
#[path = "common/occupation_case.rs"]
mod occupation_case;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "one-panel";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn scroll_to(h: &mut egui_kittest::Harness<'_, bf_client::App>, part: &str) {
    for _ in 0..400 {
        if h.query_all(egui_kittest::kittest::by().label_contains(part))
            .next()
            .is_some()
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    let n = h
        .query_all(egui_kittest::kittest::by().label_contains(part))
        .next()
        .unwrap_or_else(|| panic!("{part}"));
    n.scroll_to_me();
    settle(h);
}

fn click(h: &mut egui_kittest::Harness<'_, bf_client::App>, part: &str) {
    scroll_to(h, part);
    h.query_all(
        egui_kittest::kittest::by()
            .label_contains(part)
            .role(egui::accesskit::Role::Button),
    )
    .next()
    .unwrap_or_else(|| panic!("no button {part}"))
    .click();
    settle(h);
}

/// Portuguese at 1920 × 1080, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn one_panel() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    let rules = |r: &str| unsafe { std::env::set_var("BF_RULES", r) };
    let user = std::env::temp_dir().join(format!("bf-shots-one-panel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    rules(aging_case::RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.enable_crisis();
    let nuclear = aging_case::untested_warheads(&data);
    rules(occupation_case::RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    let war = occupation_case::resisting(&mut data);
    for (locale, size, tag, title, open_forces, occupied, fronts) in [
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt-1920",
            "Programa nuclear",
            "Abrir as forças",
            "NOSSOS, OCUPADOS PELO INIMIGO",
            "2ª geração, rumo à 3ª",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Nuclear programme",
            "Open the forces",
            "OURS, HELD BY THE ENEMY",
            "2nd generation, moving to the 3rd",
        ),
    ] {
        rules(aging_case::RULES);
        let home = user.join(format!("nuclear-{tag}"));
        let save = write_campaign(&home, &nuclear, "Programa", "USA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        click(&mut h, title);
        shot(&mut h, THEME, &format!("780-agendas-{tag}"));
        click(&mut h, open_forces);
        shot(&mut h, THEME, &format!("781-forces-{tag}"));
        drop(h);

        rules(occupation_case::RULES);
        let home = user.join(format!("war-{tag}"));
        let save = write_campaign(&home, &war, "Guerra", "POL");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        settle(&mut h);
        // Up from the fronts: the caption at the top, its table in sight.
        scroll_to(&mut h, fronts);
        shot(&mut h, THEME, &format!("783-war-army-{tag}"));
        scroll_to(&mut h, occupied);
        shot(&mut h, THEME, &format!("782-war-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
