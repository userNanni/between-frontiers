//! Print of the army in peace by the class (1a and 3b, `peace_army_by_class` and
//! `peace_refill_by_class`) in the forces tab: a country whose new conscription law grows its
//! army a class a January. The AI moves the laws (`ai_mobilise`) until late 1930; the player then
//! takes the country with the most Januaries still to go.
//! Then the laws tab, with the army each conscription law asks for.
//! `cargo test -p bf-client --release --test shots_peace_by_class -- --ignored`; images in
//! `target/screenshots/forces/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "forces";
const RULES: &str =
    "forces,ai_budget,ai_mobilise,reserve_cohorts,peace_army_by_class,peace_refill_by_class";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn peace_by_class() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let user = std::env::temp_dir().join(format!("bf-shots-byclass-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = switches;
    let rules = data.rules();
    let (mil, peace) = rules.war.clone().expect("war data");
    let mut s = bf_sim::game::Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(rules.clone()),
    );
    while s.clock().date < Date::new(1930, 12, 1) {
        s.sim.step();
    }
    // The country growing toward its law that is the most men away after five Januaries.
    let world = s.world();
    let (tag, line) = (0..world.war.countries.len())
        .filter_map(|ci| {
            let l = bf_client::forces_view::by_class_line(
                world,
                &mil,
                &peace,
                rules.politics.as_deref(),
                ci,
                s.clock().date,
            )?;
            let tag = world.countries.iter().nth(ci)?.1.tag.clone();
            (l.target > l.here).then_some((tag, l))
        })
        .max_by_key(|(_, l)| l.later.map(|later| l.target - later))
        .expect("an army growing toward its law");
    eprintln!("{tag}: {line:?}");
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: tag.clone() });
    s.sim.step();
    for (locale, size, name, title) in [
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt",
            "TERRA, NA METRÓPOLE",
        ),
        (
            "pt-BR",
            egui::vec2(1280.0, 720.0),
            "pt-1280",
            "TERRA, NA METRÓPOLE",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "LAND, IN THE METROPOLE",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Turma", &tag);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(title))
            .next()
            .expect("the army in peace by the class")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("259-peace-by-class-{name}"));
        let chart = if locale == "en" {
            "Today and after each of the next 5 Januaries"
        } else {
            "Hoje e depois de cada um dos próximos 5 janeiros"
        };
        h.query_all(egui_kittest::kittest::by().label_contains(chart))
            .next()
            .expect("the size year by year")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("259-peace-size-chart-{name}"));
        h.key_press(egui::Key::L);
        settle(&mut h);
        let (group, law) = if locale == "en" {
            ("Conscription: ", "Universal service")
        } else {
            ("Serviço militar: ", "Serviço militar universal")
        };
        let button = || egui_kittest::kittest::by().role(egui::accesskit::Role::Button);
        for scroll in [true, false] {
            let row = h.query_all(button().label_contains(group)).next();
            let row = row.expect("the group");
            if scroll {
                row.scroll_to_me();
            } else {
                row.click();
            }
            settle(&mut h);
        }
        let card = h.query_all(button().label(law)).next();
        card.expect("the law").click();
        settle(&mut h);
        shot(&mut h, THEME, &format!("laws-conscription-{name}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
