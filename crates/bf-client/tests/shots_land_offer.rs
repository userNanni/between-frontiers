//! Prints of an offer to buy land (RV3c) in the journal: Guatemala asks the United Kingdom, played,
//! for British Honduras. Portuguese at 1280 × 720 and 1920 × 1080, English at 1280 × 720.
//! `cargo test -p bf-client --release --test shots_land_offer -- --ignored`; images in
//! `target/screenshots/land/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use bf_sim::treaty_table::Pending;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn the_offer_on_paper() {
    let env = rules_env::rules_env();
    let dir = root().join("data");
    let rd1 = bf_sim::data::GameData::profile(&dir, "rd1").expect("rd1");
    env.set(&format!("{rd1},land_not_for_sale,land_price"));
    let switches = bf_sim::data::GameData::switches_in(&dir).expect("switches");
    let today = Date::new(1925, 2, 3);
    let mut s = session("GBR", today, switches);
    let d = bf_sim::data::GameData::load(&root()).expect("game data");
    let cat = d.rules().treaties.unwrap().clauses.clone().unwrap();
    let w = s.sim.world_mut();
    let (_, _, proposal) = bf_sim::land_offers::offers(w, &cat, Date::new(1936, 9, 7)).remove(0);
    w.treaties.table.open.push(Pending {
        id: 900,
        from: "GUA".into(),
        to: "GBR".into(),
        proposal,
        sent: today,
        deadline: Date::new(1925, 3, 3),
        round: 1,
    });
    let user = std::env::temp_dir().join(format!("bf-shots-land-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name, button) in [
        (
            "pt-BR",
            egui::vec2(1280.0, 720.0),
            "pt-1280",
            "quer comprar terra",
        ),
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt-1920",
            "quer comprar terra",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "wants to buy land",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Londres", "GBR");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        h.key_press(Key::J);
        h.run_steps(6);
        h.query_all(egui_kittest::kittest::by().label_contains(button))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .expect("the offer in the journal")
            .click();
        h.run_steps(6);
        h.event(egui::Event::PointerGone);
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        shot(&mut h, "land", &format!("490-offer-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
