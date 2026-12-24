//! An offer to buy land (RV3c): the United Kingdom, played, gets Guatemala's offer for British
//! Honduras. The proposal received says who wants which land, why, the offer beside the price of
//! the land and the treasury before and after, and shows the land on the map. Both languages,
//! 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::game::{GameCommand, Session};
use bf_sim::land_offers::{Why, offers};
use bf_sim::treaty_table::Pending;
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

const RULES: &str = "war,crisis,forces,relations,negotiation,land_not_for_sale,land_price";

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

/// The United Kingdom played in February 1925, with the offer of 1936 on the table.
fn offered(d: &bf_sim::data::GameData) -> Session {
    let start = Date::new(1925, 1, 1);
    let mut s = Session::new(d.new_world(), 1925, start, 2, Some(d.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "GBR".into() });
    let today = Date::new(1925, 2, 3);
    s.sim.run_until(today);
    let cat = d.rules().treaties.unwrap().clauses.clone().unwrap();
    let w = s.sim.world_mut();
    let (_, _, proposal) = offers(w, &cat, Date::new(1936, 9, 7)).remove(0);
    w.treaties.table.open.push(Pending {
        id: 900,
        from: "GUA".into(),
        to: "GBR".into(),
        proposal,
        sent: today,
        deadline: Date::new(1925, 3, 3),
        round: 1,
    });
    s
}

fn open(s: &Session, locale: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-land-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Londres", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("GBR".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "land").unwrap(),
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

#[test]
fn the_offer_reads_as_a_sale() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let d = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = offered(&d);
    let cat = d.rules().treaties.unwrap().clauses.clone().unwrap();
    let v = bf_client::treaty_view::read(s.world(), "GBR", &cat, s.clock().date, 0).unwrap();
    let l = v.incoming[0].land.as_ref().expect("a sale of land");
    assert!(l.buys);
    assert_eq!(l.states, ["BLZ"]);
    assert_eq!(l.why, Some(Why::Claim), "sent out of the month of the case");
    assert!(l.price > 0.0 && l.cash > l.price && l.cash < l.price * 1.001);
}

#[test]
fn the_offer_of_land_on_screen() {
    let env = rules_env::rules_env();
    env.set(RULES);
    let d = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = offered(&d);
    let mut failures = Vec::new();
    for (locale, button, map, parts) in [
        (
            "pt-BR",
            "Guatemala quer comprar terra",
            "Ver no mapa",
            [
                "Guatemala quer comprar:",
                "reivindica esta terra",
                "Preço da terra",
                "Seu Tesouro depois",
            ],
        ),
        (
            "en",
            "Guatemala wants to buy land",
            "See on the map",
            [
                "Guatemala wants to buy:",
                "claims this land",
                "Price of the land",
                "Your treasury after",
            ],
        ),
    ] {
        let (mut h, user) = open(&s, locale);
        let mut click = |h: &mut H, label: &str| {
            match h
                .query_all(egui_kittest::kittest::by().label_contains(label))
                .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            {
                Some(n) => n.click(),
                None => failures.push(format!("{locale}: no button \"{label}\"")),
            }
            h.run_steps(6);
        };
        h.key_press(egui::Key::J);
        h.run_steps(4);
        click(&mut h, button);
        let missing: Vec<&str> = parts.into_iter().filter(|p| !has(&h, p)).collect();
        let mut layout = Vec::new();
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (3840.0, 2160.0),
            (1600.0, 900.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let c = format!("{locale} land offer {w}×{hh}");
            layout.extend(check(&h, &c));
            layout.extend(no_overlapping_text(&h, &c));
        }
        click(&mut h, map);
        if has(&h, parts[2]) {
            layout.push(format!("{locale}: the window stayed over the map"));
        }
        failures.extend(missing.iter().map(|p| format!("{locale}: no \"{p}\"")));
        failures.extend(layout);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
