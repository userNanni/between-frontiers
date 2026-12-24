//! Prints of the historical characters in the Agendas (H7b, `characters`): Italy in February
//! 1925, what each character changes: Mussolini in office adds to the legitimacy, the others not in place yet.
//! `cargo test -p bf-client --release --test shots_character_effects -- --ignored`; images in
//! `target/screenshots/character_effects/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "history_entries,characters";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn character_effects() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let s = session("ITA", Date::new(1925, 2, 2), switches);
    let ita = s
        .world()
        .countries
        .iter()
        .position(|(_, c)| c.tag == "ITA")
        .expect("ITA");
    assert!(
        s.world().characters.head(ita).is_some(),
        "Mussolini in office"
    );
    let user = std::env::temp_dir().join(format!("bf-shots-characters-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name, title) in [
        ("pt-BR", egui::vec2(1600.0, 900.0), "pt", "Adolf Hitler ("),
        ("en", egui::vec2(1280.0, 720.0), "en-1280", "Adolf Hitler ("),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Personagens", "ITA");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        // The characters of other countries come folded.
        let others = if locale == "en" {
            "Of other countries ("
        } else {
            "De outros países ("
        };
        for click in [false, true] {
            let fold = h
                .query_all(egui_kittest::kittest::by().label_contains(others))
                .next()
                .expect("the other countries");
            if click {
                fold.click();
            } else {
                fold.scroll_to_me();
            }
            settle(&mut h);
        }
        h.query_all(egui_kittest::kittest::by().label_contains(title))
            .next()
            .expect("the characters")
            .scroll_to_me();
        settle(&mut h);
        shot(
            &mut h,
            "character_effects",
            &format!("255-character-effects-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
