//! The historical track in the Agendas: Germany in March 1935, with its entry open, two
//! milestones reached, three late and the push of the entry on its movements, one of them led by
//! Hitler, whose card gives his part of the pressure. Each part reads,
//! the folded ones after a click, and fits the screens in both languages.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::characters::{CharacterState, CharactersFile};
use bf_sim::history_entries::{EntriesFile, EntryState};
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

const RULES: &str = "war,crisis,negotiation,ai_peace,ai_crisis,ai_join_war,casus_belli,\
                     history_entries,history_pressure,history_war_push,history_agendas,characters";

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

/// Germany with nobody at work, so that the entry's condition holds.
fn session() -> bf_sim::game::Session {
    let data = bf_sim::data::GameData::load_with(&root(), RULES).expect("game data");
    let p = data.politics.clone().expect("politics");
    let text = std::fs::read_to_string(root().join("data/history/entries.ron")).expect("entries");
    let file: EntriesFile = ron::from_str(&text).expect("entries parse");
    let mut world = data.new_world();
    let ger = world
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GER")
        .expect("GER");
    world.history_entries.entries = file
        .entries
        .iter()
        .map(|e| {
            let mut s = EntryState {
                milestones: vec![None; e.milestones.len()],
                ..EntryState::default()
            };
            if e.key == "revisionist_rise" {
                s.opened = Some((1930, 1, 8));
                s.milestones[0] = Some((1932, 4, 8));
                s.milestones[1] = Some((1933, 8, 8));
            }
            s
        })
        .collect();
    let mut factors = vec![vec![0u16; p.movements.len()]; world.countries.len()];
    factors[ger][p.movement("revisionism").expect("revisionism")] = 500;
    world.history_pressure.factors = factors;
    // Led since 1930: the margin is 500, the leader adds 300 per mille of it and history 500.
    let characters = std::fs::read_to_string(root().join("data/history/characters.ron"));
    let characters: CharactersFile =
        ron::from_str(&characters.expect("characters")).expect("parse");
    let hitler = characters
        .characters
        .iter()
        .position(|c| c.key == "hitler")
        .expect("hitler");
    world.characters.characters = vec![CharacterState::default(); characters.characters.len()];
    world.characters.characters[hitler].appeared = Some((1930, 1, 8));
    // News of another country in the overview: he appeared and died.
    let roosevelt = characters
        .characters
        .iter()
        .position(|c| c.key == "roosevelt")
        .expect("roosevelt");
    world.characters.characters[roosevelt] = CharacterState {
        appeared: Some((1932, 5, 8)),
        died: Some((1935, 2, 8)),
    };
    let led = &mut world.politics.movements[ger][p.movement("revisionism").expect("revisionism")];
    led.leader = Some(hitler as u32);
    led.pressure = 900;
    for r in &mut world.econ.regions {
        if usize::from(r.market) == ger {
            for x in &mut r.pops {
                x.employed = 0;
            }
        }
    }
    // A Thursday away from the 8th, when the entries and the pressure run.
    let mut s =
        bf_sim::game::Session::new(world, 1925, Date::new(1935, 3, 14), 2, Some(data.rules()));
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "GER".into() });
    s.sim.step();
    s
}

#[test]
fn the_historical_track_reads_and_fits() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let s = session();
    let mut failures = Vec::new();
    for (locale, texts, folds, folded) in [
        (
            "pt-BR",
            [
                "10 meses antes",
                "3 meses depois",
                "20 meses de atraso",
                "História: 14 jul. 1933 · Partida: ainda não",
                "Lei: Sem eleições livres",
                "Vem de: Ascensão revisionista",
                "Ascensão revisionista: condições a",
                "Hoje a pressão do movimento é de 90\u{a0}%; sem ele, seria de 75\u{a0}%.",
            ],
            ["Condições", "Outras potências (", "Como funciona"],
            [
                "(mínimo 15",
                "Mare Nostrum",
                "A agenda nunca escolhe a ação",
            ],
        ),
        (
            "en",
            [
                "10 months earlier",
                "3 months later",
                "20 months overdue",
                "Run: not yet",
                "Law: ",
                "From: Revisionist rise",
                "Revisionist rise: conditions at",
                "Today the movement's pressure is 90%; without the leader it would be 75%.",
            ],
            ["Conditions", "Other powers (", "How it works"],
            [
                "(at least 15",
                "Mare Nostrum",
                "An agenda never picks the action",
            ],
        ),
    ] {
        let user =
            std::env::temp_dir().join(format!("bf-history-track-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Trilho", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("GER".into());
        save.meta.date = s.clock().date;
        std::fs::write(
            save.dir.join(saves::WORLD_FILE),
            s.save("test", "history").unwrap(),
        )
        .unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        for _ in 0..200 {
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        // The overview tells of the death of a month ago, not of who came five years ago.
        let (died, came) = if locale == "en" {
            ("Franklin Delano Roosevelt died", "Adolf Hitler appeared")
        } else {
            ("Morreu Franklin Delano Roosevelt", "Surgiu Adolf Hitler")
        };
        if !has(&h, died) || has(&h, came) {
            failures.push(format!("{locale}: the overview's news of the characters"));
        }
        for (w, hh) in [(960.0, 540.0), (1280.0, 720.0), (1600.0, 900.0)] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} overview");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        // The entry open now stands above the agendas: the track is at the end of the list.
        h.key_press(egui::Key::J);
        h.run_steps(6);
        let (now, agendas) = if locale == "en" {
            ("Historical track now open", "Agendas")
        } else {
            ("Trilho histórico aberto", "Agendas")
        };
        let all = nodes(&h);
        let head = all.iter().find(|n| n.label == now).map(|n| n.rect.top());
        // The window's title has the same word: the heading is the lowest of them.
        let list = all
            .iter()
            .filter(|n| n.label == agendas)
            .map(|n| n.rect.top())
            .fold(f32::MIN, f32::max);
        if head.is_none_or(|y| y >= list) {
            failures.push(format!(
                "{locale}: {now:?} at {head:?}, the agendas at {list}"
            ));
        }
        h.key_press(egui::Key::J);
        h.run_steps(6);
        // The click opens the track.
        match h
            .query_all(egui_kittest::kittest::by().label_contains(died))
            .next()
        {
            Some(n) => n.click(),
            None => failures.push(format!("{locale}: no {died:?} to click")),
        }
        h.run_steps(8);
        for t in texts {
            if !has(&h, t) {
                failures.push(format!("{locale}: no {t:?}"));
            }
        }
        for t in folded {
            if has(&h, t) {
                failures.push(format!("{locale}: {t:?} not folded"));
            }
        }
        for t in folds {
            for click in [false, true] {
                // The count follows some titles; the others are the whole label.
                let by = egui_kittest::kittest::by();
                let by = if t.ends_with('(') {
                    by.label_contains(t)
                } else {
                    by.label(t)
                };
                let found = h.query_all(by).last();
                match found {
                    Some(n) if click => n.click(),
                    Some(n) => n.scroll_to_me(),
                    None => failures.push(format!("{locale}: no fold {t:?}")),
                }
                h.run_steps(4);
            }
        }
        for t in folded {
            if !has(&h, t) {
                failures.push(format!("{locale}: no {t:?} once open"));
            }
        }
        for (w, hh) in [(960.0, 540.0), (1280.0, 720.0), (1920.0, 1080.0)] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} historical track");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
