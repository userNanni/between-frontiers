//! Prints of the grant of the citizen's status (CM3): Britain's colonies by community in January
//! 1926, the second step with what the grant does, and a grant waiting for January 2nd.
//! `cargo test -p bf-client --release --test shots_status -- --ignored`; images in
//! `target/screenshots/status/`.

#[path = "common/shots.rs"]
mod shots;
#[path = "common/status_case.rs"]
mod status_case;

use egui_kittest::kittest::{NodeT, Queryable};
use shots::*;

const THEME: &str = "status";

/// Clicks the first button labelled `text` (or containing it, with `exact` false).
fn press(h: &mut egui_kittest::Harness<'_, bf_client::App>, text: &str, exact: bool) {
    let by = || {
        if exact {
            egui_kittest::kittest::by().label(text)
        } else {
            egui_kittest::kittest::by().label_contains(text)
        }
    };
    let n = h
        .query_all(by())
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .unwrap_or_else(|| panic!("button {text}"));
    n.scroll_to_me();
    h.run_steps(4);
    h.query_all(by())
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .unwrap()
        .click();
}

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn grant_of_status() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", status_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-status-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = status_case::colonies(&data);
    let (g, _) = status_case::granted(&data);
    const LANGS: [(&str, egui::Vec2, &str, &str, &str); 2] = [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Conceder o estatuto de cidadão…",
            "Conceder…",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Grant the citizen's status…",
            "Grant…",
        ),
    ];
    for (locale, size, tag, decision, grant) in LANGS {
        let home = user.join(format!("before-{tag}"));
        let save = write_campaign(&home, &s, "Estatuto", "GBR");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        press(&mut h, decision, false);
        settle(&mut h);
        shot(&mut h, THEME, &format!("350-status-decision-{tag}"));
        press(&mut h, grant, true);
        settle(&mut h);
        shot(&mut h, THEME, &format!("351-status-confirm-{tag}"));

        let home = user.join(format!("after-{tag}"));
        let save = write_campaign(&home, &g, "Estatuto", "GBR");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        press(&mut h, decision, false);
        settle(&mut h);
        shot(&mut h, THEME, &format!("352-status-granted-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
