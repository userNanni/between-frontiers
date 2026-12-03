//! Prints of the nuclear section under an umbrella, with the launchers' range (N-IA, FN3):
//! Poland, played, demands a Soviet state under the American umbrella; the crisis's balance with
//! the reach to each capital, the bases and the AI's chance of escalation, and the umbrella in the
//! forces tab.
//! `cargo test -p bf-client --release --test shots_nuclear_reach -- --ignored`; images in
//! `target/screenshots/nuclear_reach/`.

#[path = "common/nuclear_reach_case.rs"]
mod nuclear_reach_case;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::{NodeT, Queryable};
use shots::*;

const THEME: &str = "nuclear_reach";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn scroll_to(h: &mut egui_kittest::Harness<'_, bf_client::App>, part: &str) {
    for _ in 0..2 {
        h.query_all(egui_kittest::kittest::by().label_contains(part))
            .next()
            .unwrap_or_else(|| panic!("no \"{part}\""))
            .scroll_to_me();
        settle(h);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn nuclear_reach_and_umbrella() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", nuclear_reach_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-nuclear-reach-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = nuclear_reach_case::crisis(&data);
    for (locale, size, tag, line, reach, umbrella) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Polônia exige",
            "de chance de escalar",
            "Sob o guarda-chuva",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Poland demands",
            "chance of escalating",
            "defends you by agreement",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Guarda-chuva", "POL");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        for _ in 0..2 {
            h.query_all(egui_kittest::kittest::by().label_contains(line))
                .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                .expect("the crisis")
                .scroll_to_me();
            settle(&mut h);
        }
        h.query_all(egui_kittest::kittest::by().label_contains(line))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .expect("the crisis")
            .click();
        settle(&mut h);
        scroll_to(&mut h, reach);
        shot(&mut h, THEME, &format!("433-nuclear-reach-{tag}"));
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        settle(&mut h);
        scroll_to(&mut h, umbrella);
        shot(&mut h, THEME, &format!("434-umbrella-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}

/// NU1 (`umbrella_direction` on): the same demand, without the American umbrella on Poland's
/// side. Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn the_demand_without_the_umbrella() {
    let rules = format!("{},umbrella_direction", nuclear_reach_case::RULES);
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", &rules) };
    let user = std::env::temp_dir().join(format!("bf-shots-nu1-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = nuclear_reach_case::crisis(&data);
    for (locale, size, tag, line, at) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Polônia exige",
            "de chance de escalar",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Poland demands",
            "chance of escalating",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Direção", "POL");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        for _ in 0..2 {
            h.query_all(egui_kittest::kittest::by().label_contains(line))
                .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                .expect("the crisis")
                .scroll_to_me();
            settle(&mut h);
        }
        h.query_all(egui_kittest::kittest::by().label_contains(line))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .expect("the crisis")
            .click();
        settle(&mut h);
        scroll_to(&mut h, at);
        shot(&mut h, THEME, &format!("436-demand-no-umbrella-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
