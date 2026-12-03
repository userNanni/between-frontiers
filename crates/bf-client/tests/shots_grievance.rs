//! Prints of the blockade grievance (NB1) in the country panel's relations: the United States in
//! January 1926, after a year of Britain's blockade of Germany cut their trade with it.
//! `cargo test -p bf-client --release --test shots_grievance -- --ignored`; images in
//! `target/screenshots/grievance/`.

#[path = "common/grievance_case.rs"]
mod grievance_case;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "grievance";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn grievance_in_the_relations() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", grievance_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-grievance-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = grievance_case::grieved(&data);
    for (locale, size, tag, line, source) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "O neutro cujo comércio",
            "Fonte:",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "A neutral whose trade",
            "Source:",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Agravo", "USA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        let banner = egui::pos2(54.0, 42.0);
        h.hover_at(banner);
        h.run_steps(1);
        h.drag_at(banner);
        h.run_steps(1);
        h.drop_at(banner);
        h.hover_at(egui::pos2(size.x / 2.0, size.y - 100.0));
        settle(&mut h);
        for _ in 0..400 {
            if let Some(n) = h
                .query_all(egui_kittest::kittest::by().label_contains(source))
                .last()
            {
                n.scroll_to_me();
            }
            if h.query_all(egui_kittest::kittest::by().label_contains(line))
                .next()
                .is_some()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        h.query_all(egui_kittest::kittest::by().label_contains(line))
            .next()
            .expect("the grievance's note")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("370-grievance-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}

/// MF5b: the ships sunk, in the same panel. Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn ships_sunk_in_the_relations() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", grievance_case::RULES_SUNK) };
    let user = std::env::temp_dir().join(format!("bf-shots-sunk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = grievance_case::sinking(&data);
    for (locale, size, tag, line, source) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Os submarinos que atacam",
            "Fonte:",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Submarines raiding",
            "Source:",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Agravo", "USA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        let banner = egui::pos2(54.0, 42.0);
        h.hover_at(banner);
        h.run_steps(1);
        h.drag_at(banner);
        h.run_steps(1);
        h.drop_at(banner);
        h.hover_at(egui::pos2(size.x / 2.0, size.y - 100.0));
        settle(&mut h);
        for _ in 0..400 {
            if let Some(n) = h
                .query_all(egui_kittest::kittest::by().label_contains(source))
                .last()
            {
                n.scroll_to_me();
            }
            if h.query_all(egui_kittest::kittest::by().label_contains(line))
                .next()
                .is_some()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        h.query_all(egui_kittest::kittest::by().label_contains(line))
            .next()
            .expect("the note on the ships sunk")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("432-ships-sunk-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
