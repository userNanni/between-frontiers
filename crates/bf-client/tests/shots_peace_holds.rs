//! Print of the peace that holds the pair (3, `crisis_after_peace`): China in 1925 with a treaty
//! signed at the table with Japan in force and one with the Soviet Union ended in 1924; the
//! Agendas' agreements say the AI of the other side opens no crisis against China while the
//! first holds and five years after, and until when the second still holds.
//! `cargo test -p bf-client --release --test shots_peace_holds -- --ignored`; images in
//! `target/screenshots/agreements/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "agreements";
const RULES: &str = "war,crisis,negotiation,ai_peace,ai_crisis,crisis_after_peace";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn treaty(
    id: u32,
    other: &str,
    signed: i32,
    status: bf_sim::treaty::AgreementStatus,
) -> bf_sim::treaty::Agreement {
    bf_sim::treaty::Agreement {
        id,
        key: format!("agreement-{id}"),
        side_a: vec![other.into()],
        side_b: vec!["CHN".into()],
        signed,
        term_years: None,
        notice_years: 0,
        kept: Vec::new(),
        status,
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn peace_holds() {
    use bf_sim::treaty::AgreementStatus;
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let user = std::env::temp_dir().join(format!("bf-shots-peaceholds-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = switches;
    let mut world = data.new_world();
    world
        .treaties
        .agreements
        .push(treaty(9001, "JAP", 1925, AgreementStatus::InForce));
    world.treaties.ended.push(treaty(
        9002,
        "SOV",
        1922,
        AgreementStatus::Ended { year: 1924 },
    ));
    let mut s =
        bf_sim::game::Session::new(world, 1925, Date::new(1925, 1, 1), 2, Some(data.rules()));
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "CHN".into() });
    while s.clock().date < Date::new(1925, 2, 2) {
        s.sim.step();
    }
    for (locale, size, tag, open_label, line) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Acordos do país",
            "A paz segura o par",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "The country's agreements",
            "The peace holds the pair",
        ),
    ] {
        let home = user.join(tag);
        let save = write_campaign(&home, &s, "Paz", "CHN");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::J);
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(open_label))
            .next()
            .expect("the agreements")
            .click();
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(line))
            .next()
            .expect("the peace that holds the pair")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("258-peace-holds-{tag}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
