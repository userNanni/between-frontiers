//! The country panel names who heads the government (`characters`), with the effect on hover. The
//! line is gone once the head dies and with the switch off, and fits every logical screen in both
//! languages with the longest name of the characters' file. The legitimacy block of the top bar
//! gives the head's part on hover, by name.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::characters::{CharactersFile, Role};
use bf_sim::game::{GameCommand, Session};
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

/// The language, the row, what its hover says and a text the panel always has and nothing else on
/// the screen does (`stat-rank-population`).
const LOCALES: [(&str, &str, &str, &str); 2] = [
    (
        "pt-BR",
        "Chefe de governo",
        "à legitimidade",
        "º do mundo em população",
    ),
    (
        "en",
        "Head of government",
        "legitimacy",
        "in the world by population",
    ),
];

fn has(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

/// Whether the country panel says `part`, in sight or scrolled out of it: the follow list, on the
/// other side of the screen, gives the news of a head's death by name.
fn panel_says(h: &H, part: &str) -> bool {
    let all = nodes(h);
    let panel = all.iter().find(|n| n.label == "country-panel");
    let x = panel.expect("the country panel").rect.x_range();
    all.iter()
        .any(|n| n.label.contains(part) && x.contains(n.rect.center().x))
}

/// The first week of February 1925 of `tag`.
fn session(tag: &str, rules: &str) -> Session {
    let data = bf_sim::data::GameData::load_with(&root(), rules).expect("game data");
    let mut s = Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(data.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: tag.into() });
    s.sim.run_until(Date::new(1925, 2, 2));
    s
}

/// The campaign of `tag`, with its country panel open.
fn open(s: &Session, tag: &str, locale: &str, case: &str) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-head-{case}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut save =
        saves::create(&user.join("saves"), "Chefe", 1925, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some(tag.into());
    save.meta.date = s.clock().date;
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        s.save("test", "head").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    settle(&mut h);
    h.key_press(egui::Key::C);
    h.run_steps(6);
    (h, user)
}

#[test]
fn the_country_panel_names_the_head_of_government_while_there_is_one() {
    let env = rules_env::rules_env();
    let text = std::fs::read_to_string(root().join("data/history/characters.ron")).expect("file");
    let file: CharactersFile = ron::from_str(&text).expect("characters parse");
    let (i, longest) = file
        .characters
        .iter()
        .enumerate()
        .filter(|(_, c)| matches!(c.role, Role::HeadOfGovernment))
        .max_by_key(|(_, c)| c.name.chars().count())
        .expect("a head of government");
    let tag = longest.country.as_str();
    let mut failures = Vec::new();
    for (case, rules) in [
        ("office", "characters"),
        ("dead", "characters"),
        ("off", ""),
    ] {
        env.set(rules);
        let mut s = session(tag, rules);
        if case != "off" {
            // Put in for the screen, not a result of the game: in office, or dead since.
            let world = s.sim.world_mut();
            let ci = {
                let mut all = world.countries.iter();
                all.position(|(_, c)| c.tag == tag).expect("the country")
            };
            let dead = case == "dead";
            world.characters.characters[i].appeared = Some((1925, 1, 1));
            world.characters.characters[i].died = dead.then_some((1925, 2, 1));
            world.characters.heads[ci] = (!dead).then_some(i as u16);
        }
        for (locale, title, effect, panel) in LOCALES {
            let name = format!("{locale} {case}");
            let (mut h, user) = open(&s, tag, locale, case);
            // The panel's own text, so that a panel that did not open is not read as a line gone.
            if !has(&h, panel) {
                failures.push(format!("{name}: the country panel is not open"));
            }
            let shown = case == "office";
            for text in [title, longest.name.as_str()] {
                if panel_says(&h, text) != shown {
                    failures.push(format!("{name}: {text:?}, wanted {shown}"));
                }
            }
            if shown {
                for (w, hh) in SIZES {
                    h.set_size(egui::vec2(w, hh));
                    h.run_steps(4);
                    let case = format!("{name} {w}×{hh}");
                    failures.extend(check(&h, &case));
                    failures.extend(no_overlapping_text(&h, &case));
                }
                h.set_size(egui::vec2(1600.0, 900.0));
                h.run_steps(4);
                if let Some(n) = h.query_all_by_label(longest.name.as_str()).next() {
                    n.hover();
                }
                if !until(&mut h, |h| has(h, effect)) {
                    failures.push(format!("{name}: the hover does not say the effect"));
                }
            }
            // The block is not in the standard set: put it first.
            h.key_press(egui::Key::C);
            let layout = &mut h.state_mut().shared.hud.layout;
            let mut tiles = vec!["legitimacy".to_owned()];
            tiles.extend(layout.tiles().iter().map(|k| (*k).to_owned()));
            layout.set_tiles(tiles);
            h.run_steps(6);
            let (block, part) = if locale == "en" {
                ("Legitimacy", "Head of government, ")
            } else {
                ("Legitimidade", "Chefe de governo, ")
            };
            let by = egui_kittest::kittest::by().label_contains(block);
            match h.query_all(by).next() {
                Some(n) => n.hover(),
                None => failures.push(format!("{name}: no {block:?} block")),
            }
            let consent = if locale == "en" {
                "Consent to the laws"
            } else {
                "Consentimento às leis"
            };
            if !until(&mut h, |h| has(h, consent)) {
                failures.push(format!("{name}: the block has no hover"));
            }
            let whose = format!("{part}{}", longest.name);
            if has(&h, &whose) != shown {
                failures.push(format!("{name}: {whose:?} on the block, wanted {shown}"));
            }
            drop(h);
            let _ = std::fs::remove_dir_all(&user);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
