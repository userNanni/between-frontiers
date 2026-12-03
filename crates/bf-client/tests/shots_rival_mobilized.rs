//! Prints of IU3: the overview warns that Italy mobilized in its crisis with Yugoslavia, played,
//! and the click opens the forces' agenda with the mobilization asked.
//! `cargo test -p bf-client --release --test shots_rival_mobilized -- --ignored`; images in
//! `target/screenshots/overview/`.

#[path = "common/rival_case.rs"]
mod rival_case;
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
fn rival_mobilized() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", rival_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-rival-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = rival_case::rival(&data);
    for (locale, size, tag, warning) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "mobilizou na crise",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "mobilized in the crisis",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Iugoslávia", "YUG");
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
        shot(&mut h, THEME, &format!("423-rival-mobilized-{tag}"));
        h.query_all(egui_kittest::kittest::by().label_contains(warning))
            .next()
            .expect("the warning")
            .click();
        settle(&mut h);
        shot(&mut h, THEME, &format!("424-rival-mobilize-asked-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
