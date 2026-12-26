//! Prints of the January retirements in the Agendas (FN4) and of the warhead cap in the nuclear
//! programme (FN5).
//! `cargo test -p bf-client --release --test shots_aging_warheads -- --ignored`; images in
//! `target/screenshots/aging/`.

#[path = "common/aging_case.rs"]
mod aging_case;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "aging";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn scroll_to(h: &mut egui_kittest::Harness<'_, bf_client::App>, part: &str) {
    for _ in 0..400 {
        if h.query_all(egui_kittest::kittest::by().label_contains(part))
            .next()
            .is_some()
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    let n = h
        .query_all(egui_kittest::kittest::by().label_contains(part))
        .next()
        .unwrap_or_else(|| panic!("{part}"));
    n.scroll_to_me();
    settle(h);
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn aging_and_warheads() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", aging_case::RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-aging-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.enable_crisis();
    let october = aging_case::britain_in_october(&data);
    let capped = aging_case::capped_programme(&data);
    for (locale, size, tag, title, cost, line) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Navios e aviões dão baixa em janeiro",
            "Chegam ao fim da vida",
            "só encomenda ogivas até o teto",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Ships and aircraft retire in January",
            "They reach the end of their service",
            "orders warheads only up to the cap",
        ),
    ] {
        let home = user.join(format!("aging-{tag}"));
        let save = write_campaign(&home, &october, "Idade", "GBR");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        scroll_to(&mut h, title);
        h.query_all(
            egui_kittest::kittest::by()
                .label_contains(title)
                .role(egui::accesskit::Role::Button),
        )
        .next()
        .expect("the entry's card")
        .click();
        settle(&mut h);
        scroll_to(&mut h, cost);
        shot(&mut h, THEME, &format!("425-aging-{tag}"));
        // The fraction behind the whole ships, in the tip.
        let ships = if tag == "pt" {
            "Encouraçados: "
        } else {
            "Battleships: "
        };
        scroll_to(&mut h, ships);
        h.query_all(egui_kittest::kittest::by().label_contains(ships))
            .next()
            .expect("the battleships")
            .hover();
        settle(&mut h);
        shot(&mut h, THEME, &format!("425b-aging-tip-{tag}"));
        drop(h);

        let home = user.join(format!("cap-{tag}"));
        let save = write_campaign(&home, &capped, "Teto", "USA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::G);
        settle(&mut h);
        h.key_press(egui::Key::T);
        settle(&mut h);
        scroll_to(&mut h, line);
        shot(&mut h, THEME, &format!("426-warhead-cap-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
