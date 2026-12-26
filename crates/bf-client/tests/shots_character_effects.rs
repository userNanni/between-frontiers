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
        // The parts of the legitimacy, on the hover of its block in the top bar.
        h.key_press(egui::Key::J);
        let layout = &mut h.state_mut().shared.hud.layout;
        let mut tiles = vec!["legitimacy".to_owned()];
        tiles.extend(layout.tiles().iter().map(|k| (*k).to_owned()));
        layout.set_tiles(tiles);
        settle(&mut h);
        let block = if locale == "en" {
            "Legitimacy: "
        } else {
            "Legitimidade: "
        };
        h.query_all(egui_kittest::kittest::by().label_contains(block))
            .next()
            .expect("the legitimacy block")
            .hover();
        settle(&mut h);
        shot(
            &mut h,
            "character_effects",
            &format!("255c-legitimacy-parts-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// Put in for the screen, not a result of the game: Hitler leading the revisionist movement of a
/// Germany where it is strong, with his part of the pressure on his card.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn leader_push() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let mut s = session("GER", Date::new(1925, 2, 2), switches);
    let text = std::fs::read_to_string(root().join("data/history/characters.ron")).expect("file");
    let file: bf_sim::characters::CharactersFile = ron::from_str(&text).expect("characters");
    let mut all = file.characters.iter();
    let i = all.position(|c| c.key == "hitler").expect("hitler");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let politics = data.politics.expect("politics");
    let k = politics.movement("revisionism").expect("revisionism");
    let world = s.sim.world_mut();
    let ger = {
        let mut all = world.countries.iter();
        all.position(|(_, c)| c.tag == "GER").expect("GER")
    };
    world.characters.characters[i].appeared = Some((1925, 1, 8));
    let led = &mut world.politics.movements[ger][k];
    led.leader = Some(i as u32);
    led.support = 220;
    led.pressure = 260;
    let user = std::env::temp_dir().join(format!("bf-shots-leader-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name, news) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Surgiu Adolf Hitler",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Adolf Hitler appeared",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Líder", "GER");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        settle(&mut h);
        // He appeared in January: the overview tells of it.
        h.query_all(egui_kittest::kittest::by().label_contains(news))
            .next()
            .expect("the notice")
            .scroll_to_me();
        settle(&mut h);
        shot(
            &mut h,
            "character_effects",
            &format!("254b-character-news-{name}"),
        );
        h.key_press(egui::Key::J);
        h.run_steps(4);
        h.query_all(egui_kittest::kittest::by().label_contains("Adolf Hitler ("))
            .next()
            .expect("the agitator")
            .scroll_to_me();
        settle(&mut h);
        shot(
            &mut h,
            "character_effects",
            &format!("255b-leader-push-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
