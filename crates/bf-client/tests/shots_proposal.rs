//! Prints of FN15 on screen: the overview warns of Germany's proposal to Poland, played, waiting
//! at the table in January 1925, and the click opens it in the journal.
//! `cargo test -p bf-client --release --test shots_proposal -- --ignored`; images in
//! `target/screenshots/overview/`.

#[path = "common/proposal_case.rs"]
mod proposal_case;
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
fn proposal() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", proposal_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-proposal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = proposal_case::asked(&data);
    for (locale, size, tag, warning) in [
        ("pt-BR", egui::vec2(1600.0, 900.0), "pt", "Alemanha propõe"),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Germany proposes",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Polônia", "POL");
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
        shot(&mut h, THEME, &format!("425-proposal-{tag}"));
        h.query_all(egui_kittest::kittest::by().label_contains(warning))
            .next()
            .expect("the proposal")
            .click();
        settle(&mut h);
        shot(&mut h, THEME, &format!("426-proposal-opened-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
