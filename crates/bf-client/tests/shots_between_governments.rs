//! Prints of what a country pays other governments, on the budget, the money tab and the debts
//! between governments. `cargo test -p bf-client --test shots_between_governments -- --ignored`;
//! images in `target/screenshots/governments/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Germany pays reparations and France is paid them, in March 1926.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn payments_between_governments() {
    let user = std::env::temp_dir().join(format!("bf-shots-governments-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let switches = bf_sim::data::GameData::load(&root())
        .expect("game data")
        .switches;
    let small = egui::vec2(1280.0, 720.0);
    let pt = [
        "Orçamento",
        "A outros governos",
        "De outros governos",
        "Moeda e dívida",
        "À parte: a outros governos",
        "Dívidas entre governos",
    ];
    let en = [
        "Budget",
        "To other governments",
        "From other governments",
        "Money and debt",
        "Apart: to other governments",
        "Debts between governments",
    ];
    for (tag, locale, words) in [
        ("GER", "pt-BR", pt),
        ("GER", "en", en),
        ("FRA", "pt-BR", pt),
    ] {
        let s = session(tag, Date::new(1926, 3, 2), switches);
        let name = format!("{tag}-{locale}");
        let home = user.join(&name);
        let save = write_campaign(&home, &s, "Dívidas", tag);
        let mut h = harness(home, locale, small);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::G);
        settle(&mut h);
        h.get_by_label(words[0]).click();
        settle(&mut h);
        let line = if tag == "GER" { words[1] } else { words[2] };
        h.get_by_label_contains(line).scroll_to_me();
        settle(&mut h);
        shot(&mut h, "governments", &format!("340-budget-{name}"));
        h.get_by_label(words[3]).click();
        settle(&mut h);
        // France owes nothing by treaty here, so the line is only Germany's.
        assert_eq!(
            h.query_by_label_contains(words[4]).is_some(),
            tag == "GER",
            "{name}"
        );
        shot(&mut h, "governments", &format!("341-money-{name}"));
        h.get_by_label(words[5]).click();
        settle(&mut h);
        shot(&mut h, "governments", &format!("342-debts-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
