//! The defence folder on the government's forces tab (`folder_delegation`,
//! docs/delegation.pt-BR.md): the strip with who holds its levers, the military share of the
//! state's purchases, and the head of the orders of January. A lever taken starts from the value
//! it has. The share is set here and nowhere else: the budget's tab only links to it.

use bf_i18n::{Arg, I18n};
use bf_sim::delegation::Lever;
use bf_sim::econ::levers::{Levers, PurchasesView};
use bf_sim::game::GameCommand;
use bf_ui_kit::tokens::space;
use egui::Ui;

use super::folder_offer::motive;
use super::gov_ui::StepTips;
use super::government::TabContext;
use super::levers::{MILITARY_STEP, levers_of, military_effect, pct_of_milli, start, step_row};
use super::money_folder::{Act, Holder, head, strip_of};
use crate::folder_view::{DefenceChange, FolderView};
use crate::government::GovernmentView;
use crate::orders_view::ThreatOrders;
use crate::text::month_year;

/// The folder's moves shown.
const MOVES: usize = 5;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// The defence folder and the state's purchases; `None` with the folders off.
fn folder<'a>(cx: &TabContext<'a>) -> Option<(&'a GovernmentView, &'a FolderView)> {
    let v = cx.view.filter(|v| v.folders)?;
    Some((v, v.folder.as_ref()?))
}

/// The budget's levers as the player left them this tick.
pub(super) fn levers(cx: &TabContext<'_>, v: &GovernmentView) -> Levers {
    cx.drafts.levers.unwrap_or_else(|| {
        v.levers
            .as_ref()
            .map(|l| levers_of(l, v.purchases.as_ref()))
            .unwrap_or_default()
    })
}

/// Who holds `lever`; `None` where the campaign has no such lever.
fn holder(cx: &TabContext<'_>, v: &GovernmentView, f: &FolderView, lever: Lever) -> Option<Holder> {
    let own = match lever {
        Lever::MilitaryShare => {
            v.purchases.as_ref()?;
            v.levers.as_ref()?;
            cx.drafts.military_taken.unwrap_or(f.military_taken)
        }
        Lever::ArmsOrders if f.orders_move => cx.drafts.orders_taken.unwrap_or(f.orders_taken),
        // A volunteer army has no months to set.
        Lever::ServiceMonths if f.service_moves && months(cx).is_some() => {
            cx.drafts.service_taken.unwrap_or(f.service_taken)
        }
        _ => return None,
    };
    Some(if own { Holder::Player } else { Holder::Folder })
}

/// The months of service in force; `None` without conscription or without the reserve by cohort.
fn months(cx: &TabContext<'_>) -> Option<u16> {
    let s = cx.snap.forces.as_deref()?.service.as_ref()?;
    (s.law_months > 0).then_some(s.law_months)
}

/// Sets the military share, or (`None`) puts it back at the basket's.
fn set_share(cx: &mut TabContext<'_>, v: &GovernmentView, military: Option<u16>) {
    let l = Levers {
        military,
        ..levers(cx, v)
    };
    cx.drafts.touch(cx.snap.tick);
    cx.drafts.levers = Some(l);
    cx.commands.push(GameCommand::SetStatePurchases {
        tag: cx.tag.to_owned(),
        goods: l.purchases,
        military,
    });
}

/// Takes `lever` at the value it has, or hands it back.
fn act(cx: &mut TabContext<'_>, v: &GovernmentView, f: &FolderView, lever: Lever, asked: Act) {
    let taken = asked == Act::Take;
    if lever == Lever::MilitaryShare {
        let fixed = levers(cx, v).military;
        match (asked, &v.purchases) {
            (Act::Take, Some(p)) if fixed.is_none() => set_share(cx, v, Some(start(&p.military))),
            // A folder that does not move the share goes by the basket's weight.
            (Act::GiveBack, _) if fixed.is_some() && !f.military_moves => set_share(cx, v, None),
            _ => {}
        }
    }
    cx.drafts.touch(cx.snap.tick);
    match lever {
        Lever::MilitaryShare => cx.drafts.military_taken = Some(taken),
        Lever::ServiceMonths => cx.drafts.service_taken = Some(taken),
        _ => cx.drafts.orders_taken = Some(taken),
    }
    let tag = cx.tag.to_owned();
    cx.commands.push(if taken {
        GameCommand::TakeLever { tag, lever }
    } else {
        GameCommand::ReturnLever { tag, lever }
    });
}

/// How many of the folder's levers are the player's, and how many its own; `None` with the folders
/// off.
pub fn count(cx: &TabContext<'_>) -> Option<(usize, usize)> {
    let (v, f) = folder(cx)?;
    let of = |who: Holder| {
        let held = |l: &Lever| holder(cx, v, f, *l) == Some(who);
        Lever::DEFENCE.iter().filter(|l| held(l)).count()
    };
    Some((of(Holder::Player), of(Holder::Folder)))
}

/// The strip that opens the tab, the military share and what the folder did. Nothing with the
/// folders off.
pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let Some((v, f)) = folder(cx) else { return };
    let i18n = cx.i18n;
    let of = |cx: &TabContext<'_>, who: Holder| -> Vec<Lever> {
        Lever::DEFENCE
            .into_iter()
            .filter(|l| holder(cx, v, f, *l) == Some(who))
            .collect()
    };
    let (own, delegated) = (of(cx, Holder::Player), of(cx, Holder::Folder));
    if own.is_empty() && delegated.is_empty() {
        return;
    }
    let asked = strip_of(ui, i18n, "folder-defence", own.len(), delegated.len());
    if let Some(a) = asked {
        let all = if a == Act::Take { delegated } else { own };
        all.into_iter().for_each(|l| act(cx, v, f, l, a));
    }
    bf_ui_kit::gap(ui, space::SM);
    if let (Some(who), Some(p)) = (holder(cx, v, f, Lever::MilitaryShare), &v.purchases) {
        share(ui, cx, (v, f), p, who);
        bf_ui_kit::gap(ui, space::SM);
    }
    service(ui, cx, (v, f));
    moves(ui, i18n, f);
    bf_ui_kit::gap(ui, space::MD);
}

/// The military share of the state's purchases.
fn share(
    ui: &mut Ui,
    cx: &mut TabContext<'_>,
    (v, f): (&GovernmentView, &FolderView),
    p: &PurchasesView,
    who: Holder,
) {
    let i18n = cx.i18n;
    let lever = Lever::MilitaryShare;
    let fixed = levers(cx, v).military;
    let now = fixed.unwrap_or_else(|| start(&p.military));
    let why = i18n.tr(match who {
        Holder::Player if f.military_moves => "folder-military-means",
        Holder::Player => "folder-military-means-basket",
        _ if f.military_moves => "folder-military-why",
        _ => "folder-military-still",
    });
    let value = pct_of_milli(i18n, f64::from(now));
    let (name, tip) = (i18n.tr("lever-military"), i18n.tr("folder-military-tip"));
    let asked = head(ui, i18n, lever, (&name, &value, &tip), who, &why);
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "folder-military-room",
            &[("room", arg(crate::text::money(i18n, p.military_room)))],
        ),
    );
    if who == Holder::Player {
        let step = step_row(
            ui,
            i18n,
            &i18n.tr("lever-military-fixed"),
            &p.military,
            now,
            value,
            MILITARY_STEP,
            StepTips {
                family: 'M',
                id: "gov.lever.military",
                row: 0,
            },
        );
        if let Some(new) = step {
            set_share(cx, v, Some(new));
        }
        military_effect(ui, i18n, p);
    }
    if let Some(a) = asked {
        act(cx, v, f, lever, a);
    }
}

/// The months of service. The player sets them in the Agendas, in the forces' entry, which shows
/// what a new length costs before it is confirmed.
fn service(ui: &mut Ui, cx: &mut TabContext<'_>, (v, f): (&GovernmentView, &FolderView)) {
    let lever = Lever::ServiceMonths;
    let (Some(who), Some(now)) = (holder(cx, v, f, lever), months(cx)) else {
        return;
    };
    let i18n = cx.i18n;
    let why = i18n.tr(match who {
        Holder::Player => "folder-service-means",
        _ => "folder-service-why",
    });
    let value = months_text(i18n, i32::from(now));
    let (name, tip) = (i18n.tr("folder-service"), i18n.tr("folder-service-tip"));
    if let Some(a) = head(ui, i18n, lever, (&name, &value, &tip), who, &why) {
        act(cx, v, f, lever, a);
    }
    bf_ui_kit::gap(ui, space::SM);
}

fn months_text(i18n: &I18n, m: i32) -> String {
    i18n.tr_args("service-months", &[("months", Arg::Num(f64::from(m)))])
}

/// The folder's last moves, with why.
fn moves(ui: &mut Ui, i18n: &I18n, f: &FolderView) {
    if f.defence.is_empty() {
        return;
    }
    bf_ui_kit::caption(ui, &i18n.tr("folder-moves"));
    for m in f.defence.iter().take(MOVES) {
        let when = ("when", arg(month_year(i18n, m.when)));
        let why = ("why", arg(motive(i18n, m.motive, None)));
        let line = match &m.change {
            DefenceChange::Share { from, to } => {
                let of = |x: &i32| arg(pct_of_milli(i18n, f64::from(*x)));
                i18n.tr_args(
                    "folder-move-military",
                    &[when, ("from", of(from)), ("to", of(to)), why],
                )
            }
            DefenceChange::Service { from, to } => i18n.tr_args(
                "folder-move-service",
                &[
                    when,
                    ("from", arg(months_text(i18n, *from))),
                    ("to", arg(months_text(i18n, *to))),
                    why,
                ],
            ),
            DefenceChange::Ordered {
                unit,
                domain,
                elements,
            } => {
                // Ships and aircraft only: no men to count.
                let n = super::forces::amount(i18n, *domain, f64::from(*elements), 0);
                i18n.tr_args(
                    "folder-move-orders",
                    &[
                        when,
                        ("unit", arg(super::forces::unit_name(i18n, unit))),
                        ("amount", arg(n)),
                        why,
                    ],
                )
            }
        };
        bf_ui_kit::small(ui, &line);
    }
}

/// The head of the orders of January, in the place of the button of IU2 (`GameCommand::
/// SetThreatOrders`). False where the folder has no such lever, and the button stays.
pub fn orders(ui: &mut Ui, cx: &mut TabContext<'_>, threat: Option<&ThreatOrders>) -> bool {
    let Some((v, f)) = folder(cx) else {
        return false;
    };
    let lever = Lever::ArmsOrders;
    let Some(who) = holder(cx, v, f, lever) else {
        return false;
    };
    let i18n = cx.i18n;
    let (value, why) = match (who, threat) {
        (Holder::Player, _) => ("folder-orders-yours", i18n.tr("folder-orders-means")),
        (_, Some(t)) => (
            "folder-orders-january",
            super::forces::threat_detail(i18n, t, true),
        ),
        _ => ("folder-orders-january", i18n.tr("folder-orders-why")),
    };
    let (name, tip) = (i18n.tr("folder-orders"), i18n.tr("folder-orders-tip"));
    let asked = head(ui, i18n, lever, (&name, &i18n.tr(value), &tip), who, &why);
    if who == Holder::Folder && threat.is_some_and(|t| t.mobilized) {
        bf_ui_kit::small(ui, &i18n.tr("orders-threat-mobilized"));
    }
    if let Some(a) = asked {
        act(cx, v, f, lever, a);
    }
    bf_ui_kit::gap(ui, space::SM);
    true
}
