//! The monuments, in the journal (owner's decision MN; `docs/monuments.pt-BR.md`): a rare
//! decision. Each monument whose state the country owns, what is still missing for it, and the
//! order in two steps, with a restore point written before the command goes. The same page
//! answers a click on the site in the map; the works themselves follow in the works queue.

use bf_i18n::{Arg, I18n};
use bf_sim::monuments::WarKind;
use bf_ui_kit::theme::sans;
use bf_ui_kit::tokens::{color, size, space};
use bf_ui_kit::{Button, ButtonSize};
use egui::{RichText, Ui};

use super::journal::{Mark, Response, mark};
use crate::keys;
use crate::map::landmark::{MonumentDef, Origin};
use crate::monuments_view::{MonumentRow, MonumentsView, Need, Standing};
use crate::state_view::Stage;
use crate::text::{date_long, money, pct_text, state_name};
use crate::world::World;

/// The monument whose order is asked, and the last one ordered until the simulation shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MonumentsUi {
    pub asked: Option<String>,
    pub sent: Option<String>,
}

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

fn wrapped(ui: &mut Ui, text: String, tint: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text).font(sans(size::SMALL)).color(tint)).wrap());
}

/// A number never breaks across lines.
fn nbsp(s: String) -> String {
    s.replace(' ', "\u{a0}")
}

/// The decision's button in the Agendas: "Monumentos (n disponíveis)".
pub fn open_label(i18n: &I18n, view: &MonumentsView) -> String {
    let n = view.open();
    let args = [
        ("n", Arg::Num(n as f64)),
        ("count", arg(i18n.int(n as i64))),
    ];
    i18n.tr_args("monuments-open", &args)
}

/// The name of a monument, from the file of the monuments.
pub fn name(i18n: &I18n, world: Option<&World>, key: &str) -> String {
    let def = world.and_then(|w| w.monuments.iter().find(|m| m.key == key));
    def.map_or_else(
        || key.to_owned(),
        |m| {
            if i18n.locale() == bf_i18n::Locale::PtBr {
                m.name.pt.clone()
            } else {
                m.name.en.clone()
            }
        },
    )
}

/// The monument in works in a state (1-based).
fn in_works_at(world: &World, state: u16) -> Option<&str> {
    let state = &world
        .states
        .get(usize::from(state).checked_sub(1)?)?
        .def
        .key;
    let raised = world.live_states.as_deref().map(|s| &s.monuments);
    let stage = |m: &MonumentDef| {
        let mut raised = raised.into_iter().flatten();
        raised.find(|r| r.key == m.key).map(|r| r.stage)
    };
    let here = || {
        let all = world.monuments.iter();
        all.filter(|m| m.state == *state && m.origin != Origin::Existing)
    };
    // One at a time in a state. Ordered this month, it is not in the figures yet: then only a
    // state with a single one left tells which.
    let mut left = here().filter(|m| stage(m).is_none());
    here()
        .find(|m| matches!(stage(m), Some(Stage::Works(_))))
        .or_else(|| left.next().filter(|_| left.next().is_none()))
        .map(|m| m.key.as_str())
}

/// What a work in the queue of a state (1-based) raises: a monument by its own name, any other
/// building by its kind.
pub fn work_name(i18n: &I18n, world: Option<&World>, building: &str, state: u16) -> String {
    world
        .filter(|_| building == "monument")
        .and_then(|w| in_works_at(w, state))
        .map_or_else(
            || i18n.tr(&format!("building-{building}")),
            |key| name(i18n, world, key),
        )
}

/// "1 ano e 4 meses", from weeks.
pub fn time(i18n: &I18n, weeks: u16) -> String {
    let months = (f64::from(weeks) * 12.0 / 52.18).round().max(1.0) as i64;
    let (years, rest) = (months / 12, months % 12);
    let n = |key: &str, n: i64| {
        let args = [("n", Arg::Num(n as f64)), ("count", arg(i18n.int(n)))];
        i18n.tr_args(key, &args)
    };
    match (years, rest) {
        (0, m) => n("monuments-months", m),
        (y, 0) => n("monuments-years", y),
        (y, m) => i18n.tr_args(
            "monuments-years-and-months",
            &[
                ("years", arg(n("monuments-years", y))),
                ("months", arg(n("monuments-months", m))),
            ],
        ),
    }
}

fn need_text(i18n: &I18n, need: &Need) -> String {
    let named = |key: &str, name: String| i18n.tr_args(key, &[("name", arg(i18n.tr(&name)))]);
    match need {
        Need::Law(k) => named("monuments-need-law", format!("law-{k}")),
        Need::NotLaw(k) => named("monuments-need-not-law", format!("law-{k}")),
        Need::Technology(k) => named("monuments-need-technology", format!("tech-{k}")),
        Need::NotBefore(y) => i18n.tr_args("monuments-need-year", &[("year", arg(y.to_string()))]),
        Need::AfterWar(WarKind::Great) => i18n.tr("monuments-need-great-war"),
        Need::AfterWar(WarKind::Civil) => i18n.tr("monuments-need-civil-war"),
    }
}

fn standing_text(i18n: &I18n, row: &MonumentRow) -> (String, egui::Color32) {
    match row.standing {
        Standing::Open => (i18n.tr("monuments-available"), color::ACCENT),
        Standing::Needs => (i18n.tr("monuments-needs"), color::TEXT_MUTED),
        Standing::Occupied => (i18n.tr("monuments-occupied"), color::DANGER),
        Standing::Busy => (i18n.tr("monuments-busy"), color::TEXT_MUTED),
        Standing::Works(done) => {
            let share = pct_text(i18n, i18n.decimal(done * 100.0, 0));
            let text = i18n.tr_args("monuments-in-works", &[("share", arg(nbsp(share)))]);
            (text, color::TEXT)
        }
        Standing::Done(d) => {
            let text = i18n.tr_args("monuments-done", &[("date", arg(date_long(i18n, d)))]);
            (text, color::POSITIVE)
        }
    }
}

pub fn show(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    view: &MonumentsView,
    st: &mut MonumentsUi,
    out: &mut Response,
) {
    ui.spacing_mut().item_spacing.y = space::SM;
    bf_ui_kit::title(ui, &i18n.tr("monuments-title"));
    bf_ui_kit::small(ui, &i18n.tr("monuments-basis"));
    // The order sent shows until the simulation has taken it.
    if let Some(key) = st.sent.clone() {
        let taken = |r: &MonumentRow| {
            r.key == key && matches!(r.standing, Standing::Works(_) | Standing::Done(_))
        };
        if view.rows.iter().any(taken) {
            st.sent = None;
        } else {
            let args = [("name", arg(name(i18n, world, &key)))];
            wrapped(ui, i18n.tr_args("monuments-sent", &args), color::ACCENT);
        }
    }
    if view.rows.is_empty() {
        bf_ui_kit::small(ui, &i18n.tr("monuments-none"));
    }
    for (k, row) in view.rows.iter().enumerate() {
        bf_ui_kit::card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = space::XS;
            card(ui, i18n, world, (k, row), st, out);
        });
    }
}

fn card(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    (k, row): (usize, &MonumentRow),
    st: &mut MonumentsUi,
    out: &mut Response,
) {
    let place = usize::from(row.state).saturating_sub(1);
    let state = world.and_then(|w| w.states.get(place));
    let state = state.map_or_else(String::new, |s| state_name(i18n, &s.def));
    ui.strong(name(i18n, world, &row.key));
    let (text, tint) = standing_text(i18n, row);
    let line = i18n.tr_args(
        "monuments-line",
        &[("state", arg(state)), ("standing", arg(text))],
    );
    wrapped(ui, line, tint);
    let begun = matches!(row.standing, Standing::Works(_) | Standing::Done(_));
    if !begun {
        let args = [
            ("cost", arg(nbsp(money(i18n, row.cost)))),
            ("time", arg(nbsp(time(i18n, row.weeks)))),
        ];
        wrapped(ui, i18n.tr_args("monuments-cost", &args), color::TEXT_MUTED);
        for (need, holds) in &row.needs {
            ui.horizontal(|ui| {
                let (glyph, tint) = if *holds {
                    (Mark::Reached, color::POSITIVE)
                } else {
                    (Mark::Ahead, color::TEXT_MUTED)
                };
                mark(ui, glyph, tint);
                wrapped(ui, need_text(i18n, need), color::TEXT);
            });
        }
    }
    if st.asked.as_deref() == Some(row.key.as_str()) && row.standing == Standing::Open {
        confirm(ui, i18n, world, row, st, out);
        return;
    }
    ui.horizontal_wrapped(|ui| {
        if row.standing == Standing::Open && st.sent.as_ref() != Some(&row.key) {
            let ask = i18n.tr(if row.authorised {
                "monuments-authorise"
            } else {
                "monuments-build"
            });
            let b = Button::secondary(&ask).size(ButtonSize::Small).show(ui);
            let id = format!("monuments.build.{}", row.key);
            if b.clicked() || keys::item(ui, 'D', id, &(k + 1).to_string(), b.rect) {
                st.asked = Some(row.key.clone());
            }
        }
        let see = Button::ghost(&i18n.tr("monuments-on-map"))
            .size(ButtonSize::Small)
            .show(ui);
        let id = format!("monuments.map.{}", row.key);
        if see.clicked() || keys::item(ui, 'V', id, &(k + 1).to_string(), see.rect) {
            out.goto_monument = Some(row.key.clone());
        }
    });
}

/// The second step: what it costs and brings, and the two buttons.
fn confirm(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    row: &MonumentRow,
    st: &mut MonumentsUi,
    out: &mut Response,
) {
    let args = [
        ("name", arg(name(i18n, world, &row.key))),
        ("cost", arg(nbsp(money(i18n, row.cost)))),
        ("time", arg(nbsp(time(i18n, row.weeks)))),
    ];
    wrapped(ui, i18n.tr_args("monuments-explain", &args), color::TEXT);
    if row.authorised {
        wrapped(ui, i18n.tr("monuments-explain-private"), color::TEXT);
    }
    let points = |per_mille: i32| arg(i18n.decimal(f64::from(per_mille) / 10.0, 0));
    let gain = [
        ("gain", points(bf_sim::monuments::LEGITIMACY)),
        ("most", points(bf_sim::monuments::MOST)),
        ("years", arg((bf_sim::monuments::FADES / 12).to_string())),
    ];
    wrapped(ui, i18n.tr_args("monuments-effect", &gain), color::TEXT);
    bf_ui_kit::small(ui, &i18n.tr("monuments-restore-point"));
    ui.horizontal_wrapped(|ui| {
        let yes = i18n.tr(if row.authorised {
            "monuments-authorise-yes"
        } else {
            "monuments-build-yes"
        });
        let yes = Button::primary(&yes).size(ButtonSize::Medium).show(ui);
        if yes.clicked() || keys::single(ui, "monuments.yes", 'Y', yes.rect) {
            out.monument = Some(row.key.clone());
            st.sent = Some(row.key.clone());
            st.asked = None;
        }
        let no = Button::ghost(&i18n.tr("journal-decision-cancel"))
            .size(ButtonSize::Medium)
            .show(ui);
        if no.clicked() || keys::single(ui, "monuments.no", 'N', no.rect) {
            st.asked = None;
        }
    });
}
