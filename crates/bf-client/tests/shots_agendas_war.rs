//! Prints of the third batch: the overview and the Agendas of a country at war, and those of one
//! under a demand. `cargo test -p bf-client --release --test shots_agendas_war -- --ignored`;
//! images in `target/screenshots/agendas/`.

#[path = "common/rival_case.rs"]
mod rival_case;
#[path = "common/shots.rs"]
mod shots;
#[path = "common/war_case.rs"]
mod war_case;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "agendas";
const RULES: &str = "forces,crisis,war,fronts,scorched_earth";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn agendas() {
    let user = std::env::temp_dir().join(format!("bf-shots-agendas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (rules, player, name) in [
        (RULES, "SOV", "275-war"),
        (rival_case::RULES, "YUG", "276-crisis"),
    ] {
        // SAFETY: the client takes its switches from `BF_RULES`; one thread.
        unsafe { std::env::set_var("BF_RULES", rules) };
        let data = bf_sim::data::GameData::load(&root()).expect("game data");
        let s = if player == "SOV" {
            war_case::at_war(&data)
        } else {
            rival_case::rival(&data)
        };
        for (locale, size, tag, notice) in [
            (
                "pt-BR",
                egui::vec2(1920.0, 1080.0),
                "pt-1920",
                ["Em guerra contra", "cabe a nós"],
            ),
            (
                "en",
                egui::vec2(1280.0, 720.0),
                "en-1280",
                ["At war with", "ours to answer"],
            ),
        ] {
            let home = user.join(format!("{player}-{tag}"));
            let save = write_campaign(&home, &s, "Agendas", player);
            let mut h = harness(home, locale, size);
            open(&mut h, save);
            for _ in 0..400 {
                let seen = notice.iter().any(|n| {
                    h.query_all(egui_kittest::kittest::by().label_contains(n))
                        .next()
                        .is_some()
                });
                if seen {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
                h.run_steps(1);
            }
            settle(&mut h);
            shot(&mut h, THEME, &format!("{name}-overview-{tag}"));
            h.key_press(egui::Key::J);
            settle(&mut h);
            shot(&mut h, THEME, &format!("{name}-{tag}"));
        }
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
