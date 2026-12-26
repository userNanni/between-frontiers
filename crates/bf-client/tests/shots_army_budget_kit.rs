//! Print of the army in peace within the budget and the call-up by the kit (OB1 A and B,
//! `peace_army_budget` and `call_up_by_kit`) in the forces tab, with the army by the class (1a):
//! the player takes the country whose army is furthest over what the budget pays.
//! `cargo test -p bf-client --release --test shots_army_budget_kit -- --ignored`; images in
//! `target/screenshots/forces/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use laplace_schelling::fixed::Fixed;
use shots::*;

const THEME: &str = "forces";
const RULES: &str = "forces,ai_budget,ai_mobilise,reserve_cohorts,peace_army_by_class,\
                     peace_army_budget,call_up_by_kit";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn army_budget_and_kit() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let user = std::env::temp_dir().join(format!("bf-shots-budget-kit-{}", std::process::id()));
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
    while s.clock().date < Date::new(1926, 12, 1) {
        s.sim.step();
    }
    // The army furthest over what the budget pays (or nearest under it).
    let world = s.world();
    let lines: Vec<_> = (0..world.war.countries.len())
        .filter_map(|ci| {
            let l = bf_client::forces_view::budget_line(
                world,
                &mil,
                &peace,
                rules.politics.as_deref(),
                ci,
                s.clock().date,
            )?;
            let tag = world.countries.iter().nth(ci)?.1.tag.clone();
            Some((tag, l))
        })
        .collect();
    for (tag, l) in lines.iter().filter(|(_, l)| l.here > l.afford) {
        eprintln!(
            "over: {tag} {} -> {} (pays {})",
            l.here,
            l.floor(),
            l.afford
        );
    }
    eprintln!("{} countries with a ceiling", lines.len());
    let (tag, line) = lines
        .into_iter()
        .max_by_key(|(_, l)| l.here - l.afford)
        .expect("a country with a budget ceiling");
    eprintln!("{tag}: {line:?}");
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: tag.clone() });
    s.sim.step();
    let me = s.world().countries.iter().position(|(_, c)| c.tag == tag);
    let me = me.expect("the player");
    shots_of(&s, &mil, &peace, me, &tag, &user, "");
    // The same depot with half of each good and a quarter of the first, put in for the screen.
    let kit = &mil
        .spec(mil.unit("infantry").expect("infantry"), 0)
        .equipment;
    let c = &mut s.sim.world_mut().war.countries[me];
    for (g, q) in &mut c.depot {
        let first = kit.first().is_some_and(|(k, _)| k == g);
        *q *= Fixed::from_ratio(1, if first { 4 } else { 2 });
    }
    // Two weeks on, the state buys for the depot it now has.
    for _ in 0..14 {
        s.sim.step();
    }
    let short = bf_sim::war::system::kit_short(s.world(), &mil, &peace, me);
    assert!(!short.is_empty(), "the depot was cut below the reserve");
    shots_of(&s, &mil, &peace, me, &tag, &user, "short-");
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}

/// The three prints of the tab of `s`; the goods short in the depot are named only when there are
/// some, and then they are what the print is scrolled to.
fn shots_of(
    s: &bf_sim::game::Session,
    mil: &bf_sim::war::Military,
    peace: &bf_sim::war::PeaceRules,
    me: usize,
    tag: &str,
    user: &std::path::Path,
    case: &str,
) {
    let short = bf_sim::war::system::kit_short(s.world(), mil, peace, me);
    eprintln!("{case} short in the depot: {short:?}");
    for (locale, size, name, title) in [
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt",
            "TETO DO ORÇAMENTO",
        ),
        (
            "pt-BR",
            egui::vec2(1280.0, 720.0),
            "pt-1280",
            "TETO DO ORÇAMENTO",
        ),
        ("en", egui::vec2(1280.0, 720.0), "en-1280", "BUDGET CEILING"),
    ] {
        let home = user.join(format!("{case}{name}"));
        let save = write_campaign(&home, s, "Teto", tag);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(title))
            .next()
            .expect("the budget ceiling")
            .scroll_to_me();
        settle(&mut h);
        let cost = if locale == "en" {
            "Cost of today's army"
        } else {
            "Custo do exército de hoje"
        };
        let cost = h.query_all(egui_kittest::kittest::by().label_contains(cost));
        assert_eq!(cost.count(), 1, "{case}{name}");
        let label = if locale == "en" {
            "Short in the depot: "
        } else {
            "Falta no depósito: "
        };
        let mut told = 0;
        for line in h.query_all(egui_kittest::kittest::by().label_contains(label)) {
            line.scroll_to_me();
            told += 1;
        }
        settle(&mut h);
        assert_eq!(told, usize::from(!short.is_empty()), "{case}{name}");
        shot(&mut h, THEME, &format!("262-army-budget-kit-{case}{name}"));
    }
}
