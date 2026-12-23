//! Prints of the supply by the path (FN1, FN1b): Italy at war with Ethiopia in April 1925, the
//! war window with the segments open after a week fought (the route is not saved): the front's
//! supply line and each segment's route with its bottleneck; then the army's transport.
//! `cargo test -p bf-client --release --test shots_supply -- --ignored`; images in
//! `target/screenshots/war-window/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;
#[path = "common/supply_case.rs"]
mod supply_case;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "war-window";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn find(h: &egui_kittest::Harness<'_, bf_client::App>, part: &str) -> bool {
    h.query_all(egui_kittest::kittest::by().label_contains(part))
        .next()
        .is_some()
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn supply() {
    let env = rules_env::rules_env();
    env.set(supply_case::RULES);
    let user = std::env::temp_dir().join(format!("bf-shots-supply-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = supply_case::at_war(&data, "ITA", "ETH", Date::new(1925, 4, 20));
    for (locale, size, name, show, front, transport, fixed) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Ver ",
            "mais mal servido",
            "Transporte do exército",
            "Fixado",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Show ",
            "worst-served state",
            "The army's transport",
            "Fixed",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Rota", "ITA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
        settle(&mut h);
        let query = || {
            egui_kittest::kittest::by()
                .label_contains(show)
                .role(egui::accesskit::Role::Button)
        };
        h.query_all(query())
            .next()
            .expect("segments")
            .scroll_to_me();
        settle(&mut h);
        h.query_all(query()).next().unwrap().click();
        settle(&mut h);
        h.key_press(egui::Key::Space);
        let mut found = false;
        for _ in 0..2400 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            h.run_steps(1);
            if find(&h, front) {
                found = true;
                break;
            }
        }
        h.key_press(egui::Key::Space);
        settle(&mut h);
        assert!(found, "{locale}: the front's supply");
        h.query_all(egui_kittest::kittest::by().label_contains(front))
            .next()
            .unwrap()
            .scroll_to_me();
        settle(&mut h);
        // The tonnes, the route and its bottleneck are in the tip.
        h.query_all(egui_kittest::kittest::by().label_contains(front))
            .next()
            .unwrap()
            .hover();
        settle(&mut h);
        shot(&mut h, THEME, &format!("400-supply-front-{name}"));
        h.hover_at(egui::Pos2::ZERO);
        h.query_all(egui_kittest::kittest::by().label_contains(transport))
            .next()
            .expect("the army's transport")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("401-supply-transport-{name}"));
        // IU1: the share of the freight fixed by the government.
        let radio = || {
            egui_kittest::kittest::by()
                .label(fixed)
                .role(egui::accesskit::Role::RadioButton)
        };
        h.query_all(radio())
            .next()
            .expect("the freight's lever")
            .scroll_to_me();
        settle(&mut h);
        h.query_all(radio()).next().unwrap().click();
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(transport))
            .next()
            .expect("the army's transport")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("402-supply-requisition-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
