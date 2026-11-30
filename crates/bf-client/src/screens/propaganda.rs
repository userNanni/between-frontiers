//! Paid propaganda (MD4, `docs/politics.pt-BR.md`, "Mídia"), a line of the Budget below the
//! state's purchases: the historical rule (nothing paid beyond the state media the laws give) or
//! a share of GDP fixed by the government, from 0 to the ceiling. The money comes out of the
//! state's civilian purchases (the total spent stays the same; the military share does not
//! move), and buys part of the reach the state does not own, a stock that moves slowly toward
//! what the spending buys. Without the media's effects in the game the line says so and stays
//! off. `GameCommand::SetPropaganda`.

use bf_i18n::{Arg, I18n};
use bf_sim::game::GameCommand;
use bf_ui_kit::tokens::space;
use egui::Ui;

use super::gov_ui::{StepTips, control_row, stepper};
use super::government::TabContext;
use crate::keys;
use crate::propaganda_view::PropagandaView;

/// The step, millionths of GDP a year: half a thousandth.
const STEP: i32 = 500;
/// A newly fixed value starts here: one thousandth of GDP a year.
const START: u16 = 1_000;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// Millionths of GDP as thousandths, one decimal: "3,0 ‰".
fn per_mille(i18n: &I18n, millionths: f64) -> String {
    i18n.tr_args(
        "propaganda-per-mille",
        &[("v", arg(i18n.decimal(millionths / 1000.0, 1)))],
    )
}

fn pct(i18n: &I18n, x: f64) -> String {
    crate::text::pct_text(i18n, i18n.decimal(x * 100.0, 0))
}

pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>, v: &PropagandaView) {
    let i18n = cx.i18n;
    bf_ui_kit::gap(ui, space::SM);
    // What the player set this tick wins over the view until the tick applies it.
    let now = cx.drafts.propaganda.unwrap_or(v.fixed);
    let mut fixed = now.is_some();
    let (changed, rects) = ui
        .add_enabled_ui(v.on, |ui| {
            bf_ui_kit::lever_header(
                ui,
                &i18n.tr("propaganda"),
                &mut fixed,
                &i18n.tr("lever-rule"),
                &i18n.tr("lever-fixed"),
            )
        })
        .inner;
    let mut typed = false;
    if v.on {
        for (r, (key, on)) in rects.into_iter().zip([("rule", false), ("fixed", true)]) {
            if keys::item(ui, 'F', format!("gov.lever.propaganda.{key}"), key, r) && fixed != on {
                fixed = on;
                typed = true;
            }
        }
    }
    let mut set: Option<Option<u16>> = None;
    if changed || typed {
        set = Some(fixed.then_some(v.fixed.unwrap_or(START).min(v.ceiling)));
    }
    if !v.on {
        bf_ui_kit::lever_rule_line(ui, &i18n.tr("propaganda-off"), None);
        return;
    }
    bf_ui_kit::lever_rule_line(
        ui,
        &i18n.tr("propaganda-rule"),
        now.map(|_| i18n.tr("propaganda-note")).as_deref(),
    );
    if let Some(n) = set.unwrap_or(now) {
        let tip = i18n.tr_args(
            "propaganda-limits",
            &[
                ("ceiling", arg(per_mille(i18n, f64::from(v.ceiling)))),
                ("full", arg(per_mille(i18n, v.full_cost * 1_000_000.0))),
            ],
        );
        let d = control_row(ui, &i18n.tr("propaganda-fixed"), |ui| {
            stepper(
                ui,
                &per_mille(i18n, f64::from(n)),
                &tip,
                n > 0,
                n < v.ceiling,
                StepTips {
                    family: 'F',
                    id: "gov.lever.propaganda",
                    row: 7,
                },
            )
        });
        if d != 0 {
            let next = (i32::from(n) + d * STEP).clamp(0, i32::from(v.ceiling)) as u16;
            set = Some(Some(next));
        }
    }
    // The week: what it spent, out of the civilian purchases; what was missing; the stock.
    if let (Some(spent), Some(want)) = (v.spent, v.want) {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "propaganda-week",
                &[("spent", arg(crate::text::money(i18n, spent)))],
            ),
        );
        if want - spent >= 0.5 {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "propaganda-short",
                    &[("short", arg(crate::text::money(i18n, want - spent)))],
                ),
            );
        }
    }
    if now.is_some() || v.paid > 0.0 {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args("propaganda-bought", &[("share", arg(pct(i18n, v.paid)))]),
        );
    }
    if let Some(s) = set
        && s != now
    {
        cx.commands.push(GameCommand::SetPropaganda {
            tag: cx.tag.to_owned(),
            per_million_gdp: s,
        });
        cx.drafts.touch(cx.snap.tick);
        cx.drafts.propaganda = Some(s);
    }
}
