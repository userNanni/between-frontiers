//! Prints of the level of mobilization in the forces tab and of the journal's entry that leads to
//! it (`mobilization_levels`): the Soviet Union at war with Poland, the reserve put in for the
//! screen. `cargo test -p bf-client --test shots_mobilization_level -- --ignored`; images in
//! `target/screenshots/levels/`.

#[path = "common/shots.rs"]
mod shots;
#[path = "common/war_rules.rs"]
mod war_rules;

use bf_sim::game::GameCommand;
use egui_kittest::kittest::Queryable;
use shots::*;

type H = egui_kittest::Harness<'static, bf_client::App>;

/// Brings the last text that holds `part` into view: a click out of view does nothing. The last
/// is the button, below the table's row of the same name.
fn scroll(h: &mut H, part: &str) {
    h.query_all(egui_kittest::kittest::by().label_contains(part))
        .last()
        .unwrap_or_else(|| panic!("no {part}"))
        .scroll_to_me();
    h.run_steps(8);
}

fn press(h: &mut H, part: &str) {
    scroll(h, part);
    h.query_all(egui_kittest::kittest::by().label_contains(part))
        .last()
        .unwrap_or_else(|| panic!("no {part}"))
        .click();
    h.run_steps(4);
}

/// The parts of the cost of a reservist, dollars a man, to read beside the prints.
fn cost_parts(rules: &str, name: &str, world: &bf_sim::game::GameWorld) {
    let data = bf_sim::data::GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"));
    let r = data.rules();
    let (mil, peace) = r.war.as_ref().expect("war rules");
    let mut all = world.countries.iter();
    let ci = all.position(|(_, c)| c.tag == war_rules::TAG).unwrap();
    let floor = r.switches.small_market_wage_floor;
    let v = bf_sim::war::orders_view(world, &r.catalogue, mil, peace, ci, floor).unwrap();
    let inf = mil.unit("infantry").unwrap();
    let o = v.offers.iter().find(|o| o.unit == inf).unwrap();
    let man = |x: laplace_schelling::Fixed| x.to_f64_lossy() / f64::from(o.men);
    println!(
        "{name}: goods and wear {:.0}, soldier's wage {:.0} a man a year",
        man(o.upkeep_year),
        man(o.pay_year)
    );
    let m = &world.econ.markets[ci];
    for (g, q) in &mil.spec(inf, 0).upkeep {
        let price = m.price[usize::from(*g)].to_f64_lossy();
        println!("  good {g}: {} a week at {price:.0}", q.to_f64_lossy());
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn mobilization_level() {
    let rules = format!("{},mobilization_levels", war_rules::ON);
    // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
    unsafe { std::env::set_var("BF_RULES", &rules) };
    let data = bf_sim::data::GameData::load_with(&root(), &rules).expect("game data");
    cost_parts(&rules, "January 1925", &data.new_world());
    let mut session = war_rules::at_war(&rules);
    cost_parts(&rules, "June 1925, at war", session.world());
    session.submit(GameCommand::SetMobilization {
        tag: war_rules::TAG.into(),
        level: 1,
    });
    session.sim.step();
    let user = std::env::temp_dir().join(format!("bf-shots-levels-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name) in [
        ("pt-BR", egui::vec2(960.0, 540.0), "pt-960"),
        ("pt-BR", egui::vec2(1280.0, 720.0), "pt-1280"),
        ("pt-BR", egui::vec2(1920.0, 1080.0), "pt-1920"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280"),
        ("en", egui::vec2(1920.0, 1080.0), "en-1920"),
    ] {
        let pt = locale == "pt-BR";
        let home = user.join(name);
        let save = write_campaign(&home, &session, "Nível", war_rules::TAG);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::J);
        h.run_steps(8);
        let entry = if pt {
            "Mobilização em curso"
        } else {
            "Mobilization under way"
        };
        press(&mut h, entry);
        h.run_steps(8);
        shot(&mut h, "levels", &format!("491-level-journal-{name}"));
        h.key_press(egui::Key::J);
        h.run_steps(4);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(8);
        scroll(
            &mut h,
            if pt {
                "Homens pela reserva"
            } else {
                "Men from today"
            },
        );
        shot(&mut h, "levels", &format!("492-level-tab-{name}"));
        let level = if pt { "3. Geral" } else { "3. General" };
        press(&mut h, level);
        h.run_steps(8);
        scroll(
            &mut h,
            if pt {
                "Passar ao nível"
            } else {
                "Move to level"
            },
        );
        shot(&mut h, "levels", &format!("493-level-picked-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
