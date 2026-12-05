//! Print of the first peace that waits (2a, `peace_ask_wait`): Poland declares on Czechoslovakia,
//! and two weeks in, the Czech side in the war window says it has not proposed peace yet and
//! when it first may.
//! `cargo test -p bf-client --release --test shots_peace_ask_wait -- --ignored`; images in
//! `target/screenshots/war-window/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "war-window";
const RULES: &str = "forces,crisis,war,peace_ask_wait";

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

/// Poland at war with Czechoslovakia since 20 March 1925, two weeks in: the Czech side has not
/// proposed peace, and the line says when it first may. Portuguese at 1600 × 900, English at
/// 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn peace_ask_wait() {
    use bf_sim::game::GameCommand;
    use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
    use laplace_schelling::Fixed;
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let user = std::env::temp_dir().join(format!("bf-shots-askwait-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = switches;
    let world = data.new_world();
    let mut s =
        bf_sim::game::Session::new(world, 1925, Date::new(1925, 1, 1), 2, Some(data.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "POL".into() });
    while s.clock().date < Date::new(1925, 3, 2) {
        s.sim.step();
    }
    s.submit(GameCommand::Demand {
        tag: "POL".into(),
        target: "CZE".into(),
        demand: Proposal {
            side_a: vec!["POL".into()],
            side_b: vec!["CZE".into()],
            clauses: vec![Clause {
                kind: ClauseKind::Payment {
                    amount: Fixed::from_int(100),
                },
                giver: Side::Junior,
                receiver: Side::Senior,
                until: None,
                note: None,
            }],
            term_years: None,
            notice_years: 0,
        },
        weeks: None,
    });
    while s.clock().date < Date::new(1925, 3, 20) {
        s.sim.step();
    }
    let id = s.world().war.conflicts.crises[0].id;
    s.submit(GameCommand::Declare {
        tag: "POL".into(),
        crisis: id,
        war: true,
    });
    while s.clock().date < Date::new(1925, 4, 7) {
        s.sim.step();
    }
    let cze = s
        .world()
        .countries
        .iter()
        .position(|(_, c)| c.tag == "CZE")
        .unwrap() as u16;
    let sup = s
        .world()
        .war
        .fighting
        .support_of(cze)
        .expect("Czech support");
    assert_eq!(u32::from(sup.asked), sup.weeks, "no proposal yet");
    for (locale, size, tag, war, line) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Polônia",
            "Ainda não propôs a paz",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Poland",
            "has not proposed peace yet",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Guerra", "POL");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        press(&mut h, war);
        settle(&mut h);
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(line))
            .next()
            .expect("the first proposal's wait")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("257-peace-ask-wait-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
