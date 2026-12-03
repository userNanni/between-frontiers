//! The peace of two coalitions at the table (FN9): France, played, and Belgium at war with
//! Czechoslovakia, which offers the peace of both sides. The proposal received reads each
//! member's part, what the war's end is worth to it, and whether Belgium (no player) accepts
//! its part: here it refuses, so the peace would not be signed. Both languages, 960 × 540 to 4K.

mod common;
use common::layout::*;
#[path = "common/coalition_case.rs"]
mod coalition_case;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn open(s: &bf_sim::game::Session, locale: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-coalition-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save = saves::create(&user.join("saves"), "França", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some("FRA".into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "coalition").unwrap(),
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

/// The members as the table reads them: France and Belgium on the player's side, Czechoslovakia
/// on the other; France's part is the payment it receives, Belgium's the one it gives, and
/// Belgium refuses it; the war's end is worth something to both at war.
#[test]
fn the_table_reads_each_members_part() {
    let env = rules_env::rules_env();
    env.set(coalition_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = coalition_case::offered(&data);
    let cat = data.clauses.as_ref().expect("the clauses");
    let v = bf_client::treaty_view::read(s.world(), "FRA", cat, s.clock().date, 1000).unwrap();
    let line = v
        .incoming
        .iter()
        .find(|l| l.id == coalition_case::ID)
        .expect("the offer");
    let m = &line.weighed.members;
    let tags: Vec<(&str, bool)> = m.iter().map(|x| (x.tag.as_str(), x.mine)).collect();
    assert_eq!(tags, [("FRA", true), ("BEL", true), ("CZE", false)]);
    let fra = &m[0];
    let bel = &m[1];
    assert_eq!(fra.clauses, [0]);
    assert_eq!(bel.clauses, [1]);
    assert!(fra.accepts.is_none(), "the player answers for itself");
    assert!(matches!(bel.accepts, Some((false, _))), "{:?}", bel.accepts);
    assert!(fra.war_end > 0.0 && bel.war_end > 0.0);
    eprintln!(
        "France {:.0} + {:.0}, Belgium {:.0} + {:.0}",
        fra.account, fra.war_end, bel.account, bel.war_end
    );
    // Off, no member line.
    let off = bf_client::treaty_view::read(s.world(), "FRA", cat, s.clock().date, 0).unwrap();
    assert!(off.incoming.iter().all(|l| l.weighed.members.is_empty()));
}

#[test]
fn the_offer_reads_the_members_on_screen() {
    let env = rules_env::rules_env();
    env.set(coalition_case::RULES);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = coalition_case::offered(&data);
    let mut failures = Vec::new();
    for (locale, button, parts) in [
        (
            "pt-BR",
            "Tchecoslováquia propõe",
            [
                "A paz das duas coalizões",
                "DO SEU LADO",
                "Bélgica recusa a sua parte",
                "Inclui o fim da guerra",
            ],
        ),
        (
            "en",
            "Czechoslovakia proposes",
            [
                "The peace of the two coalitions",
                "ON YOUR SIDE",
                "Belgium refuses its part",
                "Includes the war's end",
            ],
        ),
    ] {
        let (mut h, user) = open(&s, locale);
        h.key_press(egui::Key::J);
        h.run_steps(4);
        match h
            .query_all(egui_kittest::kittest::by().label_contains(button))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        {
            Some(n) => n.click(),
            None => failures.push(format!("{locale}: no offer in the Agendas")),
        }
        h.run_steps(6);
        for part in parts {
            if !has(&h, part) {
                failures.push(format!("{locale}: no \"{part}\""));
            }
        }
        for (w, hh) in [
            (960.0, 540.0),
            (1280.0, 720.0),
            (1600.0, 900.0),
            (3840.0, 2160.0),
        ] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let c = format!("{locale} coalition peace {w}×{hh}");
            failures.extend(check(&h, &c));
            failures.extend(no_overlapping_text(&h, &c));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
