//! Prints of the demand screen with the metropole's account by its rules (`account_full_value`,
//! `account_by_people`): Nigeria's demand on Britain in 1925, with the parts of the value and
//! the colony's part of the world's colonial people. `cargo test -p bf-client --release --test
//! shots_colonial_account -- --ignored`; images in `target/screenshots/colonial_account/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn colonial_account_lines() {
    let env = rules_env::rules_env();
    env.set("independence,colonial_value,war,account_by_people,account_full_value");
    use bf_sim::borders::independence::{Account, Answer, Demand, units_of};
    use laplace_schelling::Fixed;
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = bf_sim::game::Switches::parse(
        "independence,colonial_value,war,account_by_people,account_full_value",
    )
    .expect("switches");
    let rules = data.rules();
    let setup = rules.independence.clone().expect("independence rules");
    let mut world = data.new_world();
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
    // A few weeks in, so that the parts of the value read a week of incomes.
    s.sim.run_until(Date::new(1925, 2, 9));
    let user =
        std::env::temp_dir().join(format!("bf-shots-colonial-account-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name, title) in [
        ("pt-BR", egui::vec2(1600.0, 900.0), "pt", "Nigéria"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280", "Nigeria"),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Exigencia", "GBR");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        let b = h
            .query_all(egui_kittest::kittest::by().label_contains(title))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .expect("the demand in the Agendas");
        b.click();
        h.run_steps(4);
        shot(
            &mut h,
            "colonial_account",
            &format!("245-colonial-account-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
