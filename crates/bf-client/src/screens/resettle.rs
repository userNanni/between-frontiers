//! The resettlement of a colonial war's unit (GC7, switch `resettlement`): the Agendas'
//! decision, rare, heavy and with no way back, in two steps with a restore point first. Before
//! the order it shows, for each state of the unit the player owns and holds, what moving its
//! rural people would cost: the people to move, the deaths a year among them, the treasury's
//! money and the rise of the movement's mobilization in the rest of the unit. After it, for each
//! order: the people to move, those moved, those dead and the money spent
//! (`GameCommand::Resettle`, sent in `screens/game.rs`).

use bf_i18n::{Arg, I18n};
use bf_ui_kit::theme::sans;
use bf_ui_kit::tokens::{color, size, space};
use bf_ui_kit::{Button, ButtonSize};
use egui::{RichText, Ui};

use super::journal::Response;
use crate::keys;
use crate::text::{country_article, money, with_article};
use crate::war_view::{Resettle, WarView};
use crate::world::World;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// The state whose order waits for its confirmation, if any (its region).
#[derive(Clone, Debug, Default)]
pub struct ResettleUi {
    pub confirming: Option<u32>,
}

/// The player's colonial wars with the rule on: (war id, resettlement).
pub fn wars(war: &WarView) -> Vec<(u32, &Resettle)> {
    war.wars
        .iter()
        .filter_map(|w| w.resettle.as_ref().map(|r| (w.id, r)))
        .filter(|(_, r)| !r.candidates.is_empty() || !r.orders.is_empty())
        .collect()
}

fn names(i18n: &I18n, r: &Resettle) -> [(&'static str, Arg<'static>); 2] {
    [
        ("country", arg(with_article(i18n, &r.colony))),
        ("article", arg(country_article(i18n, &r.colony))),
    ]
}

/// The button's label in the Agendas.
pub fn open_label(i18n: &I18n, r: &Resettle) -> String {
    let [a, b] = names(i18n, r);
    if r.orders.is_empty() {
        i18n.tr_args("resettle-open", &[a, b])
    } else {
        i18n.tr_args(
            "resettle-open-ordered",
            &[
                a,
                b,
                ("n", arg(i18n.int(r.orders.len() as i64))),
                ("count", Arg::Num(r.orders.len() as f64)),
            ],
        )
    }
}

fn header(ui: &mut Ui, i18n: &I18n, keys: &[&str]) {
    for key in keys {
        ui.label(
            RichText::new(i18n.tr(key))
                .font(sans(size::SMALL))
                .color(color::TEXT_MUTED),
        );
    }
    ui.end_row();
}

pub fn show(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    r: &Resettle,
    st: &mut ResettleUi,
    out: &mut Response,
) {
    ui.spacing_mut().item_spacing.y = space::SM;
    let pct = |per_mille: f64| super::budget::pct(i18n, per_mille / 10.0, 1);
    let state = |s: u16| super::war::state_name(i18n, world, s);
    bf_ui_kit::title(ui, &i18n.tr_args("resettle-title", &names(i18n, r)));
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "resettle-basis",
            &[
                ("share", arg(pct(f64::from(r.share)))),
                ("weeks", Arg::Num(f64::from(r.weeks))),
                ("cut", arg(pct(f64::from(r.recruit_cut)))),
                ("deaths", arg(pct(f64::from(r.deaths_per_mille)))),
            ],
        ),
    );
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("resettle-moved-now"),
        &i18n.tr_args(
            "resettle-moved-now-value",
            &[
                ("share", arg(pct(f64::from(r.moved_share)))),
                ("people", arg(i18n.int(r.unit_people))),
            ],
        ),
    );
    // Before the order: the states that may still be resettled, with their costs.
    bf_ui_kit::heading(ui, &i18n.tr("resettle-candidates"));
    if r.candidates.is_empty() {
        bf_ui_kit::small(ui, &i18n.tr("resettle-candidates-none"));
    } else {
        egui::Grid::new("resettle-candidates")
            .num_columns(6)
            .striped(true)
            .show(ui, |ui| {
                header(
                    ui,
                    i18n,
                    &[
                        "resettle-col-state",
                        "resettle-col-people",
                        "resettle-col-deaths",
                        "resettle-col-cost",
                        "resettle-col-rise",
                        "resettle-col-order",
                    ],
                );
                for (i, c) in r.candidates.iter().enumerate() {
                    ui.label(state(c.state));
                    ui.label(i18n.int(c.people as i64));
                    ui.label(i18n.int(c.deaths_year as i64));
                    ui.label(money(i18n, c.cost));
                    ui.label(i18n.tr_args(
                        "resettle-rise",
                        &[("value", arg(i18n.decimal(c.rise / 10.0, 1)))],
                    ));
                    let label = i18n.tr("resettle-order");
                    let b = if st.confirming == Some(c.region) {
                        Button::primary(&label)
                    } else {
                        Button::secondary(&label)
                    }
                    .size(ButtonSize::Small)
                    .show(ui);
                    if b.clicked()
                        || keys::item(
                            ui,
                            'R',
                            format!("journal.resettle.{}", c.region),
                            &(i + 1).to_string(),
                            b.rect,
                        )
                    {
                        st.confirming = Some(c.region);
                    }
                    ui.end_row();
                }
            });
        bf_ui_kit::small(ui, &i18n.tr("resettle-candidates-note"));
    }
    // The second step: the costs of the state picked, again, and no way back.
    if let Some(c) = st
        .confirming
        .and_then(|ri| r.candidates.iter().find(|c| c.region == ri))
    {
        bf_ui_kit::gap(ui, space::SM);
        ui.add(
            egui::Label::new(
                RichText::new(i18n.tr_args(
                    "resettle-confirm-explain",
                    &[
                        ("state", arg(state(c.state))),
                        ("people", arg(i18n.int(c.people as i64))),
                        ("weeks", Arg::Num(f64::from(r.weeks))),
                        ("deaths", arg(i18n.int(c.deaths_year as i64))),
                        ("cost", arg(money(i18n, c.cost))),
                        ("rise", arg(i18n.decimal(c.rise / 10.0, 1))),
                    ],
                ))
                .font(sans(size::SMALL))
                .color(color::DANGER),
            )
            .wrap(),
        );
        let region = c.region;
        ui.horizontal(|ui| {
            let yes = Button::primary(&i18n.tr("resettle-confirm"))
                .size(ButtonSize::Small)
                .show(ui);
            if yes.clicked() || keys::single(ui, "journal.resettle.yes", 'Y', yes.rect) {
                out.resettle = Some(region);
                st.confirming = None;
                return;
            }
            let no = Button::ghost(&i18n.tr("journal-decision-cancel"))
                .size(ButtonSize::Small)
                .show(ui);
            if no.clicked() || keys::single(ui, "journal.resettle.no", 'N', no.rect) {
                st.confirming = None;
            }
        });
    }
    // After the order: each one under way or done.
    if !r.orders.is_empty() {
        bf_ui_kit::heading(ui, &i18n.tr("resettle-orders"));
        egui::Grid::new("resettle-orders")
            .num_columns(6)
            .striped(true)
            .show(ui, |ui| {
                header(
                    ui,
                    i18n,
                    &[
                        "resettle-col-state",
                        "resettle-col-target",
                        "resettle-col-moved",
                        "resettle-col-dead",
                        "resettle-col-spent",
                        "resettle-col-status",
                    ],
                );
                for o in &r.orders {
                    ui.label(state(o.state));
                    ui.label(i18n.int(o.target as i64));
                    ui.label(i18n.int(o.moved as i64));
                    ui.label(i18n.int(o.dead as i64));
                    ui.label(money(i18n, o.spent));
                    ui.label(if o.waiting {
                        i18n.tr("resettle-status-waiting")
                    } else if o.weeks_left == 0 {
                        i18n.tr("resettle-status-done")
                    } else {
                        i18n.tr_args(
                            "resettle-status-weeks",
                            &[("weeks", Arg::Num(f64::from(o.weeks_left)))],
                        )
                    });
                    ui.end_row();
                }
            });
        bf_ui_kit::small(ui, &i18n.tr("resettle-orders-note"));
    }
}
