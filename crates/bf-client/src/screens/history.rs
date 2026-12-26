//! The historical track in the Agendas (`docs/history-rails.pt-BR.md`): the entries of the
//! player's country first, each milestone on a timeline with its day in history over its day in
//! the run and the months between them; then what the open entries push and from which entry,
//! the powers' agendas with the condition that is missing, and the characters. What is not
//! about the player's country, and how the rules work, stay folded.

use bf_i18n::{Arg, I18n};
use bf_sim::agendas::AgendaCondition;
use bf_ui_kit::surface::ink;
use bf_ui_kit::theme::{sans, sans_medium, sans_semibold};
use bf_ui_kit::tokens::{size, space};
use egui::{Align2, RichText, Sense, Stroke, Ui, Vec2, pos2};
use laplace_schelling::calendar::Date;

use crate::characters_view::{CharacterLine, CharacterRole};
use crate::history_view::{
    AgendaLine, ConditionLine, Entry, HistoryView, Milestone, StartingRule, WarPush,
};
use crate::keys;
use crate::text::{country_name, date_short, pct_text};

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

fn day(i18n: &I18n, d: (i32, u8, u8)) -> String {
    date_short(i18n, Date::new(d.0, d.1, d.2))
}

/// "mar. 1932".
pub(super) fn month(i18n: &I18n, m: (i32, u8)) -> String {
    i18n.tr_args(
        "history-month",
        &[
            ("month", arg(i18n.tr(&format!("month-short-{}", m.1)))),
            ("year", arg(m.0.to_string())),
        ],
    )
}

fn entry_name(i18n: &I18n, key: &str) -> String {
    i18n.tr(&format!("history-entry-{key}"))
}

fn milestone_name(i18n: &I18n, key: &str) -> String {
    i18n.tr(&format!("history-milestone-{key}"))
}

/// A fraction of 1 as a whole percentage.
fn share(i18n: &I18n, x: f64) -> String {
    pct_text(i18n, i18n.decimal(x * 100.0, 0))
}

/// A value per mille, with its decimal when it has one.
fn mille(i18n: &I18n, v: i64) -> String {
    pct_text(
        i18n,
        i18n.decimal(v as f64 / 10.0, usize::from(v % 10 != 0)),
    )
}

/// The name of an item of the track.
fn name(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(sans_medium(size::BODY))
                .color(ink(ui).text),
        )
        .wrap(),
    )
}

/// A folded part of the track.
fn fold(ui: &mut Ui, id: &str, title: &str) -> bool {
    fold_at(ui, &format!("journal.history.{id}"), id, title)
}

/// A folded part: its title opens and closes it. True while it is open. `path` is its stable id
/// and `key` what its key tip is drawn from.
pub(super) fn fold_at(ui: &mut Ui, path: &str, key: &str, title: &str) -> bool {
    let memory = egui::Id::unique(("fold", path));
    let mut open = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(memory))
        .unwrap_or(false);
    let tint = ink(ui).accent;
    let (clicked, rect) = ui
        .horizontal(|ui| {
            let (rect, arrow) = ui.allocate_exact_size(Vec2::new(10.0, 16.0), Sense::click());
            let c = rect.center();
            let tip = if open {
                [(-4.0, -2.0), (4.0, -2.0), (0.0, 3.0)]
            } else {
                [(-2.0, -4.0), (3.0, 0.0), (-2.0, 4.0)]
            };
            ui.painter().add(egui::Shape::convex_polygon(
                tip.iter().map(|&(x, y)| c + Vec2::new(x, y)).collect(),
                tint,
                Stroke::NONE,
            ));
            let label = ui
                .add(
                    egui::Label::new(
                        RichText::new(title)
                            .font(sans_semibold(size::SMALL))
                            .color(tint),
                    )
                    .sense(Sense::click())
                    .selectable(false),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            (
                arrow.clicked() || label.clicked(),
                arrow.rect.union(label.rect),
            )
        })
        .inner;
    if clicked || keys::item(ui, 'F', path.to_owned(), key, rect) {
        open = !open;
        ui.ctx().data_mut(|d| d.insert_temp(memory, open));
    }
    open
}

/// The entries open now, one button each, above the agendas: the track itself is at the end of a
/// long list. Whether one was pressed.
pub fn open_entries(ui: &mut Ui, i18n: &I18n, h: &HistoryView) -> bool {
    let open: Vec<&Entry> = h
        .entries
        .iter()
        .filter(|e| e.opened.is_some() && e.closed.is_none())
        .collect();
    if open.is_empty() {
        return false;
    }
    bf_ui_kit::heading(ui, &i18n.tr("journal-history-now"));
    let mut pressed = false;
    for (k, e) in open.iter().enumerate() {
        let b = bf_ui_kit::Button::secondary(&entry_name(i18n, &e.key))
            .size(bf_ui_kit::ButtonSize::Small)
            .show(ui);
        pressed |= b.clicked()
            || crate::keys::item(
                ui,
                'V',
                format!("journal.history.{}", e.key),
                &(k + 1).to_string(),
                b.rect,
            );
    }
    bf_ui_kit::gap(ui, space::SM);
    pressed
}

/// The historical track of the player's country, at the end of the Agendas' list.
pub fn show(ui: &mut Ui, i18n: &I18n, h: &HistoryView) {
    bf_ui_kit::heading(ui, &i18n.tr("journal-history"));
    for (k, e) in h.entries.iter().enumerate() {
        entry(ui, i18n, h, e, k);
        bf_ui_kit::gap(ui, space::SM);
    }
    pressure(ui, i18n, h);
    war_push(ui, i18n, h);
    if !h.agendas.is_empty() {
        agendas(ui, i18n, h);
    }
    if !h.characters.is_empty() {
        characters(ui, i18n, h);
    }
    if h.rule.on || !h.rule.parts.is_empty() {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("history-rule"),
            &i18n.tr(if h.rule.on {
                "history-rule-value-on"
            } else {
                "history-rule-value-off"
            }),
        );
    }
    if fold(ui, "how", &i18n.tr("history-how")) {
        how(ui, i18n, h);
    }
}

/// How the parts on screen work, in the order they are drawn.
fn how(ui: &mut Ui, i18n: &I18n, h: &HistoryView) {
    let mut lines = Vec::new();
    if !h.entries.is_empty() {
        lines.push(i18n.tr(if h.rule.parts.contains(&"history_pressure") {
            "journal-history-pressure-hint"
        } else {
            "journal-history-hint"
        }));
    }
    if !h.war_push.is_empty() {
        lines.push(i18n.tr("history-war-push-hint"));
    }
    if !h.agendas.is_empty() {
        lines.push(i18n.tr("history-agendas-hint"));
    }
    if !h.characters.is_empty() {
        lines.push(i18n.tr("history-characters-hint"));
        lines.push(i18n.tr(if h.rule.lives {
            "history-characters-death-historical"
        } else {
            "history-characters-death"
        }));
    }
    lines.extend(starting_rule(i18n, &h.rule));
    for l in lines {
        bf_ui_kit::small(ui, &l);
        bf_ui_kit::gap(ui, space::XS);
    }
}

/// H8: the starting rule "historical pressure", or the parts of it on without it.
pub(super) fn starting_rule(i18n: &I18n, r: &StartingRule) -> Option<String> {
    if r.on {
        return Some(i18n.tr("history-rule-on"));
    }
    (!r.parts.is_empty()).then(|| {
        let parts = r
            .parts
            .iter()
            .map(|p| i18n.tr(&format!("history-rule-part-{p}")))
            .collect::<Vec<_>>()
            .join(", ");
        i18n.tr_args("history-rule-off", &[("parts", arg(parts))])
    })
}

/// H2: one entry: its state, its timeline and its milestones, with the conditions folded.
fn entry(ui: &mut Ui, i18n: &I18n, h: &HistoryView, e: &Entry, k: usize) {
    name(ui, &entry_name(i18n, &e.key));
    let done = e.milestones.iter().filter(|m| m.reached.is_some()).count();
    let state = match (e.opened, e.closed) {
        (_, Some((_, true))) => "history-state-done",
        (_, Some((_, false))) => "history-state-failed",
        (Some(_), None) => "history-state-open",
        (None, None) if h.month.0 > e.window.1 => "history-state-missed",
        (None, None) => "history-state-waiting",
    };
    bf_ui_kit::stat_row(ui, &i18n.tr("history-state"), &i18n.tr(state));
    if let Some(d) = e.opened {
        bf_ui_kit::stat_row(ui, &i18n.tr("history-opened"), &day(i18n, d));
    } else {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("history-window"),
            &i18n.tr_args(
                "history-window-value",
                &[
                    ("from", arg(e.window.0.to_string())),
                    ("to", arg(e.window.1.to_string())),
                ],
            ),
        );
    }
    if let Some((d, _)) = e.closed {
        bf_ui_kit::stat_row(ui, &i18n.tr("history-closed"), &day(i18n, d));
    }
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("history-milestones"),
        &i18n.tr_args(
            "history-count",
            &[
                ("done", arg(done.to_string())),
                ("total", arg(e.milestones.len().to_string())),
            ],
        ),
    );
    timeline(ui, i18n, h, e);
    for m in &e.milestones {
        milestone(ui, i18n, h, e, m);
    }
    // An entry that closed has no condition left to follow.
    if e.closed.is_none() && fold(ui, &(k + 1).to_string(), &i18n.tr("history-conditions")) {
        conditions(ui, i18n, e);
    }
}

/// What opens an entry, against its thresholds, and when it closes unfinished.
fn conditions(ui: &mut Ui, i18n: &I18n, e: &Entry) {
    bf_ui_kit::caption(ui, &i18n.tr("history-enter"));
    if e.enter.is_empty() {
        bf_ui_kit::small(ui, &i18n.tr("history-enter-none"));
    }
    for c in &e.enter {
        condition(ui, i18n, c);
    }
    bf_ui_kit::caption(ui, &i18n.tr("history-exit"));
    if !e.enter.is_empty() {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("history-exit-failing"),
            &i18n.tr_args(
                "history-years",
                &[("years", Arg::Num(f64::from(e.exit_years)))],
            ),
        );
        if e.opened.is_some() {
            bf_ui_kit::stat_row(
                ui,
                &i18n.tr("history-exit-since"),
                &e.failing_since
                    .map_or_else(|| i18n.tr("history-exit-holding"), |d| day(i18n, d)),
            );
        }
    }
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("history-exit-closes"),
        &month(i18n, e.closes()),
    );
}

/// A condition by its name, with the value now beside the threshold.
fn condition(ui: &mut Ui, i18n: &I18n, c: &ConditionLine) {
    let label = match &c.what {
        AgendaCondition::Law(k) => i18n.tr_args(
            "history-condition-law",
            &[("law", arg(i18n.tr(&format!("law-{k}"))))],
        ),
        AgendaCondition::NotLaw(k) => i18n.tr_args(
            "history-condition-not-law",
            &[("law", arg(i18n.tr(&format!("law-{k}"))))],
        ),
        AgendaCondition::Movement(k, _) => i18n.tr_args(
            "history-condition-movement",
            &[("movement", arg(i18n.tr(&format!("movement-{k}"))))],
        ),
        AgendaCondition::Unemployment(_) => i18n.tr("history-condition-unemployment"),
        AgendaCondition::LegitimacyAtMost(_) => i18n.tr("history-condition-legitimacy"),
        AgendaCondition::Dependence(g, _) => i18n.tr_args(
            "history-condition-dependence",
            &[("good", arg(i18n.tr(&format!("good-{g}"))))],
        ),
    };
    let value = match (c.limit(), c.reading.now) {
        (Some((at, most)), Some(now)) => i18n.tr_args(
            if most {
                "history-condition-most"
            } else {
                "history-condition-least"
            },
            &[
                ("now", arg(mille(i18n, now))),
                ("at", arg(mille(i18n, i64::from(at)))),
            ],
        ),
        // A law: what is asked is met or not.
        _ => i18n.tr(if c.reading.holds {
            "history-condition-met"
        } else {
            "history-condition-unmet"
        }),
    };
    bf_ui_kit::stat_row(ui, &label, &value);
}

/// Decimal year of a date.
fn at_year(year: i32, month: u8, day: u8) -> f32 {
    year as f32 + (f32::from(month) - 1.0 + (f32::from(day) - 1.0) / 31.0) / 12.0
}

/// The milestones on a line of years: over it their days in history, under it those of the run,
/// joined; and the present.
fn timeline(ui: &mut Ui, i18n: &I18n, h: &HistoryView, e: &Entry) {
    const HEIGHT: f32 = 46.0;
    const DOT: f32 = 3.5;
    let points: Vec<(Option<f32>, Option<f32>)> = e
        .milestones
        .iter()
        .map(|m| {
            (
                m.reference.map(|d| at_year(d.year, d.month, d.day)),
                m.reached.map(|d| at_year(d.0, d.1, d.2)),
            )
        })
        .collect();
    let (mut from, mut to) = (e.window.0 as f32, (e.window.1 + 1) as f32);
    for x in points.iter().flat_map(|p| [p.0, p.1]).flatten() {
        from = from.min(x.floor());
        to = to.max(x.ceil());
    }
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, HEIGHT), Sense::hover());
    let ink = ink(ui);
    let p = ui.painter();
    let (left, right) = (rect.left() + DOT, rect.right() - DOT);
    let x = |year: f32| left + (year - from) / (to - from) * (right - left);
    let axis = rect.top() + 16.0;
    p.hline(left..=right, axis, Stroke::new(1.0, ink.border_strong));
    // The entry's window, thicker.
    p.hline(
        x(e.window.0 as f32)..=x((e.window.1 + 1) as f32),
        axis,
        Stroke::new(3.0, ink.border_strong),
    );
    for (reference, reached) in points {
        let over = reference.map(|r| pos2(x(r), axis - 9.0));
        let under = reached.map(|r| pos2(x(r), axis + 9.0));
        if let (Some(a), Some(b)) = (over, under) {
            p.line_segment([a, b], Stroke::new(1.0, ink.text_faint));
        }
        if let Some(a) = over {
            p.circle_stroke(a, DOT, Stroke::new(1.5, ink.text_muted));
        }
        if let Some(b) = under {
            p.circle_filled(b, DOT, ink.accent);
        }
    }
    let now = at_year(h.month.0, h.month.1, 1);
    if (from..=to).contains(&now) {
        p.vline(
            x(now),
            axis - 12.0..=axis + 12.0,
            Stroke::new(1.0, ink.danger),
        );
    }
    for (at, align, year) in [
        (left, Align2::LEFT_BOTTOM, from),
        (right, Align2::RIGHT_BOTTOM, to),
    ] {
        p.text(
            pos2(at, rect.bottom()),
            align,
            format!("{}", year as i32),
            sans(size::CAPTION),
            ink.text_muted,
        );
    }
    response.on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("history-timeline-tip")));
}

/// A milestone: how far the run is from history, the two dates, and what it still lacks.
fn milestone(ui: &mut Ui, i18n: &I18n, h: &HistoryView, e: &Entry, m: &Milestone) {
    let late = m.months_late(h.month);
    let months = |n: i32| [("months", Arg::Num(f64::from(n.abs())))];
    let value = match (m.reached, late) {
        (Some(_), Some(0)) => i18n.tr("history-late-same"),
        (Some(_), Some(n)) if n < 0 => i18n.tr_args("history-late-before", &months(n)),
        (Some(_), Some(n)) => i18n.tr_args("history-late-after", &months(n)),
        (Some(_), None) => i18n.tr("history-late-came"),
        (None, _) if e.closed.is_some() => i18n.tr("history-late-never"),
        (None, Some(n)) if n > 0 => i18n.tr_args("history-late-overdue", &months(n)),
        (None, _) => i18n.tr("history-late-pending"),
    };
    bf_ui_kit::stat_row(ui, &milestone_name(i18n, &m.key), &value);
    let reference = m
        .reference
        .map_or_else(|| "—".to_owned(), |d| date_short(i18n, d));
    let line = match m.reached {
        Some(d) => i18n.tr_args(
            "history-dates",
            &[("reference", arg(reference)), ("date", arg(day(i18n, d)))],
        ),
        None => i18n.tr_args("history-dates-pending", &[("reference", arg(reference))]),
    };
    bf_ui_kit::small(ui, &line).on_hover_text(bf_ui_kit::tooltip_text(&m.source));
    // While the entry can still bring it: what is missing.
    if m.reached.is_none() && e.opened.is_some() && e.closed.is_none() {
        for c in m.when.iter().filter(|c| !c.reading.holds) {
            condition(ui, i18n, c);
        }
    }
}

/// H3: the movements the country's open entries push, each with the entries behind it.
fn pressure(ui: &mut Ui, i18n: &I18n, h: &HistoryView) {
    let own: Vec<_> = h.sources.iter().filter(|s| s.tag == h.tag).collect();
    if h.pressure.is_empty() && own.is_empty() {
        return;
    }
    bf_ui_kit::caption(ui, &i18n.tr("history-pressure"));
    for (key, f) in &h.pressure {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr(&format!("movement-{key}")),
            &i18n.tr_args("history-pressure-value", &[("share", arg(share(i18n, *f)))]),
        );
        let from: Vec<String> = own
            .iter()
            .filter(|s| s.add > 0.0 && s.movements.contains(key))
            .map(|s| entry_name(i18n, &s.entry))
            .collect();
        if !from.is_empty() {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args("history-from", &[("entries", arg(from.join(", ")))]),
            );
        }
    }
    if !h.pressure.is_empty() {
        bf_ui_kit::small(ui, &i18n.tr("history-pressure-margin"));
    }
    // The two parts of each push: the conditions and the window.
    for s in own {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "history-source",
                &[
                    ("entry", arg(entry_name(i18n, &s.entry))),
                    ("proximity", arg(share(i18n, s.proximity))),
                    ("window", arg(share(i18n, s.window))),
                ],
            ),
        );
    }
    bf_ui_kit::gap(ui, space::SM);
}

/// H5: the popular pressure of the war milestones on the AI, the player's pairs first, with the
/// entry and the milestone each comes from.
fn war_push(ui: &mut Ui, i18n: &I18n, h: &HistoryView) {
    if h.war_push.is_empty() {
        return;
    }
    bf_ui_kit::caption(ui, &i18n.tr("history-war-push"));
    for p in &h.war_push {
        let key = if p.by == h.tag {
            "history-war-push-own"
        } else if p.against == h.tag {
            "history-war-push-against-you"
        } else {
            "history-war-push-line"
        };
        name(
            ui,
            &i18n.tr_args(
                key,
                &[
                    ("by", arg(country_name(i18n, &p.by))),
                    ("against", arg(country_name(i18n, &p.against))),
                ],
            ),
        );
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("history-war-push-weight"),
            &i18n.tr_args("history-plus", &[("share", arg(share(i18n, p.share)))]),
        );
        push_sources(ui, i18n, h, p);
    }
    bf_ui_kit::gap(ui, space::SM);
}

/// The entries and milestones behind a popular pressure for war.
fn push_sources(ui: &mut Ui, i18n: &I18n, h: &HistoryView, p: &WarPush) {
    for s in h.sources.iter().filter(|s| s.tag == p.by && s.add > 0.0) {
        for (m, _) in s.wars.iter().filter(|(_, t)| *t == p.against) {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "history-from-milestone",
                    &[
                        ("entry", arg(entry_name(i18n, &s.entry))),
                        ("milestone", arg(milestone_name(i18n, m))),
                    ],
                ),
            );
        }
    }
}

/// A name or summary of the agendas' file in the interface's language.
pub(super) fn text_of(i18n: &I18n, t: &bf_sim::agendas::Text) -> String {
    match i18n.locale() {
        bf_i18n::Locale::En => t.en.clone(),
        _ => t.pt.clone(),
    }
}

/// What an agenda or a pressure adds to the AI's value of a war, with its sign.
pub(super) fn signed(i18n: &I18n, x: f64) -> String {
    i18n.tr_args(
        if x < 0.0 {
            "history-minus"
        } else {
            "history-plus"
        },
        &[("share", arg(share(i18n, x.abs())))],
    )
}

fn danger(ui: &mut Ui, text: &str) {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(sans(size::SMALL))
                .color(ink(ui).danger),
        )
        .wrap(),
    );
}

/// In the country panel of `tag`: its agenda and the wars its people demand, then what the others
/// have against it, with the way to the whole track. On the player's own panel, only what stands
/// against it. True when the way to the Agendas is clicked.
pub fn on_country(ui: &mut Ui, i18n: &I18n, h: &HistoryView, tag: &str) -> bool {
    let mine = tag == h.tag;
    let own: Vec<_> = h.agendas.iter().filter(|a| !mine && a.tag == tag).collect();
    let wants: Vec<_> = h
        .war_push
        .iter()
        .filter(|p| !mine && p.by == tag && p.share > 0.0)
        .collect();
    let agendas: Vec<_> = h.agendas_against(tag).collect();
    let pushes: Vec<_> = h.pushes_against(tag).collect();
    if own.is_empty() && wants.is_empty() && agendas.is_empty() && pushes.is_empty() {
        return false;
    }
    bf_ui_kit::divider(ui);
    if !own.is_empty() || !wants.is_empty() {
        bf_ui_kit::caption(ui, &i18n.tr("history-on-title"));
    }
    for a in own {
        name(ui, &text_of(i18n, &a.name));
        if !a.active {
            bf_ui_kit::small(ui, &i18n.tr("history-on-off"));
            continue;
        }
        let targets: Vec<String> = a
            .against
            .iter()
            .filter(|t| **t != h.tag)
            .map(|t| country_name(i18n, t))
            .collect();
        let weight = signed(i18n, f64::from(a.weight) / 1000.0);
        if a.against.contains(&h.tag) {
            let line = i18n.tr_args("history-on-you", &[("weight", arg(weight.clone()))]);
            if a.weight > 0 {
                danger(ui, &line);
            } else {
                bf_ui_kit::small(ui, &line);
            }
        }
        if !targets.is_empty() {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "history-on-targets",
                    &[
                        ("targets", arg(targets.join(", "))),
                        ("weight", arg(weight)),
                    ],
                ),
            );
        }
    }
    for p in wants {
        let weight = ("weight", arg(signed(i18n, p.share)));
        if p.against == h.tag {
            danger(ui, &i18n.tr_args("history-on-push-you", &[weight]));
        } else {
            let against = ("against", arg(country_name(i18n, &p.against)));
            bf_ui_kit::small(ui, &i18n.tr_args("history-on-push", &[against, weight]));
        }
        push_sources(ui, i18n, h, p);
    }
    if !agendas.is_empty() || !pushes.is_empty() {
        bf_ui_kit::caption(
            ui,
            &i18n.tr(if mine {
                "history-on-against-you"
            } else {
                "history-on-against"
            }),
        );
    }
    for a in agendas {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "history-on-agenda",
                &[
                    ("country", arg(country_name(i18n, &a.tag))),
                    ("name", arg(text_of(i18n, &a.name))),
                    ("weight", arg(signed(i18n, f64::from(a.weight) / 1000.0))),
                ],
            ),
        );
    }
    for p in pushes {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "history-on-pushed",
                &[
                    ("country", arg(country_name(i18n, &p.by))),
                    ("weight", arg(signed(i18n, p.share))),
                ],
            ),
        );
    }
    bf_ui_kit::small(ui, &i18n.tr("history-on-weight"));
    let b = bf_ui_kit::link(ui, &i18n.tr("history-on-open"));
    b.clicked() || keys::single(ui, "country.history", 'H', b.rect)
}

/// In the draft of a demand on `target`, under its name: the popular pressure for war
/// between it and the player, with where it comes from.
pub(super) fn on_demand(ui: &mut Ui, i18n: &I18n, h: &HistoryView, target: &str) {
    for p in h.war_push.iter().filter(|p| p.share > 0.0) {
        let key = if p.by == h.tag && p.against == target {
            "history-war-push-own"
        } else if p.by == target && p.against == h.tag {
            "history-on-push-you"
        } else {
            continue;
        };
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                key,
                &[
                    ("against", arg(country_name(i18n, &p.against))),
                    ("weight", arg(signed(i18n, p.share))),
                ],
            ),
        );
        push_sources(ui, i18n, h, p);
    }
}

/// H6: the agendas of the player's country and those aimed at it; the others folded.
fn agendas(ui: &mut Ui, i18n: &I18n, h: &HistoryView) {
    bf_ui_kit::caption(ui, &i18n.tr("history-agendas"));
    let (near, far): (Vec<_>, Vec<_>) = h
        .agendas
        .iter()
        .partition(|a| a.tag == h.tag || a.against.contains(&h.tag));
    for a in near {
        agenda(ui, i18n, h, a);
    }
    if !far.is_empty()
        && fold(
            ui,
            "agendas",
            &i18n.tr_args(
                "history-agendas-others",
                &[("n", arg(far.len().to_string()))],
            ),
        )
    {
        for a in far {
            agenda(ui, i18n, h, a);
        }
    }
    bf_ui_kit::gap(ui, space::SM);
}

fn agenda(ui: &mut Ui, i18n: &I18n, h: &HistoryView, a: &AgendaLine) {
    let text = |t: &bf_sim::agendas::Text| text_of(i18n, t);
    name(
        ui,
        &i18n.tr_args(
            "history-agenda-title",
            &[
                ("country", arg(country_name(i18n, &a.tag))),
                ("name", arg(text(&a.name))),
            ],
        ),
    );
    bf_ui_kit::small(ui, &text(&a.summary));
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("history-state"),
        &i18n.tr(if a.active {
            "history-agenda-on"
        } else {
            "history-agenda-off"
        }),
    );
    for c in a.conditions.iter().filter(|c| !c.reading.holds) {
        condition(ui, i18n, c);
    }
    let weight = pct_text(i18n, i18n.decimal(f64::from(a.weight.abs()) / 10.0, 0));
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("history-agenda-weight"),
        &i18n.tr_args(
            if a.weight < 0 {
                "history-minus"
            } else {
                "history-plus"
            },
            &[("share", arg(weight))],
        ),
    );
    if !a.against.is_empty() {
        let targets: Vec<String> = a.against.iter().map(|t| country_name(i18n, t)).collect();
        bf_ui_kit::stat_row(ui, &i18n.tr("history-agenda-targets"), &targets.join(", "));
    }
    if a.rearm {
        bf_ui_kit::small(ui, &i18n.tr("history-agenda-rearm"));
    }
    if a.tag == h.tag {
        bf_ui_kit::small(ui, &i18n.tr("history-agenda-own"));
    }
    bf_ui_kit::gap(ui, space::XS);
}

/// H7: the characters of the player's country; the others folded.
fn characters(ui: &mut Ui, i18n: &I18n, h: &HistoryView) {
    bf_ui_kit::caption(ui, &i18n.tr("history-characters"));
    let (own, others): (Vec<_>, Vec<_>) = h.characters.iter().partition(|c| c.tag == h.tag);
    for c in own {
        character(ui, i18n, h, c);
    }
    if !others.is_empty()
        && fold(
            ui,
            "characters",
            &i18n.tr_args(
                "history-characters-others",
                &[("n", arg(others.len().to_string()))],
            ),
        )
    {
        for c in others {
            character(ui, i18n, h, c);
        }
    }
    bf_ui_kit::gap(ui, space::SM);
}

/// One character: role, the day they appeared and died in the run, the head of government now,
/// the effect, and the item's reference.
fn character(ui: &mut Ui, i18n: &I18n, h: &HistoryView, c: &CharacterLine) {
    let year = |y: i32| arg(y.to_string());
    name(
        ui,
        &i18n.tr_args(
            "history-character-title",
            &[
                ("name", arg(c.name.clone())),
                ("country", arg(country_name(i18n, &c.tag))),
            ],
        ),
    )
    .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr_args(
        "history-character-source",
        &[("item", arg(c.wikidata.clone()))],
    )));
    bf_ui_kit::small(
        ui,
        &match &c.role {
            CharacterRole::Agitator(m) => i18n.tr_args(
                "history-character-agitator",
                &[("movement", arg(i18n.tr(&format!("movement-{m}"))))],
            ),
            CharacterRole::HeadOfGovernment => i18n.tr("history-character-head"),
            CharacterRole::GroupLeader(g) => i18n.tr_args(
                "history-character-group-leader",
                &[("group", arg(i18n.tr(&format!("ig-{g}"))))],
            ),
        },
    );
    let state = match (c.appeared, c.died) {
        (_, Some(d)) => {
            // Whole years from the birth to the day it died in the run.
            let age = c.born.map_or(0, |b| {
                d.0 - b.year - i32::from((d.1, d.2) < (b.month, b.day))
            });
            i18n.tr_args(
                "history-character-died",
                &[
                    ("date", arg(day(i18n, d))),
                    ("age", Arg::Num(f64::from(age))),
                    (
                        "reference",
                        arg(c
                            .died_ref
                            .map_or_else(|| "—".to_owned(), |d| date_short(i18n, d))),
                    ),
                ],
            )
        }
        (Some(d), None) if c.head => i18n.tr_args(
            "history-character-in-office",
            &[("date", arg(day(i18n, d)))],
        ),
        (Some(d), None) => {
            i18n.tr_args("history-character-appeared", &[("date", arg(day(i18n, d)))])
        }
        (None, None) if h.month.0 > c.window.1 => i18n.tr_args(
            "history-character-missed",
            &[("from", year(c.window.0)), ("to", year(c.window.1))],
        ),
        (None, None) => i18n.tr_args(
            "history-character-waiting",
            &[("from", year(c.window.0)), ("to", year(c.window.1))],
        ),
    };
    bf_ui_kit::small(ui, &state);
    // H7b: what it changes while it lives.
    bf_ui_kit::small(ui, &effect(i18n, c));
    if let Some(p) = c.push {
        let share = |v: i32| arg(crate::text::pct_read(i18n, f64::from(v) / 10.0));
        // The month's pressure is of the 1st and the characters come on the 8th.
        let new = c.appeared.is_some_and(|d| (d.0, d.1) == h.month);
        let line = if new {
            i18n.tr("history-character-push-next")
        } else if p.leader > 0 {
            i18n.tr_args(
                "history-character-push",
                &[
                    ("pressure", share(p.pressure)),
                    ("without", share(p.pressure - p.leader)),
                ],
            )
        } else {
            i18n.tr("history-character-push-none")
        };
        bf_ui_kit::small(ui, &line);
    }
    if let Some(o) = c.office {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "history-character-office-ref",
                &[("date", arg(date_short(i18n, o)))],
            ),
        );
    }
    bf_ui_kit::gap(ui, space::XS);
}

/// In the country panel of `tag`: who heads its government now (`characters`), with the date, the
/// one of history and the effect on hover. Nothing with the switch off, or for a country whose
/// head is not in the characters' file or died.
pub(super) fn head_of_government(ui: &mut Ui, i18n: &I18n, h: &HistoryView, tag: &str) {
    let mut all = h.characters.iter();
    let Some(c) = all.find(|c| c.tag == tag && c.head && c.alive()) else {
        return;
    };
    let mut tip = Vec::new();
    if let Some(d) = c.appeared {
        let date = ("date", arg(day(i18n, d)));
        tip.push(i18n.tr_args("history-character-in-office", &[date]));
    }
    if let Some(o) = c.office {
        let date = ("date", arg(date_short(i18n, o)));
        tip.push(i18n.tr_args("history-character-office-ref", &[date]));
    }
    tip.push(effect(i18n, c));
    ui.scope(|ui| bf_ui_kit::stat_row(ui, &i18n.tr("history-character-head"), &c.name))
        .response
        .on_hover_text(bf_ui_kit::tooltip_text(&tip.join("\n")));
}

/// H7b: what the character changes, by role: on while it lives, else what it would change.
fn effect(i18n: &I18n, c: &CharacterLine) -> String {
    let pct = |v: i64| {
        Arg::String(crate::text::pct_text(
            i18n,
            i18n.decimal(v as f64 / 10.0, 0),
        ))
    };
    let (key, args) = match &c.role {
        CharacterRole::Agitator(m) => (
            "history-character-effect-agitator",
            vec![
                ("movement", Arg::String(i18n.tr(&format!("movement-{m}")))),
                ("share", pct(i64::from(bf_sim::polity::AGITATOR_SHARE))),
            ],
        ),
        CharacterRole::GroupLeader(g) => (
            "history-character-effect-group",
            vec![
                ("group", Arg::String(i18n.tr(&format!("ig-{g}")))),
                (
                    "laws",
                    Arg::String(
                        c.laws
                            .iter()
                            .map(|l| i18n.tr(&format!("law-{l}")))
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
                ),
                ("share", pct(bf_sim::characters::GROUP_LEADER_STANCE)),
            ],
        ),
        CharacterRole::HeadOfGovernment => (
            "history-character-effect-head",
            vec![("share", pct(i64::from(bf_sim::characters::HEAD_LEGITIMACY)))],
        ),
    };
    let line = i18n.tr_args(key, &args);
    let when = match (c.alive(), c.died.is_some()) {
        (true, _) if !matches!(c.role, CharacterRole::HeadOfGovernment) || c.head => {
            "history-character-effect-on"
        }
        (_, true) => "history-character-effect-dead",
        _ => "history-character-effect-off",
    };
    i18n.tr_args(when, &[("effect", Arg::String(line))])
}
