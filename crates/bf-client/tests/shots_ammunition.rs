//! Prints of the overview's and the war window's warnings of rationed ammunition
//! (`depot_ammunition`): the Soviet Union at war with Poland. The depot and what the market delivers are put in for the screen.
//! `cargo test -p bf-client --test shots_ammunition -- --ignored`; images in
//! `target/screenshots/ammunition/`.

#[path = "common/shots.rs"]
mod shots;
#[path = "common/war_rules.rs"]
mod war_rules;

use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn ammunition_warning() {
    // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
    unsafe { std::env::set_var("BF_RULES", war_rules::ON) };
    let mut session = war_rules::at_war(war_rules::ON);
    war_rules::ammunition(&mut session, 400, 550);
    let user = std::env::temp_dir().join(format!("bf-shots-ammo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name) in [
        ("pt-BR", egui::vec2(1280.0, 720.0), "pt-1280"),
        ("pt-BR", egui::vec2(1920.0, 1080.0), "pt-1920"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280"),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &session, "Munição", war_rules::TAG);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        shot(
            &mut h,
            "ammunition",
            &format!("490-ammunition-overview-{name}"),
        );
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        h.run_steps(8);
        shot(&mut h, "ammunition", &format!("489-ammunition-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
