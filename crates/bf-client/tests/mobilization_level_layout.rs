//! The levels of mobilization (`mobilization_levels`) are chosen in the forces tab, and the
//! journal's entry only leads there; with the switch off, the journal's button is the only way and
//! the tab has no level. Fits every logical screen in both languages. Its own binary: only a
//! process alone may write `BF_RULES`.

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::game::{GameCommand, Session};
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

mod common;
use common::layout::*;
#[path = "common/war_rules.rs"]
mod war_rules;

type H = egui_kittest::Harness<'static, bf_client::App>;

struct Texts {
    locale: &'static str,
    /// The tab's heading, a level to pick and its confirmation.
    title: &'static str,
    level: &'static str,
    /// The cost says it is an estimate, what it leaves out and that a treasury short of money pays
    /// less, and the men stop at the ceiling of the call-up, which the reserve of the scenario
    /// passes.
    estimate: [&'static str; 4],
    confirm: &'static str,
    suspends: &'static str,
    /// The journal's entry, its button (switch off) and where it leads (switch on).
    entry: &'static str,
    button: &'static str,
    pointer: &'static str,
    /// The tab's hint towards the journal, only with the switch off.
    hint: &'static str,
}

const TEXTS: [Texts; 2] = [
    Texts {
        locale: "pt-BR",
        title: "Nível de mobilização",
        level: "3. Geral",
        estimate: [
            "(estimativa)",
            "deixa de fora a munição de combate",
            "Sem verba, o Tesouro paga menos e o exército recebe menos.",
            "O teto da convocação corta a conta",
        ],
        confirm: "Passar ao nível 3. Geral",
        suspends: "o exército de paz para",
        entry: "Mobilização em curso",
        button: "Mandar a reserva para casa",
        pointer: "se escolhe na aba Forças",
        hint: "abra Agendas",
    },
    Texts {
        locale: "en",
        title: "Level of mobilization",
        level: "3. General",
        estimate: [
            "(estimate)",
            "leaves out combat ammunition",
            "When money is short, the treasury pays less and the army gets less.",
            "The ceiling of the call-up cuts the count",
        ],
        confirm: "Move to level 3. General",
        suspends: "the peace army stops",
        entry: "Mobilization under way",
        button: "Send the reserve home",
        pointer: "is chosen in the Government's Forces tab",
        hint: "open Agendas",
    },
];

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn click(h: &mut H, label: &str) -> bool {
    let Some(n) = h
        .query_all(egui_kittest::kittest::by().label_contains(label))
        .last()
    else {
        return false;
    };
    n.scroll_to_me();
    h.run_steps(4);
    if let Some(n) = h
        .query_all(egui_kittest::kittest::by().label_contains(label))
        .last()
    {
        n.click();
    }
    h.run_steps(6);
    true
}

fn open(s: &Session, locale: &str, case: &str) -> (H, std::path::PathBuf) {
    let user =
        std::env::temp_dir().join(format!("bf-levels-{case}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save =
        saves::create(&user.join("saves"), "Nível", 1925, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some(war_rules::TAG.into());
    save.meta.date = s.clock().date;
    let world = s.save("test", "levels").unwrap();
    std::fs::write(save.dir.join(saves::WORLD_FILE), world).unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    h.run_steps(4);
    (h, user)
}

fn sizes(h: &mut H, name: &str, failures: &mut Vec<String>) {
    for (w, hh) in SIZES {
        h.set_size(egui::vec2(w, hh));
        h.run_steps(4);
        let case = format!("{name} {w}×{hh}");
        failures.extend(check(h, &case));
        failures.extend(no_overlapping_text(h, &case));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(4);
}

#[test]
fn the_level_is_chosen_in_the_forces_tab_and_the_journal_leads_there() {
    let on = format!("{},mobilization_levels", war_rules::ON);
    let mut failures = Vec::new();
    for (rules, levels) in [(on.as_str(), true), (war_rules::ON, false)] {
        // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
        unsafe { std::env::set_var("BF_RULES", rules) };
        let mut session = war_rules::at_war(rules);
        if levels {
            session.submit(GameCommand::SetMobilization {
                tag: war_rules::TAG.into(),
                level: 1,
            });
            session.sim.step();
        }
        for t in &TEXTS {
            let case = format!("{} levels {levels}", t.locale);
            let (mut h, user) = open(&session, t.locale, if levels { "on" } else { "off" });
            h.key_press(egui::Key::J);
            if !until(&mut h, |h| has(h, t.entry)) || !click(&mut h, t.entry) {
                failures.push(format!("{case}: no {:?} in the journal", t.entry));
            }
            for (text, wanted) in [(t.pointer, levels), (t.button, !levels)] {
                if has(&h, text) != wanted {
                    failures.push(format!("{case}: journal {text:?}, wanted {wanted}"));
                }
            }
            sizes(&mut h, &format!("{case} journal"), &mut failures);
            h.key_press(egui::Key::J);
            h.run_steps(4);
            h.key_press(egui::Key::G);
            h.run_steps(4);
            h.key_press(egui::Key::T);
            h.run_steps(6);
            for (text, wanted) in [(t.title, levels), (t.hint, !levels)] {
                if has(&h, text) != wanted {
                    failures.push(format!("{case}: tab {text:?}, wanted {wanted}"));
                }
            }
            if levels {
                // The whole reserve put in, more than the ceiling leaves.
                if has(&h, "24.000.000") || has(&h, "24,000,000") {
                    failures.push(format!("{case}: a level promises the whole reserve"));
                }
                for text in t.estimate {
                    if !has(&h, text) {
                        failures.push(format!("{case}: the cost does not say {text:?}"));
                    }
                }
                if !click(&mut h, t.level) {
                    failures.push(format!("{case}: no {:?}", t.level));
                }
                for text in [t.suspends, t.confirm] {
                    if !has(&h, text) {
                        failures.push(format!("{case}: no {text:?} before the confirmation"));
                    }
                }
                sizes(&mut h, &format!("{case} tab"), &mut failures);
                click(&mut h, t.confirm);
                if has(&h, t.confirm) {
                    failures.push(format!("{case}: the confirmation stays"));
                }
            }
            drop(h);
            let _ = std::fs::remove_dir_all(&user);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
