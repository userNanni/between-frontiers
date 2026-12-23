//! The casus belli by name (H4) and the peace that holds off the AI's crises
//! (`crisis_after_peace`): Germany in February 1925, with its claim on the Polish Corridor, a
//! treaty signed at the table with Japan in force and one with the Soviet Union ended in 1924.
//! Read in its own country panel, in Poland's and in the draft of a demand of Poland, in both
//! languages.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::treaty::{Agreement, AgreementStatus};
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

const RULES: &str = "war,forces,crisis,relations,reputation,casus_belli,negotiation,ai_peace,\
                     ai_crisis,crisis_after_peace";

fn treaty(id: u32, other: &str, status: AgreementStatus) -> Agreement {
    Agreement {
        id,
        key: format!("agreement-{id}"),
        side_a: vec![other.into()],
        side_b: vec!["GER".into()],
        signed: 1922,
        term_years: None,
        notice_years: 0,
        kept: Vec::new(),
        status,
    }
}

fn session() -> bf_sim::game::Session {
    let data = bf_sim::data::GameData::load_with(&root(), RULES).expect("game data");
    let mut world = data.new_world();
    let t = &mut world.treaties;
    t.agreements
        .push(treaty(9001, "JAP", AgreementStatus::InForce));
    t.ended
        .push(treaty(9002, "SOV", AgreementStatus::Ended { year: 1924 }));
    let mut s =
        bf_sim::game::Session::new(world, 1925, Date::new(1925, 1, 1), 2, Some(data.rules()));
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "GER".into() });
    while s.clock().date < Date::new(1925, 2, 2) {
        s.sim.step();
    }
    s
}

/// Waits for a text and brings it into view; false when it never shows.
fn reach(h: &mut H, part: &str) -> bool {
    for _ in 0..200 {
        let found = h
            .query_all(egui_kittest::kittest::by().label_contains(part))
            .last()
            .map(|n| n.scroll_to_me())
            .is_some();
        h.run_steps(2);
        if found {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    false
}

fn select(h: &mut H, tag: &str) {
    let i = h
        .state()
        .shared
        .world
        .as_ref()
        .and_then(|w| w.countries.iter().position(|c| c.tag() == tag));
    assert!(i.is_some(), "{tag} on the map");
    if let bf_client::screens::Screen::Game(g) = &mut h.state_mut().screen {
        g.select(i);
    }
    h.run_steps(4);
}

/// Every part reads, and the screen fits at the sizes.
fn read(h: &mut H, case: &str, parts: &[&str], failures: &mut Vec<String>) {
    for part in parts {
        if !reach(h, part) {
            failures.push(format!("{case}: no \"{part}\""));
        }
    }
    for (w, hh) in [(1280.0, 720.0), (1920.0, 1080.0)] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let case = format!("{case} {w}×{hh}");
        failures.extend(check(h, &case));
        failures.extend(no_overlapping_text(h, &case));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn the_casus_belli_and_the_peace_read_by_name() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let s = session();
    let mut failures = Vec::new();
    for (locale, own, other, demand, draft) in [
        (
            "pt-BR",
            [
                "Polônia: Reivindicação: ",
                "Japão: não abre crise contra você enquanto",
                "União Soviética: não abre crise contra você até",
            ],
            ["Seu casus belli contra este país", "até o fim de 1934"],
            "Exigir d",
            ["Reivindicação: ", "até o fim de 1934"],
        ),
        (
            "en",
            [
                "Poland: Claim: ",
                "Japan: opens no crisis against you while",
                "Soviet Union: opens no crisis against you until",
            ],
            [
                "Your casus belli against this country",
                "to the end of 1934",
            ],
            "Demand of",
            ["Claim: ", "to the end of 1934"],
        ),
    ] {
        let user = std::env::temp_dir().join(format!("bf-cb-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Casus belli", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("GER".into());
        save.meta.date = s.clock().date;
        std::fs::write(
            save.dir.join(saves::WORLD_FILE),
            s.save("test", "casus belli").unwrap(),
        )
        .unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        h.run_steps(4);

        select(&mut h, "GER");
        read(&mut h, &format!("{locale} own"), &own, &mut failures);
        select(&mut h, "POL");
        // The caption is drawn in capitals.
        let title = other[0].to_uppercase();
        let parts = [title.as_str(), other[1]];
        read(&mut h, &format!("{locale} Poland"), &parts, &mut failures);

        h.key_press(egui::Key::J);
        h.run_steps(4);
        reach(&mut h, demand);
        h.query_all(egui_kittest::kittest::by().label_contains(demand))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .expect("the button of the demand")
            .click();
        h.run_steps(4);
        if let Some(b) = h
            .query_all(egui_kittest::kittest::by().role(egui::accesskit::Role::CheckBox))
            .nth(1)
        {
            b.click();
        }
        h.run_steps(4);
        read(&mut h, &format!("{locale} draft"), &draft, &mut failures);
        // The panel of Poland says the same: the draft holds its own.
        if let bf_client::screens::Screen::Game(g) = &h.state().screen
            && g.snapshot()
                .crisis_draft
                .is_none_or(|w| w.causes.is_empty())
        {
            failures.push(format!("{locale}: the draft names no cause"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
