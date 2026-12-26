//! The levels of mobilization (`mobilization_levels`) are chosen in the forces tab, and the
//! journal's entry only leads there; with the switch off, the journal's button is the only way and
//! the tab has no level. Fits every logical screen in both languages. Its own binary: only a
//! process alone may write `BF_RULES`.

use bf_client::app::Transition;
use bf_client::saves;
use bf_client::sim::{Command, SimHandle};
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
    /// A lower level to pick, its confirmation, and who goes home: in a week, or in as many
    /// monthly installments as `{n}`, with any of the two starting as `home`.
    lower: &'static str,
    lower_confirm: &'static str,
    home: &'static str,
    in_a_week: &'static str,
    in_parts: &'static str,
    suspends: &'static str,
    /// The journal's entry, its button (switch off) and where it leads (switch on).
    entry: &'static str,
    /// The entry while the excess goes home, and its count, `{c}` under arms and `{k}` kept.
    returning: &'static str,
    count: &'static str,
    button: &'static str,
    pointer: &'static str,
    /// The tab's hint towards the journal, only with the switch off.
    hint: &'static str,
    /// Nobody goes home within a tenth of the level.
    slack: &'static str,
    /// The table's column of what each level adds to the land power.
    power: &'static str,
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
        lower: "1. Parcial",
        lower_confirm: "Passar ao nível 1. Parcial",
        home: "Os reservistas acima do nível voltam",
        in_a_week: "Os reservistas acima do nível voltam para casa e para o trabalho na semana seguinte.",
        in_parts: "Os reservistas acima do nível voltam para casa e para o trabalho em {n} parcelas mensais.",
        suspends: "o exército de paz para",
        entry: "Mobilização em curso",
        returning: "Reservistas voltando para casa",
        count: "{c} em armas; o nível mantém {k}",
        button: "Mandar a reserva para casa",
        pointer: "se escolhe na aba Forças",
        hint: "abra Agendas",
        slack: "mas ninguém volta para casa",
        power: "Poder em terra",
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
        lower: "1. Partial",
        lower_confirm: "Move to level 1. Partial",
        home: "The reservists above the level go back",
        in_a_week: "The reservists above the level go back home and to work the following week.",
        in_parts: "The reservists above the level go back home and to work in {n} monthly batches.",
        suspends: "the peace army stops",
        entry: "Mobilization under way",
        returning: "Reservists going home",
        count: "{c} under arms; the level keeps {k}",
        button: "Send the reserve home",
        pointer: "is chosen in the Government's Forces tab",
        hint: "open Agendas",
        slack: "but nobody goes home",
        power: "Land power",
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

/// The reservists each level promises on the tab. None of them, with the rest of the army in
/// uniform, passes the ceiling of the call-up.
fn promised(s: &Session, rules: &str, failures: &mut Vec<String>) -> Vec<i64> {
    let data = bf_sim::data::GameData::load_with(&root(), rules).expect("game data");
    let r = data.rules();
    let (mil, peace) = r.war.as_ref().expect("war rules");
    let w = s.world();
    let mut all = w.countries.iter();
    let me = all.position(|(_, c)| c.tag == war_rules::TAG).unwrap();
    let room = bf_sim::war::call_up_reading(w, mil, peace, me).expect("a ceiling");
    let called = bf_sim::war::levels::called_men(mil, &w.war.countries[me]);
    let others = room.uniform - called;
    let view = bf_client::forces_view::read(
        w,
        war_rules::TAG,
        s.clock().date,
        &r.catalogue,
        mil,
        peace,
        r.politics.as_deref(),
        r.switches.small_market_wage_floor,
    );
    let levels = view.and_then(|v| v.levels).expect("the levels");
    let men: Vec<i64> = levels.steps.iter().map(|x| x.men).collect();
    for (level, n) in men.iter().enumerate() {
        if others + *n as u64 > room.top {
            failures.push(format!(
                "level {level}: {n} reservists and {others} others, over the ceiling of {}",
                room.top
            ));
        }
    }
    // The scenario has to reach the ceiling, or the test proves nothing.
    // The army in service is the measure of the land power.
    let power: Vec<f64> = levels.steps.iter().filter_map(|x| x.power).collect();
    if power.len() != men.len() || power[0] != 100.0 || power.iter().any(|p| *p < 0.0) {
        failures.push(format!("the land power of the levels: {power:?}"));
    }
    if !levels.capped {
        failures.push("the reserve of the scenario fits under the ceiling".into());
    }
    men
}

/// `n` with its thousands apart, as the screen writes it.
fn thousands(n: i64, locale: &str) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(if locale == "en" { ',' } else { '.' });
        }
        out.push(d);
    }
    out
}

/// Puts level `level` in force.
fn put(s: &mut Session, level: u8) {
    s.submit(GameCommand::SetMobilization {
        tag: war_rules::TAG.into(),
        level,
    });
    s.sim.step();
}

/// Opens the forces tab.
fn forces(h: &mut H) {
    h.key_press(egui::Key::G);
    h.run_steps(4);
    h.key_press(egui::Key::T);
    h.run_steps(6);
}

/// The journal's entry counts against level `level`, in force, not against the whole reserve.
fn entry_counts(
    s: &Session,
    h: &mut H,
    t: &Texts,
    rules: &str,
    level: u8,
    failures: &mut Vec<String>,
) {
    let data = bf_sim::data::GameData::load_with(&root(), rules).expect("game data");
    let r = data.rules();
    let (mil, _) = r.war.as_ref().expect("war rules");
    let me = |c: &bf_sim::game::CountryState| c.tag == war_rules::TAG;
    let me = s.world().countries.iter().position(|(_, c)| me(c));
    let called = bf_sim::war::levels::called_men(mil, &s.world().war.countries[me.unwrap()]);
    let keeps = promised(s, rules, failures)[usize::from(level)];
    let line = t
        .count
        .replace("{c}", &thousands(called as i64, t.locale))
        .replace("{k}", &thousands(keeps, t.locale));
    let title = if level == 3 { t.entry } else { t.returning };
    let case = format!("{} level {level} journal", t.locale);
    h.key_press(egui::Key::J);
    if !until(h, |h| has(h, title)) || !click(h, title) {
        failures.push(format!("{case}: no {title:?}"));
    }
    if !has(h, &line) {
        failures.push(format!("{case}: no {line:?}"));
    }
    sizes(h, &case, failures);
    h.key_press(egui::Key::J);
    h.run_steps(4);
}

/// Who goes home when the level goes down: nothing at the level that keeps them all; at a lower
/// one, before the confirmation and once in force, when they go by `rules`. Leaves `s` at level 1.
fn going_home(s: &mut Session, rules: &str, failures: &mut Vec<String>) {
    let data = bf_sim::data::GameData::load_with(&root(), rules).expect("game data");
    let r = data.rules();
    let (_, peace) = r.war.as_ref().expect("war rules");
    let months = peace.demob.as_ref().map(|d| d.months);
    for level in [3, 1] {
        put(s, level);
        for t in &TEXTS {
            let case = format!("{} months {months:?} level {level}", t.locale);
            let line = match months {
                Some(n) => t.in_parts.replace("{n}", &n.to_string()),
                None => t.in_a_week.to_owned(),
            };
            let (mut h, user) = open(s, t.locale, "home");
            entry_counts(s, &mut h, t, rules, level, failures);
            forces(&mut h);
            if !has(&h, t.title) {
                failures.push(format!("{case}: no {:?}", t.title));
            }
            if level == 3 {
                if has(&h, t.home) {
                    failures.push(format!("{case}: says they go home, and nobody does"));
                }
                if !click(&mut h, t.lower) || !has(&h, t.lower_confirm) {
                    failures.push(format!("{case}: no {:?}", t.lower_confirm));
                }
            }
            if !has(&h, &line) {
                failures.push(format!("{case}: no {line:?}"));
            }
            sizes(&mut h, &format!("{case} going home"), failures);
            if level == 1 {
                // The top level keeps them all.
                click(&mut h, t.level);
                if !has(&h, t.confirm) || has(&h, t.home) {
                    failures.push(format!("{case}: level 3 picked, and they still go home"));
                }
            }
            drop(h);
            let _ = std::fs::remove_dir_all(&user);
        }
    }
}

/// The reservists under arms pass level 1, in force, by a twentieth: the tab says that nobody
/// goes home, and not that they do. Leaves `s` with the reserve that makes it so.
fn within_the_slack(s: &mut Session, rules: &str, failures: &mut Vec<String>) {
    let data = bf_sim::data::GameData::load_with(&root(), rules).expect("game data");
    let r = data.rules();
    let (mil, peace) = r.war.as_ref().expect("war rules");
    let share = peace
        .mobilization
        .as_ref()
        .expect("levels")
        .reserve_share(1);
    let mine = |c: &bf_sim::game::CountryState| c.tag == war_rules::TAG;
    let me = s.world().countries.iter().position(|(_, c)| mine(c));
    let c = &mut s.sim.world_mut().war.countries[me.unwrap()];
    let called = bf_sim::war::levels::called_men(mil, c);
    c.reserve = called * 1000 * 20 / 21 / u64::from(share) - called;
    for t in &TEXTS {
        let case = format!("{} slack", t.locale);
        let (mut h, user) = open(s, t.locale, "slack");
        forces(&mut h);
        if !has(&h, t.slack) || has(&h, t.home) {
            failures.push(format!("{case}: no {:?}, or they go home", t.slack));
        }
        sizes(&mut h, &case, failures);
        // Nobody passes the top level.
        click(&mut h, t.level);
        if !has(&h, t.confirm) || has(&h, t.slack) {
            failures.push(format!("{case}: level 3 picked, and the line stays"));
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
}

/// In peace the forces are read once a month, and even so the line on who goes home leaves the
/// tab in the week the last of them do: a formation gone reads them again. Goes through the
/// simulation thread, which keeps the month's reading.
fn line_leaves_in_peace(rules: &str, failures: &mut Vec<String>) {
    let data = bf_sim::data::GameData::load_with(&root(), rules).expect("game data");
    let r = data.rules();
    let mil = r.war.as_ref().expect("war rules").0.clone();
    let start = Date::new(1925, 1, 1);
    let mut s = Session::new(data.new_world(), 1925, start, 2, Some(r.clone()));
    s.submit(GameCommand::ChoosePlayer {
        tag: war_rules::TAG.into(),
    });
    s.sim.run_until(Date::new(1925, 2, 3));
    let mine = |c: &bf_sim::game::CountryState| c.tag == war_rules::TAG;
    let me = s.world().countries.iter().position(|(_, c)| mine(c));
    let me = me.unwrap();
    s.sim.world_mut().war.countries[me].reserve = 2_000_000;
    put(&mut s, 3);
    s.sim.run_until(Date::new(1925, 3, 3));
    // A Tuesday: the week's step is six days away.
    put(&mut s, 0);
    assert!(
        !bf_sim::war::budget::at_war(s.world(), me),
        "the scenario is in peace"
    );
    let called = |s: &Session| bf_sim::war::levels::called_men(&mil, &s.world().war.countries[me]);
    assert!(called(&s) > 0, "the scenario calls reservists up");
    // In installments: up to the 1st of the month of the last one.
    if r.switches.demob_follows_war {
        let last = |s: &Session| {
            let step = s.world().war_demob.of(me as u16);
            step.is_some_and(|n| called(s) <= n)
        };
        while !last(&s) || s.clock().date.day != 1 {
            assert!(
                called(&s) > 0 && s.clock().date < Date::new(1926, 3, 1),
                "no last installment"
            );
            s.sim.step();
        }
    }
    let from = s.clock().date;
    let sim = SimHandle::start(s, Some(r), Default::default(), || {});
    let line = |f: &bf_client::forces_view::ForcesView| f.levels.as_ref().map(|l| l.returning);
    // The journal, read by the month as well, follows the tab.
    let title = |j: Option<std::sync::Arc<bf_client::journal::Journal>>| {
        let j = j.expect("the journal");
        j.entry("forces").map(|e| e.title.id.clone())
    };
    let snapshot = sim.snapshot();
    let first = snapshot.forces.expect("the forces");
    if line(&first) != Some(true) {
        failures.push(format!("{from:?}: men still to go home, and no line"));
    }
    let entry = title(snapshot.journal);
    if entry.as_deref() != Some("journal-forces-returning-title") {
        failures.push(format!(
            "{from:?}: men going home, the journal has {entry:?}"
        ));
    }
    sim.send(Command::SetPaused(false));
    // Past the first Monday from `from` on, in the same month: no new monthly reading.
    let limit = std::time::Instant::now() + std::time::Duration::from_secs(120);
    let seen = loop {
        let now = sim.snapshot();
        if now.date.to_days() >= from.to_days() + 8 {
            break now;
        }
        assert!(std::time::Instant::now() < limit, "the days do not pass");
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    sim.send(Command::SetPaused(true));
    assert_eq!(
        (seen.date.year, seen.date.month),
        (from.year, from.month),
        "the month turned: the test proves nothing"
    );
    let forces = seen.forces.expect("the forces");
    if line(&forces) != Some(false) {
        failures.push(format!("{:?}: all are home, and the line stays", seen.date));
    }
    let entry = title(seen.journal);
    if entry.as_deref() != Some("journal-forces-title") {
        failures.push(format!(
            "{:?}: all home, the journal has {entry:?}",
            seen.date
        ));
    }
    if forces.week.is_some() {
        failures.push(format!("{:?}: in peace, still read by the week", seen.date));
    }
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
            going_home(&mut session, rules, &mut failures);
        }
        let men = if levels {
            promised(&session, rules, &mut failures)
        } else {
            Vec::new()
        };
        for t in &TEXTS {
            let case = format!("{} levels {levels}", t.locale);
            let (mut h, user) = open(&session, t.locale, if levels { "on" } else { "off" });
            h.key_press(egui::Key::J);
            // `going_home` leaves the levels with the excess on its way.
            let entry = if levels { t.returning } else { t.entry };
            if !until(&mut h, |h| has(h, entry)) || !click(&mut h, entry) {
                failures.push(format!("{case}: no {entry:?} in the journal"));
            }
            for (text, wanted) in [(t.pointer, levels), (t.button, !levels)] {
                if has(&h, text) != wanted {
                    failures.push(format!("{case}: journal {text:?}, wanted {wanted}"));
                }
            }
            sizes(&mut h, &format!("{case} journal"), &mut failures);
            h.key_press(egui::Key::J);
            h.run_steps(4);
            forces(&mut h);
            for (text, wanted) in [(t.title, levels), (t.hint, !levels), (t.power, levels)] {
                if has(&h, text) != wanted {
                    failures.push(format!("{case}: tab {text:?}, wanted {wanted}"));
                }
            }
            if levels {
                // The whole reserve put in, more than the ceiling leaves.
                if has(&h, "24.000.000") || has(&h, "24,000,000") {
                    failures.push(format!("{case}: a level promises the whole reserve"));
                }
                // The numbers held to the ceiling above are the ones on screen.
                for n in &men {
                    let text = thousands(*n, t.locale);
                    if !nodes(&h).iter().any(|x| x.label == text) {
                        failures.push(format!("{case}: no level of {text}"));
                    }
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
    let monthly = format!("{on},demob_follows_war");
    // SAFETY: as above.
    unsafe { std::env::set_var("BF_RULES", &monthly) };
    going_home(&mut war_rules::at_war(&monthly), &monthly, &mut failures);
    let mut session = war_rules::at_war(&on);
    put(&mut session, 1);
    // SAFETY: as above.
    unsafe { std::env::set_var("BF_RULES", &on) };
    within_the_slack(&mut session, &on, &mut failures);
    for rules in [&on, &monthly] {
        line_leaves_in_peace(rules, &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
