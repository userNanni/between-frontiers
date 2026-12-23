//! The forces tab explains the three war rules (`conscript_payroll`, `essential_men`,
//! `depot_ammunition`) with their switches on, and fits every logical screen in both languages.
//! Its own binary: only a process alone may write `BF_RULES`.

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

mod common;
use common::layout::*;
#[path = "common/war_rules.rs"]
mod war_rules;

/// Text of each of the three sections: the pay, the ceiling reached, the rationing.
const TEXTS: [(&str, [&str; 6]); 2] = [
    (
        "pt-BR",
        [
            "Reservistas convocados",
            "ficam no trabalho",
            "Novas convocações só para repor",
            "O mercado entrega",
            "Munição racionada",
            "Leitura semanal",
        ],
    ),
    (
        "en",
        [
            "Reservists called up",
            "stay at work",
            "New call-ups only replace losses",
            "The market delivers",
            "Ammunition rationed",
            "Read weekly",
        ],
    ),
];

#[test]
fn the_forces_tab_explains_the_war_rules() {
    // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
    unsafe { std::env::set_var("BF_RULES", war_rules::ON) };
    let mut session = war_rules::at_war(war_rules::ON);
    war_rules::ammunition(&mut session, 400, 550);
    let mut failures = Vec::new();
    for (locale, texts) in TEXTS {
        let user =
            std::env::temp_dir().join(format!("bf-war-rules-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Regras", 1925, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some(war_rules::TAG.into());
        save.meta.date = session.clock().date;
        std::fs::write(
            save.dir.join(saves::WORLD_FILE),
            session.save("test", "rules").unwrap(),
        )
        .unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        h.run_steps(4);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(4);
        for t in texts {
            let found = h
                .query_all(egui_kittest::kittest::by().label_contains(t))
                .next();
            match found {
                Some(n) => n.scroll_to_me(),
                None => failures.push(format!("{locale}: no {t:?}")),
            }
            h.run_steps(4);
        }
        // Back to the top of the tab: rows scrolled out of view still report where they were.
        h.get_by_label(if locale == "en" { "Summary" } else { "Resumo" })
            .scroll_to_me();
        h.run_steps(4);
        for (w, hh) in SIZES {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let case = format!("{locale} {w}×{hh} war rules");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
