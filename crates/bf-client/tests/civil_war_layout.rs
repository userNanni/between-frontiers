//! The civil war on screen (FN2): Spain, played, a week into the war with Nationalist Spain. The
//! Agendas read the proclamation (the movement past its mark, the government's legitimacy), the
//! two sides, their states and irregulars, and the two endings. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/civil_case.rs"]
mod civil_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn open(s: &bf_sim::game::Session, locale: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-civil-war-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Espanha", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("ESP".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "civil_war").unwrap(),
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

/// The entry as the journal reads it: the proclamation's two conditions, the sides' states and
/// irregulars, and the two endings (the condition lines are painted, not read by the layout's
/// accessibility tree).
#[test]
fn the_journal_reads_the_civil_war() {
    use bf_client::journal::{Kind, Value};
    let env = rules_env::rules_env();
    env.set(civil_case::RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = civil_case::rising(&mut data);
    let r = data.rules();
    let jr = bf_client::journal::Rules {
        catalogue: &r.catalogue,
        tree: r.tree.as_deref(),
        politics: r.politics.as_deref(),
        military: r.war.as_ref().map(|(m, _)| m.as_ref()),
        programme: None,
        gold: None,
        peace: None,
        wage_floor: false,
        civil: r
            .fight
            .as_ref()
            .and_then(|f| f.colonial.as_deref())
            .and_then(|c| c.civil.as_deref()),
        conduct: r.fight.as_ref().and_then(|f| f.conduct.as_deref()),
        slow: None,
    };
    let j = bf_client::journal::read(s.world(), Some("ESP"), s.clock().date, jr).unwrap();
    assert!(
        !j.entries.iter().any(|e| matches!(e.kind, Kind::Revolt(_))),
        "not read as a colony's revolt"
    );
    let e = j
        .entries
        .iter()
        .find(|e| e.kind == Kind::CivilWar("NSP".into()))
        .expect("the civil war's entry");
    let ids: Vec<&str> = e.enter.iter().map(|c| c.label.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "journal-civil-cond-movement",
            "journal-civil-cond-legitimacy"
        ]
    );
    assert!(e.enter.iter().all(|c| c.holds == Some(true)));
    let ids: Vec<&str> = e.exit.iter().map(|c| c.label.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "journal-civil-exit-gives-up",
            "journal-civil-exit-rebels-lose"
        ]
    );
    assert!(e.exit[0].limit.is_some(), "the peace threshold");
    let count = |id: &str| {
        e.forces
            .iter()
            .find(|f| f.label.id == id)
            .and_then(|f| f.value)
    };
    let Some(Value::Count(rebels)) = count("journal-civil-rebel-states") else {
        panic!("the rebels' states")
    };
    let Some(Value::Count(government)) = count("journal-civil-government-states") else {
        panic!("the government's states")
    };
    eprintln!("states: rebels {rebels}, government {government}");
    assert!(rebels > 0 && government > 0);
}

#[test]
fn the_civil_war_reads_its_sides_and_endings() {
    let env = rules_env::rules_env();
    env.set(civil_case::RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = civil_case::rising(&mut data);
    let mut failures = Vec::new();
    for (locale, title, parts) in [
        (
            "pt-BR",
            "Guerra civil na Espanha",
            [
                "Lados: o governo da Espanha",
                "os rebeldes querem Estado de partido único",
                "Para jogar pelo governo ou pelos rebeldes",
            ],
        ),
        (
            "en",
            "Civil war in Spain",
            [
                "Sides: the government of Spain",
                "the rebels want One-party state",
                "To play the government or the rebels",
            ],
        ),
    ] {
        let (mut h, user) = open(&s, locale);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        // The row lies low in the list: scrolled to, then clicked.
        let row = |h: &H| {
            h.query_all(egui_kittest::kittest::by().label_contains(title))
                .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                .is_some()
        };
        if row(&h) {
            if let Some(n) = h
                .query_all(egui_kittest::kittest::by().label_contains(title))
                .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            {
                n.scroll_to_me();
            }
            h.run_steps(4);
            if let Some(n) = h
                .query_all(egui_kittest::kittest::by().label_contains(title))
                .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            {
                n.click();
            }
        } else {
            failures.push(format!("{locale}: no civil war in the Agendas"));
        }
        h.run_steps(6);
        for part in parts {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\""));
            }
        }
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (1600.0, 900.0),
            (3840.0, 2160.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let c = format!("{locale} civil war {w}×{hh}");
            failures.extend(check(&h, &c));
            failures.extend(no_overlapping_text(&h, &c));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
