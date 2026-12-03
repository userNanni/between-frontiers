//! Prints of the late deaths of the fallout (N11): the state panel of the Polish state Germany's
//! warhead hit, in January 1927 (the war over since 1925), with the productivity lost, the deaths
//! committed there and Poland's late dead; and the war window in April 1925 with a January's
//! deaths written in by hand (`late_case::at_war_with_late`), to show its lines.
//! `cargo test -p bf-client --release --test shots_late -- --ignored`; images in
//! `target/screenshots/late/`.

#[path = "common/late_case.rs"]
mod late_case;
#[path = "common/shots.rs"]
mod shots;

use bf_client::screens::Screen;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "late";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn late_deaths() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", late_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-late-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    let peace = late_case::struck(&mut data, Date::new(1927, 1, 20));
    let hit = late_case::hit_state(&peace);
    let war = late_case::at_war_with_late(&mut data);
    for (locale, size, tag, here, theirs) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "mortes comprometidas aqui",
            "Precipitação nuclear",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "deaths committed here",
            "Nuclear fallout",
        ),
    ] {
        let home = user.join(format!("peace-{tag}"));
        let save = write_campaign(&home, &peace, "Precipitação", "GER");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        {
            let app = h.state_mut();
            let world = app.shared.world.as_ref().expect("world");
            match &mut app.screen {
                Screen::Game(g) => g.select_state(world, hit),
                _ => panic!("not in a campaign"),
            }
        }
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(here))
            .next()
            .expect("the committed deaths")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("380-late-state-{tag}"));

        let home = user.join(format!("war-{tag}"));
        let save = write_campaign(&home, &war, "Precipitação", "GER");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label(theirs))
            .last()
            .expect("the fallout's heading")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("381-late-war-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
