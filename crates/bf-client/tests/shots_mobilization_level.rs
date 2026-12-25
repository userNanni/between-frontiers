//! Prints of the level of mobilization in the forces tab and of the journal's entry that leads to
//! it (`mobilization_levels`): the Soviet Union at war with Poland, the reserve put in for the
//! screen. `cargo test -p bf-client --test shots_mobilization_level -- --ignored`; images in
//! `target/screenshots/levels/`.

#[path = "common/shots.rs"]
mod shots;
#[path = "common/war_rules.rs"]
mod war_rules;

use bf_sim::game::GameCommand;
use egui_kittest::kittest::Queryable;
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn mobilization_level() {
    let rules = format!("{},mobilization_levels", war_rules::ON);
    // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
    unsafe { std::env::set_var("BF_RULES", &rules) };
    let mut session = war_rules::at_war(&rules);
    session.submit(GameCommand::SetMobilization {
        tag: war_rules::TAG.into(),
        level: 1,
    });
    session.sim.step();
    let user = std::env::temp_dir().join(format!("bf-shots-levels-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name) in [
        ("pt-BR", egui::vec2(960.0, 540.0), "pt-960"),
        ("pt-BR", egui::vec2(1280.0, 720.0), "pt-1280"),
        ("pt-BR", egui::vec2(1920.0, 1080.0), "pt-1920"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280"),
        ("en", egui::vec2(1920.0, 1080.0), "en-1920"),
    ] {
        let pt = locale == "pt-BR";
        let home = user.join(name);
        let save = write_campaign(&home, &session, "Nível", war_rules::TAG);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::J);
        h.run_steps(8);
        let entry = if pt {
            "Mobilização em curso"
        } else {
            "Mobilization under way"
        };
        assert!(click_containing(&mut h, entry), "{name}: no {entry}");
        h.run_steps(8);
        shot(&mut h, "levels", &format!("491-level-journal-{name}"));
        h.key_press(egui::Key::J);
        h.run_steps(4);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(8);
        shot(&mut h, "levels", &format!("492-level-tab-{name}"));
        let level = if pt { "3. Geral" } else { "3. General" };
        // The button, below the table's row of the same name.
        h.query_all(egui_kittest::kittest::by().label_contains(level))
            .last()
            .unwrap_or_else(|| panic!("{name}: no {level}"))
            .click();
        h.run_steps(8);
        shot(&mut h, "levels", &format!("493-level-picked-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
