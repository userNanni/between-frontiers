//! Prints of the campaigns screen with the starting rule (H8): the new campaign's form with the
//! rule as it opens and chosen on, and a saved campaign's panel.
//! `cargo test -p bf-client --test shots_new_campaign -- --ignored`; images in
//! `target/screenshots/new_campaign/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn new_campaign() {
    let env = rules_env::rules_env();
    env.set("");
    let user = std::env::temp_dir().join(format!("bf-shots-new-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name, new, option) in [
        (
            "pt-BR",
            egui::vec2(1280.0, 720.0),
            "pt-1280",
            "Nova campanha",
            "Pressão histórica",
        ),
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt-1920",
            "Nova campanha",
            "Pressão histórica",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "New campaign",
            "Historical pressure",
        ),
    ] {
        let home = user.join(name);
        let start = Date::new(1925, 1, 1);
        let mut save =
            saves::create_with(&home.join("saves"), "Itália", 7, start, Some(false)).unwrap();
        save.meta.player = Some("ITA".into());
        saves::write(&save).unwrap();
        let mut h = harness(home, locale, size);
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Saves, &ctx);
        h.run_steps(4);
        shot(
            &mut h,
            "new_campaign",
            &format!("488-saved-campaign-{name}"),
        );
        h.query_all(egui_kittest::kittest::by().label_contains(new))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .expect("the button of the form")
            .click();
        h.run_steps(4);
        shot(&mut h, "new_campaign", &format!("488-new-campaign-{name}"));
        h.query_all(egui_kittest::kittest::by().label_contains(option))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::RadioButton)
            .expect("the option")
            .click();
        h.run_steps(4);
        shot(
            &mut h,
            "new_campaign",
            &format!("488-new-campaign-rule-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
