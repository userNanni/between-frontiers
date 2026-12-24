//! The menu of a still right click on the map: the lines of each kind of place, the window each
//! opens filled in, the greyed ones that do nothing, and nothing sent from the map. Dragging
//! with the right button still moves the map.

#[path = "common/colonial_case.rs"]
mod colonial_case;
mod common;
#[path = "common/pick_case.rs"]
mod pick_case;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/sea_case.rs"]
mod sea_case;
#[path = "common/war_case.rs"]
mod war_case;

use std::collections::BTreeSet;

use bf_client::screens::map_menu::{self, Bond, Line, Place, Row};
use bf_client::screens::{fleet, government, journal, war};
use bf_sim::game::{GameCommand, Session};
use common::layout::{app, check, no_overlapping_text, root};
use egui::{Event, Key, PointerButton, Pos2};
use laplace_schelling::calendar::Date;
use pick_case::*;

fn text(h: &H, key: &str) -> String {
    h.state().shared.i18n.tr(key)
}

/// The index of a country's first state, colonial or not.
fn state_of(h: &H, tag: &str, colonial: bool) -> usize {
    let world = h.state().shared.world.as_ref().unwrap();
    let c = world.countries.iter().find(|c| c.tag() == tag).unwrap();
    if colonial {
        c.colonial_states[0]
    } else {
        c.states[0]
    }
}

fn id_of(h: &H, state: usize) -> u16 {
    h.state().shared.world.as_ref().unwrap().states[state]
        .def
        .id
}

fn rows(h: &H, place: Place) -> Vec<Row> {
    let world = h.state().shared.world.as_ref().unwrap();
    map_menu::rows(place, &game(h).snapshot(), world)
}

fn lines(rows: &[Row]) -> Vec<Line> {
    rows.iter().map(|r| r.line).collect()
}

fn row(rows: &[Row], line: Line) -> Row {
    *rows
        .iter()
        .find(|r| r.line == line)
        .unwrap_or_else(|| panic!("no {line:?} in {rows:?}"))
}

/// A still right click on a state: the menu is about it.
fn open_on(h: &mut H, state: usize) {
    let texel = inside(h, id_of(h, state));
    click_texel(h, texel, PointerButton::Secondary);
    h.run_steps(2);
    let menu = game(h).place_menu().expect("the menu");
    assert_eq!(menu.place(None), Some(Place::State(state)));
}

/// Opens the menu on a state and chooses a line; the menu is gone.
fn choose(h: &mut H, state: usize, key: &str) {
    open_on(h, state);
    let label = text(h, key);
    press(h, &label);
    assert!(game(h).place_menu().is_none(), "{key}: the menu stays");
}

fn escape(h: &mut H) {
    h.key_press(Key::Escape);
    h.run_steps(4);
}

fn no_window(h: &H) -> bool {
    game(h).open_windows().is_empty() && game(h).journal_window().is_none()
}

/// How many times `text` is painted, tips drawn straight on a layer included.
fn painted(h: &H, text: &str) -> usize {
    fn count(shape: &egui::Shape, text: &str) -> usize {
        match shape {
            egui::Shape::Text(t) => usize::from(t.galley.text() == text),
            egui::Shape::Vec(v) => v.iter().map(|s| count(s, text)).sum(),
            _ => 0,
        }
    }
    let shapes = &h.output().shapes;
    shapes.iter().map(|s| count(&s.shape, text)).sum()
}

/// The menu on `state` fits at both sizes the owner plays in.
fn menu_fits(h: &mut H, state: usize, case: &str, failures: &mut Vec<String>) {
    for (w, hh) in [(1280.0, 720.0), (1920.0, 1080.0)] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        open_on(h, state);
        let case = format!("{case} {w}×{hh}");
        // The menu's title alone: the map's own tip would cover it.
        let world = h.state().shared.world.as_ref().unwrap();
        let name = bf_client::text::state_name(&h.state().shared.i18n, &world.states[state].def);
        let times = painted(h, &name);
        if times != 1 {
            failures.push(format!(
                "{case}: {name} painted {times} times over the menu"
            ));
        }
        failures.extend(check(h, &case));
        failures.extend(no_overlapping_text(h, &case));
        escape(h);
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn own_land_other_countries_and_the_sea() {
    let env = rules_env::rules_env();
    env.set(&format!("{},negotiation", sea_case::RULES));
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let session = sea_case::at_sea(&data);
    let mut failures = Vec::new();
    for locale in ["pt-BR", "en"] {
        let user = std::env::temp_dir().join(format!("bf-menu-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.ctx.options_mut(|o| o.warn_on_id_clash = true);
        open(&mut h, &user, &session, "GBR");
        assert!(
            until(&mut h, |h| {
                let s = game(h).snapshot();
                s.fleet.is_some()
                    && s.treaty_table.is_some()
                    && s.tariffs.is_some()
                    && s.crises.is_some()
                    && s.war.is_some()
                    && s.works.is_some()
                    && s.liberation.is_some()
            }),
            "{locale}: the views did not come"
        );
        let sent = |h: &H| {
            let s = game(h).snapshot();
            (
                s.crises.as_ref().unwrap().crises.len(),
                s.tariffs.as_ref().unwrap().embargoes.clone(),
                s.fleet.as_ref().unwrap().forces.len(),
                s.works.as_ref().unwrap().asked.len(),
            )
        };
        let before = sent(&h);
        let own = state_of(&h, "GBR", false);
        let colony = state_of(&h, "GBR", true);
        let subject = state_of(&h, "IRL", false);
        let france = state_of(&h, "FRA", false);
        let italy = state_of(&h, "ITA", false);

        // Dragging with the right button moves the map and opens nothing.
        let texel = inside(&h, id_of(&h, france));
        let at = bring(&mut h, texel);
        let camera = view(&h).1;
        h.event(Event::PointerMoved(at));
        h.run_steps(1);
        button(&mut h, at, PointerButton::Secondary, true);
        for k in 1..=4 {
            h.event(Event::PointerMoved(at + egui::vec2(30.0 * k as f32, 0.0)));
            h.run_steps(1);
        }
        let end = at + egui::vec2(120.0, 0.0);
        button(&mut h, end, PointerButton::Secondary, false);
        h.run_steps(2);
        assert!(
            game(&h).place_menu().is_none(),
            "{locale}: a drag opened it"
        );
        assert_ne!(view(&h).1, camera, "{locale}: the map did not move");

        // Nor does a short drag that ends where it began.
        let texel = inside(&h, id_of(&h, france));
        let at = bring(&mut h, texel);
        h.event(Event::PointerMoved(at));
        h.run_steps(1);
        button(&mut h, at, PointerButton::Secondary, true);
        for x in [12.0, 24.0, 12.0, 0.0] {
            h.event(Event::PointerMoved(at + egui::vec2(x, 0.0)));
            h.run_steps(1);
        }
        button(&mut h, at, PointerButton::Secondary, false);
        h.run_steps(2);
        assert!(
            game(&h).place_menu().is_none(),
            "{locale}: a drag back to its start opened it"
        );

        // Still, it opens, selects nothing, and goes away with Escape or a click elsewhere.
        open_on(&mut h, france);
        assert_eq!(game(&h).selected_state(), None);
        let label = text(&h, "map-menu-demand");
        assert!(has(&h, &label));
        escape(&mut h);
        assert!(game(&h).place_menu().is_none() && no_window(&h));
        open_on(&mut h, france);
        let r = h.ctx.content_rect();
        let away = egui::pos2(r.center().x - 60.0, r.top() + r.height() * 0.62);
        button(&mut h, away, PointerButton::Primary, true);
        assert!(game(&h).place_menu().is_none(), "{locale}: a press outside");
        // Let go far from the press: no state is picked by it.
        h.event(Event::PointerMoved(away - egui::vec2(60.0, 0.0)));
        h.run_steps(1);
        button(
            &mut h,
            away - egui::vec2(60.0, 0.0),
            PointerButton::Primary,
            false,
        );

        // The lines of each kind of place, in the order of the design.
        let land = [Line::Build, Line::Buildings];
        assert_eq!(lines(&rows(&h, Place::State(own))), land);
        assert_eq!(
            lines(&rows(&h, Place::State(colony))),
            [Line::Build, Line::Buildings, Line::Liberate]
        );
        let other = rows(&h, Place::State(france));
        assert_eq!(
            lines(&other),
            [
                Line::Demand,
                Line::Treaty,
                Line::Tariff,
                Line::Embargo,
                Line::Country
            ]
        );
        assert!(other.iter().all(|r| r.blocked.is_none()), "{other:?}");
        let tied = rows(&h, Place::State(subject));
        assert_eq!(
            lines(&tied),
            [
                Line::Country,
                Line::Treaty,
                Line::Tariff,
                Line::Embargo,
                Line::Demand
            ]
        );
        assert_eq!(row(&tied, Line::Demand).against, Some(Bond::Subject));
        let enemy = rows(&h, Place::State(italy));
        assert_eq!(
            lines(&enemy),
            [Line::FrontAdd, Line::Objective, Line::Peace, Line::Country]
        );
        // Without drawn fronts in this campaign the two lines are greyed.
        assert!(row(&enemy, Line::FrontAdd).blocked.is_some());
        assert!(row(&enemy, Line::Peace).blocked.is_none());

        menu_fits(&mut h, subject, &format!("{locale} subject"), &mut failures);
        menu_fits(&mut h, colony, &format!("{locale} colony"), &mut failures);
        menu_fits(&mut h, italy, &format!("{locale} enemy"), &mut failures);

        // A greyed line does nothing.
        open_on(&mut h, italy);
        let label = text(&h, "map-menu-objective");
        press(&mut h, &label);
        assert!(no_window(&h), "{locale}: a greyed line opened a window");
        escape(&mut h);

        // Each line opens its window filled in.
        choose(&mut h, own, "map-menu-build");
        let w = game(&h).government_window().expect("the government");
        assert_eq!(w.tab, government::Tab::Works);
        assert_eq!(w.works.state, Some(id_of(&h, own)));
        escape(&mut h);
        choose(&mut h, own, "map-menu-buildings");
        assert_eq!(game(&h).selected_state(), Some(own));
        assert!(no_window(&h));
        escape(&mut h);
        escape(&mut h);
        choose(&mut h, france, "map-menu-country");
        assert_eq!(game(&h).selected_state(), None);
        assert!(no_window(&h));
        escape(&mut h);

        let world = h.state().shared.world.as_ref().unwrap();
        let key = world.states[france].def.key.clone();
        choose(&mut h, france, "map-menu-demand");
        let w = game(&h).journal_window().expect("the Agendas");
        assert_eq!(w.picked.as_deref(), Some(journal::CRISIS_DEMAND));
        assert_eq!(w.crisis_demand.target.as_deref(), Some("FRA"));
        assert_eq!(w.crisis_demand.states, BTreeSet::from([key]));
        assert!(!w.crisis_demand.confirming);
        escape(&mut h);
        choose(&mut h, france, "map-menu-treaty");
        let w = game(&h).journal_window().expect("the Agendas");
        assert_eq!(w.picked.as_deref(), Some(journal::TABLE));
        assert_eq!(w.table.draft.as_ref().unwrap().0, "FRA");
        escape(&mut h);
        choose(&mut h, france, "map-menu-embargo");
        let w = game(&h).journal_window().expect("the Agendas");
        assert_eq!(w.embargo.target.as_deref(), Some("FRA"));
        assert_eq!(w.embargo.sent, None);
        escape(&mut h);
        choose(&mut h, france, "map-menu-tariff");
        let w = game(&h).government_window().expect("the government");
        assert_eq!(w.tab, government::Tab::Trade);
        assert_eq!(w.tariffs.picked, ["FRA"]);
        escape(&mut h);
        choose(&mut h, italy, "map-menu-peace");
        let w = game(&h).journal_window().expect("the Agendas");
        assert_eq!(w.table.title, Some("table-peace-title"));
        assert_eq!(w.table.draft.as_ref().unwrap().0, "ITA");
        escape(&mut h);

        // The land to free, by a state that may be freed.
        let options = game(&h).snapshot().liberation.unwrap().options.clone();
        let world = h.state().shared.world.as_ref().unwrap();
        let (free, option) = world
            .countries
            .iter()
            .find(|c| c.tag() == "GBR")
            .unwrap()
            .colonial_states
            .iter()
            .find_map(|s| {
                let key = &world.states[*s].def.key;
                let option = options.iter().position(|o| o.states.contains(key))?;
                Some((*s, option))
            })
            .expect("a colony to free");
        choose(&mut h, free, "map-menu-liberate");
        let w = game(&h).journal_window().expect("the Agendas");
        assert_eq!(w.picked.as_deref(), Some(journal::LIBERATE));
        assert_eq!(w.liberate.option, Some(option));
        assert!(!w.liberate.confirming);
        escape(&mut h);

        // The sea: the first click on water has the zones read.
        if h.state().shared.sea.is_none() {
            let map = h.state().shared.map.as_ref().unwrap();
            let (w, hh) = (map.width as f32, map.height as f32);
            let water = (0..400)
                .map(|k| {
                    let (x, y) = ((k % 20) as f32 + 0.5, (k / 20) as f32 + 0.5);
                    egui::pos2(w * x / 20.0, hh * (0.3 + 0.4 * y / 20.0))
                })
                .find(|p: &Pos2| map.id_at(*p) == 0)
                .expect("water");
            click_texel(&mut h, water, PointerButton::Secondary);
            h.run_steps(2);
            assert!(h.state().shared.sea.is_some(), "{locale}: no zones read");
            if game(&h).place_menu().is_some() {
                escape(&mut h);
            }
        }
        let v = game(&h).snapshot().fleet.unwrap();
        let zone = v.zones[0];
        let texel = inside_zone(&h, zone);
        click_texel(&mut h, texel, PointerButton::Secondary);
        h.run_steps(2);
        let label = text(&h, "map-menu-fleet");
        press(&mut h, &label);
        let w = game(&h).war_window().expect("the war window");
        assert_eq!(w.tab, war::Tab::Fleet);
        let draft = w.fleet.draft.as_ref().expect("a task force to set");
        assert_eq!((draft.kind, draft.zone), (fleet::Kind::Control, Some(zone)));
        escape(&mut h);
        let far = (1..=v.zone_keys.len() as u16)
            .find(|z| !v.zones.contains(z))
            .expect("a zone out of reach");
        assert!(rows(&h, Place::Zone(far))[0].blocked.is_some());

        // Nothing was sent.
        std::thread::sleep(std::time::Duration::from_millis(300));
        h.run_steps(4);
        assert_eq!(sent(&h), before, "{locale}: an order left the map");
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_fronts_and_the_land_held() {
    let env = rules_env::rules_env();
    env.set("forces,crisis,war,fronts,occupier_works");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut session = war_case::at_war(&data);
    // The Soviet Union holds a Polish region far from the line, put in by hand.
    let held = {
        let w = session.sim.world_mut();
        let index = |t: &str| w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16;
        let (sov, pol) = (index("SOV"), index("POL"));
        let control = &w.war.fighting.control;
        let region = (0..w.econ.regions.len() as u32)
            .rev()
            .find(|r| {
                w.econ.regions[*r as usize].market == pol && control.iter().all(|c| c.0 != *r)
            })
            .expect("a Polish region");
        w.war.fighting.control.push((region, sov));
        w.war.fighting.control.sort_by_key(|(r, _)| *r);
        w.econ.regions[region as usize].state
    };
    let user = std::env::temp_dir().join(format!("bf-menu-fronts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut h = app(user.clone(), "pt-BR", egui::vec2(1600.0, 900.0));
    open(&mut h, &user, &session, "SOV");
    assert!(
        until(&mut h, |h| {
            let s = game(h).snapshot();
            s.fronts.is_some() && s.works.is_some() && s.control.is_some() && s.war.is_some()
        }),
        "the views did not come"
    );
    let fronts = game(&h).snapshot().fronts.unwrap();
    let front = fronts.fronts[0].clone();
    let (mine, target) = (front.states[0], front.targets[0]);
    let index = |id: u16| usize::from(id) - 1;

    // Our state on the line leaves its front; the enemy's next to it is an objective.
    choose(&mut h, index(mine), "map-menu-front-remove");
    let w = game(&h).war_window().expect("the war window");
    assert_eq!(w.tab, war::Tab::Fronts);
    let draft = w.fronts.draft.as_ref().expect("the front to save");
    assert_eq!(draft.front, Some(front.id));
    assert!(!draft.states.contains(&mine));
    assert_eq!(draft.states.len(), front.states.len() - 1);
    escape(&mut h);
    assert!(no_window(&h));
    let enemy = rows(&h, Place::State(index(target)));
    assert_eq!(
        row(&enemy, Line::FrontAdd).blocked,
        Some("map-menu-not-on-line")
    );
    // No negotiation table in this campaign: no peace to propose there.
    assert!(row(&enemy, Line::Peace).blocked.is_some());
    choose(&mut h, index(target), "map-menu-objective");
    let w = game(&h).war_window().expect("the war window");
    let (id, state) = w.fronts.objective.expect("an objective to order");
    assert_eq!(state, target);
    assert!(fronts.front(id).unwrap().targets.contains(&target));
    escape(&mut h);

    // On the land held only a railway or a road: the same the order accepts.
    let works = game(&h).snapshot().works.unwrap();
    let there: BTreeSet<&str> = works
        .buildable
        .iter()
        .filter(|b| b.regions.iter().any(|o| o.state == held))
        .map(|b| b.building.as_str())
        .collect();
    assert!(!there.is_empty(), "nothing to build on the land held");
    assert!(
        there
            .iter()
            .all(|b| ["railway", "road_transport"].contains(b)),
        "{there:?}"
    );
    let rows_there = rows(&h, Place::State(index(held)));
    assert_eq!(row(&rows_there, Line::Build).blocked, None);
    choose(&mut h, index(held), "map-menu-build");
    let w = game(&h).government_window().expect("the government");
    assert_eq!(w.works.state, Some(held));
    assert!(!w.works.factories);

    // Nothing was sent.
    std::thread::sleep(std::time::Duration::from_millis(300));
    h.run_steps(4);
    let now = game(&h).snapshot();
    let after = now.fronts.as_ref().unwrap().front(front.id).unwrap();
    assert_eq!(after.states, front.states);
    assert_eq!(after.objective, front.objective);
    assert_eq!(now.works.as_ref().unwrap().asked.len(), works.asked.len());
    let _ = std::fs::remove_dir_all(&user);
}

#[test]
fn an_ally_and_a_state_to_resettle() {
    let env = rules_env::rules_env();
    env.set("forces,crisis,war,resettlement");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");

    // France and Poland, allied since 1921: the demand comes last, with the warning.
    let mut s = Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(data.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "FRA".into() });
    s.sim.run_until(Date::new(1925, 1, 10));
    let user = std::env::temp_dir().join(format!("bf-menu-ally-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut h = app(user.clone(), "pt-BR", egui::vec2(1600.0, 900.0));
    open(&mut h, &user, &s, "FRA");
    assert!(
        until(&mut h, |h| {
            let s = game(h).snapshot();
            s.agreements.is_some() && s.crises.is_some()
        }),
        "the views did not come"
    );
    let poland = state_of(&h, "POL", false);
    let ally = rows(&h, Place::State(poland));
    assert_eq!(ally.last().unwrap().line, Line::Demand);
    assert_eq!(ally.last().unwrap().against, Some(Bond::Ally));
    let germany = state_of(&h, "GER", false);
    let other = rows(&h, Place::State(germany));
    assert_eq!(other[0].line, Line::Demand);
    assert_eq!(other[0].against, None);
    let _ = std::fs::remove_dir_all(&user);

    // Britain at war with Malaya in revolt.
    let (session, _) = colonial_case::malaya(&data);
    let mut h = app(user.clone(), "pt-BR", egui::vec2(1600.0, 900.0));
    open(&mut h, &user, &session, "GBR");
    assert!(
        until(&mut h, |h| game(h).snapshot().war.is_some()),
        "no war"
    );
    let war = game(&h).snapshot().war.unwrap();
    let (id, candidate) = war
        .wars
        .iter()
        .find_map(|w| Some((w.id, w.resettle.as_ref()?.candidates[0].clone())))
        .expect("the colonial war");
    choose(
        &mut h,
        usize::from(candidate.state) - 1,
        "map-menu-resettle",
    );
    let w = game(&h).journal_window().expect("the Agendas");
    let picked = format!("{}{id}", journal::RESETTLE);
    assert_eq!(w.picked.as_deref(), Some(picked.as_str()));
    assert_eq!(w.resettle.confirming, Some(candidate.region));
    let _ = std::fs::remove_dir_all(&user);
}
