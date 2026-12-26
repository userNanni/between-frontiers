//! Prints of the three war rules in the forces tab: the pay of the men called, the ceiling of
//! the call-up and the front's ammunition, rationed and not. The scenario is put in for the print
//! (`common/war_rules.rs`). `cargo test -p bf-client --release --test shots_war_rules --
//! --ignored`; images in `target/screenshots/forces/`.

#[path = "common/shots.rs"]
mod shots;
#[path = "common/war_rules.rs"]
mod war_rules;

use egui_kittest::kittest::Queryable;
use shots::*;

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn the_war_rules_in_the_forces_tab() {
    // With the routes to the fronts, which the ammunition's link leads to.
    let rules = format!("{},supply_path", war_rules::ON);
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", &rules) };
    let user = std::env::temp_dir().join(format!("bf-shots-war-rules-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut s = war_rules::at_war(&rules);
    let (small, large) = (egui::vec2(1280.0, 720.0), egui::vec2(1920.0, 1080.0));
    for (locale, size, name, mille) in [
        ("pt-BR", small, "pt-1280", 400),
        ("pt-BR", large, "pt-1920", 400),
        ("en", small, "en-1280", 400),
        ("en", large, "en-1920", 400),
        ("pt-BR", small, "pt-1280-stocked", 3_200),
    ] {
        war_rules::ammunition(&mut s, mille, 550);
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Regras", war_rules::TAG);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        settle(&mut h);
        let row = if locale == "en" {
            "stay at work"
        } else {
            "ficam no trabalho"
        };
        h.query_all(egui_kittest::kittest::by().label_contains(row))
            .next()
            .expect("the ceiling of the call-up")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, "forces", &format!("267-war-rules-{name}"));
        let link = if locale == "en" {
            "See the fronts"
        } else {
            "Ver as frentes"
        };
        h.get_by_label(link).scroll_to_me();
        settle(&mut h);
        shot(&mut h, "forces", &format!("268-ammo-link-{name}"));
        h.get_by_label(link).click();
        settle(&mut h);
        shot(&mut h, "forces", &format!("269-ammo-fronts-{name}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
