//! Choosing on the map for the actions on another country, the land to free or resettle and the
//! sea: only what the window's list offers goes in, the choice comes back to the window filled
//! in, and no command leaves the map.

#[path = "common/colonial_case.rs"]
mod colonial_case;
mod common;
#[path = "common/pick_case.rs"]
mod pick_case;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/sea_case.rs"]
mod sea_case;

use std::collections::BTreeSet;

use bf_client::map::lens::Lens;
use bf_client::screens::country_find;
use bf_client::screens::fleet::{Draft, Kind};
use bf_client::screens::lens_panel::choose;
use bf_client::screens::map_pick::{CountryFor, Place, Purpose, Request};
use bf_client::screens::{government, journal, war};
use bf_sim::treaty::{Clause, ClauseKind, Side};
use common::layout::{app, check, no_overlapping_text, root};
use egui::{Key, PointerButton};
use pick_case::*;

const ON_MAP: [(&str, &str); 2] = [("pt-BR", "Escolher no mapa"), ("en", "Choose on the map")];

/// The map ids and the keys of a country's states.
fn states_of(h: &H, tag: &str) -> Vec<(u16, String)> {
    let world = h.state().shared.world.as_ref().unwrap();
    world
        .states_of(tag)
        .iter()
        .map(|s| (s.def.id, s.def.key.clone()))
        .collect()
}

/// A zone the mission may not name, as far as may be from the map's top and foot, where the HUD
/// would take the click.
fn other_zone(h: &H, valid: &[u16]) -> u16 {
    let layer = h.state().shared.sea.as_ref().unwrap().as_ref().unwrap();
    let middle = layer.height as f32 / 2.0;
    let off = |z: &bf_sim::sea::ZoneDef| (z.center.1 - middle).abs();
    let zones = layer.graph.file.zones.iter();
    zones
        .filter(|z| !valid.contains(&z.id))
        .min_by(|a, b| off(a).total_cmp(&off(b)))
        .unwrap()
        .id
}

fn journal_at(h: &mut H, picked: &str) {
    game_mut(h).journal_window_mut().picked = Some(picked.into());
    h.run_steps(4);
}

/// The lit zones lean with the map: every point of their images on the screen falls on the map
/// where the image says, in columns and rows of texels.
fn light_leans(h: &mut H, texel: egui::Pos2, case: &str) {
    let camera = h.state_mut().shared.map_view.as_mut().unwrap();
    camera.camera.as_mut().unwrap().look_at(texel, 1.0);
    h.run_steps(2);
    let camera = view(h).1;
    assert!(camera.tilt > 0.2, "{case}: the map lies flat");
    let rect = h.ctx.content_rect();
    let textures = h.ctx.tex_manager();
    let mut seen = 0;
    for clipped in &h.output().shapes {
        let egui::Shape::Mesh(mesh) = &clipped.shape else {
            continue;
        };
        let lit = textures
            .read()
            .meta(mesh.texture_id)
            .is_some_and(|m| m.name.starts_with("pick-zone"));
        if !lit {
            continue;
        }
        let on_screen: Vec<_> = mesh
            .vertices
            .iter()
            .filter(|v| rect.contains(v.pos))
            .map(|v| (v.uv, camera.to_texel(rect, v.pos)))
            .collect();
        for (i, (uv, at)) in on_screen.iter().enumerate() {
            for (other, there) in &on_screen[i + 1..] {
                let column = uv.x != other.x || (at.x - there.x).abs() < 0.5;
                let row = uv.y != other.y || (at.y - there.y).abs() < 0.5;
                assert!(column && row, "{case}: the light bends off the map");
            }
        }
        seen += on_screen.len();
    }
    assert!(seen >= 6, "{case}: {seen} points of the light in sight");
}

/// With the whole table in sight, its papers are painted after the images called `on_map`: what is
/// laid on the map does not colour them.
fn table_on_top(h: &mut H, on_map: &str, case: &str) {
    let v = h.state_mut().shared.map_view.as_mut().unwrap();
    v.camera.as_mut().unwrap().zoom = 0.0;
    h.run_steps(3);
    let textures = h.ctx.tex_manager();
    let names: Vec<String> = h
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Mesh(mesh) => Some(textures.read().meta(mesh.texture_id)?.name.clone()),
            _ => None,
        })
        .collect();
    let last = names.iter().rposition(|n| n.starts_with(on_map));
    let paper = names.iter().position(|n| n == "Paper" || n == "Card");
    let (Some(last), Some(paper)) = (last, paper) else {
        panic!("{case}: {on_map} at {last:?}, the table's papers at {paper:?}");
    };
    assert!(last < paper, "{case}: {on_map} lies over the table");
}

/// The bar of the choice under way fits at both sizes the owner plays in.
fn bar_fits(h: &mut H, case: &str, failures: &mut Vec<String>) {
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
fn countries_their_states_and_the_sea() {
    let env = rules_env::rules_env();
    let rules = format!("{},negotiation", sea_case::RULES);
    env.set(&rules);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let session = sea_case::at_sea(&data);
    let mut failures = Vec::new();
    for (locale, on_map) in ON_MAP {
        let user = std::env::temp_dir().join(format!("bf-places-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.ctx.options_mut(|o| o.warn_on_id_clash = true);
        open(&mut h, &user, &session, "GBR");
        assert!(
            until(&mut h, |h| {
                let s = game(h).snapshot();
                s.fleet.is_some() && s.treaty_table.is_some() && s.tariffs.is_some()
            }),
            "{locale}: the views did not come"
        );
        let before = view(&h);
        let everyone: BTreeSet<Place> = {
            let world = h.state().shared.world.as_ref().unwrap();
            country_find::listed(world, "GBR")
                .map(|c| Place::Country(c.tag().into()))
                .collect()
        };
        let france = states_of(&h, "FRA");
        let own = states_of(&h, "GBR")[0].0;
        let crises = game(&h).snapshot().crises.as_ref().map(|c| c.crises.len());
        let embargoes = game(&h).snapshot().tariffs.unwrap().embargoes.clone();

        // A demand: the country, by any of its states; the player's own land does nothing.
        journal_at(&mut h, journal::CRISIS_DEMAND);
        press(&mut h, on_map);
        assert_eq!(pick(&h).purpose, Purpose::Country(CountryFor::Demand));
        assert_eq!(pick(&h).valid, everyone, "{locale}: the search's countries");
        bar_fits(&mut h, &format!("{locale} country"), &mut failures);
        click_state(&mut h, own);
        assert!(
            game(&h).map_pick().is_some(),
            "{locale}: demanded of itself"
        );
        click_state(&mut h, france[0].0);
        assert!(game(&h).map_pick().is_none());
        assert_eq!(view(&h), before, "{locale}: the map as it was");
        let demand = |h: &H| game(h).journal_window().unwrap().crisis_demand.clone();
        h.run_steps(4);
        assert_eq!(demand(&h).chosen.as_deref(), Some("FRA"));
        assert_eq!(demand(&h).target.as_deref(), Some("FRA"));

        // Its states, several; cancelling keeps the ones of before.
        let ask = Request::new(Purpose::DemandStates("FRA".into()));
        start(&mut h, ask);
        let valid: BTreeSet<Place> = france.iter().map(|s| Place::State(s.0)).collect();
        assert_eq!(pick(&h).valid, valid);
        click_state(&mut h, own);
        assert!(pick(&h).chosen.is_empty(), "{locale}: own land demanded");
        for s in &france[..2] {
            click_state(&mut h, s.0);
        }
        h.key_press(Key::Enter);
        h.run_steps(4);
        let two: BTreeSet<String> = france[..2].iter().map(|s| s.1.clone()).collect();
        assert_eq!(demand(&h).states, two);
        assert!(!demand(&h).confirming, "{locale}: the review was skipped");
        start(
            &mut h,
            Request::states(Purpose::DemandStates("FRA".into()), [france[0].0]),
        );
        click_state(&mut h, france[0].0);
        h.key_press(Key::Escape);
        h.run_steps(4);
        assert_eq!(demand(&h).states, two, "{locale}: cancelled");

        // The negotiation table: the other party, then the states of a clause.
        journal_at(&mut h, journal::TABLE);
        start(&mut h, Request::new(Purpose::Country(CountryFor::Treaty)));
        click_state(&mut h, france[0].0);
        let journal = game_mut(&mut h).journal_window_mut();
        let (other, draft) = journal.table.draft.as_mut().expect("a draft");
        assert_eq!(other, "FRA");
        draft.clauses.push(Clause {
            kind: ClauseKind::CedeStates { states: Vec::new() },
            giver: Side::Junior,
            receiver: Side::Senior,
            until: None,
            note: None,
        });
        h.run_steps(4);
        let clause = Purpose::ClauseStates {
            clause: 0,
            kind: "cede_states".into(),
            giver: "FRA".into(),
        };
        start(&mut h, Request::new(clause));
        assert_eq!(pick(&h).valid, valid);
        bar_fits(&mut h, &format!("{locale} clause"), &mut failures);
        click_state(&mut h, france[1].0);
        h.key_press(Key::Enter);
        h.run_steps(4);
        let table = game(&h).journal_window().unwrap().table.clone();
        let kind = &table.draft.expect("the draft stays").1.clauses[0].kind;
        assert!(
            matches!(kind, ClauseKind::CedeStates { states } if *states == [france[1].1.clone()]),
            "{locale}: {kind:?}"
        );

        // An embargo stops at its confirmation.
        journal_at(&mut h, journal::EMBARGO);
        press(&mut h, on_map);
        assert_eq!(pick(&h).purpose, Purpose::Country(CountryFor::Embargo));
        click_state(&mut h, france[0].0);
        let embargo = game(&h).journal_window().unwrap().embargo.clone();
        assert_eq!(embargo.target.as_deref(), Some("FRA"));
        assert_eq!(embargo.sent, None);

        // The land to free: any state of what may be freed.
        assert!(
            until(&mut h, |h| game(h).snapshot().liberation.is_some()),
            "{locale}: nothing to free"
        );
        journal_at(&mut h, journal::LIBERATE);
        press(&mut h, on_map);
        assert_eq!(pick(&h).purpose, Purpose::Liberate);
        let options = game(&h).snapshot().liberation.unwrap().options.clone();
        let key = options[0].states[0].clone();
        let id = states_of(&h, "GBR")
            .into_iter()
            .find(|s| s.1 == key)
            .expect("the player holds it")
            .0;
        click_state(&mut h, id);
        let free = game(&h).journal_window().unwrap().liberate.clone();
        assert_eq!(free.option, Some(0));
        assert!(!free.confirming);

        // The tariff: the partner joins the list.
        h.key_press(Key::Escape);
        h.run_steps(4);
        game_mut(&mut h).government_window_mut().tab = government::Tab::Trade;
        h.run_steps(4);
        start(&mut h, Request::new(Purpose::Country(CountryFor::Tariff)));
        click_state(&mut h, france[0].0);
        let tariffs = &game(&h).government_window().unwrap().tariffs;
        assert_eq!(tariffs.picked, ["FRA"]);
        h.key_press(Key::Escape);
        h.run_steps(4);

        // The sea: a zone the mission may name, then the coast behind it.
        let fleet = game(&h).snapshot().fleet.unwrap();
        let (state, _, ports) = fleet.coast[0].clone();
        let zone = *ports
            .iter()
            .find(|z| fleet.zones.contains(z))
            .unwrap_or(&fleet.zones[0]);
        let forces = fleet.forces.len();
        let w = game_mut(&mut h).war_window_mut();
        w.tab = war::Tab::Fleet;
        w.fleet.draft = Some(Draft {
            kind: Kind::Bombard,
            ..Draft::new(&fleet)
        });
        h.run_steps(4);
        start(&mut h, Request::new(Purpose::Zone));
        let zones: BTreeSet<Place> = fleet.zones.iter().map(|z| Place::Zone(*z)).collect();
        assert_eq!(pick(&h).valid, zones);
        bar_fits(&mut h, &format!("{locale} zone"), &mut failures);
        let texel = inside_zone(&h, zone);
        light_leans(&mut h, texel, locale);
        table_on_top(&mut h, "pick-zone", locale);
        let far = other_zone(&h, &fleet.zones);
        let texel = inside_zone(&h, far);
        click_texel(&mut h, texel, PointerButton::Primary);
        click_state(&mut h, own);
        assert!(game(&h).map_pick().is_some(), "{locale}: any zone goes in");
        let texel = inside_zone(&h, zone);
        click_texel(&mut h, texel, PointerButton::Primary);
        assert!(game(&h).map_pick().is_none(), "{locale}: the zone is lit");
        let draft = |h: &H| game(h).war_window().unwrap().fleet.draft.clone().unwrap();
        assert_eq!((draft(&h).zone, draft(&h).state), (Some(zone), None));
        if ports.contains(&zone) {
            start(&mut h, Request::new(Purpose::Coast(zone)));
            assert!(pick(&h).valid.contains(&Place::State(state)));
            assert!(!pick(&h).valid.contains(&Place::State(own)));
            click_state(&mut h, state);
            assert_eq!(draft(&h).state, Some(state));
        }

        // The sea lens, too, stays under what lies on the table.
        let shared = &mut h.state_mut().shared;
        let world = shared.world.as_ref().unwrap();
        choose(shared.map_view.as_mut().unwrap(), world, Lens::Sea, 1925);
        table_on_top(&mut h, "sea-overlay", locale);

        // Nothing was sent: no force, demand or embargo more.
        std::thread::sleep(std::time::Duration::from_millis(300));
        h.run_steps(4);
        let now = game(&h).snapshot();
        assert_eq!(now.fleet.as_ref().unwrap().forces.len(), forces);
        assert_eq!(now.crises.as_ref().map(|c| c.crises.len()), crises);
        assert_eq!(now.tariffs.as_ref().unwrap().embargoes, embargoes);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_state_to_resettle() {
    let env = rules_env::rules_env();
    env.set("forces,crisis,war,resettlement");
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let (session, _) = colonial_case::malaya(&data);
    for (locale, on_map) in ON_MAP {
        let user =
            std::env::temp_dir().join(format!("bf-resettle-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        open(&mut h, &user, &session, "GBR");
        assert!(
            until(&mut h, |h| game(h).snapshot().war.is_some()),
            "{locale}: no war"
        );
        let war = game(&h).snapshot().war.unwrap();
        let (id, candidates) = war
            .wars
            .iter()
            .find_map(|w| Some((w.id, w.resettle.as_ref()?.candidates.clone())))
            .expect("the colonial war");
        journal_at(&mut h, &format!("{}{id}", journal::RESETTLE));
        press(&mut h, on_map);
        let states: BTreeSet<Place> = candidates.iter().map(|c| Place::State(c.state)).collect();
        assert_eq!(pick(&h).valid, states);
        click_state(&mut h, candidates[0].state);
        let journal = game(&h).journal_window().unwrap();
        assert_eq!(journal.resettle.confirming, Some(candidates[0].region));
        let now = game(&h).snapshot().war.unwrap();
        let orders = |w: &bf_client::war_view::WarView| -> usize {
            w.wars
                .iter()
                .filter_map(|w| w.resettle.as_ref())
                .map(|r| r.orders.len())
                .sum()
        };
        assert_eq!(orders(&now), orders(&war), "{locale}: ordered from the map");
        let _ = std::fs::remove_dir_all(&user);
    }
}
