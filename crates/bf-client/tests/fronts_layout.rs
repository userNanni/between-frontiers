//! The war window's "Frentes" tab fits every supported logical screen, in both languages: the
//! fronts, the divisions with a selection and where to send it, and a front's second step.

mod common;
use common::layout::*;

#[path = "common/war_case.rs"]
mod war_case;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

/// Clicks what carries `part`, once it shows.
fn click(h: &mut egui_kittest::Harness<'static, bf_client::App>, part: &str) -> bool {
    use egui_kittest::kittest::by;
    let found = until(h, |h| {
        h.query_all(by().label_contains(part)).next().is_some()
    });
    if found && let Some(n) = h.query_all(by().label_contains(part)).next() {
        n.click();
    }
    h.run_steps(4);
    found
}

/// Steps until `ok`, for the answers of the simulation's thread: they come when the machine lets
/// them. The limit only ends a test whose answer never comes.
fn until(
    h: &mut egui_kittest::Harness<'static, bf_client::App>,
    ok: impl Fn(&egui_kittest::Harness<'static, bf_client::App>) -> bool,
) -> bool {
    let started = std::time::Instant::now();
    while !ok(h) {
        if started.elapsed().as_secs() >= 120 {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    true
}

#[test]
fn the_fronts_tab_fits() {
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = data
        .switches
        .with("forces,crisis,war,fronts")
        .expect("switches");
    // SAFETY: the client takes its switches from `BF_RULES`; this test binary has one test.
    unsafe { std::env::set_var("BF_RULES", "forces,crisis,war,fronts") };
    let session = war_case::at_war(&data);
    let mut failures = Vec::new();
    for (locale, tab, objective, other, select, draw, more, delete) in [
        (
            "pt-BR",
            "Frentes",
            ["Objetivo: ", "nenhum"],
            "(Romênia)",
            "Selecionar as divisões",
            "Desenhar no mapa",
            "Mais opções da frente",
            "Apagar a frente",
        ),
        (
            "en",
            "Fronts",
            ["Objective: ", "none"],
            "(Romania)",
            "Select its divisions",
            "Draw on the map",
            "More about the front",
            "Delete the front",
        ),
    ] {
        let user =
            std::env::temp_dir().join(format!("bf-matrix-fronts-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Frentes", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("SOV".into());
        std::fs::write(
            save.dir.join(saves::WORLD_FILE),
            session.save("test", "fronts").unwrap(),
        )
        .unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        let ready = |h: &egui_kittest::Harness<'static, bf_client::App>| {
            let shared = &h.state().shared;
            shared.world.is_some() && shared.map.is_some()
        };
        if !until(&mut h, ready) {
            failures.push(format!("{locale}: the campaign did not open"));
            continue;
        }
        h.key_press(egui::Key::K);
        h.run_steps(4);
        if !click(&mut h, tab) {
            failures.push(format!("{locale}: no fronts tab"));
            continue;
        }
        // The objective is picked from the list of the enemy states next to the front.
        let [label, none] = objective;
        let unset = format!("{label}{none}");
        if !click(&mut h, &unset) {
            failures.push(format!("{locale}: no objective to pick"));
        }
        let listed = |h: &egui_kittest::Harness<'static, bf_client::App>| {
            let list = nodes(h);
            let at = list.iter().position(|n| n.label == none)?;
            Some(list.get(at + 1)?.label.clone())
        };
        // The front against Poland also touches Romania: its state there says the country.
        if !nodes(&h).iter().any(|n| n.label.ends_with(other)) {
            failures.push(format!("{locale}: no state {other} in the list"));
        }
        match listed(&h) {
            None => failures.push(format!("{locale}: no list of objectives")),
            Some(state) => {
                click(&mut h, &state);
                let chosen = format!("{label}{state}");
                if !until(&mut h, |h| nodes(h).iter().any(|n| n.label == chosen)) {
                    failures.push(format!("{locale}: \"{state}\" picked, not set"));
                }
            }
        }
        if !click(&mut h, select) {
            failures.push(format!("{locale}: no selection of a front's divisions"));
        }
        // A front's buttons are one row: drawing on the map in sight, deleting under the "⋯".
        h.set_size(egui::vec2(1280.0, 720.0));
        h.run_steps(4);
        let all = nodes(&h);
        if all.iter().any(|n| n.label.contains(delete)) {
            failures.push(format!("{locale}: the deletion outside the menu"));
        }
        let row = |label: &str| {
            all.iter()
                .find(|n| n.label.starts_with(label))
                .map(|n| n.rect)
        };
        match (row(label), row(draw), row(select), row(more)) {
            (Some(o), Some(d), Some(s), Some(m))
                if [d, s, m]
                    .iter()
                    .all(|r| (r.center().y - o.center().y).abs() < 2.0) => {}
            r => failures.push(format!("{locale}: not one row: {r:?}")),
        }
        if !click(&mut h, more) || !click(&mut h, delete) {
            failures.push(format!("{locale}: no delete"));
        }
        for (w, hh) in SIZES {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} fronts");
            failures.extend(check(&h, &case));
            // Over the HUD's panels, the war window's texts lie over theirs: there only cut
            // numbers count (as in `late_screens_layout`).
            failures.extend(
                no_overlapping_text(&h, &case)
                    .into_iter()
                    .filter(|l| l.contains(" cut to ")),
            );
        }
        let _ = std::fs::remove_dir_all(&user);
    }
    unsafe { std::env::remove_var("BF_RULES") };
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
