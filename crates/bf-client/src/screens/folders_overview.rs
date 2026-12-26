//! The six folders of the government on the budget's tab (`folder_delegation`,
//! docs/delegation.pt-BR.md): who decides in each, and the way to the page where its levers are
//! taken or handed back. Nothing is delegated here. Nothing with the folders off.

use bf_i18n::Arg;
use bf_sim::delegation::Lever;
use bf_ui_kit::tokens::space;
use egui::Ui;

use super::gov_ui::control_row;
use super::government::{Tab, TabContext};
use super::{defence_folder, money_folder, trade_folder, treasury_folder, works_folder};
use crate::government::GovernmentView;
use crate::keys;

/// How many levers of a folder are the player's, and how many its own.
pub type Count = (usize, usize);

/// Where a folder's levers are.
#[derive(Clone, Copy)]
enum Page {
    /// On this same tab.
    Here,
    Tab(Tab),
    Research,
}

/// The research folder's; `None` without a technology tree.
fn research(cx: &TabContext<'_>) -> Option<Count> {
    let taken = cx.snap.research.as_ref()?.folder.as_ref()?.taken;
    let all = Lever::RESEARCH.len();
    Some(if taken { (all, 0) } else { (0, all) })
}

/// True when the works' page is among the listed.
pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>, v: &GovernmentView) -> bool {
    if !v.folders || v.folder.is_none() {
        return false;
    }
    let i18n = cx.i18n;
    bf_ui_kit::caption(ui, &i18n.tr("folder-overview"));
    let folders = [
        (
            "folder-treasury",
            "treasury",
            Page::Here,
            treasury_folder::count(cx),
        ),
        (
            "folder-money",
            "money",
            Page::Tab(Tab::Money),
            Some(money_folder::count(cx, v)),
        ),
        (
            "folder-trade",
            "trade",
            Page::Tab(Tab::Trade),
            trade_folder::count(cx),
        ),
        (
            "folder-defence",
            "defence",
            Page::Tab(Tab::Forces),
            defence_folder::count(cx),
        ),
        (
            "folder-works",
            "works",
            Page::Tab(Tab::Works),
            works_folder::count(cx),
        ),
        ("folder-research", "research", Page::Research, research(cx)),
    ];
    let mut works = false;
    for (name, key, page, count) in folders {
        // A folder without levers in this campaign.
        let Some((own, delegated)) = count.filter(|(own, delegated)| own + delegated > 0) else {
            continue;
        };
        works |= key == "works";
        let name = i18n.tr(name);
        let who = if own == 0 {
            i18n.tr("folder-overview-delegated")
        } else if delegated == 0 {
            i18n.tr("folder-overview-yours")
        } else {
            i18n.tr_args(
                "folder-overview-some",
                &[
                    ("n", Arg::Num(own as f64)),
                    ("total", Arg::Num((own + delegated) as f64)),
                ],
            )
        };
        if matches!(page, Page::Here) {
            control_row(ui, &format!("{name}: {who}"), |ui| {
                bf_ui_kit::small(ui, &i18n.tr("folder-overview-here"));
            });
            continue;
        }
        let open = i18n.tr("folder-overview-open");
        let button = control_row(ui, &format!("{name}: {who}"), |ui| {
            bf_ui_kit::link(ui, &open)
        });
        // Which one it opens, to who hears the page instead of seeing it.
        let said = format!("{open}: {name}");
        button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, said.as_str()));
        let id = format!("gov.folder.open.{key}");
        if button.clicked() || keys::item(ui, 'P', id, key, button.rect) {
            match page {
                Page::Here => {}
                Page::Tab(tab) => *cx.goto = Some(tab),
                Page::Research => *cx.open_research = true,
            }
        }
    }
    bf_ui_kit::gap(ui, space::SM);
    works
}
