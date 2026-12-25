//! What the rule builds by itself, on the works tab: the weight of each kind of public work in the
//! money for new ones (`GameCommand::SetPublicPriority`), with how much of the kind is in the
//! queue on hover. "Only my list" sets every weight to zero: under the folder's head, or
//! beside the queue's order with the folders off.

use bf_i18n::Arg;
use bf_sim::econ::Catalogue;
use bf_sim::econ::public::{DEFAULT_PRIORITY, MAX_PRIORITY, PublicKinds};
use bf_sim::econ::state::PUBLIC_CATEGORIES;
use bf_sim::game::GameCommand;
use bf_ui_kit::tokens::space;
use egui::Ui;

use super::budget::pct;
use super::gov_ui::{STEP_VALUE_W, StepTips, control_row, step_to, stepper_typed, typed_int};
use super::government::TabContext;
use crate::government::{GovernmentView, Work};

/// The narrowest column a weight's name and its stepper fit side by side in.
const COLUMN: f32 = 290.0;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// The public works in the queue by category: how many, their points in all and those delivered.
/// The category is the rule's own (`PublicKinds`): a work the weights do not choose, as a
/// monument's or a factory's of the state, is in none.
fn by_category(cat: &Catalogue, works: &[Work]) -> [(usize, f64, f64); PUBLIC_CATEGORIES] {
    let kinds = PublicKinds::new(cat);
    let mut out = [(0, 0.0, 0.0); PUBLIC_CATEGORIES];
    for w in works.iter().filter(|w| w.public) {
        if let Some(k) = kinds.category_of(usize::from(w.kind)) {
            let e = &mut out[k];
            e.0 += 1;
            e.1 += w.points;
            e.2 += w.points - w.left;
        }
    }
    out
}

pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>, v: &GovernmentView) {
    let i18n = cx.i18n;
    let b = &v.budget;
    bf_ui_kit::heading(ui, &i18n.tr("works-weights"));
    bf_ui_kit::small(ui, &i18n.tr("works-weights-note"));
    if super::works_folder::on(cx) {
        super::works_folder::weights(ui, cx);
        ui.horizontal_wrapped(|ui| super::works::only_mine(ui, cx));
    }
    let weights = cx.drafts.priority.unwrap_or(b.priority);
    let sum: u32 = weights.iter().map(|w| u32::from(*w)).sum();
    let by_cat = by_category(cx.catalogue, &v.works);
    let n = ((ui.available_width() / COLUMN) as usize).clamp(1, 3);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = space::XL;
        bf_ui_kit::columns(ui, n, |cols| {
            for k in 0..PUBLIC_CATEGORIES {
                let ui = &mut cols[k % n];
                let share = if sum > 0 {
                    f64::from(weights[k]) / f64::from(sum) * 100.0
                } else {
                    0.0
                };
                let (n, points, done) = by_cat[k];
                let tip = i18n.tr_args(
                    "gov-tip-priority",
                    &[
                        ("weight", arg(weights[k].to_string())),
                        ("sum", arg(sum.to_string())),
                        ("share", arg(pct(i18n, share, 0))),
                        ("default", arg(DEFAULT_PRIORITY[k].to_string())),
                        ("works", arg(i18n.int(n as i64))),
                        (
                            "done",
                            arg(pct(
                                i18n,
                                if points > 0.0 {
                                    done / points * 100.0
                                } else {
                                    0.0
                                },
                                0,
                            )),
                        ),
                    ],
                );
                let label = i18n.tr_args(
                    &format!("gov-cat-{k}"),
                    &[("share", arg(pct(i18n, share, 0)))],
                );
                let step = control_row(ui, &label, |ui| {
                    stepper_typed(
                        ui,
                        &weights[k].to_string(),
                        STEP_VALUE_W,
                        &tip,
                        weights[k] > 0,
                        weights[k] < MAX_PRIORITY,
                        StepTips {
                            family: 'O',
                            id: &format!("gov.priority.{k}"),
                            row: k,
                        },
                        typed_int(i18n, weights[k].into(), 0, MAX_PRIORITY.into()),
                    )
                });
                if let Some(to) = step_to(step, weights[k].into(), 1, 1.0, 0, MAX_PRIORITY.into()) {
                    let mut new = weights;
                    new[k] = to as u8;
                    cx.commands.push(GameCommand::SetPublicPriority {
                        tag: cx.tag.to_owned(),
                        weights: new,
                    });
                    cx.drafts.touch(cx.snap.tick);
                    cx.drafts.priority = Some(new);
                    cx.drafts.weights_taken = Some(true);
                }
            }
        });
    });
    if sum == 0 {
        bf_ui_kit::small(ui, &i18n.tr("gov-works-stopped"));
    }
    super::budget::pending_note(ui, cx);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_sim::econ::public::{EDUCATION, INFRASTRUCTURE};

    #[test]
    fn a_work_counts_in_the_category_of_the_rule() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        // Off, the monument's building is not in the catalogue.
        let data = bf_sim::data::GameData::load_with(&root, "monuments").expect("game data");
        let cat = &data.catalogue;
        let work = |key: &str| Work {
            kind: cat.building(key).expect("a building") as u16,
            state: 1,
            public: true,
            points: 10.0,
            left: 4.0,
        };
        let private = Work {
            public: false,
            ..work("railway")
        };
        let works = [
            work("railway"),
            work("school"),
            work("secondary_school"),
            work("university"),
            work("monument"),
            private,
        ];
        let by = by_category(cat, &works);
        assert_eq!(by[INFRASTRUCTURE], (1, 10.0, 6.0), "no monument here");
        assert_eq!(by[EDUCATION], (3, 30.0, 18.0), "every level of school");
        assert_eq!(by.iter().map(|c| c.0).sum::<usize>(), 4);
    }
}
