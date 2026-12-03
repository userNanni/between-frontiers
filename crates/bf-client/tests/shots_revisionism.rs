//! Prints of the revisionism (FN18) and the drive to rearm (IA15, FN21) in the country panel's
//! relations: Germany, an AI, seen by France in February 1926, its revisionist support at 100
//! per mille.
//! `cargo test -p bf-client --release --test shots_revisionism -- --ignored`; images in
//! `target/screenshots/relations/`.

#[path = "common/revisionism_case.rs"]
mod revisionism_case;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "relations";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn revisionism_in_the_relations() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", revisionism_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-revisionism-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = revisionism_case::revisionist(&data);
    for (locale, size, tag, line, source) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "vêm do revisionismo",
            "Fonte:",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "comes from revisionism",
            "Source:",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Revisionismo", "FRA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        // Germany's panel, as a click on it opens it.
        let started = std::time::Instant::now();
        while h.state().shared.world.is_none() && started.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        let ger = h
            .state()
            .shared
            .world
            .as_ref()
            .and_then(|w| w.countries.iter().position(|c| c.tag() == "GER"));
        if let bf_client::screens::Screen::Game(g) = &mut h.state_mut().screen {
            g.select(ger);
        }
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
            .expect("the drive's note")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("420-revisionism-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
