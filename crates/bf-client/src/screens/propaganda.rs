//! Paid propaganda (MD4, `docs/politics.pt-BR.md`, "Mídia"), a line of the Budget below the
//! state's purchases: the historical rule (nothing paid beyond the state media the laws give) or
//! a share of GDP fixed by the government, from 0 to the ceiling. The money comes out of the
//! state's civilian purchases (the total spent stays the same; the military share does not
//! move), and buys part of the reach the state does not own, a stock that moves slowly toward
//! what the spending buys. Without the media's effects in the game the line says so and stays
//! off. `GameCommand::SetPropaganda`.

use bf_i18n::{Arg, I18n};
use bf_sim::delegation::Lever;
use bf_sim::game::GameCommand;
use bf_ui_kit::tokens::space;
use egui::Ui;

use super::gov_ui::{StepTips, control_row, stepper};
use super::government::TabContext;
use super::money_folder::{self, Act, Holder};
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
    crate::text::share_text(i18n, x, 0)
}

/// Fixes the spending, in millionths of GDP a year, or (`None`) puts it back at the rule's.
pub(super) fn set(cx: &mut TabContext<'_>, per_million_gdp: Option<u16>) {
    cx.commands.push(GameCommand::SetPropaganda {
        tag: cx.tag.to_owned(),
        per_million_gdp,
    });
    cx.drafts.touch(cx.snap.tick);
    cx.drafts.propaganda = Some(per_million_gdp);
}

/// The choice between the rule and a fixed value; what it was changed to.
fn choice(ui: &mut Ui, i18n: &I18n, v: &PropagandaView, now: Option<u16>) -> Option<Option<u16>> {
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
    (changed || typed).then(|| fixed.then_some(v.fixed.unwrap_or(START).min(v.ceiling)))
}

/// Whose the lever is, with the folders on; what it was changed to. Taken, it starts from nothing
/// paid, as the folder leaves it.
fn hands(ui: &mut Ui, i18n: &I18n, now: Option<u16>) -> Option<Option<u16>> {
    let (who, why) = if now.is_some() {
        (Holder::Player, "propaganda-note")
    } else {
        (Holder::Folder, "folder-propaganda-why")
    };
    let value = per_mille(i18n, f64::from(now.unwrap_or(0)));
    let (name, tip) = (i18n.tr("propaganda"), i18n.tr("folder-propaganda-tip"));
    let texts = (&*name, &*value, &*tip);
    match money_folder::head(ui, i18n, Lever::Propaganda, texts, who, &i18n.tr(why))? {
        Act::Take => Some(Some(0)),
        Act::GiveBack => Some(None),
    }
}

pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>, v: &PropagandaView) {
    let i18n = cx.i18n;
    bf_ui_kit::gap(ui, space::SM);
    // What the player set this tick wins over the view until the tick applies it.
    let now = cx.drafts.propaganda.unwrap_or(v.fixed);
    if !v.on {
        choice(ui, i18n, v, now);
        bf_ui_kit::lever_rule_line(ui, &i18n.tr("propaganda-off"), None);
        return;
    }
    let mut to = if super::treasury_folder::folder(cx).is_some() {
        hands(ui, i18n, now)
    } else {
        let to = choice(ui, i18n, v, now);
        bf_ui_kit::lever_rule_line(
            ui,
            &i18n.tr("propaganda-rule"),
            now.map(|_| i18n.tr("propaganda-note")).as_deref(),
        );
        to
    };
    if let Some(n) = to.unwrap_or(now) {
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
            to = Some(Some(next));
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
    if let Some(s) = to
        && s != now
    {
        set(cx, s);
    }
}
