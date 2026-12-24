//! The trade folder on the government's trade tab (`folder_delegation`,
//! docs/delegation.pt-BR.md): the strip with who holds its levers, the head of each one (the
//! tariff by good, the points by partner), and what the folder moved by itself, with why. A lever
//! taken starts from the value it has. Setting a good or a partner by hand takes the lever too.

use bf_i18n::Arg;
use bf_sim::delegation::Lever;
use bf_sim::econ::customs::TariffTable;
use bf_sim::game::GameCommand;
use egui::Ui;

use super::folder_offer::motive;
use super::government::TabContext;
use super::money_folder::{Act, Holder, head, strip_of};
use super::tariffs::{points, rate};
use crate::folder_view::FolderView;
use crate::tariff_view::TariffView;
use crate::text::{country_name, month_year};

/// The folder's moves shown.
const MOVES: usize = 5;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

fn holder(cx: &TabContext<'_>, f: &FolderView, table: &TariffTable, lever: Lever) -> Holder {
    let own = match lever {
        Lever::GoodsTariffs => !table.goods.is_empty(),
        _ => cx.drafts.points_taken.unwrap_or(f.points_taken),
    };
    if own { Holder::Player } else { Holder::Folder }
}

/// Takes `lever` at the value it has: every good at the rate it pays today.
fn take(
    cx: &mut TabContext<'_>,
    v: &TariffView,
    table: &mut TariffTable,
    lever: Lever,
    out: &mut Vec<GameCommand>,
) {
    let tag = cx.tag.to_owned();
    if lever == Lever::GoodsTariffs {
        let goods: Vec<u16> = v
            .categories
            .iter()
            .flat_map(|c| c.goods.iter().map(|g| g.good))
            .collect();
        let per_mille = Some((v.rule.to_f64_lossy() * 1000.0).round().max(0.0) as u16);
        for &g in &goods {
            table.set_good(g, per_mille);
        }
        out.push(GameCommand::SetGoodsTariff {
            tag,
            goods,
            per_mille,
        });
    } else {
        cx.drafts.points_taken = Some(true);
        out.push(GameCommand::TakeLever { tag, lever });
    }
}

fn give_back(
    cx: &mut TabContext<'_>,
    table: &mut TariffTable,
    lever: Lever,
    out: &mut Vec<GameCommand>,
) {
    if lever == Lever::GoodsTariffs {
        table.goods.clear();
    } else {
        cx.drafts.points_taken = Some(false);
    }
    out.push(GameCommand::ReturnLever {
        tag: cx.tag.to_owned(),
        lever,
    });
}

/// How many of the folder's levers are the player's, and how many its own; `None` with the folders
/// off or before the tariffs are read.
pub fn count(cx: &TabContext<'_>) -> Option<(usize, usize)> {
    let f = cx.view?.folder.as_ref()?;
    let v = cx.snap.tariffs.as_ref().filter(|v| v.tag == cx.tag)?;
    let table = cx.drafts.tariffs.as_ref().unwrap_or(&v.table);
    let held = |l: &Lever| holder(cx, f, table, *l) == Holder::Player;
    let own = Lever::TRADE.iter().filter(|l| held(l)).count();
    Some((own, Lever::TRADE.len() - own))
}

pub fn strip(
    ui: &mut Ui,
    cx: &mut TabContext<'_>,
    v: &TariffView,
    f: &FolderView,
    table: &mut TariffTable,
    out: &mut Vec<GameCommand>,
) {
    let (own, delegated): (Vec<Lever>, Vec<Lever>) = Lever::TRADE
        .into_iter()
        .partition(|l| holder(cx, f, table, *l) == Holder::Player);
    match strip_of(ui, cx.i18n, "folder-trade", own.len(), delegated.len()) {
        Some(Act::GiveBack) => own.iter().for_each(|l| give_back(cx, table, *l, out)),
        Some(Act::Take) => delegated.iter().for_each(|l| take(cx, v, table, *l, out)),
        None => {}
    }
}

/// The head of the tariff by good.
pub fn goods(
    ui: &mut Ui,
    cx: &mut TabContext<'_>,
    v: &TariffView,
    table: &mut TariffTable,
    out: &mut Vec<GameCommand>,
) {
    let i18n = cx.i18n;
    let fixed = table.goods.len();
    let all: usize = v.categories.iter().map(|c| c.goods.len()).sum();
    let (who, value, why) = if fixed == 0 {
        (
            Holder::Folder,
            rate(i18n, v.rule),
            i18n.tr("folder-goods-why"),
        )
    } else {
        (
            Holder::Player,
            i18n.tr_args(
                "tariff-fixed-count",
                &[
                    ("n", Arg::Num(fixed as f64)),
                    ("of", Arg::Num(all.max(fixed) as f64)),
                ],
            ),
            i18n.tr("folder-goods-means"),
        )
    };
    let (name, tip) = (i18n.tr("folder-goods"), i18n.tr("folder-goods-tip"));
    let lever = Lever::GoodsTariffs;
    match head(ui, i18n, lever, (&name, &value, &tip), who, &why) {
        Some(Act::Take) => take(cx, v, table, lever, out),
        Some(Act::GiveBack) => give_back(cx, table, lever, out),
        None => {}
    }
}

/// The head of the points by partner, and the folder's last moves.
pub fn partners(
    ui: &mut Ui,
    cx: &mut TabContext<'_>,
    f: &FolderView,
    table: &mut TariffTable,
    out: &mut Vec<GameCommand>,
) {
    let i18n = cx.i18n;
    let lever = Lever::PartnerTariffs;
    let who = holder(cx, f, table, lever);
    let why = i18n.tr(match who {
        Holder::Player => "folder-partners-means",
        _ if f.points_move => "folder-partners-why",
        _ => "folder-partners-still",
    });
    let value = i18n.tr_args(
        "folder-partners-count",
        &[("n", Arg::Num(table.partners.len() as f64))],
    );
    let (name, tip) = (i18n.tr("folder-partners"), i18n.tr("tariff-points-tip"));
    match head(ui, i18n, lever, (&name, &value, &tip), who, &why) {
        Some(Act::GiveBack) => give_back(cx, table, lever, out),
        Some(Act::Take) => {
            cx.drafts.points_taken = Some(true);
            out.push(GameCommand::TakeLever {
                tag: cx.tag.to_owned(),
                lever,
            });
        }
        None => {}
    }
    if f.moves.is_empty() {
        return;
    }
    bf_ui_kit::caption(ui, &i18n.tr("folder-moves"));
    for m in f.moves.iter().take(MOVES) {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "folder-move-points",
                &[
                    ("when", arg(month_year(i18n, m.when))),
                    ("country", arg(country_name(i18n, &m.partner))),
                    ("from", arg(points(i18n, m.from))),
                    ("to", arg(points(i18n, m.to))),
                    ("why", arg(motive(i18n, m.motive, Some(&m.partner)))),
                ],
            ),
        );
    }
}
