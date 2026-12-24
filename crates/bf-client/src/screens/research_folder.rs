//! The research folder on the technology tree (`folder_delegation`, docs/delegation.pt-BR.md): a
//! row under the title with who holds the focus, why it stands where it does, and the button that
//! takes it or hands it back. Nothing with the folders off.

use bf_i18n::{Arg, I18n};
use bf_sim::research::Stage;
use bf_ui_kit::{Button, ButtonSize, Tone};
use egui::Ui;

use super::research::ResearchResponse;
use crate::folder_view::FocusFolder;
use crate::keys::{self, id};
use crate::sim::ResearchView;

/// Why the focus is where it is.
fn why(i18n: &I18n, view: &ResearchView, f: &FocusFolder) -> String {
    // A focus found out stays chosen, and the points go on to the cheapest open science.
    let done = view
        .focus
        .and_then(|t| view.stages.get(usize::from(t)))
        .is_some_and(|s| *s != Stage::Unknown);
    if done {
        return i18n.tr(if f.taken {
            "folder-focus-done-yours"
        } else {
            "folder-focus-done"
        });
    }
    if f.taken {
        return i18n.tr("folder-focus-means");
    }
    match f.last {
        Some((motive, when)) if f.moves => i18n.tr_args(
            "folder-focus-moved",
            &[
                ("when", Arg::String(crate::text::month_year(i18n, when))),
                (
                    "why",
                    Arg::String(super::folder_offer::motive(i18n, motive, None)),
                ),
            ],
        ),
        _ if f.moves => i18n.tr("folder-focus-why"),
        _ => i18n.tr("folder-focus-still"),
    }
}

pub fn show(ui: &mut Ui, i18n: &I18n, view: &ResearchView, out: &mut ResearchResponse) {
    let Some(f) = &view.folder else { return };
    ui.horizontal(|ui| {
        let (seal, tone) = if f.taken {
            ("folder-seal-yours", Tone::Accent)
        } else {
            ("folder-research", Tone::Neutral)
        };
        bf_ui_kit::badge(ui, &i18n.tr(seal), tone);
        let label = i18n.tr(if f.taken {
            "folder-give-back"
        } else {
            "folder-take"
        });
        let button = Button::secondary(&label).size(ButtonSize::Small).show(ui);
        let said = format!("{label}: {}", i18n.tr("folder-focus"));
        button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, said.as_str()));
        let asked = if f.taken {
            let button =
                button.on_hover_text(keys::tip(ui.ctx(), &label, id::RESEARCH_CLEAR_FOCUS));
            keys::pressed(ui, id::RESEARCH_CLEAR_FOCUS, &button)
                || keys::fired(ui.ctx(), id::RESEARCH_CLEAR_FOCUS)
        } else {
            button.clicked()
                || keys::item(ui, 'R', "research.focus.take".into(), "take", button.rect)
        };
        if asked && f.taken {
            out.focus = Some(None);
        } else if asked {
            out.take = true;
        }
        bf_ui_kit::small(ui, &why(i18n, view, f));
    });
}
