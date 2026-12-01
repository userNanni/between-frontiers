//! The grant of the citizen's status to a colonial community (CM3, switch `community_support`,
//! `docs/borders.pt-BR.md` section 12): the Agendas' decision, rare and with no way back, in two
//! steps with a restore point first. For each colonial unit of the player's, its support and
//! mobilization against the marks, and its communities with their people, the support for the
//! movement, the movement's organization and the loyal one; a community picked shows what the
//! grant does before it is confirmed (`GameCommand::GrantStatus`, sent in `screens/game.rs`).

use bf_i18n::{Arg, I18n};
use bf_ui_kit::theme::sans;
use bf_ui_kit::tokens::radius;
use bf_ui_kit::tokens::{color, size, space};
use bf_ui_kit::{Button, ButtonSize};
use egui::{Align2, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};

use super::journal::Response;
use crate::keys;
use crate::status_view::{StatusLine, StatusUnit, StatusView};
use crate::world::World;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// The unit shown (the first, strongest movement, by default) and the community picked, waiting
/// for its confirmation: (unit, community).
#[derive(Clone, Debug, Default)]
pub struct StatusUi {
    pub unit: Option<String>,
    pub confirming: Option<(String, u16)>,
    /// Bring the second step into view on the next frame.
    pub scroll: bool,
}

/// The button's label in the Agendas.
pub fn open_label(i18n: &I18n, v: &StatusView) -> String {
    i18n.tr_args(
        "status-open",
        &[
            ("n", arg(i18n.int(v.grantable() as i64))),
            ("count", Arg::Num(v.grantable() as f64)),
        ],
    )
}

/// "Kikuyu animists": the culture and religion names, as the population screen gives them.
pub fn community_name(i18n: &I18n, l: &StatusLine) -> String {
    i18n.tr_args(
        "community",
        &[
            ("culture", arg(i18n.tr(&format!("culture-{}", l.culture)))),
            (
                "religion",
                arg(i18n.tr(&format!("religion-{}", l.religion))),
            ),
        ],
    )
}

fn per_mille(i18n: &I18n, x: u16) -> String {
    i18n.tr_args(
        "status-per-mille",
        &[("value", arg(i18n.int(i64::from(x))))],
    )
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

fn wrap(ui: &mut Ui, text: String, tint: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text).font(sans(size::SMALL)).color(tint)).wrap());
}

pub fn show(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    v: &StatusView,
    st: &mut StatusUi,
    out: &mut Response,
) {
    ui.spacing_mut().item_spacing.y = space::SM;
    // The title and what the grant is, at the head of the scroll that holds the colony shown.
    let head = |ui: &mut Ui| {
        bf_ui_kit::title(ui, &i18n.tr("status-title"));
        wrap(ui, i18n.tr("status-basis"), color::TEXT_MUTED);
    };
    if v.units.is_empty() {
        head(ui);
        bf_ui_kit::muted(ui, &i18n.tr("status-none"));
        return;
    }
    let shown = st
        .unit
        .as_deref()
        .and_then(|k| v.units.iter().find(|u| u.unit == k))
        .unwrap_or(&v.units[0])
        .clone();
    let body = ui.available_rect_before_wrap();
    if body.width() < TWO_COLUMNS {
        // Narrow: the colonies as buttons above the one shown, one scroll.
        egui::ScrollArea::vertical()
            .id_salt("status")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() - SCROLL_GUTTER);
                super::scroll_keys(ui);
                head(ui);
                bf_ui_kit::caption(ui, &i18n.tr("status-units"));
                ui.horizontal_wrapped(|ui| {
                    for (i, u) in v.units.iter().enumerate() {
                        let label = unit_label(i18n, u);
                        let b = if u.unit == shown.unit {
                            Button::primary(&label)
                        } else {
                            Button::secondary(&label)
                        }
                        .size(ButtonSize::Small)
                        .show(ui);
                        pick_unit(ui, i, u, b.clicked(), b.rect, st);
                    }
                });
                bf_ui_kit::gap(ui, space::SM);
                unit(ui, i18n, world, v, &shown, st, out);
            });
        return;
    }
    // Wide: the colonies listed on the left, the one picked on the right.
    let list = Rect::from_min_size(body.min, vec2(LIST_W, body.height()));
    let detail = Rect::from_min_max(pos2(list.right() + space::XL, body.top()), body.max);
    ui.painter().vline(
        list.right() + space::XL / 2.0,
        body.y_range(),
        Stroke::new(1.0, color::BORDER),
    );
    super::region(ui, list, |ui| {
        egui::ScrollArea::vertical()
            .id_salt("status-units")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(LIST_W - SCROLL_GUTTER);
                ui.spacing_mut().item_spacing.y = space::XS;
                bf_ui_kit::caption(ui, &i18n.tr("status-units"));
                for (i, u) in v.units.iter().enumerate() {
                    let row = unit_row(ui, i18n, u, u.unit == shown.unit);
                    pick_unit(ui, i, u, row.clicked(), row.rect, st);
                }
            });
    });
    super::region(ui, detail, |ui| {
        egui::ScrollArea::vertical()
            .id_salt("status-unit")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(detail.width() - SCROLL_GUTTER);
                ui.spacing_mut().item_spacing.y = space::SM;
                super::scroll_keys(ui);
                head(ui);
                unit(ui, i18n, world, v, &shown, st, out);
            });
    });
}

/// Wide enough for the list of colonies beside the one shown.
const TWO_COLUMNS: f32 = 680.0;
const LIST_W: f32 = 240.0;
const SCROLL_GUTTER: f32 = 16.0;

fn unit_label(i18n: &I18n, u: &StatusUnit) -> String {
    i18n.tr_args(
        "status-unit-button",
        &[
            ("unit", arg(crate::text::country_name(i18n, &u.unit))),
            ("support", arg(per_mille(i18n, u.support))),
        ],
    )
}

/// A colony picked by a click, or by Alt, U and its number (the first nine).
fn pick_unit(ui: &mut Ui, i: usize, u: &StatusUnit, clicked: bool, rect: Rect, st: &mut StatusUi) {
    let numbered = i < 9
        && keys::item(
            ui,
            'U',
            format!("journal.status.unit.{}", u.unit),
            &(i + 1).to_string(),
            rect,
        );
    if clicked || numbered {
        st.unit = Some(u.unit.clone());
        st.confirming = None;
    }
}

/// A colony in the list: its name on the left, the support for the movement on the right.
fn unit_row(ui: &mut Ui, i18n: &I18n, u: &StatusUnit, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click());
    let label = unit_label(i18n, u);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label.clone()));
    let p = ui.painter();
    let fill = if selected {
        color::ACCENT_SOFT
    } else if response.hovered() {
        color::SURFACE_HOVER
    } else {
        color::SURFACE_RAISED
    };
    p.rect(
        rect,
        radius::MD,
        fill,
        Stroke::new(
            1.0,
            if selected {
                color::ACCENT.gamma_multiply(0.7)
            } else {
                color::BORDER
            },
        ),
        egui::StrokeKind::Inside,
    );
    let value = per_mille(i18n, u.support);
    let right = p.text(
        pos2(rect.right() - space::SM, rect.center().y),
        Align2::RIGHT_CENTER,
        &value,
        sans(size::SMALL),
        color::TEXT_MUTED,
    );
    let name = crate::text::country_name(i18n, &u.unit);
    let room = right.left() - rect.left() - space::SM * 2.0;
    let (galley, _) = super::journal::one_line(p, &name, sans(size::SMALL), color::TEXT, room);
    p.galley(
        pos2(
            rect.left() + space::SM,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        color::TEXT,
    );
    response
}

fn unit(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    v: &StatusView,
    u: &StatusUnit,
    st: &mut StatusUi,
    out: &mut Response,
) {
    let mut n = 0usize;
    let name = crate::text::country_name(i18n, &u.unit);
    bf_ui_kit::heading(ui, &name);
    let states: Vec<String> = u
        .states
        .iter()
        .map(|s| super::war::state_name(i18n, world, *s))
        .collect();
    wrap(
        ui,
        i18n.tr_args("status-states", &[("list", arg(states.join(", ")))]),
        color::TEXT_MUTED,
    );
    bf_ui_kit::stat_row(ui, &i18n.tr("status-support"), &per_mille(i18n, u.support));
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("status-mobilized"),
        &i18n.tr_args(
            "status-mobilized-value",
            &[
                ("value", arg(per_mille(i18n, u.mobilized))),
                ("demand", arg(i18n.int(i64::from(v.demand_mark)))),
                ("revolt", arg(i18n.int(i64::from(v.revolt_mark)))),
            ],
        ),
    );
    egui::Grid::new(("status-lines", &u.unit))
        .num_columns(6)
        .striped(true)
        .spacing([space::LG, space::XS])
        .show(ui, |ui| {
            header(
                ui,
                i18n,
                &[
                    "status-col-community",
                    "status-col-people",
                    "status-col-support",
                    "status-col-organization",
                    "status-col-rival",
                    "status-col-status",
                ],
            );
            for l in &u.lines {
                ui.label(community_name(i18n, l));
                ui.label(i18n.compact(l.people as f64));
                ui.label(per_mille(i18n, l.support));
                ui.label(per_mille(i18n, l.organization));
                ui.label(per_mille(i18n, l.rival));
                if l.citizen {
                    ui.label(RichText::new(i18n.tr("status-citizen")).color(color::TEXT_MUTED));
                } else if l.granted {
                    ui.label(RichText::new(i18n.tr("status-granted")).color(color::ACCENT));
                } else {
                    n += 1;
                    let picked = st.confirming.as_ref() == Some(&(u.unit.clone(), l.id));
                    let label = i18n.tr("status-grant");
                    let b = if picked {
                        Button::primary(&label)
                    } else {
                        Button::secondary(&label)
                    }
                    .size(ButtonSize::Small)
                    .show(ui);
                    if b.clicked()
                        || keys::item(
                            ui,
                            'G',
                            format!("journal.status.{}.{}", u.unit, l.id),
                            &n.to_string(),
                            b.rect,
                        )
                    {
                        st.confirming = Some((u.unit.clone(), l.id));
                        st.scroll = true;
                    }
                }
                ui.end_row();
            }
        });
    if u.lines.iter().any(|l| l.granted) {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "status-granted-note",
                &[("year", arg(v.acts_in.to_string()))],
            ),
        );
    }
    // The second step, under the unit's table: what the grant does, and no way back.
    let Some(l) = st
        .confirming
        .as_ref()
        .filter(|(unit, _)| *unit == u.unit)
        .and_then(|(_, id)| {
            u.lines
                .iter()
                .find(|l| l.id == *id && !l.citizen && !l.granted)
        })
    else {
        return;
    };
    let community = community_name(i18n, l);
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::caption(
        ui,
        &i18n.tr_args(
            "status-confirm-title",
            &[
                ("community", arg(community)),
                ("unit", arg(crate::text::country_name(i18n, &u.unit))),
            ],
        ),
    );
    let rival_after = l.rival.saturating_add(v.rival_on_status).min(1000);
    for line in [
        i18n.tr_args(
            "status-effect-cause",
            &[
                ("support", arg(per_mille(i18n, l.support))),
                ("years", Arg::Num(f64::from(v.half_life))),
            ],
        ),
        i18n.tr_args(
            "status-effect-rival",
            &[
                ("before", arg(per_mille(i18n, l.rival))),
                ("after", arg(per_mille(i18n, rival_after))),
            ],
        ),
        i18n.tr_args(
            "status-effect-unit",
            &[("year", arg(v.acts_in.to_string()))],
        ),
    ] {
        wrap(ui, format!("•  {line}"), color::TEXT);
    }
    wrap(ui, i18n.tr("status-effect-final"), color::DANGER);
    let (unit_key, id) = (u.unit.clone(), l.id);
    ui.horizontal(|ui| {
        let yes = Button::danger(&i18n.tr("status-confirm"))
            .size(ButtonSize::Small)
            .show(ui);
        if yes.clicked() || keys::single(ui, "journal.status.yes", 'Y', yes.rect) {
            out.grant_status = Some((unit_key, id));
            st.confirming = None;
            return;
        }
        let no = Button::ghost(&i18n.tr("journal-decision-cancel"))
            .size(ButtonSize::Small)
            .show(ui);
        if no.clicked() || keys::single(ui, "journal.status.no", 'N', no.rect) {
            st.confirming = None;
        }
        if std::mem::take(&mut st.scroll) {
            yes.scroll_to_me_animation(
                Some(egui::Align::Max),
                egui::style::ScrollAnimation::none(),
            );
        }
    });
}
