//! Prints of the staff school in the forces tab (FN6): France funds its school with 4 % of the
//! military budget.
//! `cargo test -p bf-client --release --test shots_officer_school -- --ignored`; images in
//! `target/screenshots/officer_school/`.

#[path = "common/school_case.rs"]
mod school_case;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "officer_school";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn the_school_in_the_forces_tab() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", school_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-school-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = school_case::funded(&data);
    for (locale, size, tag, note) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "A turma aprende o que a escola ensina",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "The class learns what the school teaches",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Escola", "FRA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        settle(&mut h);
        for _ in 0..2 {
            h.query_all(egui_kittest::kittest::by().label_contains(note))
                .next()
                .expect("the school's note")
                .scroll_to_me();
            settle(&mut h);
        }
        shot(&mut h, THEME, &format!("435-officer-school-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
