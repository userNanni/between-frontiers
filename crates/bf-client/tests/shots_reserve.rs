//! Prints of the reserve by cohort (Forces tab) and of the decision to lengthen the service
//! (Agendas), with the switch `reserve_cohorts` on and
//! the army in peace by the class (1a and 3b).
//! `cargo test -p bf-client --release --test shots_reserve -- --ignored`; images in
//! `target/screenshots/reserve/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "reserve";
const RULES: &str = "forces,crisis,war,reserve_cohorts,peace_army_by_class,peace_refill_by_class,\
                     peace_army_budget";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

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

/// France in February 1926, a January after the start: the reserve by cohort on the Forces tab
/// (18 months of service, 28 years in the reserve), and the Agendas' decision to lengthen the
/// service at its second step, 24 months asked. Portuguese at 1600 × 900, English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn reserve_and_service() {
    let user = std::env::temp_dir().join(format!("bf-shots-reserve-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    let switches = data.switches.with(RULES).expect("switches");
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let mut s = session("FRA", Date::new(1926, 2, 2), switches);
    assert!(
        s.world()
            .war
            .reserve
            .of(s
                .world()
                .countries
                .iter()
                .position(|(_, c)| c.tag == "FRA")
                .unwrap() as u16)
            .is_some(),
        "France has a reserve by cohort"
    );
    data.switches = switches;
    let rules = data.rules();
    let (mil, peace) = rules.war.clone().expect("war data");
    // Six months more than the law's: how many men of the size five Januaries on go unpaid.
    let unpaid = |s: &bf_sim::game::Session, tag: &str| {
        let view = bf_client::forces_view::read(
            s.world(),
            tag,
            s.clock().date,
            &rules.catalogue,
            &mil,
            &peace,
            rules.politics.as_deref(),
            rules.switches.small_market_wage_floor,
        );
        let service = view?.service?;
        let change = service
            .by_class_change(service.law_months + 6)
            .filter(|c| c.men > 0)?;
        Some(change.later - change.paid?)
    };
    assert_eq!(unpaid(&s, "FRA"), None, "France pays for 24 months");
    shots_of(&s, "FRA", &user, "", false);
    let tags: Vec<String> = s
        .world()
        .countries
        .iter()
        .map(|(_, c)| c.tag.clone())
        .collect();
    let (_, tag) = tags
        .into_iter()
        .filter_map(|t| unpaid(&s, &t).map(|n| (n, t)))
        .max()
        .expect("a country whose budget does not pay a longer service");
    eprintln!("the budget pays fewer: {tag}");
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: tag.clone() });
    s.sim.step();
    assert!(unpaid(&s, &tag).is_some(), "{tag} the day after");
    shots_of(&s, &tag, &user, "budget-", true);
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}

/// The table of the cohorts and the decision at its second step, a service six months longer
/// asked. `short`: the budget does not pay the size it gives, and the decision says so.
fn shots_of(
    s: &bf_sim::game::Session,
    country: &str,
    user: &std::path::Path,
    case: &str,
    short: bool,
) {
    for (locale, size, tag, reserve, entry, ask, more, effect, paid) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Saída em",
            "Forças armadas em paz",
            "Alterar a duração do serviço",
            "+",
            "em 5 janeiros",
            "O orçamento de hoje só paga",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Left in",
            "Armed forces in peace",
            "Change the length of service",
            "+",
            "in 5 Januaries",
            "Today's budget pays for only",
        ),
    ] {
        let home = user.join(format!("{case}{tag}"));
        let save = write_campaign(&home, s, "Reserva", country);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::G);
        settle(&mut h);
        h.key_press(egui::Key::T);
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(reserve))
            .next()
            .expect("the cohorts' table")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("325-reserve-cohorts-{case}{tag}"));
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        let node = || egui_kittest::kittest::by().label_contains(entry);
        h.query_all(node())
            .last()
            .expect("the forces' entry")
            .scroll_to_me();
        h.run_steps(4);
        h.query_all(node()).last().unwrap().click();
        settle(&mut h);
        press(&mut h, ask);
        settle(&mut h);
        press(&mut h, more);
        settle(&mut h);
        let told = h.query_all(egui_kittest::kittest::by().label_contains(effect));
        assert_eq!(told.count(), 1, "the size five Januaries on");
        let told = h.query_all(egui_kittest::kittest::by().label_contains(paid));
        assert_eq!(told.count(), usize::from(short), "the men the budget pays");
        shot(&mut h, THEME, &format!("326-service-decision-{case}{tag}"));
    }
}
