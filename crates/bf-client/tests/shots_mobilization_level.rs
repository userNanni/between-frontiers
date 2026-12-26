//! Prints of the level of mobilization in the forces tab and of the journal's entry that leads to
//! it (`mobilization_levels`): the Soviet Union at war with Poland, the reserve put in for the
//! screen. Fails when a print does not show what its name says, at any size, or when picking the
//! level changes nothing. `cargo test -p bf-client --test shots_mobilization_level -- --ignored`; images in
//! `target/screenshots/levels/`.

mod common;
#[path = "common/shots.rs"]
mod shots;
#[path = "common/war_rules.rs"]
mod war_rules;

use bf_sim::game::GameCommand;
use common::layout::{Node, nodes};
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use shots::*;

type H = egui_kittest::Harness<'static, bf_client::App>;

/// Brings the last text that holds `part` into view: a click out of view does nothing. The last
/// is the button, below the table's row of the same name.
fn scroll(h: &mut H, part: &str) {
    h.query_all(egui_kittest::kittest::by().label_contains(part))
        .last()
        .unwrap_or_else(|| panic!("no {part}"))
        .scroll_to_me();
    h.run_steps(8);
}

fn press(h: &mut H, part: &str) {
    scroll(h, part);
    h.query_all(egui_kittest::kittest::by().label_contains(part))
        .last()
        .unwrap_or_else(|| panic!("no {part}"))
        .click();
    h.run_steps(4);
}

/// The height at each end of a sheet of the government where the text fades into the paper
/// (`dossier::scroll`).
const FADE: f32 = 36.0;

/// Whether `n` is whole on the screen and in the part of its page that shows, `fade` away from
/// the ends of the page.
fn in_sight(h: &H, n: &Node, all: &[Node], fade: f32) -> bool {
    // The bar of the page `n` is on, as tall as the part that shows: the next one at its right.
    let page = all
        .iter()
        .filter(|b| b.role == Role::ScrollBar && b.rect.height() > b.rect.width())
        .filter(|b| b.rect.left() >= n.rect.center().x)
        .min_by(|a, b| a.rect.left().total_cmp(&b.rect.left()))
        .map(|b| b.rect.y_range());
    h.ctx.content_rect().contains_rect(n.rect)
        && !n.scrolled
        && n.shown.height() >= n.rect.height() - 0.5
        && page.is_none_or(|y| n.rect.top() >= y.min + fade && n.rect.bottom() <= y.max - fade)
}

/// The `promised` texts (`true`: a choice, `false`: any other text) that print `name` does not
/// show whole.
fn missing(h: &H, name: &str, fade: f32, promised: &[(&str, bool)]) -> Vec<String> {
    let all = nodes(h);
    promised
        .iter()
        .filter(|(text, choice)| {
            !all.iter().any(|n| {
                n.label.contains(text)
                    && (n.role == Role::RadioButton) == *choice
                    && in_sight(h, n, &all, fade)
            })
        })
        .map(|(text, _)| format!("{name}: {text:?} is not in sight"))
        .collect()
}

/// Whether the choice `label` is the one marked.
fn marked(h: &H, label: &str) -> bool {
    h.query_all(egui_kittest::kittest::by().role(Role::RadioButton))
        .map(|n| n.accesskit_node())
        .any(|n| {
            n.label().as_deref() == Some(label)
                && n.toggled() == Some(egui::accesskit::Toggled::True)
        })
}

/// The parts of the cost of a reservist, dollars a man, to read beside the prints.
fn cost_parts(rules: &str, name: &str, world: &bf_sim::game::GameWorld) {
    let data = bf_sim::data::GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"));
    let r = data.rules();
    let (mil, peace) = r.war.as_ref().expect("war rules");
    let mut all = world.countries.iter();
    let ci = all.position(|(_, c)| c.tag == war_rules::TAG).unwrap();
    let floor = r.switches.small_market_wage_floor;
    let v = bf_sim::war::orders_view(world, &r.catalogue, mil, peace, ci, floor).unwrap();
    let inf = mil.unit("infantry").unwrap();
    let o = v.offers.iter().find(|o| o.unit == inf).unwrap();
    let man = |x: laplace_schelling::Fixed| x.to_f64_lossy() / f64::from(o.men);
    println!(
        "{name}: goods and wear {:.0}, soldier's wage {:.0} a man a year",
        man(o.upkeep_year),
        man(o.pay_year)
    );
    let m = &world.econ.markets[ci];
    for (g, q) in &mil.spec(inf, 0).upkeep {
        let price = m.price[usize::from(*g)].to_f64_lossy();
        println!("  good {g}: {} a week at {price:.0}", q.to_f64_lossy());
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn mobilization_level() {
    let rules = format!("{},mobilization_levels", war_rules::ON);
    // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
    unsafe { std::env::set_var("BF_RULES", &rules) };
    let data = bf_sim::data::GameData::load_with(&root(), &rules).expect("game data");
    cost_parts(&rules, "January 1925", &data.new_world());
    let mut session = war_rules::at_war(&rules);
    cost_parts(&rules, "June 1925, at war", session.world());
    session.submit(GameCommand::SetMobilization {
        tag: war_rules::TAG.into(),
        level: 1,
    });
    session.sim.step();
    let user = std::env::temp_dir().join(format!("bf-shots-levels-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut failures = Vec::new();
    for (locale, size, name) in [
        ("pt-BR", egui::vec2(960.0, 540.0), "pt-960"),
        ("pt-BR", egui::vec2(1280.0, 720.0), "pt-1280"),
        ("pt-BR", egui::vec2(1920.0, 1080.0), "pt-1920"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280"),
        ("en", egui::vec2(1920.0, 1080.0), "en-1920"),
    ] {
        let pt = locale == "pt-BR";
        let home = user.join(name);
        let save = write_campaign(&home, &session, "Nível", war_rules::TAG);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::J);
        h.run_steps(8);
        let entry = if pt {
            "Reservistas voltando para casa"
        } else {
            "Reservists going home"
        };
        press(&mut h, entry);
        h.run_steps(8);
        let pointer = if pt {
            "O nível de mobilização se escolhe na aba Forças"
        } else {
            "The level of mobilization is chosen in the Government's Forces tab"
        };
        scroll(&mut h, pointer);
        let journal = format!("491-level-journal-{name}");
        shot(&mut h, "levels", &journal);
        let count = if pt {
            "em armas; o nível mantém"
        } else {
            "under arms; the level keeps"
        };
        let open = [(entry, false), (count, false), (pointer, false)];
        failures.extend(missing(&h, &journal, 0.0, &open));
        h.key_press(egui::Key::J);
        h.run_steps(4);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        h.run_steps(8);
        // The middle of the table: its head and its rows stand around it.
        let (table, level, confirm) = if pt {
            (
                [
                    "Reservistas, até",
                    "Poder em terra",
                    "0. Só o exército em serviço",
                    "1. Parcial (em vigor)",
                    "2. Ampla",
                    "3. Geral",
                ],
                "3. Geral",
                "Passar ao nível 3. Geral",
            )
        } else {
            (
                [
                    "Reservists, up to",
                    "Land power",
                    "0. Only the army in service",
                    "1. Partial (in force)",
                    "2. Broad",
                    "3. General",
                ],
                "3. General",
                "Move to level 3. General",
            )
        };
        scroll(&mut h, table[3]);
        let tab = format!("492-level-tab-{name}");
        shot(&mut h, "levels", &tab);
        failures.extend(missing(&h, &tab, FADE, &table.map(|t| (t, false))));
        press(&mut h, level);
        h.run_steps(8);
        scroll(&mut h, confirm);
        let picked = format!("493-level-picked-{name}");
        shot(&mut h, "levels", &picked);
        let choice = [(level, true), (confirm, false)];
        failures.extend(missing(&h, &picked, FADE, &choice));
        if !marked(&h, level) {
            failures.push(format!("{picked}: {level:?} is not marked"));
        }
        let bytes = |print: &str| {
            std::fs::read(out_dir("levels").join(format!("{print}.png"))).expect("the print")
        };
        if bytes(&tab) == bytes(&picked) {
            failures.push(format!("{picked}: the same image as {tab}"));
        }
    }
    let _ = std::fs::remove_dir_all(&user);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
