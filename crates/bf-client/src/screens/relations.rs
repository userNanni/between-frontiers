//! The relations' measures in the country panel (switch `relations`, read only): the country's
//! power (the CINC and its six shares), rank, role, trend and threat, the territory it lost, and
//! its hostility with the player term by term — or, for the player's own country, the countries
//! most hostile to it.

use bf_i18n::{Arg, I18n};
use bf_sim::relations::{Pair, Role, Terms, Weights};
use bf_ui_kit::theme::sans;
use bf_ui_kit::tokens::{color, radius, size, space};
use egui::Ui;

use crate::sim::RelationsView;
use crate::text::country_name;
use crate::world::World;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

fn pm(i18n: &I18n, x: f64, decimals: usize) -> String {
    super::budget::pct(i18n, x / 10.0, decimals)
}

/// The terms of a pair, the weighted ones that count, the largest first: (key, points).
fn terms(t: &Terms, w: &Weights) -> Vec<(&'static str, i32)> {
    let mut out = vec![
        ("claim", t.claim * w.claim / 1000),
        ("territory", t.territory * w.territory / 1000),
        ("minority", t.minority * w.minority / 1000),
        ("regime", t.regime * w.regime / 1000),
        ("causes", t.causes * w.causes / 1000),
        ("arms_race", t.arms_race * w.arms_race / 1000),
        ("war", t.war * w.war / 1000),
        ("grievance", t.grievance * w.grievance / 1000),
        ("memory", t.memory * w.memory / 1000),
        ("pretext", t.pretext * w.pretext / 1000),
        ("agenda", t.agenda * w.agenda / 1000),
        ("rivalry", t.rivalry * w.rivalry / 1000),
        ("trade", -(t.trade * w.trade / 1000)),
        ("agreement", -(t.agreement * w.agreement / 1000)),
        ("common_enemy", -(t.common_enemy * w.common_enemy / 1000)),
        ("deterrence", -(t.deterrence * w.deterrence / 1000)),
    ];
    out.retain(|(_, v)| *v != 0);
    out.sort_by_key(|(_, v)| -v.abs());
    out
}

fn pair_line(i18n: &I18n, a: &str, b: &str, p: &Pair, w: &Weights) -> String {
    let parts: Vec<String> = terms(&p.terms, w)
        .into_iter()
        .map(|(k, v)| {
            i18n.tr_args(
                "relations-term",
                &[
                    ("term", arg(i18n.tr(&format!("relations-term-{k}")))),
                    ("points", arg(format!("{v:+}"))),
                ],
            )
        })
        .collect();
    i18n.tr_args(
        "relations-pair",
        &[
            ("a", arg(country_name(i18n, a))),
            ("b", arg(country_name(i18n, b))),
            ("hostility", arg(p.hostility.to_string())),
            ("terms", arg(parts.join(", "))),
        ],
    )
}

pub fn show(
    ui: &mut Ui,
    i18n: &I18n,
    world: &World,
    v: &RelationsView,
    tag: &str,
    player: Option<&str>,
) {
    let index = |t: &str| v.tags.iter().position(|x| x == t).map(|i| i as u16);
    let Some(c) = index(tag) else {
        return;
    };
    let Some(m) = v.measures.countries.iter().find(|m| m.country == c) else {
        return;
    };
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::heading(ui, &i18n.tr("relations-title"));
    let role = match m.role {
        Role::Leading => "relations-role-leading",
        Role::Great => "relations-role-great",
        Role::Rising => "relations-role-rising",
        Role::Declining => "relations-role-declining",
        Role::Small => "relations-role-small",
    };
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("relations-power"),
        &i18n.tr_args(
            "relations-power-value",
            &[
                ("cinc", arg(pm(i18n, f64::from(m.cinc), 1))),
                ("rank", arg(m.rank.to_string())),
            ],
        ),
    );
    bf_ui_kit::stat_row(ui, &i18n.tr("relations-role"), &i18n.tr(role));
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("relations-trend"),
        &if v.trend_known {
            let sign = if m.trend > 0 { "+" } else { "" };
            format!("{sign}{}", pm(i18n, f64::from(m.trend), 1))
        } else {
            i18n.tr("relations-trend-short")
        },
    );
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("relations-threat"),
        &pm(i18n, f64::from(m.threat), 0),
    );
    // The AI's military budget: its target, the threat or support behind it, what limits it.
    if let Some(p) = v.budget.iter().find(|p| p.country == c) {
        let own = player.and_then(index) == Some(c);
        budget_lines(ui, i18n, v, p, own);
    }
    // FN17: the January orders of ships and aircraft by the threat ratio.
    if let Some((full, cap)) = v.orders_rule
        && let Some(o) = v.orders.iter().find(|o| o.country == c)
    {
        orders_lines(ui, i18n, o, full, cap);
    }
    if m.lost_territory > 0 {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("relations-lost"),
            &pm(i18n, f64::from(m.lost_territory), 1),
        );
    }
    // FN18: the revisionist movement the lost territory feeds.
    if let Some(rv) = &v.revisionism
        && let Some(st) = rv.states.get(usize::from(c))
        && (m.lost_territory > 0 || st.support > 0)
    {
        revisionism_lines(ui, i18n, rv, st);
    }
    // IA15 and FN21: the AI's drive to rearm.
    if let Some(rule) = &v.drive_rule
        && let Some(d) = v.drive.iter().find(|d| d.country == c)
    {
        let own = player.and_then(index) == Some(c);
        drive_lines(ui, i18n, rule, d, own);
    }
    // The hostility with the player, or the most hostile to the player.
    if let Some(me) = player.and_then(index) {
        let me_tag = player.unwrap_or_default();
        if me != c {
            match v.measures.pair(me, c) {
                Some(p) => {
                    bf_ui_kit::small(ui, &pair_line(i18n, me_tag, tag, p, &v.weights));
                }
                None => {
                    bf_ui_kit::small(
                        ui,
                        &i18n.tr_args(
                            "relations-pair-none",
                            &[
                                ("a", arg(country_name(i18n, me_tag))),
                                ("b", arg(country_name(i18n, tag))),
                            ],
                        ),
                    );
                }
            }
        } else {
            let mut hostile: Vec<&Pair> = v
                .measures
                .pairs
                .iter()
                .filter(|p| (p.a == me || p.b == me) && p.hostility > 0)
                .collect();
            hostile.sort_by_key(|p| -p.hostility);
            if !hostile.is_empty() {
                bf_ui_kit::caption(ui, &i18n.tr("relations-most-hostile"));
            }
            for p in hostile.into_iter().take(5) {
                let other = if p.a == me { p.b } else { p.a };
                let other = v.tags.get(usize::from(other)).map_or("", String::as_str);
                bf_ui_kit::small(ui, &pair_line(i18n, me_tag, other, p, &v.weights));
            }
        }
    }
    casus_belli(ui, i18n, world, v, c, player.and_then(index));
    grievances(ui, i18n, v, c, player.and_then(index));
    memories(ui, i18n, v, c);
    // The six shares of the world, as bars.
    let max = m.shares.iter().copied().max().unwrap_or(1).max(1) as f32;
    const LABEL: f32 = 140.0;
    const VALUE: f32 = 48.0;
    let width = (ui.available_width() - LABEL - VALUE - 2.0 * space::XS).max(40.0);
    for (k, share) in bf_sim::relations::COMPONENTS.iter().zip(m.shares) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = space::XS;
            let (label, _) = ui.allocate_exact_size(egui::vec2(LABEL, 14.0), egui::Sense::hover());
            ui.painter().text(
                label.left_center(),
                egui::Align2::LEFT_CENTER,
                i18n.tr(&format!("relations-share-{k}")),
                sans(size::SMALL),
                color::TEXT_MUTED,
            );
            let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(rect, radius::XS, color::SURFACE_HOVER);
            let mut fill = rect;
            fill.set_width(rect.width() * share as f32 / max);
            ui.painter().rect_filled(fill, radius::XS, color::ACCENT);
            let (value, _) = ui.allocate_exact_size(egui::vec2(VALUE, 14.0), egui::Sense::hover());
            ui.painter().text(
                value.right_center(),
                egui::Align2::RIGHT_CENTER,
                pm(i18n, f64::from(share), 1),
                sans(size::SMALL),
                color::TEXT,
            );
        });
    }
}

/// H4: the others' grudge against the country shown, the player's casus belli against it (on
/// the player's own panel, against everyone) and the peace that keeps the AI's crises away.
fn casus_belli(
    ui: &mut Ui,
    i18n: &I18n,
    world: &World,
    v: &RelationsView,
    c: u16,
    me: Option<u16>,
) {
    let grudge = v.grudge.get(usize::from(c)).copied().unwrap_or(0);
    if grudge > 0 {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("relations-grudge"),
            &pm(i18n, f64::from(grudge), 0),
        );
    }
    let Some(me) = me else {
        return;
    };
    let own = me == c;
    let name = |i: u16| country_name(i18n, v.tags.get(usize::from(i)).map_or("", String::as_str));
    let mut causes = v.causes.iter().filter(|(to, _)| own || *to == c).peekable();
    if causes.peek().is_some() {
        bf_ui_kit::caption(
            ui,
            &i18n.tr(if own {
                "relations-casus-belli-own"
            } else {
                "relations-casus-belli"
            }),
        );
    }
    for (to, cause) in causes {
        let text = super::crisis::cause_text(i18n, world, cause);
        bf_ui_kit::small(
            ui,
            &if own {
                i18n.tr_args(
                    "relations-casus-belli-line",
                    &[("country", arg(name(*to))), ("cause", arg(text))],
                )
            } else {
                text
            },
        );
    }
    let mut peace = v.peace.iter().filter(|(to, _)| own || *to == c).peekable();
    if peace.peek().is_some() {
        bf_ui_kit::caption(ui, &i18n.tr("relations-peace"));
    }
    for (to, until) in peace {
        let country = ("country", arg(name(*to)));
        let line = match until {
            Some(m) => i18n.tr_args(
                "relations-peace-until",
                &[country, ("month", arg(super::history::month(i18n, *m)))],
            ),
            None => i18n.tr_args("relations-peace-in-force", &[country]),
        };
        bf_ui_kit::small(ui, &line);
    }
}

/// NB1: the grievances of the country shown, as a neutral harmed by a blockade or as the
/// blockader, the player's first; each 0 to 1000 ‰ (a whole grievance is a whole term of the
/// hostility).
fn grievances(ui: &mut Ui, i18n: &I18n, v: &RelationsView, c: u16, me: Option<u16>) {
    let mut lines: Vec<&bf_sim::war::grievance::Grievance> = v
        .grievances
        .iter()
        .filter(|g| g.value > 0 && (g.neutral == c || g.against == c))
        .collect();
    if lines.is_empty() {
        return;
    }
    lines.sort_by_key(|g| {
        let mine = me.is_some_and(|m| g.neutral == m || g.against == m);
        (!mine, std::cmp::Reverse(g.value))
    });
    let tag = |i: u16| v.tags.get(usize::from(i)).map_or("", String::as_str);
    bf_ui_kit::caption(ui, &i18n.tr("relations-grievances"));
    for g in lines.into_iter().take(5) {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "relations-grievance",
                &[
                    ("neutral", arg(country_name(i18n, tag(g.neutral)))),
                    ("against", arg(country_name(i18n, tag(g.against)))),
                    ("value", arg(g.value.to_string())),
                ],
            ),
        );
        // MF5b: the neutral's merchant ships the raider sinks this month.
        if let Some(&(_, t)) = v.sunk.iter().find(|(k, _)| *k == (g.neutral, g.against)) {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "relations-grievance-sunk",
                    &[
                        ("tonnes", arg(i18n.int(t as i64))),
                        (
                            "added",
                            arg(v
                                .sunk_per_kilotonne
                                .map_or(0, |k| (t * u64::from(k) / 1000).min(1000))
                                .to_string()),
                        ),
                    ],
                ),
            );
        }
    }
    if let Some(d) = v.grievance_decay {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "relations-grievance-note",
                &[("decay", arg(i18n.decimal(f64::from(d) / 10.0, 0)))],
            ),
        );
    }
    if let Some(k) = v.sunk_per_kilotonne {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "relations-grievance-sunk-note",
                &[("per", arg(k.to_string()))],
            ),
        );
    }
}

/// FN8: what the country shown remembers of its wars, against whom, the largest first: of its
/// dead and of its people under the enemy, each per mille of a whole memory.
fn memories(ui: &mut Ui, i18n: &I18n, v: &RelationsView, c: u16) {
    let mut lines: Vec<&bf_sim::war::memory::Memory> = v
        .memories
        .iter()
        .filter(|m| m.country == c && m.term() > 0)
        .collect();
    if lines.is_empty() {
        return;
    }
    lines.sort_by_key(|m| std::cmp::Reverse(m.term()));
    let tag = |i: u16| v.tags.get(usize::from(i)).map_or("", String::as_str);
    bf_ui_kit::caption(ui, &i18n.tr("relations-memory"));
    for m in lines.into_iter().take(5) {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "relations-memory-line",
                &[
                    ("against", arg(country_name(i18n, tag(m.against)))),
                    ("losses", arg((m.losses / 1000).to_string())),
                    ("occupation", arg((m.occupation / 1000).to_string())),
                ],
            ),
        );
    }
    bf_ui_kit::small(ui, &i18n.tr("relations-memory-note"));
}

/// FN18: the revisionist movement's support and pressure, the cause it grows on, and what
/// holds it back.
fn revisionism_lines(
    ui: &mut Ui,
    i18n: &I18n,
    rv: &crate::sim::Revisionism,
    st: &bf_sim::polity::MovementState,
) {
    use bf_sim::politics::Bound;
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("relations-revisionism"),
        &i18n.tr_args(
            "relations-revisionism-value",
            &[
                ("support", arg(pm(i18n, f64::from(st.support), 1))),
                ("pressure", arg(pm(i18n, f64::from(st.pressure), 1))),
            ],
        ),
    );
    let cause: Vec<String> = rv
        .cause
        .iter()
        .map(|(measure, bound)| {
            let (key, limit) = match *bound {
                Bound::AtLeast(t) => ("relations-cause-at-least", t),
                Bound::AtMost(t) => ("relations-cause-at-most", t),
            };
            i18n.tr_args(
                key,
                &[
                    ("measure", arg(lower_first(&i18n.tr(measure)))),
                    ("limit", arg(pm(i18n, f64::from(limit), 0))),
                ],
            )
        })
        .collect();
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "relations-revisionism-cause",
            &[("cause", arg(cause.join(&i18n.tr("relations-cause-and"))))],
        ),
    );
    if st.pressure > 0 {
        bf_ui_kit::small(ui, &i18n.tr("relations-revisionism-grows"));
    } else if let Some((measure, _)) = rv.cause.get(usize::from(st.weakest)) {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "relations-revisionism-held",
                &[("measure", arg(lower_first(&i18n.tr(measure))))],
            ),
        );
    }
}

/// A measure's name inside a sentence.
fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_lowercase().chain(c).collect())
        .unwrap_or_default()
}

/// IA15 and FN21: the drive to rearm the AI reads in January, what it moves, and the part the
/// revisionist movement adds.
fn drive_lines(
    ui: &mut Ui,
    i18n: &I18n,
    rule: &bf_sim::war::mobilise::MobiliseRule,
    d: &crate::sim::Drive,
    own: bool,
) {
    let p = |x: u32| pm(i18n, f64::from(x), 0);
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr(if own {
            "relations-drive-player"
        } else {
            "relations-drive"
        }),
        &pm(i18n, f64::from(d.total), 1),
    );
    if let Some(r) = d.revisionist {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "relations-drive-revisionism",
                &[("part", arg(pm(i18n, f64::from(r), 1)))],
            ),
        );
    }
    if d.at_war {
        bf_ui_kit::small(ui, &i18n.tr("relations-drive-war"));
    } else {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "relations-drive-rule",
                &[
                    ("up", arg(p(rule.law_up))),
                    ("down", arg(p(rule.law_down))),
                    ("research", arg(p(rule.research_up))),
                ],
            ),
        );
    }
}

/// FN17: the share of the year's room the AI turns into ships and aircraft in January, and the
/// threat ratio behind it.
fn orders_lines(ui: &mut Ui, i18n: &I18n, o: &crate::sim::OrdersShare, full: u32, cap: u32) {
    let p = |x: u32| pm(i18n, f64::from(x), 0);
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("relations-orders"),
        &pm(i18n, f64::from(o.share.share), 1),
    );
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "relations-orders-detail",
            &[
                (
                    "room",
                    arg(super::budget::pct(i18n, o.share.room * 100.0, 2)),
                ),
                ("cap", arg(p(cap))),
                ("ratio", arg(pm(i18n, f64::from(o.share.ratio), 0))),
                ("full", arg(p(full))),
            ],
        ),
    );
}

/// The AI's military budget of a country (switch `ai_budget`); for the player's own, what the AI
/// would fix in its place (its levers are the player's).
fn budget_lines(
    ui: &mut Ui,
    i18n: &I18n,
    v: &RelationsView,
    p: &bf_sim::war::budget::Plan,
    own: bool,
) {
    use bf_sim::war::budget::Bound;
    let pc = |x: laplace_schelling::Fixed| super::budget::pct(i18n, x.to_f64_lossy() * 100.0, 1);
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr(if own {
            "relations-budget-player"
        } else {
            "relations-budget"
        }),
        &i18n.tr_args("relations-budget-value", &[("target", arg(pc(p.target)))]),
    );
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "relations-budget-detail",
            &[("now", arg(pc(p.now))), ("floor", arg(pc(p.floor)))],
        ),
    );
    let cap = |x: u32| super::budget::pct(i18n, f64::from(x) / 10.0, 0);
    let why = match p.bound {
        Bound::Threat => i18n.tr_args(
            "relations-budget-why-threat",
            &[("cap", arg(cap(v.budget_rule.0)))],
        ),
        Bound::PeaceCeiling => i18n.tr_args(
            "relations-budget-why-peace-ceiling",
            &[("cap", arg(cap(v.budget_rule.0)))],
        ),
        Bound::NoForces => i18n.tr("relations-budget-why-no-forces"),
        Bound::Support => i18n.tr_args(
            "relations-budget-why-support",
            &[
                (
                    "support",
                    arg(pm(i18n, f64::from(p.support.unwrap_or(0)), 0)),
                ),
                ("cap", arg(cap(v.budget_rule.1))),
            ],
        ),
        Bound::WarCeiling => i18n.tr_args(
            "relations-budget-why-war-ceiling",
            &[("cap", arg(cap(v.budget_rule.1)))],
        ),
    };
    bf_ui_kit::small(ui, &why);
    if p.credit {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args("relations-budget-credit", &[("reach", arg(pc(p.reach)))]),
        );
    } else if p.pace {
        bf_ui_kit::small(ui, &i18n.tr("relations-budget-pace"));
    }
    if p.fund.extra > 0 {
        let extra = super::budget::pct(i18n, f64::from(p.fund.extra) / 10_000.0, 1);
        bf_ui_kit::small(
            ui,
            &i18n.tr_args("relations-budget-fund", &[("extra", arg(extra))]),
        );
    }
}
