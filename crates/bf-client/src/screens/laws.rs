//! Government tab: laws. Drawn inside the government window (`government.rs`).
//!
//! Three columns: the law groups by category, each with the law in force; the laws of the chosen
//! group with their effects in words and numbers; and, for the chosen law, how each interest
//! group stands on it with the sum open term by term (the group's weight on an effect times the
//! law's distance from neutral). There is no ideology behind a stance: the terms are all of it.
//! A law not in force is compared with the one in force, effect by effect.

use bf_i18n::{Arg, I18n};
use bf_sim::politics::Scope;
use bf_ui_kit::theme::{sans, sans_medium, sans_semibold};
use bf_ui_kit::tokens::{size, space};
use bf_ui_kit::{Button, ButtonSize, figure, ink};
use egui::text::LayoutJob;
use egui::{Align2, Color32, Rect, Sense, Ui, Vec2};

use super::government::TabContext;
use crate::forces_view::{LAW_JANUARIES, LawArmy};
use crate::keys::{self, id};
use crate::laws_view::{Blocked, Catalogue, LawsView, Reading, Stance, reading};
use bf_sim::game::GameCommand;
use bf_sim::polity::Enactor;

/// Width of the group list and of the stances column; the laws take the rest.
const GROUPS_W: f32 = 236.0;
const STANCES_W: f32 = 384.0;
/// Height of a row in the group list.
const ROW_H: f32 = 40.0;

/// What the player picked, kept per country while the game runs.
#[derive(Clone, Copy, Debug, Default)]
struct Picked {
    group: usize,
    law: Option<usize>,
    /// Law proposed and the tick it was proposed on: pending until the simulation moves on.
    sent: Option<(usize, u64)>,
}

/// Where what the player picked for `tag` is kept.
fn picked_id(tag: &str) -> egui::Id {
    egui::Id::unique(("laws-tab", tag))
}

/// Whether the country's laws have the group `key`.
pub fn has_group(cx: &TabContext<'_>, key: &str) -> bool {
    Catalogue::shared()
        .and_then(|c| c.country(cx.tag, cx.snap.laws.as_deref()))
        .is_some_and(|view| (0..view.group_count()).any(|g| view.group_key(g) == key))
}

/// The movement for the insurance of the deposits: the level of the households' confidence at and
/// below which it grows, and its support, per mille. `None` without the law or the campaign.
pub fn deposit_movement(cx: &TabContext<'_>) -> Option<(i32, u16)> {
    let view = Catalogue::shared()?.country(cx.tag, cx.snap.laws.as_deref())?;
    let fear = bf_sim::politics::indicator_index("bank_fear")?;
    let (_, bound, support) = view.movement_for("deposit_insurance", fear)?;
    Some((-bound, support))
}

/// Picks the law group `key` for the next time the tab shows.
pub fn open_group(ctx: &egui::Context, cx: &TabContext<'_>, key: &str) {
    let Some(view) = Catalogue::shared().and_then(|c| c.country(cx.tag, cx.snap.laws.as_deref()))
    else {
        return;
    };
    if let Some(group) = (0..view.group_count()).find(|g| view.group_key(*g) == key) {
        ctx.data_mut(|d| {
            let picked = d.get_temp_mut_or_default::<Picked>(picked_id(cx.tag));
            picked.group = group;
            picked.law = None;
        });
    }
}

pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let i18n = cx.i18n;
    let Some(view) = Catalogue::shared().and_then(|c| c.country(cx.tag, cx.snap.laws.as_deref()))
    else {
        bf_ui_kit::muted(ui, &i18n.tr("laws-missing"));
        return;
    };
    let id = picked_id(cx.tag);
    let mut picked: Picked = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    if picked.group >= view.group_count() {
        picked = Picked::default();
    }
    // A command applies on the next tick; until then the snapshot does not show it.
    picked.sent = picked.sent.filter(|&(_, tick)| tick == cx.snap.tick);
    let view = view.with_sent(picked.sent.map(|(l, _)| l));
    let law = picked
        .law
        .filter(|&l| view.law_group(l) == picked.group)
        .or_else(|| view.in_force(picked.group))
        .unwrap_or_else(|| view.laws_of(picked.group)[0]);

    let forces = cx.snap.forces.as_deref();
    let armies = forces.map_or(&[][..], |f| &f.by_law);
    // The men the budget pays today (OB1 A).
    let paid = forces.and_then(|f| f.budget.as_ref()).map(|b| b.afford);
    let army = armies.iter().find(|a| a.law == law).map(|a| (a, paid));

    // The window scrolls as a whole; the columns scroll each on their own inside the height
    // left in it.
    // A little short of the window, so its own scroll bar never shows and steals width.
    let height = (ui.available_height() - space::SM).max(360.0);
    let width = ui.available_width();
    // Four gaps around the two dividers, and the dividers. On a narrow window the stances give
    // up width first, then the laws, down to what still reads.
    let room = width - GROUPS_W - 4.0 * space::LG - 2.0;
    let stances_w = (room - 260.0).clamp(240.0, STANCES_W);
    let laws_w = (room - stances_w).max(240.0);
    ui.spacing_mut().item_spacing.x = space::LG;
    ui.horizontal_top(|ui| {
        column(ui, "laws-groups", GROUPS_W, height, |ui| {
            groups(ui, i18n, &view, &mut picked);
        });
        divider_v(ui, height);
        column(ui, "laws-laws", laws_w, height, |ui| {
            laws(
                ui,
                i18n,
                &view,
                armies,
                picked.group,
                law,
                &mut picked,
                |ui| {
                    if let Some(v) = cx.view {
                        super::migration_law::show(ui, cx, v);
                    }
                },
            );
        });
        divider_v(ui, height);
        column(ui, "laws-stances", stances_w, height, |ui| {
            if let Some(command) = stances(ui, i18n, &view, army, law) {
                cx.commands.push(command);
                picked.sent = Some((law, cx.snap.tick));
            }
        });
    });
    ui.data_mut(|d| d.insert_temp(id, picked));
}

fn column(ui: &mut Ui, id: &str, width: f32, height: f32, add: impl FnOnce(&mut Ui)) {
    let layout = egui::Layout::top_down(egui::Align::Min);
    ui.allocate_ui_with_layout(Vec2::new(width, height), layout, |ui| {
        ui.set_width(width);
        ui.set_height(height);
        bf_ui_kit::dossier::scroll(ui, id, true, |ui| {
            ui.set_width(width - space::MD);
            ui.spacing_mut().item_spacing = Vec2::new(space::SM, space::SM);
            add(ui);
        });
    });
}

fn divider_v(ui: &mut Ui, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, height), Sense::hover());
    ui.painter().rect_filled(rect, 0, ink(ui).border);
}

// ---------------------------------------------------------------------------------------------
// Column 1: categories and law groups

fn groups(ui: &mut Ui, i18n: &I18n, view: &LawsView, picked: &mut Picked) {
    if let Some(live) = view.live() {
        pair_line(
            ui,
            &i18n.tr("laws-legitimacy"),
            &crate::text::pct_text(i18n, percent(i18n, i32::from(live.legitimacy))),
            ink(ui).text,
        );
        if live.movements.is_empty() {
            bf_ui_kit::small(ui, &i18n.tr("laws-movements-none"));
        }
        for (kind, m) in &live.movements {
            let name = i18n.tr(&format!(
                "movement-{}",
                view.movement_key(usize::from(*kind))
            ));
            pair_line(
                ui,
                &name,
                &i18n.tr_args(
                    "laws-movement-support",
                    &[("value", Arg::String(percent(i18n, i32::from(m.support))))],
                ),
                ink(ui).accent,
            );
        }
        bf_ui_kit::gap(ui, space::XS);
    }
    for (category, groups) in view.categories() {
        if groups.is_empty() {
            continue;
        }
        bf_ui_kit::gap(ui, space::XS);
        bf_ui_kit::caption(ui, &i18n.tr(&format!("law-category-{category}")));
        for g in groups {
            let name = i18n.tr(&format!("law-group-{}", view.group_key(g)));
            let mut current = match view.in_force(g) {
                Some(l) => i18n.tr(&format!("law-{}", view.law_key(l))),
                None => i18n.tr("laws-not-held"),
            };
            if view.laws_of(g).iter().any(|&l| view.is_pending(l)) {
                current = i18n.tr_args("laws-row-pending", &[("law", Arg::String(current))]);
            }
            let held = view.in_force(g).is_some();
            let row = group_row(ui, &name, &current, picked.group == g, held);
            let key = view.group_key(g);
            if row.clicked() || keys::item(ui, 'H', format!("laws.group.{key}"), key, row.rect) {
                picked.group = g;
                picked.law = None;
            }
        }
    }
}

fn group_row(
    ui: &mut Ui,
    title: &str,
    subtitle: &str,
    selected: bool,
    held: bool,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click());
    let label = format!("{title}: {subtitle}");
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, true, selected, label.clone())
    });
    let fill = if selected {
        ink(ui).accent_soft
    } else if response.hovered() {
        ink(ui).hover
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 0, fill);
    if selected {
        painter.rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
            0,
            ink(ui).accent,
        );
    }
    let x = rect.left() + space::MD;
    let w = rect.width() - space::MD * 1.5;
    painter.galley(
        egui::pos2(x, rect.top() + 4.0),
        one_line(ui, title, sans_semibold(size::SMALL), ink(ui).text, w),
        ink(ui).text,
    );
    let sub = if held {
        ink(ui).text_muted
    } else {
        ink(ui).text_faint
    };
    painter.galley(
        egui::pos2(x, rect.top() + 21.0),
        one_line(ui, subtitle, sans(size::HINT), sub, w),
        sub,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One line of text cut with an ellipsis at `width`.
pub(super) fn one_line(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    ui.painter().layout_job(job)
}

// ---------------------------------------------------------------------------------------------
// Column 2: the laws of the group

/// `migration` draws the migration law, under the laws of the group it adds to.
#[allow(clippy::too_many_arguments)]
fn laws(
    ui: &mut Ui,
    i18n: &I18n,
    view: &LawsView,
    armies: &[LawArmy],
    group: usize,
    law: usize,
    picked: &mut Picked,
    migration: impl FnOnce(&mut Ui),
) {
    bf_ui_kit::heading(
        ui,
        &i18n.tr(&format!("law-group-{}", view.group_key(group))),
    );
    let current = view.in_force(group);
    if current.is_none() {
        bf_ui_kit::small(ui, &i18n.tr("laws-not-held-hint"));
    }
    for l in view.laws_of(group) {
        let army = armies.iter().find(|a| a.law == l);
        let card = law_card(ui, i18n, view, army, l, l == law, Some(l) == current);
        let key = view.law_key(l);
        if card.clicked() || keys::item(ui, 'Y', format!("laws.law.{key}"), key, card.rect) {
            picked.group = group;
            picked.law = Some(l);
        }
    }
    if view.group_key(group) == super::migration_law::GROUP {
        bf_ui_kit::gap(ui, space::SM);
        migration(ui);
    }
    let changes = view.changes_in(group);
    if !changes.is_empty() {
        bf_ui_kit::gap(ui, space::SM);
        bf_ui_kit::caption(ui, &i18n.tr("laws-history"));
        for (date, from, to, by) in changes {
            let by = match by {
                Enactor::Command => i18n.tr("laws-by-command"),
                Enactor::Groups => i18n.tr("laws-by-groups"),
                // H7b: a law the movement won led by a character names it.
                Enactor::Led(m, ch) if crate::characters_view::name_of(ch).is_some() => i18n
                    .tr_args(
                        "laws-by-led",
                        &[
                            (
                                "movement",
                                Arg::String(i18n.tr(&format!(
                                    "movement-{}",
                                    view.movement_key(usize::from(m))
                                ))),
                            ),
                            (
                                "name",
                                Arg::String(
                                    crate::characters_view::name_of(ch).unwrap_or_default(),
                                ),
                            ),
                        ],
                    ),
                Enactor::Movement(m) | Enactor::Led(m, _) => i18n.tr_args(
                    "laws-by-movement",
                    &[(
                        "movement",
                        Arg::String(
                            i18n.tr(&format!("movement-{}", view.movement_key(usize::from(m)))),
                        ),
                    )],
                ),
            };
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "laws-history-line",
                    &[
                        ("date", Arg::String(crate::text::date_long(i18n, date))),
                        (
                            "from",
                            Arg::String(i18n.tr(&format!("law-{}", view.law_key(from)))),
                        ),
                        (
                            "to",
                            Arg::String(i18n.tr(&format!("law-{}", view.law_key(to)))),
                        ),
                        ("by", Arg::String(by)),
                    ],
                ),
            );
        }
    }
    if current.is_some()
        && let Some(source) = &view.source
    {
        bf_ui_kit::gap(ui, space::SM);
        bf_ui_kit::caption(ui, &i18n.tr("laws-source"));
        bf_ui_kit::small(ui, source);
    }
}

fn law_card(
    ui: &mut Ui,
    i18n: &I18n,
    view: &LawsView,
    army: Option<&LawArmy>,
    law: usize,
    selected: bool,
    in_force: bool,
) -> egui::Response {
    let key = view.law_key(law);
    let name = i18n.tr(&format!("law-{key}"));
    let fill = if selected {
        ink(ui).accent_soft
    } else {
        ink(ui).raised
    };
    let frame = bf_ui_kit::card_frame()
        .fill(fill)
        .inner_margin(egui::Margin::same(space::MD as i8));
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = space::XS;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(&name)
                    .font(sans_semibold(size::BODY))
                    .color(ink(ui).text),
            );
            if in_force {
                bf_ui_kit::badge(ui, &i18n.tr("laws-in-force"), bf_ui_kit::Tone::Accent);
            } else if view.is_pending(law) {
                bf_ui_kit::badge(ui, &i18n.tr("laws-pending"), bf_ui_kit::Tone::Neutral);
            }
            if view.is_targeted(law) {
                bf_ui_kit::badge(ui, &i18n.tr("laws-targeted"), bf_ui_kit::Tone::Danger);
            }
        });
        bf_ui_kit::small(ui, &i18n.tr(&format!("law-{key}-desc")));
        let effects = view.effects(law);
        if effects.is_empty() {
            bf_ui_kit::small(ui, &i18n.tr("laws-no-effects"));
        }
        for e in effects {
            effect_line(
                ui,
                i18n,
                e.effect,
                &value_text(i18n, e.effect, e.value),
                ink(ui).text,
            );
        }
        if let Some(a) = army {
            let target = i18n.int(a.target);
            pair_line(ui, &i18n.tr("laws-army-size"), &target, ink(ui).text);
        }
        let scopes: Vec<String> = view
            .scopes(law)
            .into_iter()
            .map(|s| {
                i18n.tr(match s {
                    Scope::Metropole => "laws-scope-metropole",
                    Scope::Targeted => "laws-scope-targeted",
                    Scope::Colonies => "laws-scope-colonies",
                })
            })
            .collect();
        ui.label(
            egui::RichText::new(scopes.join(" · "))
                .font(sans(size::CAPTION))
                .color(ink(ui).text_faint),
        );
    });
    let rect = inner.response.rect;
    if selected {
        // The same mark as the group's, in the list at the left.
        let mark = Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height()));
        ui.painter().rect_filled(mark, 0, ink(ui).accent);
    }
    let response = ui.interact(
        rect,
        ui.make_persistent_id(("law-card", law)),
        Sense::click(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, true, selected, name.clone())
    });
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// "Effect name ........ value", the name wrapping and the value pinned right.
fn effect_line(ui: &mut Ui, i18n: &I18n, effect: usize, value: &str, value_color: Color32) {
    let name = i18n.tr(&format!(
        "law-effect-{}",
        bf_sim::politics::effect_kind(effect).key
    ));
    pair_line(ui, &name, value, value_color);
}

fn pair_line(ui: &mut Ui, left: &str, right: &str, right_color: Color32) {
    let width = ui.available_width();
    // Only the numbers are typed: a value in words would take the name's room.
    let right_font = if right.chars().any(|c| c.is_ascii_digit()) {
        figure(ui, sans_medium(size::SMALL))
    } else {
        sans_medium(size::SMALL)
    };
    let right_g = ui
        .painter()
        .layout_no_wrap(right.to_owned(), right_font, right_color);
    let left_w = (width - right_g.size().x - space::MD).max(60.0);
    let left_g = ui.painter().layout(
        left.to_owned(),
        sans(size::SMALL),
        ink(ui).text_muted,
        left_w,
    );
    let h = left_g.size().y.max(right_g.size().y);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let painter = ui.painter();
    painter.galley(rect.min, left_g, ink(ui).text_muted);
    painter.galley(
        egui::pos2(rect.right() - right_g.size().x, rect.top()),
        right_g,
        right_color,
    );
}

// ---------------------------------------------------------------------------------------------
// Column 3: the chosen law, its comparison with the law in force, and the stances

/// The land army in peace the chosen conscription law asks for, and how far the next Januaries
/// take it (1a, `peace_army_by_class`). `paid`: the men the budget pays today.
fn law_army(ui: &mut Ui, i18n: &I18n, a: &LawArmy, paid: Option<i64>) {
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::caption(ui, &i18n.tr("forces-by-class"));
    let januaries = [("januaries", Arg::Num(LAW_JANUARIES as f64))];
    for (name, men) in [
        (i18n.tr("forces-by-class-here"), a.here),
        (i18n.tr("laws-army-target"), a.target),
        (i18n.tr("forces-by-class-next"), a.next),
        (i18n.tr_args("laws-army-later", &januaries), a.later),
    ] {
        bf_ui_kit::stat_row(ui, &name, &i18n.int(men));
    }
    bf_ui_kit::small(ui, &i18n.tr("laws-army-note"));
    if let Some(paid) = paid.filter(|&p| p < a.next.max(a.later)) {
        let men = [("men", Arg::String(i18n.int(paid)))];
        bf_ui_kit::small(ui, &i18n.tr_args("laws-army-budget", &men));
    }
}

/// Returns the command when the player proposes the law.
fn stances(
    ui: &mut Ui,
    i18n: &I18n,
    view: &LawsView,
    army: Option<(&LawArmy, Option<i64>)>,
    law: usize,
) -> Option<GameCommand> {
    let mut out = None;
    let in_force = view.in_force(view.law_group(law)) == Some(law);
    bf_ui_kit::heading(ui, &i18n.tr(&format!("law-{}", view.law_key(law))));
    let stances = view.stances(law);
    if !in_force && let Some(b) = LawsView::balance(&stances) {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "laws-balance",
                &[
                    ("for", Arg::String(percent(i18n, b.for_ as i32))),
                    ("against", Arg::String(percent(i18n, b.against as i32))),
                ],
            ),
        );
        // What the balance means for the law, in words.
        let reading = if b.for_ == 0 {
            "laws-balance-none"
        } else if b.against > b.for_ {
            "laws-balance-minority"
        } else {
            "laws-balance-majority"
        };
        ui.label(
            egui::RichText::new(i18n.tr(reading))
                .font(sans(size::SMALL))
                .color(if b.against > b.for_ {
                    ink(ui).danger
                } else {
                    ink(ui).positive
                }),
        );
    }
    match view.propose(law) {
        Ok(command) => {
            let propose = Button::primary(&i18n.tr("laws-propose"))
                .size(ButtonSize::Small)
                .show(ui);
            let propose = propose.on_hover_text(keys::tip(
                ui.ctx(),
                &i18n.tr("laws-propose"),
                id::PROPOSE_LAW,
            ));
            if keys::pressed(ui, id::PROPOSE_LAW, &propose)
                || keys::fired(ui.ctx(), id::PROPOSE_LAW)
            {
                out = Some(command);
            }
        }
        Err(why) => {
            Button::primary(&i18n.tr("laws-propose"))
                .size(ButtonSize::Small)
                .enabled(false)
                .show(ui)
                .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr(why.key())));
            if why == Blocked::Pending {
                bf_ui_kit::small(ui, &i18n.tr(why.key()));
            }
        }
    }

    if !in_force {
        bf_ui_kit::small(ui, &i18n.tr("laws-effects-inert"));
    }

    let changes = view.changes(law);
    if !in_force && let Some(current) = view.in_force(view.law_group(law)) {
        bf_ui_kit::gap(ui, space::XS);
        bf_ui_kit::caption(ui, &i18n.tr("laws-changes"));
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "laws-changes-from",
                &[(
                    "law",
                    Arg::String(i18n.tr(&format!("law-{}", view.law_key(current)))),
                )],
            ),
        );
        if changes.is_empty() {
            bf_ui_kit::small(ui, &i18n.tr("laws-changes-none"));
        }
        for c in &changes {
            let text = format!(
                "{} → {}",
                value_text(i18n, c.effect, c.from),
                value_text(i18n, c.effect, c.to)
            );
            effect_line(ui, i18n, c.effect, &text, ink(ui).text);
        }
    }

    if let Some((army, paid)) = army {
        law_army(ui, i18n, army, paid);
    }

    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::caption(ui, &i18n.tr("laws-stances"));
    bf_ui_kit::small(
        ui,
        &i18n.tr(if in_force {
            "laws-stances-hint"
        } else {
            "laws-stances-hint-change"
        }),
    );
    for s in &stances {
        bf_ui_kit::divider(ui);
        stance(ui, i18n, view, s);
    }
    out
}

fn stance(ui: &mut Ui, i18n: &I18n, view: &LawsView, s: &Stance) {
    let key = view.interest_group_key(s.group);
    let name = i18n.tr(&format!("ig-{key}"));
    let total = s.total;
    let (word, tone) = match total.signum() {
        1 => ("laws-stance-for", ink(ui).positive),
        -1 => ("laws-stance-against", ink(ui).danger),
        _ => ("laws-stance-indifferent", ink(ui).text_faint),
    };
    let inner = ui.vertical(|ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = space::XXS;
        // Header: name, then the total and what it means.
        let width = ui.available_width();
        let right = format!("{} {}", points(i18n, total), i18n.tr(word));
        let name = match s.clout {
            Some(c) => i18n.tr_args(
                "laws-group-clout",
                &[
                    ("group", Arg::String(name.clone())),
                    ("clout", Arg::String(percent(i18n, i32::from(c)))),
                ],
            ),
            None => name.clone(),
        };
        let right_g = ui
            .painter()
            .layout_no_wrap(right, sans_semibold(size::SMALL), tone);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
        let name_g = one_line(
            ui,
            &name,
            sans_semibold(size::SMALL),
            ink(ui).text,
            width - right_g.size().x - space::MD,
        );
        ui.painter().galley(rect.min, name_g, ink(ui).text);
        ui.painter().galley(
            egui::pos2(rect.right() - right_g.size().x, rect.top()),
            right_g,
            tone,
        );
        if s.terms.is_empty() {
            ui.label(
                egui::RichText::new(i18n.tr("laws-terms-none"))
                    .font(sans(size::CAPTION))
                    .color(ink(ui).text_faint),
            );
        }
        for t in &s.terms {
            let effect = i18n.tr(&format!(
                "law-effect-{}",
                bf_sim::politics::effect_kind(t.effect).key
            ));
            // weight × how far the effect moves = term, or the term alone.
            let sum = if t.weight == 0 {
                points(i18n, t.value)
            } else {
                format!(
                    "{} × {} = {}",
                    signed_int(t.weight.into()),
                    points(i18n, t.delta.into()),
                    points(i18n, t.value)
                )
            };
            term_line(ui, &effect, &sum);
        }
    });
    inner
        .response
        .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr(&format!("ig-{key}-desc"))));
}

fn term_line(ui: &mut Ui, left: &str, right: &str) {
    let width = ui.available_width();
    let right_g = ui.painter().layout(
        right.to_owned(),
        figure(ui, sans(size::HINT)),
        ink(ui).text,
        width * 0.6,
    );
    let left_w = (width - right_g.size().x - space::SM).max(40.0);
    let left_g = ui.painter().layout(
        left.to_owned(),
        sans(size::HINT),
        ink(ui).text_muted,
        left_w,
    );
    let h = left_g.size().y.max(right_g.size().y);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let painter = ui.painter();
    painter.galley(rect.min, left_g, ink(ui).text_muted);
    let rg = right_g.size();
    painter.galley(
        Align2::RIGHT_TOP
            .anchor_size(egui::pos2(rect.right(), rect.top()), rg)
            .min,
        right_g,
        ink(ui).text,
    );
}

// ---------------------------------------------------------------------------------------------
// Numbers

/// An effect's value in words: a ceiling, a share or a multiplier.
fn value_text(i18n: &I18n, effect: usize, value: i32) -> String {
    match reading(effect, value) {
        Reading::NoCap => i18n.tr("laws-value-no-cap"),
        Reading::Cap(v) => i18n.tr_args(
            "laws-value-cap",
            &[("value", Arg::String(percent(i18n, v)))],
        ),
        Reading::Share(v) => i18n.tr_args(
            "laws-value-share",
            &[("value", Arg::String(percent(i18n, v)))],
        ),
        Reading::Multiplier(v) => i18n.tr_args(
            "laws-value-multiplier",
            &[(
                "value",
                Arg::String(i18n.decimal(f64::from(v) / 1000.0, if v % 100 == 0 { 1 } else { 2 })),
            )],
        ),
    }
}

/// Per mille as a percentage, with a decimal only when it has one.
fn percent(i18n: &I18n, per_mille: i32) -> String {
    let digits = usize::from(per_mille % 10 != 0);
    let s = i18n.decimal(f64::from(per_mille.abs()) / 10.0, digits);
    if per_mille < 0 { format!("−{s}") } else { s }
}

/// A stance or a term in points: weight × percentage points, signed.
fn points(i18n: &I18n, per_mille: i64) -> String {
    let digits = usize::from(per_mille % 10 != 0);
    let s = i18n.decimal(per_mille.unsigned_abs() as f64 / 10.0, digits);
    match per_mille.signum() {
        1 => format!("+{s}"),
        -1 => format!("−{s}"),
        _ => s,
    }
}

fn signed_int(v: i64) -> String {
    match v.signum() {
        1 => format!("+{v}"),
        -1 => format!("−{}", v.unsigned_abs()),
        _ => "0".into(),
    }
}
