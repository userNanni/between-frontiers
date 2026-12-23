//! The third batch of the interface: in a war, the Agendas open with a "Guerra" group (the wars and
//! the decisions they bring) and the overview names the war; a crisis that waits for the player
//! is told in the overview and the click opens it. In peace, neither. Both languages, 960 × 540
//! to 4K.

mod common;
use common::layout::*;
#[path = "common/rival_case.rs"]
mod rival_case;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/war_case.rs"]
mod war_case;

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::game::{GameCommand, Session};
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

const RULES: &str = "forces,crisis,war,fronts,scorched_earth";

type H = egui_kittest::Harness<'static, bf_client::App>;

fn open(s: &Session, player: &str, locale: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!(
        "bf-agendas-{player}-{locale}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Agendas", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some(player.into());
    save.meta.date = s.clock().date;
    let world = s.save("test", "agendas").unwrap();
    std::fs::write(save.dir.join(saves::WORLD_FILE), world).unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    (h, user)
}

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

/// The top of the first text that holds `part`.
fn top(h: &H, part: &str) -> Option<f32> {
    let n = nodes(h).into_iter().find(|n| n.label.contains(part))?;
    Some(n.rect.top())
}

fn wait(h: &mut H, part: &str) -> bool {
    for _ in 0..400 {
        if has(h, part) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    false
}

fn click(h: &mut H, part: &str) {
    h.query_all(egui_kittest::kittest::by().label_contains(part))
        .next()
        .unwrap_or_else(|| panic!("no {part}"))
        .click();
    h.run_steps(6);
}

fn sizes(h: &mut H, name: &str, failures: &mut Vec<String>) {
    for (w, hh) in [
        (960.0, 540.0),
        (1280.0, 720.0),
        (1600.0, 900.0),
        (3840.0, 2160.0),
    ] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let c = format!("{name} {w}×{hh}");
        failures.extend(check(h, &c));
        failures.extend(no_overlapping_text(h, &c));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn a_war_leads_the_agendas_and_the_overview() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = war_case::at_war(&data);
    let mut failures = Vec::new();
    for (locale, notice, war, scorch, decisions, window) in [
        (
            "pt-BR",
            "Em guerra contra",
            "Em guerra: ",
            "Terra arrasada contra",
            "Libertar território",
            "Mudar em Frentes",
        ),
        (
            "en",
            "At war with",
            "At war: ",
            "Scorched earth against",
            "Free territory",
            "Change in Fronts",
        ),
    ] {
        let (mut h, user) = open(&s, "SOV", locale);
        assert!(wait(&mut h, notice), "{locale}: no \"{notice}\"");
        sizes(&mut h, &format!("{locale} overview at war"), &mut failures);
        h.key_press(egui::Key::J);
        assert!(wait(&mut h, war), "{locale}: no war in the Agendas");
        let tops = [war, scorch, decisions].map(|part| top(&h, part));
        if !matches!(tops, [Some(a), Some(b), Some(c)] if a < b && b < c) {
            failures.push(format!("{locale}: the war does not come first: {tops:?}"));
        }
        sizes(&mut h, &format!("{locale} Agendas at war"), &mut failures);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        click(&mut h, notice);
        if !wait(&mut h, window) {
            failures.push(format!("{locale}: the notice does not open the war window"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_crisis_that_waits_for_us_is_told_and_in_peace_there_is_no_war() {
    let env = rules_env::rules_env();
    env.set(rival_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let waiting = rival_case::rival(&data);
    // Italy, the side that demanded, hears the refusal.
    let mut refused = Session::new(
        waiting.world().clone(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(data.rules()),
    );
    refused.submit(GameCommand::ChoosePlayer { tag: "YUG".into() });
    refused.submit(GameCommand::AnswerCrisis {
        tag: "YUG".into(),
        crisis: 1,
        accept: false,
    });
    refused.submit(GameCommand::ChoosePlayer { tag: "ITA".into() });
    refused.sim.run_until(Date::new(1925, 1, 2));
    let mut failures = Vec::new();
    for (s, player, locale, notice, choice, group) in [
        (
            &waiting,
            "YUG",
            "pt-BR",
            "cabe a nós responder",
            "Recusar…",
            "Guerra",
        ),
        (
            &waiting,
            "YUG",
            "en",
            "demands: ours to answer",
            "Refuse…",
            "War",
        ),
        (
            &refused,
            "ITA",
            "pt-BR",
            "recusou a nossa exigência",
            "Recuar…",
            "Guerra",
        ),
        (
            &refused,
            "ITA",
            "en",
            "refused our demand",
            "Back down…",
            "War",
        ),
    ] {
        let (mut h, user) = open(s, player, locale);
        if !wait(&mut h, notice) {
            failures.push(format!("{locale} {player}: no \"{notice}\""));
            continue;
        }
        sizes(&mut h, &format!("{locale} {player} crisis"), &mut failures);
        h.key_press(egui::Key::J);
        h.run_steps(6);
        if nodes(&h).iter().any(|n| n.label == group) {
            failures.push(format!("{locale} {player}: \"{group}\" without a war"));
        }
        h.key_press(egui::Key::J);
        h.run_steps(4);
        click(&mut h, notice);
        if !wait(&mut h, choice) {
            failures.push(format!("{locale} {player}: the notice opens no choice"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// What a frame costs with the overview open, in peace and at war: the same country and window,
/// in turns. Layout and shapes only, without the graphics card.
#[test]
#[ignore = "a measurement, not a check"]
fn overview_cost() {
    let env = rules_env::rules_env();
    env.set("forces,crisis,war,fronts,scorched_earth");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let war = war_case::at_war(&data);
    let mut peace = bf_sim::game::Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(data.rules()),
    );
    peace.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "SOV".into() });
    peace.sim.run_until(Date::new(1925, 4, 1));
    let mut cases = [("peace", peace), ("war", war)].map(|(name, s)| {
        let (mut h, user) = open(&s, "SOV", "pt-BR");
        assert!(wait(&mut h, "Agendas"), "{name}: no overview");
        for _ in 0..80 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        assert_eq!(has(&h, "Em guerra contra"), name == "war", "{name}");
        (name, h, user, Vec::new())
    });
    for _ in 0..20 {
        for (_, h, _, times) in &mut cases {
            for _ in 0..30 {
                let t = std::time::Instant::now();
                h.run_steps(1);
                times.push(t.elapsed().as_secs_f64() * 1e3);
            }
        }
    }
    for (name, _, user, times) in &mut cases {
        times.sort_by(f64::total_cmp);
        let (n, at) = (times.len(), |q: usize| times[times.len() * q / 100]);
        println!(
            "{name}: {:.3} ms (p10 {:.3}, p90 {:.3}; {n} frames)",
            at(50),
            at(10),
            at(90)
        );
        let _ = std::fs::remove_dir_all(user);
    }
}
