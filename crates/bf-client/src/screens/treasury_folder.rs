//! The treasury folder on the government's budget tab (`folder_delegation`,
//! docs/delegation.pt-BR.md): the strip with who holds its levers and what the folder moved, and
//! what the head of each lever says. The levers themselves are set where they always were
//! (`levers`, `propaganda`). The income tax is in no folder yet: by the calendar until the player
//! sets it, and the strip says so.

use bf_i18n::{Arg, I18n};
use bf_sim::delegation::{Lever, Motive};
use bf_sim::econ::levers::{Levers, LeversView, PurchasesView};
use bf_ui_kit::tokens::space;
use egui::Ui;

use super::defence_folder::levers;
use super::government::TabContext;
use super::levers::{pct_of_milli, per_mille_people, put, send, start};
use super::money_folder::{Act, Holder, strip_of};
use crate::folder_view::{FolderView, TreasuryChange};
use crate::government::GovernmentView;
use crate::text::month_year;

/// The folder's moves shown.
const MOVES: usize = 3;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// The folder and the government's view; `None` with the folders off.
pub(super) fn folder<'a>(cx: &TabContext<'a>) -> Option<(&'a GovernmentView, &'a FolderView)> {
    let v = cx.view.filter(|v| v.folders)?;
    Some((v, v.folder.as_ref()?))
}

/// Whether `lever` is the player's, with the budget's levers as `l` holds them.
pub(super) fn held(cx: &TabContext<'_>, f: &FolderView, l: &Levers, lever: Lever) -> bool {
    match lever {
        Lever::DeficitCap => cx.drafts.cap_taken.unwrap_or(f.cap_taken),
        Lever::Purchases => cx.drafts.purchases_taken.unwrap_or(f.purchases_taken),
        Lever::Payroll => l.payroll.is_some(),
        Lever::PublicPay => l.public_pay.is_some(),
        Lever::Treasury => l.reserve_weeks.is_some() || l.surplus.is_some(),
        _ => false,
    }
}

/// Who holds `lever`; `None` where the campaign has no such lever.
fn holder(cx: &TabContext<'_>, v: &GovernmentView, f: &FolderView, lever: Lever) -> Option<Holder> {
    let own = match lever {
        Lever::Propaganda => {
            let p = v.propaganda.as_ref().filter(|p| p.on)?;
            cx.drafts.propaganda.unwrap_or(p.fixed).is_some()
        }
        _ => {
            v.levers.as_ref()?;
            if lever == Lever::Purchases {
                v.purchases.as_ref()?;
            }
            held(cx, f, &levers(cx, v), lever)
        }
    };
    Some(if own { Holder::Player } else { Holder::Folder })
}

/// The folder's levers held by `who`.
fn of(cx: &TabContext<'_>, v: &GovernmentView, f: &FolderView, who: Holder) -> Vec<Lever> {
    Lever::TREASURY
        .into_iter()
        .filter(|l| holder(cx, v, f, *l) == Some(who))
        .collect()
}

/// How many of the folder's levers are the player's, and how many its own; `None` with the folders
/// off.
pub fn count(cx: &TabContext<'_>) -> Option<(usize, usize)> {
    let (v, f) = folder(cx)?;
    let n = |who| of(cx, v, f, who).len();
    Some((n(Holder::Player), n(Holder::Folder)))
}

/// The strip that opens the levers' side of the tab, what is out of its count, and what the folder
/// did. Nothing with the folders off.
pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let Some((v, f)) = folder(cx) else { return };
    let i18n = cx.i18n;
    let (own, delegated) = (of(cx, v, f, Holder::Player), of(cx, v, f, Holder::Folder));
    if own.is_empty() && delegated.is_empty() {
        return;
    }
    match strip_of(ui, i18n, "folder-treasury", own.len(), delegated.len()) {
        Some(Act::Take) => all(cx, v, &delegated, true),
        Some(Act::GiveBack) => all(cx, v, &own, false),
        None => {}
    }
    bf_ui_kit::small(ui, &i18n.tr("folder-treasury-tax"));
    if v.war_economy.is_some() {
        bf_ui_kit::small(ui, &i18n.tr("folder-treasury-war-economy"));
    }
    moves(ui, i18n, f);
    bf_ui_kit::gap(ui, space::MD);
}

/// Takes all of `which` at the values they have, or hands them back.
fn all(cx: &mut TabContext<'_>, v: &GovernmentView, which: &[Lever], take: bool) {
    if let Some(view) = &v.levers {
        let before = levers(cx, v);
        let mut l = before;
        for lever in which {
            put(&mut l, view, v.purchases.as_ref(), *lever, take);
        }
        let hands: Vec<_> = which.iter().map(|l| (*l, take)).collect();
        send(cx, &before, l, &hands);
    }
    if which.contains(&Lever::Propaganda) {
        super::propaganda::set(cx, take.then_some(0));
    }
}

/// What the head of a lever says: its value, what the lever is, and why it stands there or, once
/// the player's, what that means.
pub(super) struct Told {
    pub value: String,
    pub tip: String,
    pub why: String,
}

/// The head of `lever` with the budget's levers as `l` holds them.
pub(super) fn told(
    i18n: &I18n,
    f: &FolderView,
    (view, purchases): (&LeversView, Option<&PurchasesView>),
    l: &Levers,
    lever: Lever,
    own: bool,
) -> Told {
    let milli = |x: u16| pct_of_milli(i18n, f64::from(x));
    let cap = |x: f64| pct_of_milli(i18n, x);
    let (value, tip, why) = match lever {
        Lever::Payroll => {
            let [s, c] = l
                .payroll
                .map_or([view.servants.rule, view.clergy.rule], |p| p.map(f64::from));
            let why = if own {
                i18n.tr("lever-payroll-note")
            } else {
                i18n.tr_args(
                    "folder-payroll-why",
                    &[
                        ("servants", arg(per_mille_people(i18n, s))),
                        ("clergy", arg(per_mille_people(i18n, c))),
                    ],
                )
            };
            let all = s.round() + c.round();
            (per_mille_people(i18n, all), "folder-payroll-tip", why)
        }
        Lever::PublicPay => {
            let now = l.public_pay.map_or(view.public_pay.rule, f64::from);
            let why = i18n.tr(if own {
                "lever-pay-note"
            } else {
                "folder-pay-why"
            });
            (cap(now), "folder-pay-tip", why)
        }
        Lever::Treasury => {
            let weeks = l.reserve_weeks.map_or(view.reserve_weeks.rule, f64::from);
            let why = i18n.tr(if own {
                "lever-treasury-note"
            } else {
                "folder-reserve-why"
            });
            let value = i18n.tr_args(
                "folder-reserve-value",
                &[("weeks", Arg::Num(weeks.round()))],
            );
            (value, "folder-reserve-tip", why)
        }
        Lever::DeficitCap => {
            let rule = ("rule", arg(cap(view.deficit_cap.rule)));
            let why = match (own, f.war_cap) {
                (true, Some(_)) => i18n.tr_args("folder-cap-means", &[rule]),
                (true, None) => i18n.tr("lever-deficit-note"),
                (false, Some(war)) => {
                    let key = if f.levels {
                        "folder-cap-why-levels"
                    } else {
                        "folder-cap-why"
                    };
                    i18n.tr_args(key, &[rule, ("war", arg(milli(war)))])
                }
                (false, None) => i18n.tr("folder-cap-still"),
            };
            let now = l.deficit_cap.map_or(view.deficit_cap.rule, f64::from);
            (cap(now), "folder-cap-tip", why)
        }
        _ => {
            let budget = purchases.map_or(0.0, |p| p.budget);
            let why = if own {
                i18n.tr("lever-purchases-note")
            } else {
                i18n.tr_args(
                    if f.war_cap.is_some() {
                        "folder-purchases-why"
                    } else {
                        "folder-purchases-still"
                    },
                    &[("budget", arg(crate::text::money(i18n, budget)))],
                )
            };
            let now = l
                .purchases
                .unwrap_or_else(|| purchases.map_or(1000, |p| start(&p.goods)));
            (milli(now), "folder-purchases-tip", why)
        }
    };
    Told {
        value,
        tip: i18n.tr(tip),
        why,
    }
}

/// The folder's last moves, with why.
fn moves(ui: &mut Ui, i18n: &I18n, f: &FolderView) {
    if f.treasury.is_empty() {
        return;
    }
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(ui, &i18n.tr("folder-moves"));
    for m in f.treasury.iter().take(MOVES) {
        let why = match m.motive {
            // No country in particular: the last of the wars ended.
            Motive::Peace => i18n.tr("folder-motive-war-over"),
            m => super::folder_offer::motive(i18n, m, None),
        };
        let (key, from, to) = match m.change {
            TreasuryChange::Cap { from, to } if to > from => ("folder-move-cap-up", from, to),
            TreasuryChange::Cap { from, to } => ("folder-move-cap-down", from, to),
            TreasuryChange::Purchases { from, to } => ("folder-move-purchases", from, to),
        };
        let of = |x: i32| arg(pct_of_milli(i18n, f64::from(x)));
        let line = i18n.tr_args(
            key,
            &[
                ("when", arg(month_year(i18n, m.when))),
                ("from", of(from)),
                ("to", of(to)),
                ("why", arg(why)),
            ],
        );
        bf_ui_kit::small(ui, &line);
    }
}
