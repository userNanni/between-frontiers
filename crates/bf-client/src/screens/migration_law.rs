//! The migration law (`GameCommand::SetMigrationLaw`): who may move to the cities. It stands on the
//! laws tab, under the laws of the internal movement, which it adds to.

use bf_sim::econ::migration::MigrationLaw;
use bf_sim::game::GameCommand;
use egui::Ui;

use super::government::TabContext;
use crate::government::GovernmentView;
use crate::keys::{self, Tip};

/// The law group it stands with (`data/politics`).
pub const GROUP: &str = "internal_movement";

/// The law's name.
pub fn key(law: MigrationLaw) -> &'static str {
    match law {
        MigrationLaw::Open => "gov-migration-open",
        MigrationLaw::Restricted => "gov-migration-restricted",
    }
}

pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>, v: &GovernmentView) {
    let i18n = cx.i18n;
    bf_ui_kit::heading(ui, &i18n.tr("gov-migration"));
    bf_ui_kit::small(ui, &i18n.tr("gov-migration-both"));
    let mut law = cx.drafts.migration.unwrap_or(v.laws.migration);
    let options = [
        (MigrationLaw::Open, i18n.tr("gov-migration-open")),
        (
            MigrationLaw::Restricted,
            i18n.tr("gov-migration-restricted"),
        ),
    ];
    let tips = [
        Tip::Item('R', "gov.migration.open".into(), "open"),
        Tip::Item('R', "gov.migration.restricted".into(), "restricted"),
    ];
    if keys::segmented(ui, &mut law, &options, &tips) {
        cx.commands.push(GameCommand::SetMigrationLaw {
            tag: cx.tag.to_owned(),
            law,
        });
        cx.drafts.touch(cx.snap.tick);
        cx.drafts.migration = Some(law);
    }
    bf_ui_kit::small(
        ui,
        &i18n.tr(match law {
            MigrationLaw::Open => "gov-migration-open-tip",
            MigrationLaw::Restricted => "gov-migration-restricted-tip",
        }),
    );
    super::budget::pending_note(ui, cx);
}
