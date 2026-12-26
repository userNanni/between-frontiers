//! Crisis and declaration (phase 5, slice B; `docs/war.pt-BR.md`, "Crise e declaração"), in the
//! journal: the decision to demand, drafted clause by clause with how the target will weigh it,
//! and each crisis with its deadline, what it takes, the expected answer term by term, who would
//! join (to come) and the player's choice: accept or refuse a demand made on it, declare war or
//! back down after a refusal. Demanding and declaring are rare decisions: two steps, and a
//! restore point before the command goes.

use std::collections::BTreeSet;

use bf_i18n::{Arg, I18n};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::war::Stage;
use bf_ui_kit::theme::sans;
use bf_ui_kit::tokens::{color, radius, size, space};
use bf_ui_kit::{Button, ButtonSize};
use egui::{RichText, Sense, Ui, vec2};
use laplace_schelling::Fixed;

use super::journal::Response;
use super::map_pick::{self, CountryFor, Purpose, Request};
use crate::crisis_view::{CauseLine, CrisisLine, DraftWeighing, Role};
use crate::keys;
use crate::text::country_name;
use crate::world::World;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// The demand being drafted.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DemandUi {
    /// The target the draft was made for: a new target starts a new draft.
    pub target: Option<String>,
    pub states: BTreeSet<String>,
    /// Absorb the whole country.
    pub union: bool,
    /// One payment, in thousandths of the target's GDP.
    pub payment: u16,
    /// A tribute a year, in thousandths of the target's GDP.
    pub tribute: u16,
    pub confirming: bool,
    /// The target found by name (keyboard), over the one selected on the map.
    pub chosen: Option<String>,
    pub find: super::country_find::FindUi,
    /// The target, or its states, asked for on the map.
    pub pick: Option<Request>,
}

/// The choice waiting for its second click in a crisis: accept/declare (`true`) or refuse/back
/// down (`false`).
#[derive(Clone, Debug, Default)]
pub struct CrisisUi {
    pub confirm: Option<(u32, bool)>,
}

const PAYMENT_STEP: i32 = 10;
const TRIBUTE_STEP: i32 = 5;
const MONEY_MAX: i32 = 1000;

fn pct(i18n: &I18n, per_mille: f64) -> String {
    crate::text::pct_text(i18n, i18n.decimal(per_mille / 10.0, 1))
}

/// The proposal the draft makes: what the target gives the player.
pub fn proposal(me: &str, target: &str, d: &DemandUi, target_gdp: f64) -> Proposal {
    let give = |kind| Clause {
        kind,
        giver: Side::Junior,
        receiver: Side::Senior,
        until: None,
        note: None,
    };
    let money = |per_mille: u16| Fixed::from_f64_lossy(target_gdp * f64::from(per_mille) / 1000.0);
    let mut clauses = Vec::new();
    if d.union {
        clauses.push(give(ClauseKind::Union));
    } else if !d.states.is_empty() {
        clauses.push(give(ClauseKind::CedeStates {
            states: d.states.iter().cloned().collect(),
        }));
    }
    if d.payment > 0 && target_gdp > 0.0 {
        clauses.push(give(ClauseKind::Payment {
            amount: money(d.payment),
        }));
    }
    if d.tribute > 0 && target_gdp > 0.0 {
        clauses.push(give(ClauseKind::Tribute {
            yearly: money(d.tribute),
        }));
    }
    Proposal {
        side_a: vec![me.to_owned()],
        side_b: vec![target.to_owned()],
        clauses,
        term_years: None,
        notice_years: 0,
    }
}

/// What a demand takes, in words: states, the whole country, money.
fn takes(i18n: &I18n, world: Option<&World>, l: &CrisisLine) -> String {
    let mut parts = Vec::new();
    if l.union {
        parts.push(i18n.tr_args(
            "crisis-takes-union",
            &[("country", arg(country_name(i18n, &l.target)))],
        ));
    }
    if !l.states.is_empty() {
        let names: Vec<String> = l
            .states
            .iter()
            .map(|k| {
                world
                    .and_then(|w| w.states.iter().find(|s| s.def.key == *k))
                    .map_or_else(|| k.clone(), |s| crate::text::state_name(i18n, &s.def))
            })
            .collect();
        parts.push(i18n.tr_args("crisis-takes-states", &[("list", arg(names.join(", ")))]));
    }
    if l.money > 0.0 {
        parts.push(i18n.tr_args(
            "crisis-takes-money",
            &[("money", arg(crate::text::money(i18n, l.money)))],
        ));
    }
    if parts.is_empty() {
        i18n.tr("crisis-takes-nothing")
    } else {
        parts.join(" · ")
    }
}

/// How the target weighs it, term by term (W3).
fn weighing(ui: &mut Ui, i18n: &I18n, l: &CrisisLine) {
    let w = &l.weighing;
    bf_ui_kit::caption(ui, &i18n.tr("crisis-weighing"));
    let ratio = |r: i64| format!("{}×", i18n.decimal(r as f64 / 1000.0, 1));
    // A target without soldiers: no ratio to read, only that.
    let force = if l.land_target <= 0 {
        i18n.tr("crisis-no-troops")
    } else {
        i18n.tr_args(
            "crisis-force-value",
            &[
                ("ratio", arg(ratio(w.ratio))),
                ("by", arg(i18n.int(l.land_by))),
                ("target", arg(i18n.int(l.land_target))),
            ],
        )
    };
    bf_ui_kit::stat_row(ui, &i18n.tr("crisis-force"), &force);
    // An annexation takes the whole country: the simulation counts it apart, as existential.
    let share = if l.union {
        i18n.tr("crisis-share-all")
    } else {
        pct(i18n, w.share as f64)
    };
    bf_ui_kit::stat_row(ui, &i18n.tr("crisis-share"), &share);
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("crisis-needed"),
        &w.needed
            .map_or_else(|| i18n.tr("crisis-needed-never"), ratio),
    );
    // N4 with N10: a one-sided secure arsenal weighs as force on the periphery, for either side.
    if w.nuclear != 0 {
        bf_ui_kit::stat_row(ui, &i18n.tr("crisis-nuclear-term"), &ratio(w.nuclear));
        bf_ui_kit::small(
            ui,
            &i18n.tr(if w.coerced {
                "crisis-coerced"
            } else {
                "crisis-deterred"
            }),
        );
    }
    let (key, c) = if w.yields {
        ("crisis-yields", color::POSITIVE)
    } else {
        ("crisis-refuses", color::DANGER)
    };
    ui.label(RichText::new(i18n.tr(key)).font(sans(size::SMALL)).color(c));
    bf_ui_kit::caption(ui, &i18n.tr("crisis-third-parties"));
    third_parties(ui, i18n, l);
}

/// A reachable force from which the screen says "more than" instead of the number (a target
/// without forces gives a ratio of a thousand).
const OVERWHELMING: u32 = 100_000;

/// IA13 and FN12: how the AI reads the crisis: the demander's reachable power with those who
/// would join each side, the marks at which it declares after a refusal and mobilizes while it
/// waits, and whether each party the AI plays stands mobilized.
fn reach(ui: &mut Ui, i18n: &I18n, l: &CrisisLine, r: &crate::crisis_view::Reach) {
    let x = |v: u32| format!("{}×", i18n.decimal(f64::from(v) / 1000.0, 2));
    bf_ui_kit::caption(ui, &i18n.tr("crisis-ai"));
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr_args(
            "crisis-ai-reach",
            &[
                ("by", arg(country_name(i18n, &l.by))),
                ("by_article", arg(crate::text::country_article(i18n, &l.by))),
                ("target", arg(country_name(i18n, &l.target))),
                (
                    "target_article",
                    arg(crate::text::country_article(i18n, &l.target)),
                ),
            ],
        ),
        // Without troops of its own and no one joining it, the target side weighs nothing.
        &if l.land_target <= 0 && r.ratio >= OVERWHELMING {
            i18n.tr("crisis-no-troops")
        } else if r.ratio >= OVERWHELMING {
            i18n.tr_args("crisis-ai-overwhelming", &[("x", arg(x(OVERWHELMING)))])
        } else {
            x(r.ratio)
        },
    );
    let marks = match r.mobilise {
        Some(m) => i18n.tr_args(
            "crisis-ai-marks-mobilise",
            &[("war", arg(x(r.war))), ("mobilise", arg(x(m)))],
        ),
        None => i18n.tr_args("crisis-ai-marks", &[("war", arg(x(r.war)))]),
    };
    ui.add(
        egui::Label::new(
            RichText::new(marks)
                .font(sans(size::SMALL))
                .color(color::TEXT_MUTED),
        )
        .wrap(),
    )
    .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("crisis-ai-tip")));
    // FN12: each party the AI plays, mobilized or not, and why.
    let Some(m) = r.mobilise else {
        return;
    };
    let near = r.ratio >= m;
    for (tag, ai, on) in [
        (&l.by, r.by_ai, r.by_mobilized),
        (&l.target, r.target_ai, r.target_mobilized),
    ] {
        if !ai {
            continue;
        }
        let key = match (on, near) {
            (true, true) => "crisis-ai-mobilized",
            (true, false) => "crisis-ai-mobilized-stands-down",
            (false, true) => "crisis-ai-will-mobilise",
            (false, false) => "crisis-ai-not-mobilized",
        };
        let tint = if on { color::DANGER } else { color::TEXT_MUTED };
        ui.add(
            egui::Label::new(
                RichText::new(i18n.tr_args(
                    key,
                    &[
                        ("country", arg(country_name(i18n, tag))),
                        ("article", arg(crate::text::country_article(i18n, tag))),
                        ("mobilise", arg(x(m))),
                    ],
                ))
                .font(sans(size::SMALL))
                .color(tint),
            )
            .wrap(),
        );
    }
}

/// The deadline as a bar.
fn deadline(ui: &mut Ui, i18n: &I18n, l: &CrisisLine) {
    let share = if l.deadline_weeks > 0 {
        f32::from(l.weeks_left) / f32::from(l.deadline_weeks)
    } else {
        0.0
    };
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(360.0), 6.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, radius::SM, color::SURFACE_SUNKEN);
    let mut done = r;
    done.set_width(r.width() * share.clamp(0.0, 1.0));
    p.rect_filled(done, radius::SM, color::DANGER);
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "crisis-deadline",
            &[
                ("left", arg(l.weeks_left.to_string())),
                ("count", Arg::Num(f64::from(l.weeks_left))),
            ],
        ),
    );
}

fn stage_key(l: &CrisisLine) -> &'static str {
    match (l.stage, l.role) {
        (Stage::Waiting, Role::Target) => "crisis-stage-answer",
        (Stage::Waiting, Role::Demander) => "crisis-stage-waiting",
        (Stage::Refused, Role::Demander) => "crisis-stage-decide",
        (Stage::Refused, Role::Target) => "crisis-stage-refused",
        (Stage::Accepted, _) => "crisis-stage-accepted",
    }
}

/// A crisis's line in the Agendas: who demands from whom, and where it stands.
pub fn list_label(i18n: &I18n, l: &CrisisLine) -> String {
    i18n.tr_args(
        "crisis-list",
        &[
            ("by", arg(country_name(i18n, &l.by))),
            ("by_article", arg(crate::text::country_article(i18n, &l.by))),
            ("target", arg(country_name(i18n, &l.target))),
            (
                "article",
                arg(crate::text::country_article(i18n, &l.target)),
            ),
            ("stage", arg(i18n.tr(stage_key(l)))),
        ],
    )
}

/// One crisis, with the player's choice when there is one.
pub fn show_crisis(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    l: &CrisisLine,
    st: &mut CrisisUi,
    out: &mut Response,
) {
    ui.spacing_mut().item_spacing.y = space::SM;
    bf_ui_kit::title(
        ui,
        &i18n.tr_args(
            "crisis-title",
            &[
                ("by", arg(country_name(i18n, &l.by))),
                ("by_article", arg(crate::text::country_article(i18n, &l.by))),
                ("target", arg(country_name(i18n, &l.target))),
                (
                    "article",
                    arg(crate::text::country_article(i18n, &l.target)),
                ),
            ],
        ),
    );
    bf_ui_kit::small(ui, &i18n.tr(stage_key(l)));
    if l.stage == Stage::Waiting {
        deadline(ui, i18n, l);
    }
    bf_ui_kit::body(ui, &takes(i18n, world, l));
    if !l.casus_belli {
        bf_ui_kit::small(ui, &i18n.tr("crisis-no-cause"));
    }
    bf_ui_kit::gap(ui, space::SM);
    weighing(ui, i18n, l);
    if let Some(r) = &l.reach {
        reach(ui, i18n, l, r);
    }
    if let Some(p) = &l.nuclear {
        super::nuclear::show(ui, i18n, p);
    }
    bf_ui_kit::gap(ui, space::SM);
    // The choice: the target answers while the deadline runs; the side that demanded decides
    // after a refusal.
    let choice = match (l.role, l.stage) {
        (Role::Target, Stage::Waiting) => Some((
            "crisis-accept",
            "crisis-refuse",
            "crisis-accept-confirm",
            "crisis-refuse-confirm",
        )),
        (Role::Demander, Stage::Refused) => Some((
            "crisis-declare",
            "crisis-back-down",
            "crisis-declare-confirm",
            "crisis-back-down-confirm",
        )),
        _ => None,
    };
    let Some((yes, no, yes_sure, no_sure)) = choice else {
        return;
    };
    // The nuclear ceiling blocks the declaration: only backing down is left.
    let blocked = l.role == Role::Demander && l.blocked;
    if blocked {
        ui.label(
            RichText::new(i18n.tr("crisis-declare-blocked"))
                .font(sans(size::SMALL))
                .color(color::DANGER),
        );
    }
    match st.confirm {
        Some((id, pick)) if id == l.id => {
            bf_ui_kit::small(ui, &i18n.tr(if pick { yes_sure } else { no_sure }));
            ui.horizontal(|ui| {
                let go = Button::danger(&i18n.tr("crisis-confirm"))
                    .size(ButtonSize::Medium)
                    .show(ui);
                if go.clicked() || keys::single(ui, "crisis.confirm", 'Y', go.rect) {
                    match l.role {
                        Role::Target => out.crisis_answer = Some((l.id, pick)),
                        Role::Demander => out.declare = Some((l.id, pick)),
                    }
                    st.confirm = None;
                }
                let back = Button::ghost(&i18n.tr("crisis-cancel"))
                    .size(ButtonSize::Medium)
                    .show(ui);
                if back.clicked() || keys::single(ui, "crisis.cancel", 'N', back.rect) {
                    st.confirm = None;
                }
            });
        }
        _ => {
            ui.horizontal(|ui| {
                let a = Button::secondary(&i18n.tr(yes))
                    .size(ButtonSize::Medium)
                    .enabled(!blocked)
                    .show(ui);
                if !blocked && (a.clicked() || keys::single(ui, "crisis.yes", 'A', a.rect)) {
                    st.confirm = Some((l.id, true));
                }
                let b = Button::secondary(&i18n.tr(no))
                    .size(ButtonSize::Medium)
                    .show(ui);
                if b.clicked() || keys::single(ui, "crisis.no", 'R', b.rect) {
                    st.confirm = Some((l.id, false));
                }
            });
        }
    }
}

/// The decision to demand, from the country selected on the map. Returns the draft to weigh.
#[allow(clippy::too_many_arguments)]
pub fn show_demand(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    me: &str,
    target: Option<&str>,
    weighed: Option<&DraftWeighing>,
    history: Option<&crate::history_view::HistoryView>,
    d: &mut DemandUi,
    out: &mut Response,
) -> Option<(String, Proposal)> {
    ui.spacing_mut().item_spacing.y = space::SM;
    bf_ui_kit::title(ui, &i18n.tr("crisis-demand-title"));
    let world = world?;
    // The target: found by name, or selected on the map; the search works from the keyboard.
    if let Some(tag) =
        super::country_find::show(ui, i18n, world, me, &mut d.find, "crisis.demand", 'C')
    {
        d.chosen = Some(tag);
    }
    // Written on `d` below, after a new target starts the draft again.
    let on_map = !d.confirming && map_pick::button(ui, i18n, "crisis.demand.country", "1");
    let chosen = d.chosen.clone();
    let Some(target) = chosen.as_deref().or(target) else {
        if on_map {
            d.pick = Some(Request::new(Purpose::Country(CountryFor::Demand)));
        }
        bf_ui_kit::muted(ui, &i18n.tr("crisis-demand-pick-target"));
        return None;
    };
    if d.target.as_deref() != Some(target) {
        *d = DemandUi {
            target: Some(target.to_owned()),
            chosen: d.chosen.take(),
            ..DemandUi::default()
        };
    }
    if on_map {
        d.pick = Some(Request::new(Purpose::Country(CountryFor::Demand)));
    }
    bf_ui_kit::heading(
        ui,
        &i18n.tr_args(
            "crisis-demand-of",
            &[
                ("country", arg(country_name(i18n, target))),
                ("article", arg(crate::text::country_article(i18n, target))),
            ],
        ),
    );
    // Before the clauses: it holds whatever is asked, and the list of states can be long.
    if let Some(h) = history {
        super::history::on_demand(ui, i18n, h, target);
    }
    let gdp = weighed
        .filter(|w| w.target == target)
        .map_or(0.0, |w| w.target_gdp);
    if !d.confirming {
        // What to ask: the whole country, or states of it; money.
        bf_ui_kit::caption(ui, &i18n.tr("crisis-demand-clauses"));
        let union = ui.checkbox(&mut d.union, i18n.tr("crisis-demand-union"));
        if keys::single(ui, "crisis.demand.union", 'U', union.rect) {
            d.union = !d.union;
            d.states.clear();
        } else if union.changed() {
            d.states.clear();
        }
        if !d.union {
            let of_target = world.states_of(target);
            let states: Vec<(String, String)> = of_target
                .iter()
                .map(|s| (s.def.key.clone(), crate::text::state_name(i18n, &s.def)))
                .collect();
            bf_ui_kit::small(ui, &i18n.tr("crisis-demand-states"));
            if map_pick::button(ui, i18n, "crisis.demand.states", "2") {
                d.pick = Some(Request::states(
                    Purpose::DemandStates(target.to_owned()),
                    of_target
                        .iter()
                        .filter(|s| d.states.contains(&s.def.key))
                        .map(|s| s.def.id),
                ));
            }
            egui::ScrollArea::vertical()
                .id_salt("crisis-demand-states")
                .max_height(140.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (k, (key, name)) in states.iter().enumerate() {
                            let mut on = d.states.contains(key);
                            let b = ui.checkbox(&mut on, name);
                            if keys::item(
                                ui,
                                'S',
                                format!("crisis.demand.state.{key}"),
                                &(k + 1).to_string(),
                                b.rect,
                            ) {
                                on = !on;
                            }
                            if b.changed() || on != d.states.contains(key) {
                                if on {
                                    d.states.insert(key.clone());
                                } else {
                                    d.states.remove(key);
                                }
                            }
                        }
                    });
                });
        }
        for (label, value, step, id) in [
            (
                "crisis-demand-payment",
                &mut d.payment,
                PAYMENT_STEP,
                "crisis.demand.payment",
            ),
            (
                "crisis-demand-tribute",
                &mut d.tribute,
                TRIBUTE_STEP,
                "crisis.demand.tribute",
            ),
        ] {
            let now = *value;
            let s = super::gov_ui::control_row(ui, &i18n.tr(label), |ui| {
                super::gov_ui::stepper_typed(
                    ui,
                    &pct(i18n, f64::from(now)),
                    super::gov_ui::STEP_VALUE_W,
                    &i18n.tr("crisis-demand-of-gdp"),
                    now > 0 && gdp > 0.0,
                    i32::from(now) < MONEY_MAX && gdp > 0.0,
                    super::gov_ui::StepTips {
                        family: 'M',
                        id,
                        row: usize::from(label == "crisis-demand-tribute"),
                    },
                    super::gov_ui::typed_pct(
                        i18n,
                        f64::from(now) / 10.0,
                        0.0,
                        f64::from(MONEY_MAX) / 10.0,
                        1,
                    ),
                )
            });
            if gdp > 0.0
                && let Some(to) =
                    super::gov_ui::step_to(s, i32::from(now), step, 10.0, 0, MONEY_MAX)
            {
                *value = to as u16;
            }
        }
    }
    let p = proposal(me, target, d, gdp);
    let empty = p.clauses.is_empty();
    if let Some(w) = weighed.filter(|w| w.target == target && w.demand == p) {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "crisis-demand-deadline",
                &[("weeks", arg(w.line.deadline_weeks.to_string()))],
            ),
        );
        casus_belli(ui, i18n, world, w);
        if !empty {
            weighing(ui, i18n, &w.line);
        }
        if let Some(b) = w.blocked {
            ui.label(
                RichText::new(i18n.tr(b))
                    .font(sans(size::SMALL))
                    .color(color::DANGER),
            );
            return Some((target.to_owned(), p));
        }
    }
    bf_ui_kit::gap(ui, space::SM);
    if !d.confirming {
        let next = Button::secondary(&i18n.tr("crisis-demand-review"))
            .size(ButtonSize::Medium)
            .enabled(!empty)
            .show(ui);
        if !empty && (next.clicked() || keys::single(ui, "crisis.demand.review", 'R', next.rect)) {
            d.confirming = true;
        }
    } else {
        bf_ui_kit::body(
            ui,
            &i18n.tr_args(
                "crisis-demand-confirm",
                &[("country", arg(country_name(i18n, target)))],
            ),
        );
        bf_ui_kit::small(ui, &i18n.tr("crisis-demand-final"));
        ui.horizontal(|ui| {
            let go = Button::danger(&i18n.tr("crisis-demand-send"))
                .size(ButtonSize::Medium)
                .show(ui);
            if go.clicked() || keys::single(ui, "crisis.demand.send", 'Y', go.rect) {
                out.crisis_demand = Some((target.to_owned(), p.clone()));
                d.confirming = false;
            }
            let back = Button::ghost(&i18n.tr("crisis-cancel"))
                .size(ButtonSize::Medium)
                .show(ui);
            if back.clicked() || keys::single(ui, "crisis.demand.back", 'N', back.rect) {
                d.confirming = false;
            }
        });
    }
    Some((target.to_owned(), p))
}

/// One casus belli by name with its deadline: "Reivindicação: Pomerânia · até o fim de 1934".
pub(super) fn cause_text(i18n: &I18n, world: &World, c: &CauseLine) -> String {
    let (what, until) = match c {
        CauseLine::Breach => return i18n.tr("cause-breach"),
        CauseLine::Claim { until, states } => (
            if states.is_empty() {
                i18n.tr("cause-claim")
            } else {
                let states: Vec<String> = states
                    .iter()
                    .map(|&s| super::war::state_name(i18n, Some(world), s))
                    .collect();
                i18n.tr_args("cause-claim-states", &[("states", arg(states.join(", ")))])
            },
            until.map(|y| i18n.tr_args("cause-until-year", &[("year", arg(y.to_string()))])),
        ),
        CauseLine::Milestone {
            entry,
            milestone,
            closes,
        } => (
            i18n.tr_args(
                "cause-milestone",
                &[
                    (
                        "milestone",
                        arg(i18n.tr(&format!("history-milestone-{milestone}"))),
                    ),
                    ("entry", arg(i18n.tr(&format!("history-entry-{entry}")))),
                ],
            ),
            Some(i18n.tr_args(
                "cause-until-month",
                &[("month", arg(super::history::month(i18n, *closes)))],
            )),
        ),
    };
    match until {
        Some(until) => format!("{what} · {until}"),
        None => what,
    }
}

/// H4: the player's casus belli against the target and where it comes from, or what a demand
/// without one costs, with the grudge the others already hold.
fn casus_belli(ui: &mut Ui, i18n: &I18n, world: &World, w: &DraftWeighing) {
    use bf_sim::war::casus_belli::Source;
    match w.source {
        Some(s) => bf_ui_kit::small(
            ui,
            &i18n.tr(match s {
                Source::Cause => "crisis-cause-breach",
                Source::Claim => "crisis-cause-claim",
                Source::Entry => "crisis-cause-entry",
            }),
        ),
        None => bf_ui_kit::small(ui, &i18n.tr("crisis-no-cause")),
    };
    // The sentence above says all there is of a breach.
    for c in w.causes.iter().filter(|c| **c != CauseLine::Breach) {
        bf_ui_kit::small(ui, &cause_text(i18n, world, c));
    }
    if let Some((reputation, grudge, now)) = w.cost {
        if w.source.is_none() {
            ui.label(
                RichText::new(i18n.tr_args(
                    "crisis-no-cause-cost",
                    &[
                        ("reputation", arg(pct(i18n, f64::from(reputation)))),
                        ("grudge", arg(pct(i18n, f64::from(grudge)))),
                    ],
                ))
                .font(sans(size::SMALL))
                .color(color::DANGER),
            );
        }
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "crisis-grudge-now",
                &[("grudge", arg(pct(i18n, f64::from(now))))],
            ),
        );
    }
}

/// An agreement by its name and year; the bond of a subject (year 0) by its name alone.
fn agreement_text(i18n: &I18n, key: &str, signed: i32) -> String {
    let name = super::ledger::treaty_name(i18n, key);
    if signed == 0 {
        return name;
    }
    i18n.tr_args(
        "crisis-agreement",
        &[("name", arg(name)), ("year", arg(signed.to_string()))],
    )
}

/// Who would join at the declaration, by which agreement, and the non-aggression broken (W4).
fn third_parties(ui: &mut Ui, i18n: &I18n, l: &CrisisLine) {
    use bf_sim::treaty::DutyKind;
    let Some(joiners) = &l.joiners else {
        bf_ui_kit::small(ui, &i18n.tr("crisis-third-parties-off"));
        return;
    };
    if joiners.is_empty() {
        bf_ui_kit::small(ui, &i18n.tr("crisis-third-parties-none"));
        return;
    }
    for j in joiners {
        let agreement = agreement_text(i18n, &j.agreement, j.signed);
        let kind = match j.kind {
            DutyKind::JoinDefender => "crisis-duty-defend",
            DutyKind::JoinAttacker => "crisis-duty-attack",
            DutyKind::StayOut => "crisis-duty-neutral",
            DutyKind::NotAttack => "crisis-duty-not-attack",
        };
        let mut text = i18n.tr_args(
            kind,
            &[
                ("party", arg(country_name(i18n, &j.party))),
                ("partner", arg(country_name(i18n, &j.partner))),
                (
                    "article",
                    arg(crate::text::country_article(i18n, &j.partner)),
                ),
                ("agreement", arg(agreement)),
            ],
        );
        if j.suspended {
            text = format!("{text} · {}", i18n.tr("crisis-duty-suspended"));
        } else if j.barred {
            text = format!("{text} · {}", i18n.tr("crisis-duty-barred"));
        }
        // Breaking one's own non-aggression is a warning, not a line like the others.
        let c = if j.kind == DutyKind::NotAttack {
            color::DANGER
        } else {
            color::TEXT
        };
        ui.add(egui::Label::new(RichText::new(text).font(sans(size::SMALL)).color(c)).wrap());
    }
}

/// The choice a call waits for: honour (`true`) or not, at its second click.
#[derive(Clone, Debug, Default)]
pub struct CallUi {
    pub confirm: Option<(u32, bool)>,
}

/// A call on the player to honour an agreement: who calls, against whom, by which agreement,
/// the deadline, and the price of not honouring. Two steps and a restore point.
pub fn show_call(
    ui: &mut Ui,
    i18n: &I18n,
    c: &crate::crisis_view::CallLine,
    st: &mut CallUi,
    out: &mut Response,
) {
    ui.spacing_mut().item_spacing.y = space::SM;
    bf_ui_kit::title(ui, &call_label(i18n, c));
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "call-by",
            &[(
                "agreement",
                arg(agreement_text(i18n, &c.agreement, c.signed)),
            )],
        ),
    );
    let share = if c.call_weeks > 0 {
        f32::from(c.weeks_left) / f32::from(c.call_weeks)
    } else {
        0.0
    };
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(360.0), 6.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, radius::SM, color::SURFACE_SUNKEN);
    let mut done = r;
    done.set_width(r.width() * share.clamp(0.0, 1.0));
    p.rect_filled(done, radius::SM, color::DANGER);
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "call-deadline",
            &[
                ("left", arg(c.weeks_left.to_string())),
                ("count", Arg::Num(f64::from(c.weeks_left))),
            ],
        ),
    );
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("call-honour-means"),
        &i18n.tr("call-honour-what"),
    );
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("call-refuse-means"),
        &i18n.tr_args(
            "call-refuse-what",
            &[("price", arg(crate::text::money(i18n, c.price)))],
        ),
    );
    bf_ui_kit::gap(ui, space::SM);
    match st.confirm {
        Some((war, honour)) if war == c.war => {
            bf_ui_kit::small(
                ui,
                &i18n.tr(if honour {
                    "call-honour-confirm"
                } else {
                    "call-refuse-confirm"
                }),
            );
            ui.horizontal(|ui| {
                let go = Button::danger(&i18n.tr("crisis-confirm"))
                    .size(ButtonSize::Medium)
                    .show(ui);
                if go.clicked() || keys::single(ui, "call.confirm", 'Y', go.rect) {
                    out.call_answer = Some((c.war, honour));
                    st.confirm = None;
                }
                let back = Button::ghost(&i18n.tr("crisis-cancel"))
                    .size(ButtonSize::Medium)
                    .show(ui);
                if back.clicked() || keys::single(ui, "call.cancel", 'N', back.rect) {
                    st.confirm = None;
                }
            });
        }
        _ => {
            ui.horizontal(|ui| {
                let a = Button::secondary(&i18n.tr("call-honour"))
                    .size(ButtonSize::Medium)
                    .show(ui);
                if a.clicked() || keys::single(ui, "call.honour", 'H', a.rect) {
                    st.confirm = Some((c.war, true));
                }
                let b = Button::secondary(&i18n.tr("call-refuse"))
                    .size(ButtonSize::Medium)
                    .show(ui);
                if b.clicked() || keys::single(ui, "call.refuse", 'R', b.rect) {
                    st.confirm = Some((c.war, false));
                }
            });
        }
    }
}

/// A call's line in the Agendas: "{ally} calls: {enemy} attacked it".
pub fn call_label(i18n: &I18n, c: &crate::crisis_view::CallLine) -> String {
    i18n.tr_args(
        "call-title",
        &[
            ("ally", arg(country_name(i18n, &c.ally))),
            ("enemy", arg(country_name(i18n, &c.enemy))),
        ],
    )
}
