//! With the three war rules off (`conscript_payroll`, `essential_men`, `depot_ammunition`) the
//! forces tab says nothing of them, in the same war and mobilization of `war_rules_layout`.
//! Its own binary: only a process alone may write `BF_RULES`.

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

mod common;
use common::layout::*;
#[path = "common/war_rules.rs"]
mod war_rules;

/// Text of each of the three sections, and one the tab always has in a mobilization.
const TEXTS: [(&str, [&str; 5]); 2] = [
    (
        "pt-BR",
        [
            "Reservistas convocados",
            "ficam no trabalho",
            "A convocação chegou ao teto",
            "O mercado entrega",
            "Racionamento",
        ],
    ),
    (
        "en",
        [
            "Reservists called up",
            "stay at work",
            "The call-up has reached its ceiling",
            "The market delivers",
            "Rationing",
        ],
    ),
];

#[test]
fn the_forces_tab_is_unchanged_with_the_rules_off() {
    // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
    unsafe { std::env::set_var("BF_RULES", war_rules::OFF) };
    let mut session = war_rules::at_war(war_rules::OFF);
    war_rules::ammunition(&mut session, 400, 550);
    let mut failures = Vec::new();
    for (locale, texts) in TEXTS {
        let user =
            std::env::temp_dir().join(format!("bf-war-rules-off-{locale}-{}", std::process::id()));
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
        let has = |t: &str| {
            h.query_all(egui_kittest::kittest::by().label_contains(t))
                .next()
                .is_some()
        };
        let always = if locale == "en" {
            "Mobilizing"
        } else {
            "Mobilizando"
        };
        if !has(always) {
            failures.push(format!("{locale}: not on the forces tab, or not mobilized"));
        }
        for t in texts {
            if has(t) {
                failures.push(format!("{locale}: {t:?} with its rule off"));
            }
        }
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
