//! The nuclear section under an umbrella, with the launchers' range (N-IA, FN3): Poland, played,
//! demands a Soviet state under the American umbrella. The crisis's balance reads, for each side,
//! the launchers that reach the other's capital and where they launch from (the American base in
//! Poland), and the chance of escalation the AI weighs; the forces tab reads the umbrella. Both
//! languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/nuclear_reach_case.rs"]
mod nuclear_reach_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::{nuclear_view, saves};
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn ix(w: &bf_sim::game::GameWorld, t: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16
}

/// The reading: Poland's side carries the American arsenal, whose B-29s reach Moscow from the
/// Polish base only; the Soviet B-29s reach Warsaw from home. The AI's escalation chance is read
/// from Poland's side.
#[test]
fn the_panel_reads_the_reach_and_the_umbrella() {
    use bf_sim::war::nuclear::Basing;
    let env = rules_env::rules_env();
    env.set(nuclear_reach_case::RULES);
    let d = bf_sim::data::GameData::load(&root()).expect("game data");
    let mil = d.rules().war.expect("the war rules").0;
    assert!(mil.range.is_some(), "the ranges are on");
    let w = nuclear_reach_case::world(&d);
    let (pol, sov, usa) = (ix(&w, "POL"), ix(&w, "SOV"), ix(&w, "USA"));
    assert_eq!(
        bf_sim::war::nuclear_ai::protector(&mil, &w, pol),
        Some(usa),
        "the United States shelter Poland"
    );
    let mut p = nuclear_view::read(&w, &mil, pol, sov, sov).expect("a balance");
    // France and Romania would defend it too (the alliances of 1925), without the bomb: apart.
    assert_eq!(p.sides[0].protectors, vec!["USA".to_string()]);
    assert_eq!(
        p.sides[0].unarmed_allies,
        vec!["FRA".to_string(), "ROM".to_string()]
    );
    // The American bases: Cuba's (1903) and Poland's.
    assert_eq!(
        p.sides[0].bases_in,
        vec!["CUB".to_string(), "POL".to_string()]
    );
    let bombers = |s: &nuclear_view::PanelSide| {
        s.reach
            .iter()
            .find(|l| l.basing == Basing::Bomber)
            .map(|l| (l.reaching, l.armed))
    };
    assert_eq!(bombers(&p.sides[0]), Some((300, 300)));
    assert!(p.sides[1].bases_in.is_empty());
    let (reaching, armed) = bombers(&p.sides[1]).expect("Soviet bombers");
    assert!(armed > 0 && reaching == armed, "Warsaw lies within reach");
    // Without the bases, the B-29s fall short of Moscow.
    let mut bare = w.clone();
    for a in &mut bare.treaties.agreements {
        a.kept
            .retain(|k| !matches!(k.kind, bf_sim::treaty::ClauseKind::Base { .. }));
    }
    let q = nuclear_view::read(&bare, &mil, pol, sov, sov).expect("a balance");
    assert_eq!(bombers(&q.sides[0]), Some((0, 300)));
    assert!(q.sides[0].bases_in.is_empty());
    let rule = d
        .rules()
        .ai_crisis
        .as_deref()
        .and_then(|s| s.rules.escalation)
        .expect("the AI's escalation rule");
    nuclear_view::add_escalation(&mut p, &w, &mil, rule);
    let e = p.escalation.expect("the escalation");
    assert_eq!((e.weeks, e.max), (rule.weeks, rule.max));
    eprintln!(
        "escalation {} ‰ over {} weeks (max {})",
        e.chance, e.weeks, e.max
    );
}

fn open(s: &bf_sim::game::Session, locale: &str) -> (H, std::path::PathBuf) {
    let user =
        std::env::temp_dir().join(format!("bf-nuclear-reach-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(
        &user.join("saves"),
        "Guarda-chuva",
        7,
        Date::new(1925, 1, 1),
    )
    .unwrap();
    save.meta.player = Some("POL".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "umbrella").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    (h, user)
}

fn sizes(h: &mut H, what: &str, failures: &mut Vec<String>) {
    for (w, hh) in [
        (960.0, 540.0),
        (1280.0, 720.0),
        (1600.0, 900.0),
        (3840.0, 2160.0),
    ] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let c = format!("{what} {w}×{hh}");
        failures.extend(check(h, &c));
        failures.extend(no_overlapping_text(h, &c));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn the_crisis_and_the_forces_read_the_umbrella() {
    let env = rules_env::rules_env();
    env.set(nuclear_reach_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = nuclear_reach_case::crisis(&data);
    let mut failures = Vec::new();
    for (locale, line, reach, bases, escalation, umbrella, shelter, unarmed) in [
        (
            "pt-BR",
            "Polônia exige",
            "Até Moscou, a capital da União Soviética",
            "bases no exterior (Cuba, Polônia)",
            "de chance de escalar ao uso da arma",
            "Sob o guarda-chuva dos Estados Unidos",
            "Sob o guarda-chuva dos Estados Unidos: se a União Soviética atacar",
            "Aliados sem bomba que a mesma defesa chama: a França, a Romênia.",
        ),
        (
            "en",
            "Poland demands",
            "To Moscow, the capital of the Soviet Union",
            "bases in Cuba, Poland",
            "chance of escalating to use of the weapon",
            "The United States defends you",
            "Under the umbrella of the United States: if the Soviet Union attacks",
            "Allies without the bomb that the same defence calls in: France, Romania.",
        ),
    ] {
        let (mut h, user) = open(&s, locale);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        let button = |h: &H| {
            h.query_all(egui_kittest::kittest::by().label_contains(line))
                .any(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        };
        if button(&h) {
            for _ in 0..2 {
                h.query_all(egui_kittest::kittest::by().label_contains(line))
                    .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                    .unwrap()
                    .scroll_to_me();
                h.run_steps(2);
            }
            h.query_all(egui_kittest::kittest::by().label_contains(line))
                .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                .unwrap()
                .click();
        } else {
            failures.push(format!("{locale}: no crisis in the Agendas"));
        }
        h.run_steps(6);
        for part in [reach, bases, escalation, shelter, unarmed] {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\""));
            }
        }
        sizes(&mut h, &format!("{locale} crisis"), &mut failures);
        // The forces tab: the umbrella.
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(6);
        if !has(&h, umbrella) {
            failures.push(format!("{locale}: no \"{umbrella}\""));
        }
        sizes(&mut h, &format!("{locale} forces"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// NU1 (`umbrella_direction` on): Poland demands, so the American bomb that only defends it does
/// not count; the panel says no ally joins the attack and leaves the umbrella out.
#[test]
fn the_demand_reads_without_the_umbrella() {
    let env = rules_env::rules_env();
    env.set(&format!("{},umbrella_direction", nuclear_reach_case::RULES));
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = nuclear_reach_case::crisis(&data);
    let mut failures = Vec::new();
    for (locale, line, none, shelter) in [
        (
            "pt-BR",
            "Polônia exige",
            "Nenhum aliado entra ao lado deste país na guerra que ele declarar contra a União Soviética",
            "Sob o guarda-chuva",
        ),
        (
            "en",
            "Poland demands",
            "No ally joins this country in the war it declares on the Soviet Union",
            "Under the umbrella",
        ),
    ] {
        let (mut h, user) = open(&s, locale);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        let button = |h: &H| {
            h.query_all(egui_kittest::kittest::by().label_contains(line))
                .any(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        };
        if button(&h) {
            h.query_all(egui_kittest::kittest::by().label_contains(line))
                .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                .unwrap()
                .click();
        } else {
            failures.push(format!("{locale}: no crisis in the Agendas"));
        }
        h.run_steps(6);
        if !has(&h, none) {
            failures.push(format!("{locale}: no \"{none}\""));
        }
        if has(&h, shelter) {
            failures.push(format!("{locale}: the umbrella still shows"));
        }
        sizes(&mut h, &format!("{locale} demand"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
