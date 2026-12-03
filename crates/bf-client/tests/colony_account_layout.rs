//! The colony's account (FN20, FN20b) in the war window's expedition: Britain, played, with
//! Malaya in revolt. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/colonial_case.rs"]
mod colonial_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

const RULES: &str = "forces,crisis,war,colonial_cost,colonial_value";

fn open(s: &bf_sim::game::Session, locale: &str) -> (H, std::path::PathBuf) {
    let user =
        std::env::temp_dir().join(format!("bf-colony-account-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Malaia", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("GBR".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "colony_account").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    (h, user)
}

/// Waits for `part`, scrolled to it; false when it never shows.
fn find(h: &mut H, part: &str) -> bool {
    for _ in 0..400 {
        let found = match h
            .query_all(egui_kittest::kittest::by().label_contains(part))
            .next()
        {
            Some(n) => {
                n.scroll_to_me();
                true
            }
            None => false,
        };
        if found {
            h.run_steps(4);
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    false
}

#[test]
fn the_colony_account_reads_in_the_expedition() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.enable_crisis();
    let (s, _) = colonial_case::malaya(&data);
    let mut failures = Vec::new();
    for (locale, parts) in [
        (
            "pt-BR",
            ["A CONTA DA COLÔNIA", "tributo", "um governo da IA"],
        ),
        (
            "en",
            ["THE COLONY'S ACCOUNT", "tribute", "an AI government"],
        ),
    ] {
        let (mut h, user) = open(&s, locale);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        h.run_steps(4);
        for part in parts {
            if !find(&mut h, part) {
                failures.push(format!("{locale}: no \"{part}\""));
            }
        }
        // The war window lies over the HUD (on the refinement list): as the war window's other
        // tests, only `check`, without the lines scrolled under the HUD.
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (1600.0, 900.0),
            (3840.0, 2160.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let c = format!("{locale} {w}×{hh}");
            failures.extend(check(&h, &c).into_iter().filter(|f| {
                !(f.contains(" cut to ")
                    || f.contains(" out of country-")
                    || f.contains(" out of time "))
            }));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
