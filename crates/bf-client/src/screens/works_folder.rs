//! The works folder on the government's works tab (`folder_delegation`,
//! docs/delegation.pt-BR.md): the strip with who holds its levers, and the heads of the queue's
//! order and of the weights. Moving a work or a weight takes the lever, as the button does; a work
//! ordered takes neither. Nothing with the folders off.

use bf_sim::delegation::Lever;
use bf_sim::econ::levers::WorkKey;
use bf_sim::econ::public::DEFAULT_PRIORITY;
use bf_sim::game::GameCommand;
use bf_ui_kit::tokens::space;
use egui::Ui;

use super::government::TabContext;
use super::money_folder::{Act, Holder, head, strip_of};
use crate::works_view::WorksView;

/// Whether the player's country has its works folder.
pub fn on(cx: &TabContext<'_>) -> bool {
    cx.view.is_some_and(|v| v.folders && v.folder.is_some())
}

/// Who holds `lever`, one of [`Lever::WORKS`].
fn holder(cx: &TabContext<'_>, view: &WorksView, lever: Lever) -> Holder {
    let own = if lever == Lever::WorksOrder {
        let draft = cx.drafts.works_order.as_ref();
        draft.map_or(view.ordered, Option::is_some)
    } else {
        weights_taken(cx)
    };
    if own { Holder::Player } else { Holder::Folder }
}

fn weights_taken(cx: &TabContext<'_>) -> bool {
    let folder = cx.view.and_then(|v| v.folder.as_ref());
    let taken = folder.is_some_and(|f| f.weights_taken);
    cx.drafts.weights_taken.unwrap_or(taken)
}

/// How many of the folder's levers are the player's, and how many its own; `None` with the folders
/// off or before the works are read.
pub fn count(cx: &TabContext<'_>) -> Option<(usize, usize)> {
    let view = cx.snap.works.as_ref().filter(|_| on(cx))?;
    let held = |l: &Lever| holder(cx, view, *l) == Holder::Player;
    let own = Lever::WORKS.iter().filter(|l| held(l)).count();
    Some((own, Lever::WORKS.len() - own))
}

/// Takes `lever` as it is, or hands it back to the rule's.
fn act(cx: &mut TabContext<'_>, view: &WorksView, lever: Lever, asked: Act) {
    let tag = cx.tag.to_owned();
    let taken = asked == Act::Take;
    cx.drafts.touch(cx.snap.tick);
    if lever == Lever::WorksOrder {
        let order: Option<Vec<WorkKey>> = taken.then(|| view.rows.iter().map(|r| r.key).collect());
        cx.drafts.works_order = Some(order.clone());
        cx.commands.push(GameCommand::SetWorksOrder { tag, order });
        return;
    }
    cx.drafts.weights_taken = Some(taken);
    cx.commands.push(if taken {
        GameCommand::TakeLever { tag, lever }
    } else {
        cx.drafts.priority = Some(DEFAULT_PRIORITY);
        GameCommand::ReturnLever { tag, lever }
    });
}

/// The strip that opens the tab.
pub fn strip(ui: &mut Ui, cx: &mut TabContext<'_>, view: &WorksView) {
    if !on(cx) {
        return;
    }
    let (own, delegated): (Vec<Lever>, Vec<Lever>) = Lever::WORKS
        .into_iter()
        .partition(|l| holder(cx, view, *l) == Holder::Player);
    let asked = strip_of(ui, cx.i18n, "folder-works", own.len(), delegated.len());
    if let Some(a) = asked {
        let all = if a == Act::Take { delegated } else { own };
        all.into_iter().for_each(|l| act(cx, view, l, a));
    }
    bf_ui_kit::gap(ui, space::SM);
}

/// The head of the queue's order.
pub fn order(ui: &mut Ui, cx: &mut TabContext<'_>, view: &WorksView) {
    lever(ui, cx, view, Lever::WorksOrder, "folder-order");
}

/// The head of the weights.
pub fn weights(ui: &mut Ui, cx: &mut TabContext<'_>) {
    if let Some(view) = cx.snap.works.clone() {
        lever(ui, cx, &view, Lever::WorksWeights, "folder-weights");
    }
}

/// The head of `lever`, whose texts start with `key`.
fn lever(ui: &mut Ui, cx: &mut TabContext<'_>, view: &WorksView, lever: Lever, key: &str) {
    if !on(cx) {
        return;
    }
    let i18n = cx.i18n;
    let who = holder(cx, view, lever);
    let text = |part: &str| i18n.tr(&format!("{key}{part}"));
    let (value, why) = match who {
        Holder::Player => (text("-yours"), text("-means")),
        _ => (text("-rule"), text("-why")),
    };
    let (name, tip) = (i18n.tr(key), text("-tip"));
    if let Some(a) = head(ui, i18n, lever, (&name, &value, &tip), who, &why) {
        act(cx, view, lever, a);
    }
    bf_ui_kit::gap(ui, space::SM);
}
