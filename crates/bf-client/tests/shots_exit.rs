//! Prints of FN16: the overview warns that Yugoslavia left its pact with Romania, played, and the
//! click opens the agreements screen on the pacts other countries left.
//! `cargo test -p bf-client --release --test shots_exit -- --ignored`; images in
//! `target/screenshots/overview/`.

#[path = "common/exit_case.rs"]
mod exit_case;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "overview";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn exit() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", exit_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-exit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = exit_case::exit(&data, "ROM");
    for (locale, size, tag, warning, section) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Pacto rompido",
            "Pactos deixados por outros países",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Pact broken",
            "Pacts other countries left",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Romênia", "ROM");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        for _ in 0..400 {
            if h.query_all(egui_kittest::kittest::by().label_contains(warning))
                .next()
                .is_some()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        settle(&mut h);
        shot(&mut h, THEME, &format!("436-partner-left-{tag}"));
        h.query_all(egui_kittest::kittest::by().label_contains(warning))
            .next()
            .expect("the warning")
            .click();
        settle(&mut h);
        // The section, scrolled into view.
        for _ in 0..12 {
            if h.query_all(egui_kittest::kittest::by().label_contains(section))
                .next()
                .is_some_and(|n| n.rect().top() > 80.0 && n.rect().top() < size.y * 0.5)
            {
                break;
            }
            h.event(egui::Event::PointerMoved(egui::pos2(
                size.x * 0.5,
                size.y * 0.5,
            )));
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
            h.run_steps(2);
        }
        settle(&mut h);
        shot(&mut h, THEME, &format!("437-agreements-exits-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
