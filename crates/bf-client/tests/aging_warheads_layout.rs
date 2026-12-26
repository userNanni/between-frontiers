//! The screens of the forces' ages (FN4) and the warhead cap (FN5): the Agendas' entry of the
//! January retirements (Britain, October 1925) and the warhead cap in the nuclear programme's
//! section of the forces tab (the United States, March 1925, a cap of 40). Both languages,
//! 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/aging_case.rs"]
mod aging_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn open(s: &bf_sim::game::Session, locale: &str, tag: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-aging-{tag}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "Idade", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some(tag.into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "aging").unwrap(),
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

/// Waits for `part`, scrolled to it; false when it never shows.
fn find(h: &mut H, part: &str) -> bool {
    let shown = until(h, |h| {
        h.query_all(egui_kittest::kittest::by().label_contains(part))
            .next()
            .is_some()
    });
    if let Some(n) = h
        .query_all(egui_kittest::kittest::by().label_contains(part))
        .next()
    {
        n.scroll_to_me();
    }
    h.run_steps(4);
    shown
}

/// Clicks the first node whose label contains `text`.
fn press(h: &mut H, text: &str) -> bool {
    if !find(h, text) {
        return false;
    }
    // The entry's card is a button with the title as its label.
    let Some(n) = h
        .query_all(
            egui_kittest::kittest::by()
                .label_contains(text)
                .role(egui::accesskit::Role::Button),
        )
        .next()
    else {
        return false;
    };
    n.click();
    h.run_steps(4);
    true
}

/// Every size; the windows lie over the HUD (on the refinement list): only `check`, without the
/// lines scrolled under it.
fn sizes(h: &mut H, case: &str, failures: &mut Vec<String>) {
    for (w, hh) in [
        (960.0, 540.0),
        (1280.0, 720.0),
        (1600.0, 900.0),
        (3840.0, 2160.0),
    ] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let c = format!("{case} {w}×{hh}");
        failures.extend(check(h, &c).into_iter().filter(|f| {
            !(f.contains(" cut to ")
                || f.contains(" out of country-")
                || f.contains(" out of time "))
        }));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn the_retirements_and_the_cap_read() {
    let env = rules_env::rules_env();
    env.set(aging_case::RULES);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.enable_crisis();
    let october = aging_case::britain_in_october(&data);
    let capped = aging_case::capped_programme(&data);
    let mut failures = Vec::new();
    for (locale, title, cost, ships, tip, cap, line) in [
        (
            "pt-BR",
            "Navios e aviões dão baixa em janeiro",
            "Chegam ao fim da vida",
            "Encouraçados: 1",
            "A conta é de 1,",
            "Teto de ogivas",
            "só encomenda ogivas até o teto",
        ),
        (
            "en",
            "Ships and aircraft retire in January",
            "They reach the end of their service",
            "Battleships: 1",
            "The count is 1.",
            "Warhead cap",
            "orders warheads only up to the cap",
        ),
    ] {
        let (mut h, user) = open(&october, locale, "GBR");
        h.key_press(egui::Key::J);
        h.run_steps(4);
        if !press(&mut h, title) {
            failures.push(format!("{locale}: no \"{title}\" in the Agendas"));
        }
        if !find(&mut h, cost) {
            failures.push(format!("{locale}: no \"{cost}\""));
        }
        // Whole ships in the line, the fraction in its tip.
        let whole = || egui_kittest::kittest::by().label(ships);
        if find(&mut h, ships) && h.query_all(whole()).count() == 1 {
            h.query_all(whole()).next().unwrap().hover();
            h.run_steps(40);
            if !find(&mut h, tip) {
                failures.push(format!("{locale}: no \"{tip}\" in the tip of \"{ships}\""));
            }
            h.hover_at(egui::Pos2::ZERO);
            h.run_steps(4);
        } else {
            failures.push(format!("{locale}: no \"{ships}\""));
        }
        sizes(&mut h, &format!("{locale} aging"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);

        let (mut h, user) = open(&capped, locale, "USA");
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(4);
        for part in [cap, line] {
            if !find(&mut h, part) {
                failures.push(format!("{locale}: no \"{part}\" in the programme"));
            }
        }
        sizes(&mut h, &format!("{locale} cap"), &mut failures);
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
