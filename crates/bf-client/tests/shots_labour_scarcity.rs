//! Print of the state panel with the hands its plants lack (EW1, `wage_by_scarcity` and
//! `migration_to_vacancy`): the state with the most empty manual places whose wage is still under
//! the ceiling; and of the population panel with the pull of the territory's empty places on
//! people from abroad. `cargo test -p bf-client --release --test shots_labour_scarcity -- --ignored`;
//! images in `target/screenshots/state/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "wage_by_scarcity,migration_to_vacancy";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn labour_scarcity() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let user = std::env::temp_dir().join(format!("bf-shots-scarcity-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = switches;
    let rules = data.rules();
    let mut s = bf_sim::game::Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(rules.clone()),
    );
    while s.clock().date < Date::new(1926, 12, 1) {
        s.sim.step();
    }
    let view =
        bf_client::state_view::read(s.world(), &rules.catalogue, s.clock().date, &rules.switches)
            .expect("states");
    let (state, figures) = view
        .states
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            !f.colony
                && f.scarcity
                    .as_ref()
                    .and_then(|x| x.wage)
                    .is_some_and(|w| w.factor > 1.0 && w.paid.1 < 0.95)
        })
        .max_by_key(|(_, f)| f.scarcity.as_ref().map_or(0, |x| x.places - x.filled))
        .expect("a state short of hands");
    let tag = s
        .world()
        .countries
        .iter()
        .nth(usize::from(figures.market))
        .expect("the market's country")
        .1
        .tag
        .clone();
    eprintln!("{tag}, state {state}: {:?}", figures.scarcity);
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: tag.clone() });
    s.sim.step();
    for (locale, size, name, title, abroad) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Salário contra a média do país",
            "Atração das vagas sobre quem vem de fora",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Wage against the average",
            "Pull of the jobs on people from abroad",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Braços", &tag);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        {
            let app = h.state_mut();
            let world = app.shared.world.as_ref().expect("world");
            if let bf_client::screens::Screen::Game(g) = &mut app.screen {
                g.select_state(world, state);
            }
        }
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(title))
            .next()
            .expect("the hands the state lacks")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, "state", &format!("263-labour-scarcity-{name}"));
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        h.key_press(egui::Key::Y);
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(abroad))
            .next()
            .expect("the pull of the territory's empty places")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, "state", &format!("263b-vacancy-abroad-{name}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
