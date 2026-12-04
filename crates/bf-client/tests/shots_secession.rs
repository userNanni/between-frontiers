//! Prints of the secession rules NLD2 and NLD3 (`secession_trade`, `secession_debt`): Ireland's
//! trade with Britain under the preference after the separation, Nigeria's demand with the debt
//! it would take, and the liberation decision with the rule of the debt. A constructed case:
//! Ireland's separation of December 1922 is put in the history by hand, as the game starts in
//! 1925. `cargo test -p bf-client --release --test shots_secession -- --ignored`; images in
//! `target/screenshots/secession/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use bf_sim::borders::independence::{Account, Answer, Demand, How, Record, units_of};
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "independence,colonial_value,war,secession_trade,secession_debt";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn secession_lines() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    assert!(data.switches.secession_trade && data.switches.secession_debt);
    let rules = data.rules();
    let setup = rules.independence.clone().expect("independence rules");
    let mut world = data.new_world();
    let gbr = world
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GBR")
        .expect("GBR") as u16;
    world.independence.history.push(Record {
        date: Date::new(1922, 12, 6),
        unit: "IRL".into(),
        owner: gbr,
        how: How::Agreement,
    });
    let mut units = units_of(&setup, &world, &[]);
    let u = units.iter_mut().find(|u| u.key == "NGA").expect("NGA");
    u.movement.support = 1000;
    u.mobilized = 640;
    u.demand = Some(Demand {
        since: Date::new(1925, 1, 2),
        answer: Answer::Pending,
        account: Account {
            value: Fixed::from_ratio(12, 1000),
            legitimacy: Fixed::from_ratio(4, 1000),
            international: Fixed::from_ratio(9, 1000),
            material: Fixed::from_ratio(2, 1000),
            top: Vec::new(),
        },
    });
    world.independence.units = units;
    let mut s = bf_sim::game::Session::new(world, 7, Date::new(1925, 1, 2), 1, Some(rules));
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "GBR".into() });
    s.sim.run_until(Date::new(1925, 2, 9));
    let user = std::env::temp_dir().join(format!("bf-shots-secession-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name, nigeria, answer, liberate, partners) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Nigéria",
            "Conceder a independência",
            "Libertar território",
            "PRINCIPAIS PARCEIROS",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Nigeria",
            "Grant independence",
            "Free territory",
            "LARGEST PARTNERS",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Separacao", "GBR");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        settle(&mut h);
        // Ireland's panel: Britain among its partners, with the preference.
        let irl = h
            .state()
            .shared
            .world
            .as_ref()
            .and_then(|w| w.countries.iter().position(|c| c.tag() == "IRL"));
        assert!(irl.is_some(), "IRL on the map");
        if let bf_client::screens::Screen::Game(g) = &mut h.state_mut().screen {
            g.select(irl);
        }
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label(partners))
            .next()
            .expect("the partners")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, "secession", &format!("248-secession-trade-{name}"));
        if let bf_client::screens::Screen::Game(g) = &mut h.state_mut().screen {
            g.select(None);
        }
        h.run_steps(4);
        // Nigeria's demand, the independence answer picked.
        h.key_press(egui::Key::J);
        h.run_steps(4);
        let b = h
            .query_all(egui_kittest::kittest::by().label_contains(nigeria))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .expect("the demand in the Agendas");
        b.click();
        h.run_steps(4);
        assert!(click_containing(&mut h, answer), "no independence answer");
        h.run_steps(4);
        shot(&mut h, "secession", &format!("248-secession-demand-{name}"));
        // The liberation decision.
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        if click_containing(&mut h, liberate) {
            h.run_steps(4);
            assert!(click_containing(&mut h, nigeria), "no Nigeria to free");
            h.run_steps(4);
            shot(
                &mut h,
                "secession",
                &format!("248-secession-liberate-{name}"),
            );
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
