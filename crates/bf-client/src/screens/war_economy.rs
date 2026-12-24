//! The war economy (EG1, `docs/war.pt-BR.md`, "Economia de guerra"), a line of the Budget below
//! the propaganda: the historical rule (at war, the state turns civilian plants into military
//! ones when a military good is short, and they come back at peace) or a share of the civilian
//! sources' levels fixed by the government, at war or not. Below, by pair of buildings, the
//! levels at the source, those in conversion each way with the months left, and those converted
//! that go back at peace; and the retooling the treasury buys this week.
//! `GameCommand::SetWarEconomy`.

use bf_i18n::{Arg, I18n};
use bf_sim::game::GameCommand;
use bf_ui_kit::theme::sans;
use bf_ui_kit::tokens::{size, space};
use bf_ui_kit::{figure, ink};
use egui::{RichText, Ui};

use super::gov_ui::{StepTips, control_row, step_to, stepper_typed, typed_pct};
use super::government::TabContext;
use crate::keys;
use crate::war_economy_view::{PairRow, WarEconomyView};

/// The step, per mille of the sources' levels: 5 %.
const STEP: i32 = 50;
/// A newly fixed share starts at the rule's ceiling, or here without one: 30 %.
const START: u16 = 300;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

fn pct(i18n: &I18n, x: f64) -> String {
    crate::text::share_text(i18n, x, 0)
}

/// "4 meses" or "2 a 5 meses".
fn months(i18n: &I18n, m: Option<(u16, u16)>) -> String {
    match m {
        None => String::new(),
        Some((lo, hi)) if lo == hi => {
            i18n.tr_args("war-economy-months", &[("n", Arg::Num(f64::from(lo)))])
        }
        Some((lo, hi)) => i18n.tr_args(
            "war-economy-months-span",
            &[
                ("lo", Arg::Num(f64::from(lo))),
                ("hi", Arg::Num(f64::from(hi))),
            ],
        ),
    }
}

pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>, v: &WarEconomyView) {
    let i18n = cx.i18n;
    bf_ui_kit::gap(ui, space::SM);
    // What the player set this tick wins over the view until the tick applies it.
    let now = cx.drafts.war_economy.unwrap_or(v.fixed);
    let mut fixed = now.is_some();
    let (changed, rects) = bf_ui_kit::lever_header(
        ui,
        &i18n.tr("war-economy"),
        &mut fixed,
        &i18n.tr("lever-rule"),
        &i18n.tr("lever-fixed"),
    );
    let mut typed = false;
    for (r, (key, on)) in rects.into_iter().zip([("rule", false), ("fixed", true)]) {
        if keys::item(ui, 'F', format!("gov.lever.war_economy.{key}"), key, r) && fixed != on {
            fixed = on;
            typed = true;
        }
    }
    let mut set: Option<Option<u16>> = None;
    if changed || typed {
        let start = v
            .fixed
            .unwrap_or(((v.ceiling * 1000.0).round() as u16).clamp(1, 1000));
        set = Some(fixed.then_some(if v.ceiling > 0.0 { start } else { START }));
    }
    bf_ui_kit::lever_rule_line(
        ui,
        &i18n.tr_args(
            "war-economy-rule",
            &[
                ("short", arg(pct(i18n, v.short))),
                ("pace", arg(pct(i18n, v.per_month))),
                ("ceiling", arg(pct(i18n, v.ceiling))),
                ("months", Arg::Num(f64::from(v.months))),
                ("calm", Arg::Num(f64::from(v.calm_months))),
            ],
        ),
        now.map(|_| i18n.tr("war-economy-note")).as_deref(),
    );
    if let Some(n) = set.unwrap_or(now) {
        let tip = i18n.tr("war-economy-limits");
        let out = control_row(ui, &i18n.tr("war-economy-fixed"), |ui| {
            stepper_typed(
                ui,
                &pct(i18n, f64::from(n) / 1000.0),
                super::gov_ui::STEP_VALUE_W,
                &tip,
                n > 0,
                n < 1000,
                StepTips {
                    family: 'F',
                    id: "gov.lever.war_economy",
                    row: 8,
                },
                typed_pct(i18n, f64::from(n) / 10.0, 0.0, 100.0, 0),
            )
        });
        if let Some(to) = step_to(out, i32::from(n), STEP, 10.0, 0, 1000) {
            set = Some(Some(to as u16));
        }
    }
    // Where the country stands: at war, or the months of calm before the way back.
    let state = if v.at_war {
        i18n.tr("war-economy-at-war")
    } else if v.converted() > 0 && now.is_none() {
        i18n.tr_args(
            "war-economy-calm",
            &[
                ("n", Arg::Num(f64::from(v.calm.min(v.calm_months)))),
                ("of", Arg::Num(f64::from(v.calm_months))),
            ],
        )
    } else {
        i18n.tr("war-economy-at-peace")
    };
    bf_ui_kit::small(ui, &state);
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "war-economy-totals",
            &[
                ("going", arg(i18n.int(v.going()))),
                ("back", arg(i18n.int(v.back()))),
                ("converted", arg(i18n.int(v.converted()))),
            ],
        ),
    );
    if v.retool > 0.0 {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "war-economy-retool",
                &[("money", arg(crate::text::money(i18n, v.retool)))],
            ),
        );
    }
    if !v.pairs.is_empty() {
        pairs(ui, i18n, &v.pairs);
    }
    if let Some(s) = set
        && s != now
    {
        cx.commands.push(GameCommand::SetWarEconomy {
            tag: cx.tag.to_owned(),
            share: s,
        });
        cx.drafts.touch(cx.snap.tick);
        cx.drafts.war_economy = Some(s);
    }
}

/// The pairs, a table: over each line of levels (at the source, on the way there and back with
/// the time left, converted) the source and the military plant, whose names run too long for a
/// column.
fn pairs(ui: &mut Ui, i18n: &I18n, rows: &[PairRow]) {
    let text = |ui: &mut Ui, text: String, tint| {
        ui.add(egui::Label::new(RichText::new(text).font(sans(size::SMALL)).color(tint)).wrap());
    };
    bf_ui_kit::caption(ui, &i18n.tr("war-economy-pairs"));
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(space::SM, 0.0);
        bf_ui_kit::columns(ui, 4, |cols| {
            for (ui, key) in cols.iter_mut().zip([
                "war-economy-sources",
                "war-economy-going",
                "war-economy-back",
                "war-economy-converted",
            ]) {
                let muted = ink(ui).text_muted;
                text(ui, i18n.tr(key), muted);
            }
        });
        for p in rows {
            bf_ui_kit::divider(ui);
            let muted = ink(ui).text_muted;
            text(
                ui,
                i18n.tr_args(
                    "war-economy-pair",
                    &[
                        ("from", arg(i18n.tr(&format!("building-{}", p.from)))),
                        ("to", arg(i18n.tr(&format!("building-{}", p.to)))),
                    ],
                ),
                muted,
            );
            bf_ui_kit::columns(ui, 4, |cols| {
                for (ui, (n, left)) in cols.iter_mut().zip([
                    (p.sources, None),
                    (p.going, p.going_months),
                    (p.back, p.back_months),
                    (p.converted, None),
                ]) {
                    let value = if n > 0 { i18n.int(n) } else { "—".into() };
                    ui.label(
                        RichText::new(value)
                            .font(figure(ui, sans(size::SMALL)))
                            .color(ink(ui).text),
                    );
                    if n > 0 && left.is_some() {
                        let muted = ink(ui).text_muted;
                        text(ui, months(i18n, left), muted);
                    }
                }
            });
        }
    });
    bf_ui_kit::small(ui, &i18n.tr("war-economy-pairs-note"));
}
