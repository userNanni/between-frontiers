//! Choosing on the map: only what the action accepts goes in, cancelling gives the choice, the
//! lens and the camera of before back, one place goes straight back to the window, and nothing
//! is sent from the map.

mod common;
#[path = "common/pick_case.rs"]
mod pick_case;
#[path = "common/war_case.rs"]
mod war_case;

use std::collections::BTreeSet;

use bf_client::map::lens::Lens;
use bf_client::screens::map_pick::{Place, Purpose, Request};
use bf_client::screens::war::Tab;
use common::layout::{app, check, no_overlapping_text, root};
use egui::Key;
use pick_case::*;

#[test]
fn fronts_objectives_and_works() {
    let rules = "forces,crisis,war,fronts";
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = data.switches.with(rules).expect("switches");
    // SAFETY: the client takes its switches from `BF_RULES`; this test binary has one test.
    unsafe { std::env::set_var("BF_RULES", rules) };
    let session = war_case::at_war(&data);
    let mut failures = Vec::new();
    for (locale, draw, done, cancel) in [
        ("pt-BR", "Desenhar no mapa", "Concluir", "Cancelar"),
        ("en", "Draw on the map", "Done", "Cancel"),
    ] {
        let user = std::env::temp_dir().join(format!("bf-pick-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.ctx.options_mut(|o| o.warn_on_id_clash = true);
        open(&mut h, &user, &session, "SOV");
        assert!(
            until(&mut h, |h| game(h).snapshot().fronts.is_some()),
            "{locale}: no fronts"
        );
        let view_of = |h: &H| game(h).snapshot().fronts.clone().unwrap();
        let before = view(&h);
        assert_eq!(before.0, Lens::Political);

        // The front's button: the window steps aside, the map lights the line.
        game_mut(&mut h).war_window_mut().tab = Tab::Fronts;
        h.run_steps(4);
        press(&mut h, draw);
        let fronts = view_of(&h);
        let front = fronts.fronts[0].clone();
        let line: BTreeSet<Place> = fronts.line.iter().map(|l| Place::State(l.state)).collect();
        assert_eq!(pick(&h).valid, line, "{locale}: the line and nothing else");
        let held: BTreeSet<u16> = front.states.iter().copied().collect();
        assert_eq!(pick(&h).states(), held, "{locale}: starts from the front");
        assert_eq!(view(&h).0, Lens::Pick);
        assert_ne!(view(&h).1, before.1, "{locale}: the line is framed");
        assert!(!has(&h, draw), "{locale}: the window over the map");

        // The bar fits, in both sizes the owner plays in.
        for (w, hh) in [(1280.0, 720.0), (1920.0, 1080.0)] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} bar");
            assert!(has(&h, done) && has(&h, cancel), "{case}");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        h.set_size(egui::vec2(1600.0, 900.0));
        h.run_steps(4);

        // A click takes a state out and puts it in; one off the line does nothing.
        let one = front.states[0];
        click_state(&mut h, one);
        assert!(!pick(&h).states().contains(&one), "{locale}: taken out");
        click_state(&mut h, one);
        assert!(pick(&h).states().contains(&one), "{locale}: put in");
        let off = front.targets[0];
        click_state(&mut h, off);
        assert_eq!(pick(&h).states(), held, "{locale}: an enemy state went in");
        assert_eq!(
            game(&h).selected_state(),
            None,
            "{locale}: nothing selected"
        );

        // Escape: as it was.
        click_state(&mut h, one);
        h.key_press(Key::Escape);
        h.run_steps(4);
        assert!(game(&h).map_pick().is_none());
        assert!(
            game(&h)
                .war_window()
                .expect("the window")
                .fronts
                .draft
                .is_none()
        );
        assert_eq!(
            view(&h),
            before,
            "{locale}: the lens and the camera of before"
        );

        // Enter: the draft in the window, and the front as it was: nothing sent.
        press(&mut h, draw);
        click_state(&mut h, one);
        let chosen = pick(&h).states();
        h.key_press(Key::Enter);
        h.run_steps(4);
        let draft = game(&h).war_window().unwrap().fronts.draft.clone();
        let draft = draft.expect("the front to save");
        assert_eq!((draft.front, &draft.states), (Some(front.id), &chosen));
        assert_eq!(view(&h), before);
        std::thread::sleep(std::time::Duration::from_millis(300));
        h.run_steps(4);
        let now = view_of(&h);
        assert_eq!(now.front(front.id).unwrap().states, front.states);

        // The objective: one click goes back to the window with it, not ordered yet.
        let ask = Request::new(Purpose::FrontObjective(front.id));
        start(&mut h, ask);
        assert_eq!(pick(&h).states(), BTreeSet::new());
        click_state(&mut h, one);
        assert!(
            game(&h).map_pick().is_some(),
            "{locale}: own land as objective"
        );
        click_state(&mut h, off);
        assert!(game(&h).map_pick().is_none());
        assert_eq!(
            game(&h).war_window().unwrap().fronts.objective,
            Some((front.id, off))
        );
        assert_eq!(
            view_of(&h).front(front.id).unwrap().objective,
            front.objective
        );

        // A window opened over a choice drops it, and gives the map back.
        start(&mut h, Request::new(Purpose::FrontObjective(front.id)));
        h.key_press(Key::G);
        h.run_steps(4);
        assert!(game(&h).map_pick().is_none());
        assert_eq!(view(&h), before);

        // A new work: a state the building fits in, back in the works tab.
        assert!(
            until(&mut h, |h| game(h)
                .snapshot()
                .works
                .is_some_and(|w| !w.buildable.is_empty())),
            "{locale}: nothing to build"
        );
        let works = game(&h).snapshot().works.unwrap();
        let kind = &works.buildable[0];
        let queue = works.asked.len();
        let ask = Request::new(Purpose::Work {
            kind: kind.kind,
            factories: false,
        });
        start(&mut h, ask);
        assert_eq!(pick(&h).valid.len(), kind.regions.len());
        let there = kind.regions[0].state;
        click_state(&mut h, there);
        let window = game(&h).government_window().expect("the government window");
        assert_eq!(window.tab, bf_client::screens::government::Tab::Works);
        assert_eq!(
            (window.works.kind, window.works.state),
            (Some(kind.kind), Some(there))
        );
        assert_eq!(game(&h).snapshot().works.unwrap().asked.len(), queue);
        for (w, hh) in [(1280.0, 720.0), (1920.0, 1080.0)] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            failures.extend(check(&h, &format!("{locale} {w}×{hh} works")));
        }
        let _ = std::fs::remove_dir_all(&user);
    }
    unsafe { std::env::remove_var("BF_RULES") };
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
