//! The mood of the share market in the money tab: absent without its switches; with them, a folded
//! row that opens two charts, takes a second country, and fits from 960 × 540 to 4K in both
//! languages.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::game::{GameCommand, Session, Switches};
use laplace_schelling::calendar::Date;

const RULES: &str = "private_debt,confidence,share_market,market_mood";

/// The United States after three months, so that the chart has a line.
fn session(rules: &str) -> Session {
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = Switches::parse(rules).expect("switches");
    let mut s = Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(data.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "USA".into() });
    while s.clock().date < Date::new(1925, 4, 7) {
        s.sim.step();
    }
    s
}

fn open(
    s: &Session,
    locale: &str,
) -> (
    egui_kittest::Harness<'static, bf_client::App>,
    std::path::PathBuf,
) {
    let user = std::env::temp_dir().join(format!("bf-mood-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Humor", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("USA".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "mood").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    h.key_press(egui::Key::G);
    h.run_steps(4);
    h.key_press(egui::Key::M);
    h.run_steps(4);
    (h, user)
}

fn click(h: &mut egui_kittest::Harness<'static, bf_client::App>, part: &str) -> bool {
    use egui_kittest::kittest::Queryable;
    let by = || egui_kittest::kittest::by().label_contains(part);
    match h.query_all(by()).last() {
        Some(n) => n.scroll_to_me(),
        None => return false,
    }
    h.run_steps(6);
    if let Some(n) = h.query_all(by()).last() {
        n.click();
    }
    h.run_steps(6);
    true
}

#[test]
fn the_mood_opens_and_fits() {
    let env = rules_env::rules_env();
    let mut failures = Vec::new();
    env.set(RULES);
    let s = session(RULES);
    for (locale, head, chart, compare, beside) in [
        (
            "pt-BR",
            "Humor do mercado",
            "Humor: esperança",
            "Comparar com",
            "Reino Unido",
        ),
        (
            "en",
            "Mood of the share",
            "Mood: hope",
            "Compare with",
            "United Kingdom",
        ),
    ] {
        let (mut h, user) = open(&s, locale);
        let has = |h: &egui_kittest::Harness<'static, bf_client::App>, part: &str| {
            nodes(h).iter().any(|n| n.label.contains(part))
        };
        if has(&h, chart) {
            failures.push(format!("{locale}: open before the click"));
        }
        // Without `banking_law` no law sets the insurance of the deposits: no link to it.
        if has(&h, "Ver a lei do seguro") || has(&h, "See the insurance law") {
            failures.push(format!("{locale}: a link to a law that is not there"));
        }
        if has(&h, "Movimento pela garantia") || has(&h, "Movement for the guarantee") {
            failures.push(format!("{locale}: a movement for a law that is not there"));
        }
        if !click(&mut h, head) || !has(&h, chart) {
            failures.push(format!("{locale}: no chart after the click"));
        }
        if !click(&mut h, compare) || !click(&mut h, beside) {
            failures.push(format!("{locale}: no {beside} to compare"));
        }
        if !has(&h, beside) {
            failures.push(format!("{locale}: {beside} not in the legend"));
        }
        // The pointer off the chart, or its tip would lie over the legend.
        h.event(egui::Event::PointerGone);
        for (w, hh) in SIZES {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} mood");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    // Without the switches there is no row.
    let rules = "private_debt,confidence";
    env.set(rules);
    let (h, user) = open(&session(rules), "pt-BR");
    if nodes(&h)
        .iter()
        .any(|n| n.label.contains("Humor do mercado"))
    {
        failures.push("a row with the switch off".into());
    }
    drop(h);
    let _ = std::fs::remove_dir_all(&user);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// ET4: the first crash of the largest economy's shares is told in the overview, with the way to
/// the money tab; without a crash there is no news.
#[test]
fn the_crowd_is_told_of_after_the_first_crash() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let quiet = session(RULES);
    let mut crash = session(RULES);
    let w = crash.sim.world_mut();
    let largest = (0..w.econ.markets.len())
        .min_by_key(|&i| std::cmp::Reverse(w.econ.markets[i].gdp_last_year))
        .expect("a market");
    let months = &mut w.mood.markets[largest].chart.months;
    let last = months.len() - 1;
    (months[last - 1].price, months[last].price) = (200, 100);
    let mut failures = Vec::new();
    for (locale, news, tab) in [
        ("pt-BR", "Multidão diante de um prédio", "Humor do mercado"),
        ("en", "Crowd before a building", "Mood of the share"),
    ] {
        let has = |h: &egui_kittest::Harness<'static, bf_client::App>, part: &str| {
            nodes(h).iter().any(|n| n.label.contains(part))
        };
        let (mut h, user) = open(&quiet, locale);
        h.key_press(egui::Key::Escape);
        h.run_steps(6);
        if has(&h, news) {
            failures.push(format!("{locale}: news without a crash"));
        }
        drop(h);
        let (mut h, _) = open(&crash, locale);
        h.key_press(egui::Key::Escape);
        h.run_steps(6);
        for (w, hh) in SIZES {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} crowd");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        h.set_size(egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        if !click(&mut h, news) {
            failures.push(format!("{locale}: no news after the crash"));
        } else if !has(&h, tab) {
            failures.push(format!("{locale}: the click does not open the money tab"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
