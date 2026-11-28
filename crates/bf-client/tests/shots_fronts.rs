//! Prints of the war window's "Frentes" tab (switch `fronts`): the Soviet Union at war with
//! Poland and its allies, the fronts laid down at the start; a front drawn on the map (the
//! window as a bar, the "Fronts" lens); deleting a front, its second step in red; and the
//! divisions of a front selected, with where to send them.
//! `cargo test -p bf-client --release --test shots_fronts -- --ignored`; images in
//! `target/screenshots/fronts/`.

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
    let user = std::env::temp_dir().join(format!("bf-shots-fronts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut d = bf_sim::data::GameData::load(&root()).expect("game data");
    d.switches = d.switches.with(RULES).expect("switches");
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let s = case::at_war(&d);
    for (locale, size, name, tab, draw, delete, select) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Frentes",
            "Desenhar no mapa",
            "Apagar a frente…",
            "Selecionar as divisões",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Fronts",
            "Draw on the map",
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
            egui_kittest::kittest::by().label_contains(delete),
        )
        .next()
        .expect("delete")
        .scroll_to_me();
        settle(&mut h);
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
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
