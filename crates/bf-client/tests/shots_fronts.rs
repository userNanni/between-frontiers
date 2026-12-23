//! Prints of the war window's "Frentes" tab (switch `fronts`): the Soviet Union at war with
//! Poland and its allies, the fronts laid down at the start; a front drawn on the map (the
//! window as a bar, the "Fronts" lens); deleting a front, its second step in red; and the
//! divisions of a front selected, with where to send them.
//! `cargo test -p bf-client --release --test shots_fronts -- --ignored`; images in
//! `target/screenshots/fronts/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

#[path = "common/war_case.rs"]
mod case;

use shots::*;

const RULES: &str = "forces,crisis,war,fronts";
const THEME: &str = "fronts";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn fronts_tab() {
    let rules = rules_env::rules_env();
    let user = std::env::temp_dir().join(format!("bf-shots-fronts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut d = bf_sim::data::GameData::load(&root()).expect("game data");
    d.switches = d.switches.with(RULES).expect("switches");
    rules.set(RULES);
    let s = case::at_war(&d);
    for (locale, size, name, tab, draw, more, delete, select) in [
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt",
            "Frentes",
            "Desenhar no mapa",
            "Mais opções da frente",
            "Apagar a frente…",
            "Selecionar as divisões",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Fronts",
            "Draw on the map",
            "More about the front",
            "Delete the front…",
            "Select its divisions",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Frentes", "SOV");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::K);
        settle(&mut h);
        assert!(click_containing(&mut h, tab), "no {tab} tab");
        settle(&mut h);
        shot(&mut h, THEME, &format!("410-fronts-{name}"));
        let objective = if locale == "en" {
            "Objective: "
        } else {
            "Objetivo: "
        };
        assert!(click_containing(&mut h, objective), "no {objective}");
        settle(&mut h);
        shot(&mut h, THEME, &format!("416-fronts-objective-{name}"));
        // A click on the button again folds the list.
        assert!(click_containing(&mut h, objective), "no {objective}");
        settle(&mut h);
        egui_kittest::kittest::Queryable::query_all(
            &h,
            egui_kittest::kittest::by().label_contains(select),
        )
        .next()
        .expect("select")
        .scroll_to_me();
        settle(&mut h);
        assert!(click_containing(&mut h, select), "no {select}");
        settle(&mut h);
        egui_kittest::kittest::Queryable::query_all(
            &h,
            egui_kittest::kittest::by().label_contains(if locale == "en" {
                "Send to"
            } else {
                "Mandar para"
            }),
        )
        .next()
        .expect("send to")
        .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("411-fronts-selected-{name}"));
        egui_kittest::kittest::Queryable::query_all(
            &h,
            egui_kittest::kittest::by().label_contains(more),
        )
        .next()
        .expect("more")
        .scroll_to_me();
        settle(&mut h);
        assert!(click_containing(&mut h, more), "no {more}");
        settle(&mut h);
        shot(&mut h, THEME, &format!("417-fronts-more-{name}"));
        assert!(click_containing(&mut h, delete), "no {delete}");
        settle(&mut h);
        egui_kittest::kittest::Queryable::query_all(
            &h,
            egui_kittest::kittest::by().label_contains("km"),
        )
        .next()
        .expect("km")
        .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("412-fronts-delete-{name}"));
        let keep = if locale == "en" {
            "Keep as it is"
        } else {
            "Manter como está"
        };
        assert!(click_containing(&mut h, keep), "no {keep}");
        settle(&mut h);
        egui_kittest::kittest::Queryable::query_all(
            &h,
            egui_kittest::kittest::by().label_contains(draw),
        )
        .next()
        .expect("draw")
        .scroll_to_me();
        settle(&mut h);
        assert!(click_containing(&mut h, draw), "no {draw}");
        settle(&mut h);
        shot(&mut h, THEME, &format!("413-fronts-draw-{name}"));
    }
    rules.set("");
    let _ = std::fs::remove_dir_all(&user);
}

/// One posture in sight (the war's #421): the Soviet Union attacks Poland from the war tab, then
/// holds one of its two fronts against Poland by hand. The war tab reads the mixed order, and
/// the "Frentes" tab marks the front held as an exception. Images `414-posture-*`.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn one_posture() {
    let rules = rules_env::rules_env();
    use bf_sim::game::GameCommand;
    let user = std::env::temp_dir().join(format!("bf-shots-posture-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut d = bf_sim::data::GameData::load(&root()).expect("game data");
    d.switches = d.switches.with(RULES).expect("switches");
    rules.set(RULES);
    let mut s = case::at_war(&d);
    let w = s.world();
    let index = |t: &str| w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16;
    let (sov, pol) = (index("SOV"), index("POL"));
    let first = w
        .war
        .fronts
        .of(sov)
        .and_then(|cf| {
            cf.fronts
                .iter()
                .find(|f| f.enemy == pol && f.states.len() >= 2)
        })
        .expect("a front against Poland with two states")
        .clone();
    // A second front against Poland, on the first one's last state.
    s.submit(GameCommand::DrawFront {
        tag: "SOV".into(),
        front: None,
        enemy: "POL".into(),
        states: vec![*first.states.last().unwrap()],
    });
    s.submit(GameCommand::SetPosture {
        tag: "SOV".into(),
        enemy: "POL".into(),
        attack: true,
    });
    s.submit(GameCommand::SetFrontPosture {
        tag: "SOV".into(),
        front: first.id,
        attack: false,
    });
    for (locale, size, name, tab, mixed) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Frentes",
            "Ordem mista",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Fronts",
            "Mixed order",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Postura", "SOV");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::K);
        settle(&mut h);
        egui_kittest::kittest::Queryable::query_all(
            &h,
            egui_kittest::kittest::by().label_contains(mixed),
        )
        .next()
        .expect("the mixed order")
        .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("414-posture-war-{name}"));
        assert!(click_containing(&mut h, tab), "no {tab} tab");
        settle(&mut h);
        shot(&mut h, THEME, &format!("415-posture-fronts-{name}"));
    }
    rules.set("");
    let _ = std::fs::remove_dir_all(&user);
}
