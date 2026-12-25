//! The budget levers in the budget tab (`docs/state.pt-BR.md`, "Alavancas do orçamento e da
//! dívida"): the state payroll (D1), public pay (D2), the treasury's reserve and surplus (D4)
//! and the deficit cap (D5). Each one shows what the historical rule gives now and, fixed by the
//! government, a value between the simulation's floor and ceiling. Read from
//! `bf_sim::econ::levers::view` with the government's view, once a month. With the folders on
//! (`folder_delegation`), the choice between the rule and a fixed value is whose the lever is
//! (`treasury_folder`).

use bf_i18n::{Arg, I18n};
use bf_sim::delegation::Lever;
use bf_sim::econ::levers::{LeverLine, Levers, LeversView, PurchasesView, SurplusUse};
use bf_sim::game::GameCommand;
use bf_ui_kit::tokens::space;
use egui::Ui;

use super::gov_ui::{StepTips, control_row, stepper};
use super::government::TabContext;
use super::money_folder::{self, Act, Holder};
use super::treasury_folder::{self, Told};
use crate::keys::{self, Tip};

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// Steps of each stepper, in the lever's own unit.
const SERVANT_STEP: i32 = 1;
const CLERGY_STEP: i32 = 1;
const PAY_STEP: i32 = 25;
const RESERVE_STEP: i32 = 1;
const DEFICIT_STEP: i32 = 5;
const PURCHASES_STEP: i32 = 50;
pub(super) const MILITARY_STEP: i32 = 25;

/// The levers as fixed now, from the view: what the commands carry.
pub(super) fn levers_of(v: &LeversView, p: Option<&PurchasesView>) -> Levers {
    let u = |x: Option<f64>| x.map(|v| v.round() as u16);
    Levers {
        payroll: match (v.servants.fixed, v.clergy.fixed) {
            (Some(s), Some(c)) => Some([s.round() as u16, c.round() as u16]),
            _ => None,
        },
        public_pay: u(v.public_pay.fixed),
        reserve_weeks: u(v.reserve_weeks.fixed),
        surplus: v.surplus_fixed.then_some(v.surplus),
        deficit_cap: u(v.deficit_cap.fixed),
        purchases: p.and_then(|p| u(p.goods.fixed)),
        military: p.and_then(|p| u(p.military.fixed)),
        ..Levers::default()
    }
}

fn clamp(line: &LeverLine, v: i32) -> u16 {
    (v as f64).clamp(line.floor, line.ceiling).round() as u16
}

/// The rule's value, rounded into the lever's limits: where a newly fixed value starts.
pub(super) fn start(line: &LeverLine) -> u16 {
    clamp(line, line.rule.round() as i32)
}

/// One stepper row of a fixed lever; the new value when stepped.
#[allow(clippy::too_many_arguments)]
pub(super) fn step_row(
    ui: &mut Ui,
    i18n: &I18n,
    label: &str,
    line: &LeverLine,
    now: u16,
    shown: String,
    step: i32,
    tips: StepTips<'_>,
) -> Option<u16> {
    let tip = i18n.tr_args(
        "lever-limits",
        &[
            ("floor", arg(i18n.decimal(line.floor, 0))),
            ("ceiling", arg(i18n.decimal(line.ceiling, 0))),
        ],
    );
    let d = control_row(ui, label, |ui| {
        stepper(
            ui,
            &shown,
            &tip,
            f64::from(now) > line.floor,
            f64::from(now) < line.ceiling,
            tips,
        )
    });
    (d != 0).then(|| clamp(line, i32::from(now) + d * step))
}

/// Per thousand people, as the payroll is counted.
pub(super) fn per_mille_people(i18n: &I18n, v: f64) -> String {
    i18n.tr_args("lever-per-mille-people", &[("n", arg(i18n.decimal(v, 0)))])
}

/// Thousandths as a percentage.
pub(super) fn pct_of_milli(i18n: &I18n, v: f64) -> String {
    crate::text::pct_text(i18n, i18n.decimal(v / 10.0, 1))
}

/// What a fixed value does to the treasury in a week against the rule, when the simulation
/// prices it.
fn week_effect(ui: &mut Ui, i18n: &I18n, line: &LeverLine) {
    let Some(e) = line.week_effect.filter(|e| e.abs() >= 0.5) else {
        return;
    };
    let amount = if e > 0.0 {
        format!("+{}", crate::text::money(i18n, e))
    } else {
        super::budget::signed_money(i18n, e)
    };
    bf_ui_kit::small(
        ui,
        &i18n.tr_args("lever-week-effect", &[("amount", arg(amount))]),
    );
}

/// The head of a lever with its key tips; true when the choice changed.
fn head(ui: &mut Ui, i18n: &I18n, label_key: &str, fixed: &mut bool, id: &str) -> bool {
    let (changed, rects) = bf_ui_kit::lever_header(
        ui,
        &i18n.tr(label_key),
        fixed,
        &i18n.tr("lever-rule"),
        &i18n.tr("lever-fixed"),
    );
    let mut typed = false;
    for (r, (key, on)) in rects.into_iter().zip([("rule", false), ("fixed", true)]) {
        if keys::item(ui, 'F', format!("{id}.{key}"), key, r) && *fixed != on {
            *fixed = on;
            typed = true;
        }
    }
    changed || typed
}

/// How a lever opens: with the choice between the rule and a fixed value, or, with the folders on,
/// with whose it is. Whether it is the player's from now on.
fn open(
    ui: &mut Ui,
    i18n: &I18n,
    lever: Lever,
    (label, id): (&str, &str),
    (rule, note): (String, &str),
    own: bool,
    told: Option<Told>,
) -> bool {
    let Some(t) = told else {
        let mut fixed = own;
        head(ui, i18n, label, &mut fixed, id);
        let note = fixed.then(|| i18n.tr(note));
        bf_ui_kit::lever_rule_line(ui, &rule, note.as_deref());
        return fixed;
    };
    let who = if own { Holder::Player } else { Holder::Folder };
    let texts = (&*i18n.tr(label), &*t.value, &*t.tip);
    match money_folder::head(ui, i18n, lever, texts, who, &t.why) {
        Some(Act::Take) => true,
        Some(Act::GiveBack) => false,
        None => own,
    }
}

/// Fixes `lever` at the value it has, or puts it back at the rule's.
pub(super) fn put(
    l: &mut Levers,
    view: &LeversView,
    purchases: Option<&PurchasesView>,
    lever: Lever,
    fixed: bool,
) {
    match lever {
        Lever::Payroll => {
            l.payroll = fixed.then(|| [start(&view.servants), start(&view.clergy)]);
        }
        Lever::PublicPay => l.public_pay = fixed.then(|| start(&view.public_pay)),
        Lever::Treasury => {
            l.reserve_weeks = fixed.then(|| start(&view.reserve_weeks));
            l.surplus = fixed.then_some(view.surplus);
        }
        // The folder may have moved these two: taken, they stay where it left them.
        Lever::DeficitCap => {
            let now = l.deficit_cap.unwrap_or_else(|| start(&view.deficit_cap));
            l.deficit_cap = fixed.then_some(now);
        }
        Lever::Purchases => {
            if let Some(p) = purchases {
                let now = l.purchases.unwrap_or_else(|| start(&p.goods));
                l.purchases = fixed.then_some(now);
            }
        }
        _ => {}
    }
}

/// The commands that take the country `tag` from `before` to `l`.
fn commands(tag: &str, before: &Levers, l: &Levers) -> Vec<GameCommand> {
    let mut out = Vec::new();
    let tag = || tag.to_owned();
    if l.payroll != before.payroll {
        out.push(GameCommand::SetPayroll {
            tag: tag(),
            per_mille: l.payroll,
        });
    }
    if l.public_pay != before.public_pay {
        out.push(GameCommand::SetPublicPay {
            tag: tag(),
            per_mille: l.public_pay,
        });
    }
    if (l.reserve_weeks, l.surplus) != (before.reserve_weeks, before.surplus) {
        out.push(GameCommand::SetTreasury {
            tag: tag(),
            reserve_weeks: l.reserve_weeks,
            surplus: l.surplus,
        });
    }
    if l.deficit_cap != before.deficit_cap {
        out.push(GameCommand::SetDeficitCap {
            tag: tag(),
            per_mille_gdp: l.deficit_cap,
        });
    }
    if (l.purchases, l.military) != (before.purchases, before.military) {
        out.push(GameCommand::SetStatePurchases {
            tag: tag(),
            goods: l.purchases,
            military: l.military,
        });
    }
    out
}

/// Sends what changed from `before` to `l`, and, with the folders on, which levers changed hands:
/// the player's or not. The values of the cap and of the purchases do not tell whose they are.
pub(super) fn send(cx: &mut TabContext<'_>, before: &Levers, l: Levers, hands: &[(Lever, bool)]) {
    let mut out = commands(cx.tag, before, &l);
    let kept = |x: &&(Lever, bool)| matches!(x.0, Lever::DeficitCap | Lever::Purchases);
    for &(lever, own) in hands.iter().filter(kept) {
        let tag = cx.tag.to_owned();
        out.push(if own {
            GameCommand::TakeLever { tag, lever }
        } else {
            GameCommand::ReturnLever { tag, lever }
        });
    }
    if out.is_empty() {
        return;
    }
    cx.drafts.touch(cx.snap.tick);
    cx.drafts.levers = Some(l);
    for &(lever, own) in hands {
        match lever {
            Lever::DeficitCap => cx.drafts.cap_taken = Some(own),
            Lever::Purchases => cx.drafts.purchases_taken = Some(own),
            _ => {}
        }
    }
    cx.commands.extend(out);
}

pub fn show(
    ui: &mut Ui,
    cx: &mut TabContext<'_>,
    view: &LeversView,
    purchases: Option<&PurchasesView>,
    admin: Option<&crate::government::AdminLine>,
) {
    let i18n = cx.i18n;
    // What the player set this tick wins over the view until the tick applies it.
    let mut l = cx
        .drafts
        .levers
        .unwrap_or_else(|| levers_of(view, purchases));
    let before = l;
    let mut hands: Vec<(Lever, bool)> = Vec::new();
    let folder = treasury_folder::folder(cx).map(|(_, f)| f);
    // Whose a lever is, and what its head says with the folders on.
    let of = |cx: &TabContext<'_>, l: &Levers, lever: Lever, fixed: bool| {
        let own = folder.map_or(fixed, |f| treasury_folder::held(cx, f, l, lever));
        let told = folder.map(|f| treasury_folder::told(i18n, f, (view, purchases), l, lever, own));
        (own, told)
    };

    bf_ui_kit::heading(ui, &i18n.tr("lever-heading"));
    let basis = if folder.is_some() {
        "folder-treasury-basis"
    } else {
        "lever-basis"
    };
    bf_ui_kit::small(ui, &i18n.tr(basis));

    // D1, the state payroll: servants and clergy, fixed together.
    bf_ui_kit::gap(ui, space::SM);
    let lever = Lever::Payroll;
    let (own, told) = of(cx, &l, lever, l.payroll.is_some());
    let names = ("lever-payroll", "gov.lever.payroll");
    let rule = i18n.tr_args(
        "lever-payroll-rule",
        &[
            ("servants", arg(per_mille_people(i18n, view.servants.rule))),
            ("clergy", arg(per_mille_people(i18n, view.clergy.rule))),
        ],
    );
    let texts = (rule, "lever-payroll-note");
    let fixed = open(ui, i18n, lever, names, texts, own, told);
    if fixed != own {
        put(&mut l, view, purchases, lever, fixed);
        hands.push((lever, fixed));
    }
    if let Some([s, c]) = l.payroll {
        let mut p = [s, c];
        for (k, (line, now, key, step)) in [
            (&view.servants, s, "lever-servants", SERVANT_STEP),
            (&view.clergy, c, "lever-clergy", CLERGY_STEP),
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(v) = step_row(
                ui,
                i18n,
                &i18n.tr(key),
                line,
                now,
                i18n.decimal(f64::from(now), 0),
                step,
                StepTips {
                    family: 'F',
                    id: &format!("gov.lever.payroll.{k}"),
                    row: k,
                },
            ) {
                p[k] = v;
            }
        }
        l.payroll = Some(p);
        week_effect(ui, i18n, &view.servants);
        week_effect(ui, i18n, &view.clergy);
    }
    // O1: with the fiscal capacity on, servants short of the rule leave taxes uncollected.
    if let Some(u) = view.uncollected.filter(|u| *u > 0.0) {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "lever-uncollected",
                &[(
                    "share",
                    arg(crate::text::pct_text(i18n, i18n.decimal(u * 100.0, 1))),
                )],
            ),
        );
    }
    // The offices' computers: what a servant collects against one by hand, and the computers
    // the state bought.
    if let Some(a) = admin {
        let worth = i18n.decimal(a.worth, 1);
        let line = match &a.tech {
            Some(t) => i18n.tr_args(
                "lever-admin-worth",
                &[
                    ("worth", arg(worth)),
                    ("tech", arg(i18n.tr(&format!("tech-{t}")))),
                ],
            ),
            None => i18n.tr_args("lever-admin-worth-hand", &[("worth", arg(worth))]),
        };
        bf_ui_kit::small(ui, &line);
        if let Some((ordered, found)) = a.computers.filter(|(o, _)| *o > 0.0) {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "lever-admin-computers",
                    &[
                        ("found", arg(i18n.compact(found))),
                        ("ordered", arg(i18n.compact(ordered))),
                    ],
                ),
            );
        }
    }

    // D2, public pay.
    bf_ui_kit::gap(ui, space::SM);
    let lever = Lever::PublicPay;
    let (own, told) = of(cx, &l, lever, l.public_pay.is_some());
    let rule = i18n.tr_args(
        "lever-pay-rule",
        &[("share", arg(pct_of_milli(i18n, view.public_pay.rule)))],
    );
    let names = ("lever-pay", "gov.lever.pay");
    let fixed = open(ui, i18n, lever, names, (rule, "lever-pay-note"), own, told);
    if fixed != own {
        put(&mut l, view, purchases, lever, fixed);
        hands.push((lever, fixed));
    }
    if let Some(now) = l.public_pay
        && let Some(v) = step_row(
            ui,
            i18n,
            &i18n.tr("lever-pay-fixed"),
            &view.public_pay,
            now,
            pct_of_milli(i18n, f64::from(now)),
            PAY_STEP,
            StepTips {
                family: 'F',
                id: "gov.lever.pay",
                row: 2,
            },
        )
    {
        l.public_pay = Some(v);
    }
    if l.public_pay.is_some() {
        week_effect(ui, i18n, &view.public_pay);
    }

    // D4, the treasury: the reserve and what the surplus is for, fixed together.
    bf_ui_kit::gap(ui, space::SM);
    let lever = Lever::Treasury;
    let set = l.reserve_weeks.is_some() || l.surplus.is_some();
    let (own, told) = of(cx, &l, lever, set);
    let names = ("lever-treasury", "gov.lever.treasury");
    let rule = i18n.tr_args(
        "lever-treasury-rule",
        &[("weeks", arg(i18n.decimal(view.reserve_weeks.rule, 0)))],
    );
    let texts = (rule, "lever-treasury-note");
    let fixed = open(ui, i18n, lever, names, texts, own, told);
    if fixed != own {
        put(&mut l, view, purchases, lever, fixed);
        hands.push((lever, fixed));
    }
    if fixed {
        let now = l
            .reserve_weeks
            .unwrap_or_else(|| start(&view.reserve_weeks));
        if let Some(v) = step_row(
            ui,
            i18n,
            &i18n.tr("lever-reserve"),
            &view.reserve_weeks,
            now,
            now.to_string(),
            RESERVE_STEP,
            StepTips {
                family: 'F',
                id: "gov.lever.reserve",
                row: 3,
            },
        ) {
            l.reserve_weeks = Some(v);
        }
        let mut use_ = l.surplus.unwrap_or(view.surplus);
        // Added from the right inside the row: listed backwards so it reads spend, repay, keep.
        let options = [
            (SurplusUse::Keep, i18n.tr("lever-surplus-keep")),
            (SurplusUse::Repay, i18n.tr("lever-surplus-repay")),
            (SurplusUse::Spend, i18n.tr("lever-surplus-spend")),
        ];
        let tips = [
            Tip::Item('F', "gov.lever.surplus.keep".into(), "keep"),
            Tip::Item('F', "gov.lever.surplus.repay".into(), "repay"),
            Tip::Item('F', "gov.lever.surplus.spend".into(), "spend"),
        ];
        control_row(ui, &i18n.tr("lever-surplus"), |ui| {
            keys::segmented(ui, &mut use_, &options, &tips)
        });
        l.surplus = Some(use_);
        l.reserve_weeks = Some(l.reserve_weeks.unwrap_or(now));
    }

    // D5, the deficit cap.
    bf_ui_kit::gap(ui, space::SM);
    let lever = Lever::DeficitCap;
    let (own, told) = of(cx, &l, lever, l.deficit_cap.is_some());
    let names = ("lever-deficit", "gov.lever.deficit");
    let rule = i18n.tr_args(
        "lever-deficit-rule",
        &[("share", arg(pct_of_milli(i18n, view.deficit_cap.rule)))],
    );
    let texts = (rule, "lever-deficit-note");
    let fixed = open(ui, i18n, lever, names, texts, own, told);
    if fixed != own {
        put(&mut l, view, purchases, lever, fixed);
        hands.push((lever, fixed));
    }
    // A cap the folder opened is not the player's to step.
    if let Some(now) = l.deficit_cap.filter(|_| fixed)
        && let Some(v) = step_row(
            ui,
            i18n,
            &i18n.tr("lever-deficit-fixed"),
            &view.deficit_cap,
            now,
            pct_of_milli(i18n, f64::from(now)),
            DEFICIT_STEP,
            StepTips {
                family: 'F',
                id: "gov.lever.deficit",
                row: 4,
            },
        )
    {
        l.deficit_cap = Some(v);
    }
    if fixed {
        week_effect(ui, i18n, &view.deficit_cap);
    }

    // D3, the state's purchases and their military share.
    if let Some(p) = purchases {
        bf_ui_kit::gap(ui, space::SM);
        let lever = Lever::Purchases;
        let (own, told) = of(cx, &l, lever, l.purchases.is_some());
        let names = ("lever-purchases", "gov.lever.purchases");
        let rule = i18n.tr_args(
            "lever-purchases-rule",
            &[("budget", arg(crate::text::money(i18n, p.budget)))],
        );
        let texts = (rule, "lever-purchases-note");
        let fixed = open(ui, i18n, lever, names, texts, own, told);
        if fixed != own {
            put(&mut l, view, purchases, lever, fixed);
            hands.push((lever, fixed));
        }
        if let Some(now) = l.purchases.filter(|_| fixed)
            && let Some(v) = step_row(
                ui,
                i18n,
                &i18n.tr("lever-purchases-fixed"),
                &p.goods,
                now,
                pct_of_milli(i18n, f64::from(now)),
                PURCHASES_STEP,
                StepTips {
                    family: 'F',
                    id: "gov.lever.purchases",
                    row: 5,
                },
            )
        {
            l.purchases = Some(v);
        }
        if fixed {
            week_effect(ui, i18n, &p.goods);
        }

        // With the folders on, the share is a lever of the defence folder, on the forces' tab.
        let elsewhere = cx.view.is_some_and(|v| v.folders) && cx.snap.forces.is_some();
        if elsewhere {
            bf_ui_kit::gap(ui, space::SM);
            let line = i18n.tr_args(
                "folder-military-elsewhere",
                &[(
                    "share",
                    arg(pct_of_milli(
                        i18n,
                        l.military.map_or(p.military.rule, f64::from),
                    )),
                )],
            );
            let open = i18n.tr("folder-military-open");
            if super::budget::elsewhere(ui, &line, &open, 'E', "gov.link.forces") {
                *cx.goto = Some(super::government::Tab::Forces);
            }
        } else {
            military(ui, i18n, p, &mut l);
        }
    }

    // Without the folders nobody holds a lever: only the values are sent.
    if folder.is_none() {
        hands.clear();
    }
    send(cx, &before, l, &hands);
}

/// The military share of the purchases, with the choice between the rule and a fixed value.
fn military(ui: &mut Ui, i18n: &I18n, p: &PurchasesView, l: &mut Levers) {
    bf_ui_kit::gap(ui, space::SM);
    let mut fixed = l.military.is_some();
    if head(ui, i18n, "lever-military", &mut fixed, "gov.lever.military") {
        l.military = fixed.then(|| start(&p.military));
    }
    bf_ui_kit::lever_rule_line(
        ui,
        &i18n.tr_args(
            "lever-military-rule",
            &[
                ("share", arg(pct_of_milli(i18n, p.military.rule))),
                ("room", arg(crate::text::money(i18n, p.military_room))),
            ],
        ),
        l.military
            .map(|_| i18n.tr("lever-military-note"))
            .as_deref(),
    );
    if let Some(now) = l.military
        && let Some(v) = step_row(
            ui,
            i18n,
            &i18n.tr("lever-military-fixed"),
            &p.military,
            now,
            pct_of_milli(i18n, f64::from(now)),
            MILITARY_STEP,
            StepTips {
                family: 'F',
                id: "gov.lever.military",
                row: 6,
            },
        )
    {
        l.military = Some(v);
    }
    if l.military.is_some() {
        military_effect(ui, i18n, p);
    }
}

/// What the fixed share does to the military ceiling in a week, against the basket's weight.
pub(super) fn military_effect(ui: &mut Ui, i18n: &I18n, p: &PurchasesView) {
    // The share moves money between civilian and military goods: the effect is on the
    // military ceiling, not on the cash.
    if let Some(e) = p.military.week_effect.filter(|e| e.abs() >= 0.5) {
        let amount = if e > 0.0 {
            format!("+{}", crate::text::money(i18n, e))
        } else {
            super::budget::signed_money(i18n, e)
        };
        bf_ui_kit::small(
            ui,
            &i18n.tr_args("lever-military-effect", &[("amount", arg(amount))]),
        );
    }
}
