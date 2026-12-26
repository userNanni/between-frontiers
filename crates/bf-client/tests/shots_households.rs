//! Prints of the population panel's section on how the households live, with the switch
//! `households_spend_spare` on. `cargo test -p bf-client --release --test shots_households --
//! --ignored`; images in `target/screenshots/households/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Germany in March 1926, Portuguese at 1600 × 900 and English at 1280 × 720, scrolled to the
/// section and with the pointer on its first line.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn households_by_profession() {
    let user = std::env::temp_dir().join(format!("bf-shots-households-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut switches = bf_sim::data::GameData::load(&root())
        .expect("game data")
        .switches;
    switches.households_spend_spare = true;
    let s = session("GER", Date::new(1926, 3, 2), switches);
    for (locale, size, tag, title) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Como vivem as famílias",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "How households live",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Famílias", "GER");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::Y);
        settle(&mut h);
        let found = |h: &egui_kittest::Harness<'_, bf_client::App>| {
            h.query_by_label_contains(title).map(|n| n.rect())
        };
        found(&h).expect("the section");
        h.get_by_label_contains(title).scroll_to_me();
        settle(&mut h);
        shot(&mut h, "households", &format!("330-households-{tag}"));
        let at = found(&h).expect("the section").left_bottom() + egui::vec2(60.0, 32.0);
        h.event(egui::Event::PointerMoved(at));
        settle(&mut h);
        shot(&mut h, "households", &format!("331-households-tip-{tag}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
