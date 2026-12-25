//! The war window and the overview warn of the rationing of ammunition (`depot_ammunition`), only
//! while it is rationed; both lead to the forces tab, where the depot is and whence a link leads
//! to the fronts, and fit in both languages. Its own binary: only a process alone may write `BF_RULES`.

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;

mod common;
use common::layout::*;
#[path = "common/war_rules.rs"]
mod war_rules;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    h.query_all(egui_kittest::kittest::by().label_contains(part))
        .next()
        .is_some()
}

/// The session's save, loaded.
fn campaign(session: &bf_sim::game::Session, locale: &str, name: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-ammo-{name}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let date = session.clock().date;
    let mut save = saves::create(&user.join("saves"), "Munição", 1925, date).unwrap();
    save.meta.player = Some(war_rules::TAG.into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        session.save("test", "ammunition").unwrap(),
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

/// [`campaign`] with the war window open.
fn open(session: &bf_sim::game::Session, locale: &str, name: &str) -> (H, std::path::PathBuf) {
    let (mut h, user) = campaign(session, locale, name);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::W);
    h.run_steps(4);
    (h, user)
}

/// The overview's warning, with nothing open over it: it fits, and its click opens the forces tab.
fn overview(
    session: &bf_sim::game::Session,
    locale: &str,
    warning: &str,
    market: &str,
) -> Vec<String> {
    let mut failures = Vec::new();
    let (mut h, user) = campaign(session, locale, "overview");
    if !until(&mut h, |h| h.query_all_by_label(warning).next().is_some()) {
        failures.push(format!("{locale}: the overview has no \"{warning}\""));
    }
    for (w, hh) in [(960.0, 540.0), (1280.0, 720.0), (3840.0, 2160.0)] {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let case = format!("{locale} {w}×{hh} ammunition in the overview");
        failures.extend(check(&h, &case));
        failures.extend(no_overlapping_text(&h, &case));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    if let Some(n) = h.query_all_by_label(warning).next() {
        n.click();
    }
    h.run_steps(4);
    if !until(&mut h, |h| has(h, market)) {
        failures.push(format!(
            "{locale}: the overview's click does not open the forces tab"
        ));
    }
    drop(h);
    let _ = std::fs::remove_dir_all(&user);
    failures
}

#[test]
fn the_war_window_warns_of_the_rationing() {
    // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
    unsafe { std::env::set_var("BF_RULES", war_rules::ON) };
    let mut session = war_rules::at_war(war_rules::ON);
    let mut failures = Vec::new();
    for (locale, support, warning, place, button, market, [link, fronts]) in [
        (
            "pt-BR",
            "Apoio à guerra",
            "Munição racionada: a frente recebe",
            "Governo, aba Forças (G",
            "Abrir as forças",
            "O mercado entrega",
            ["Ver a rota de cada frente", "Uma frente por país inimigo"],
        ),
        (
            "en",
            "Support for the war",
            "Ammunition rationed: the front gets",
            "Government, Forces tab (G",
            "Open the forces",
            "The market delivers",
            ["See each front's route", "One front per enemy country"],
        ),
    ] {
        // Little in the depot and a market that delivers half: rationed.
        war_rules::ammunition(&mut session, 400, 550);
        let (mut h, user) = open(&session, locale, "short");
        for part in [support, warning, place] {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\""));
            }
        }
        for (w, hh) in [(1280.0, 720.0), (1920.0, 1080.0)] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} ammunition");
            // As the war window's other tests (`war_end_layout`): it lies over the HUD, whose
            // panels and texts under it do not count.
            failures.extend(check(&h, &case).into_iter().filter(|f| {
                !(f.contains(" cut to ")
                    || f.contains(" out of country-")
                    || f.contains(" out of time "))
            }));
        }
        // The button of the warning, above the support; the one of the army's generation is below.
        let top = h.get_all_by_label_contains(support).next().unwrap().rect();
        let above = h
            .query_all_by_label(button)
            .find(|b| b.rect().bottom() <= top.top());
        match above {
            Some(b) => b.click(),
            None => failures.push(format!("{locale}: no button with the warning")),
        }
        h.run_steps(4);
        if has(&h, warning) || !has(&h, market) {
            failures.push(format!("{locale}: the button does not open the forces tab"));
        }
        // And back: from the ammunition to the fronts, whose routes carry it, at the top.
        match h.query_all_by_label(link).next() {
            Some(b) => b.scroll_to_me(),
            None => failures.push(format!("{locale}: no \"{link}\"")),
        }
        h.run_steps(8);
        if let Some(b) = h.query_all_by_label(link).next() {
            b.click();
        }
        h.run_steps(12);
        let at = h
            .query_all_by_label_contains(fronts)
            .next()
            .map(|n| n.rect());
        if has(&h, market) || !at.is_some_and(|r| r.top() > 0.0 && r.bottom() < 540.0) {
            failures.push(format!(
                "{locale}: the link does not show the fronts: {at:?}"
            ));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
        let title = warning.split(':').next().unwrap();
        failures.extend(overview(&session, locale, title, market));
        // The market delivers it all: no warning.
        war_rules::ammunition(&mut session, 4000, 1000);
        let (h, user) = open(&session, locale, "full");
        if !has(&h, support) || has(&h, title) {
            failures.push(format!("{locale}: a warning without rationing"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
