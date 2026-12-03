//! Prints of the resistance in occupied land (FN7) in the state panel and of the memory of war
//! (FN8) in the country panel's relations: Poland, played, half a year after an ally of
//! Czechoslovakia took Polish land.
//! `cargo test -p bf-client --release --test shots_occupation -- --ignored`; images in
//! `target/screenshots/occupation/`.

#[path = "common/occupation_case.rs"]
mod occupation_case;
#[path = "common/shots.rs"]
mod shots;

use bf_client::screens::Screen;
use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "occupation";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn scroll_to(h: &mut egui_kittest::Harness<'_, bf_client::App>, part: &str) {
    for _ in 0..400 {
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label_contains(part))
            .next()
        {
            n.scroll_to_me();
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    settle(h);
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn resistance_and_memory() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", occupation_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-occupation-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = occupation_case::resisting(&mut data);
    let state = occupation_case::resisting_state(&s);
    for (locale, size, tag, note, memory) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "pega em armas",
            "MEMÓRIA DA GUERRA",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "take up arms",
            "MEMORY OF WAR",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Ocupação", "POL");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        let started = std::time::Instant::now();
        while h.state().shared.world.is_none() && started.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        {
            let app = h.state_mut();
            let world = app.shared.world.as_ref().expect("world");
            match &mut app.screen {
                Screen::Game(g) => g.select_state(world, state),
                _ => panic!("not in a campaign"),
            }
        }
        settle(&mut h);
        scroll_to(&mut h, note);
        shot(&mut h, THEME, &format!("422-resistance-{tag}"));
        let pol = h
            .state()
            .shared
            .world
            .as_ref()
            .and_then(|w| w.countries.iter().position(|c| c.tag() == "POL"));
        if let Screen::Game(g) = &mut h.state_mut().screen {
            g.select(pol);
        }
        h.hover_at(egui::pos2(size.x / 2.0, size.y - 100.0));
        settle(&mut h);
        scroll_to(&mut h, memory);
        shot(&mut h, THEME, &format!("423-war-memory-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
