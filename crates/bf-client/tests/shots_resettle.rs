//! Prints of the resettlement (GC7): the Agendas' decision in Britain's colonial war with
//! Malaya, before the order with the human costs foreseen, the second step, and the order ten
//! weeks on. `cargo test -p bf-client --release --test shots_resettle -- --ignored`; images in
//! `target/screenshots/resettle/`.

#[path = "common/colonial_case.rs"]
mod colonial_case;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use shots::*;

const THEME: &str = "resettle";
const RULES: &str = "forces,crisis,war,resettlement";

/// Clicks the first button whose label contains `text`, scrolled into sight.
fn press(h: &mut egui_kittest::Harness<'_, bf_client::App>, text: &str) {
    let query = || {
        egui_kittest::kittest::by()
            .label_contains(text)
            .role(egui::accesskit::Role::Button)
    };
    h.query_all(query())
        .next()
        .unwrap_or_else(|| panic!("button {text}"))
        .scroll_to_me();
    h.run_steps(4);
    h.query_all(query()).next().unwrap().click();
}

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn resettlement() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-resettle-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let (mut s, kept) = colonial_case::malaya(&data);
    const LANGS: [(&str, egui::Vec2, &str, &str, &str, &str); 2] = [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Reassentar a população",
            "Reassentar…",
            "Ordens em curso",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Resettle the population",
            "Resettle…",
            "Orders under way",
        ),
    ];
    for (locale, size, tag, decision, order, _) in LANGS {
        let home = user.join(format!("before-{tag}"));
        let save = write_campaign(&home, &s, "Reassentamento", "GBR");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        press(&mut h, decision);
        settle(&mut h);
        shot(&mut h, THEME, &format!("340-resettle-decision-{tag}"));
        press(&mut h, order);
        settle(&mut h);
        shot(&mut h, THEME, &format!("341-resettle-confirm-{tag}"));
    }
    // The order given on the first kept state, ten weeks on.
    let region = *kept.first().expect("a kept state");
    s.submit(bf_sim::game::GameCommand::Resettle {
        tag: "GBR".into(),
        region,
    });
    for _ in 0..70 {
        s.sim.step();
    }
    assert!(
        s.world().war.resettled.first().is_some_and(|x| x.moved > 0),
        "the order under way"
    );
    for (locale, size, tag, decision, _, orders) in LANGS {
        let home = user.join(format!("after-{tag}"));
        let save = write_campaign(&home, &s, "Reassentamento", "GBR");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        press(&mut h, decision);
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(orders))
            .next()
            .expect("the orders' heading")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("342-resettle-orders-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
