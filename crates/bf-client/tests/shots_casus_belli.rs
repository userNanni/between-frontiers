//! Prints of the casus belli in a demand's draft (H4, `casus_belli`): Germany in February 1925
//! drafting a demand of Poland, against which it holds a claim (the Polish Corridor), and of
//! Denmark, against which it holds none (the cost of the demand and the others' grudge).
//! `cargo test -p bf-client --release --test shots_casus_belli -- --ignored`; images in
//! `target/screenshots/casus_belli/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "forces,crisis,relations,reputation,casus_belli";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn button(h: &mut egui_kittest::Harness<'_, bf_client::App>, text: &str) -> bool {
    let found = h
        .query_all(egui_kittest::kittest::by().label_contains(text))
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button);
    match found {
        Some(b) => {
            b.click();
            true
        }
        None => false,
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn casus_belli_in_the_draft() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let s = session("GER", Date::new(1925, 2, 2), switches);
    assert!(s.world().casus_belli.on, "casus belli on");
    let user = std::env::temp_dir().join(format!("bf-shots-cb-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name, demand) in [
        ("pt-BR", egui::vec2(1600.0, 900.0), "pt", "Exigir d"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280", "Demand of"),
    ] {
        for target in ["POL", "DEN"] {
            let home = user.join(format!("{name}-{target}"));
            let save = write_campaign(&home, &s, "Casus belli", "GER");
            let mut h = harness(home.clone(), locale, size);
            open(&mut h, save);
            settle(&mut h);
            let i = h
                .state()
                .shared
                .world
                .as_ref()
                .and_then(|w| w.countries.iter().position(|c| c.tag() == target));
            assert!(i.is_some(), "{target} on the map");
            if let bf_client::screens::Screen::Game(g) = &mut h.state_mut().screen {
                g.select(i);
            }
            h.key_press(egui::Key::J);
            settle(&mut h);
            assert!(button(&mut h, demand), "no demand button");
            settle(&mut h);
            if let Some(b) = h
                .query_all(egui_kittest::kittest::by().role(egui::accesskit::Role::CheckBox))
                .nth(1)
            {
                b.click();
            }
            settle(&mut h);
            shot(
                &mut h,
                "casus_belli",
                &format!("251-casus-belli-{}-{name}", target.to_lowercase()),
            );
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
