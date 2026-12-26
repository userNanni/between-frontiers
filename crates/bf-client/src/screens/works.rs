//! Government tab: the works (D8, `docs/state.pt-BR.md`), laid out as four questions.
//!
//! 1. **How the queue goes**: works under way, what is left to pay, last week's pace and what
//!    holds the whole queue back (one bottleneck for the country: the builders lack cement or
//!    steel, the treasury pays late, or points are dear), each said once.
//! 2. **The public works**, one line each in the order the points go to them: the building, the
//!    state, progress, when it is ready at this pace, and move up, move down or cancel (two
//!    steps). The order is the rule's (arrival) or the government's; "only my list" stops the
//!    rule from proposing works of its own (every category's priority at zero); below, the weight
//!    of each category in what it proposes (`works_weights`).
//! 3. **The private works** of the same queue, read only: the government has no hand on them
//!    (owner's decision O2), but they take points from the same builders.
//! 4. **Ordering a work**: a building first (with how many states take it and from what cost),
//!    then the state, with what it has of that building already, the cost and when it would be
//!    ready.

use bf_i18n::{Arg, I18n};
use bf_sim::econ::levers::{Bottleneck, WorkKey};
use bf_sim::econ::state::PUBLIC_CATEGORIES;
use bf_sim::game::GameCommand;
use bf_ui_kit::tokens::{radius, size, space};
use bf_ui_kit::{Button, ButtonSize, figure, ink};
use egui::{Align, Layout, Rect, RichText, Sense, Ui, vec2};
use laplace_schelling::calendar::Date;

use super::government::TabContext;
use crate::keys::{self, Tip};
use crate::text::money;
use crate::works_view::{WorkRow, WorksView};

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// Height of a line of the lists.
const ROW: f32 = 34.0;
/// Width of the progress bar.
const BAR: f32 = 90.0;

/// What the works tab keeps between frames.
#[derive(Clone, Debug, Default)]
pub struct WorksUi {
    /// A cancellation waiting for its second click.
    pub cancel: Option<WorkKey>,
    /// The building picked for a new work.
    pub kind: Option<u16>,
    /// The state of a new work, chosen on the map (map state id): the buildings that fit in it
    /// are the ones listed, and it comes first among the states.
    pub state: Option<u16>,
    /// A choice on the map asked for this frame.
    pub pick: Option<super::map_pick::Request>,
    /// The search over the buildings of "Mandar construir".
    pub search: String,
    /// Sectors folded in "Mandar construir" (`economy::BUILDING_GROUPS` indices).
    pub folded: Vec<u8>,
    /// "Mandar construir" lists the state's own factories (`state_industry`) instead of the
    /// public works.
    pub factories: bool,
    /// The priorities before "only my list" set them to zero, to give back.
    pub saved_priority: Option<[u8; PUBLIC_CATEGORIES]>,
    /// The private works' list is open.
    pub private_open: bool,
}

fn state_name(i18n: &I18n, world: Option<&crate::world::World>, state: u16) -> String {
    world
        .and_then(|w| w.states.get(usize::from(state).saturating_sub(1)))
        .map_or_else(|| "—".into(), |s| crate::text::state_name(i18n, &s.def))
}

fn share(i18n: &I18n, x: f64) -> String {
    crate::text::share_text(i18n, x, 0)
}

/// "March 1926": the month a work `weeks` from `today` is ready.
fn ready(i18n: &I18n, today: Date, weeks: i64) -> String {
    let d = Date::from_days(today.to_days() + weeks.max(0) * 7);
    i18n.tr_args(
        "works-ready-month",
        &[
            ("month", arg(i18n.tr(&format!("month-{}", d.month)))),
            ("year", arg(d.year.to_string())),
        ],
    )
}

/// What holds the queue back, in a sentence; `None` when nothing does.
fn bottleneck_line(i18n: &I18n, v: &WorksView) -> Option<String> {
    let key = match v.bottleneck {
        Bottleneck::None => return None,
        Bottleneck::Cement => "works-held-cement",
        Bottleneck::Steel => "works-held-steel",
        Bottleneck::Price => {
            // `met` is the base price over today's: today's is its inverse.
            let over = if v.met > 0.0 { 1.0 / v.met } else { 0.0 };
            return Some(i18n.tr_args("works-held-price", &[("price", arg(share(i18n, over)))]));
        }
        Bottleneck::Cash => {
            return Some(i18n.tr_args(
                "works-held-cash",
                &[
                    ("paid", arg(share(i18n, v.met))),
                    (
                        "short",
                        arg(v.short.map_or_else(|| "—".into(), |m| money(i18n, m))),
                    ),
                ],
            ));
        }
    };
    Some(i18n.tr_args(key, &[("met", arg(share(i18n, v.met)))]))
}

/// The rows in the order shown: the order the player set this tick, then the simulation's.
fn rows_in_order<'a>(view: &'a WorksView, draft: Option<&[WorkKey]>) -> Vec<&'a WorkRow> {
    let mut rows: Vec<&WorkRow> = view.rows.iter().collect();
    if let Some(order) = draft {
        let mut sorted = Vec::with_capacity(rows.len());
        for key in order {
            if let Some(j) = rows.iter().position(|r| r.key == *key) {
                sorted.push(rows.remove(j));
            }
        }
        sorted.extend(rows);
        rows = sorted;
    }
    rows
}

/// The font of a cell `w` wide: a number ("45 %", "US$ 3,2 mi") is typed on paper where it fits;
/// words and dates are not.
fn cell_font(ui: &Ui, text: &str, w: f32) -> egui::FontId {
    let sans = bf_ui_kit::theme::sans(size::SMALL);
    let number = text
        .trim_start_matches("US")
        .starts_with(|c: char| c.is_ascii_digit() || matches!(c, '$' | '−'));
    if !number {
        return sans;
    }
    let typed = figure(ui, sans.clone());
    let wide = ui
        .painter()
        .layout_no_wrap(text.to_owned(), typed.clone(), ink(ui).text);
    if wide.size().x <= w { typed } else { sans }
}

/// A text cell of a line, its left edge at `x` and `w` wide; never shortened.
fn cell(ui: &mut Ui, top: f32, x: f32, w: f32, text: &str, tint: egui::Color32, right: bool) {
    let r = Rect::from_min_size(egui::pos2(x, top), vec2(w, ROW));
    let layout = if right {
        Layout::right_to_left(Align::Center)
    } else {
        Layout::left_to_right(Align::Center)
    };
    ui.scope_builder(egui::UiBuilder::new().max_rect(r).layout(layout), |ui| {
        ui.add(
            egui::Label::new(RichText::new(text).font(cell_font(ui, text, w)).color(tint))
                .selectable(false)
                .wrap_mode(egui::TextWrapMode::Extend),
        );
    });
}

/// A name cell: shortened with an ellipsis when too long, whole on hover.
fn name_cell(ui: &mut Ui, top: f32, x: f32, w: f32, text: &str, tint: egui::Color32) {
    let r = Rect::from_min_size(egui::pos2(x, top), vec2(w, ROW));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(r)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .font(bf_ui_kit::theme::sans(size::SMALL))
                        .color(tint),
                )
                .selectable(false)
                .truncate(),
            );
        },
    );
}

/// Column widths of the public works' list: number, building, state, progress, ready, buttons.
struct Columns {
    num: f32,
    building: f32,
    state: f32,
    progress: f32,
    ready: f32,
}

impl Columns {
    const BUTTONS: f32 = 120.0;

    fn new(width: f32) -> Self {
        let num = 34.0;
        let progress = BAR + 56.0;
        let ready = 150.0;
        let rest = (width - num - progress - ready - Self::BUTTONS).max(200.0);
        Self {
            num,
            building: rest * 0.5,
            state: rest * 0.5,
            progress,
            ready,
        }
    }
}

pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let i18n = cx.i18n;
    let Some(view) = cx.snap.works.clone() else {
        bf_ui_kit::muted(ui, &i18n.tr(super::government::waiting_key(cx.snap)));
        return;
    };
    let world = cx.world;
    let today = cx.snap.date;
    ui.spacing_mut().item_spacing.y = space::XS;

    super::works_folder::strip(ui, cx, &view);
    // 1. How the queue goes.
    let width = ui.available_width();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = space::XL;
        let stat = |ui: &mut Ui, label: &str, value: &str| {
            ui.vertical(|ui| {
                bf_ui_kit::small(ui, label);
                ui.label(
                    RichText::new(value)
                        .font(figure(ui, bf_ui_kit::theme::sans_semibold(size::BODY)))
                        .color(ink(ui).text),
                );
            });
        };
        stat(
            ui,
            &i18n.tr("works-stat-public"),
            &view.rows.len().to_string(),
        );
        stat(
            ui,
            &i18n.tr("works-stat-private"),
            &view.private.len().to_string(),
        );
        stat(
            ui,
            &i18n.tr("works-stat-left"),
            &money(i18n, view.cost_left()),
        );
        stat(ui, &i18n.tr("works-stat-pace"), &share(i18n, view.pace));
    });
    match bottleneck_line(i18n, &view) {
        Some(line) => {
            ui.label(
                RichText::new(line)
                    .font(bf_ui_kit::theme::sans(size::SMALL))
                    .color(ink(ui).danger),
            );
        }
        None => {
            bf_ui_kit::small(ui, &i18n.tr("works-held-none"));
        }
    }
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::divider(ui);

    // 2. The public works.
    let draft = cx.drafts.works_order.clone();
    let rows = rows_in_order(&view, draft.as_ref().and_then(|d| d.as_deref()));
    let keys_now: Vec<WorkKey> = rows.iter().map(|r| r.key).collect();
    let mut new_order: Option<Option<Vec<WorkKey>>> = None;
    bf_ui_kit::heading(
        ui,
        &i18n.tr_args("works-queue", &[("n", arg(rows.len().to_string()))]),
    );
    bf_ui_kit::small(ui, &i18n.tr("works-basis"));
    // Works just asked for: the decision shows at once, and the queue takes them the next day.
    for a in &view.asked {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "works-asked-row",
                &[
                    (
                        "building",
                        arg(super::monuments::work_name(
                            i18n,
                            world,
                            &a.building,
                            a.state,
                        )),
                    ),
                    ("state", arg(state_name(i18n, world, a.state))),
                ],
            ),
        );
    }
    super::works_folder::order(ui, cx, &view);
    // With the folders on, the head above says whose the order is and changes it.
    let folders = super::works_folder::on(cx);
    ui.horizontal_wrapped(|ui| {
        let ordered = draft.as_ref().map_or(view.ordered, Option::is_some);
        let mut mode = ordered;
        let options = [
            (false, i18n.tr("works-order-arrival")),
            (true, i18n.tr("works-order-mine")),
        ];
        let tips = [
            Tip::Item('W', "works.order.arrival".into(), "arrival"),
            Tip::Item('W', "works.order.mine".into(), "mine"),
        ];
        if !folders {
            if keys::segmented(ui, &mut mode, &options, &tips) {
                new_order = Some(mode.then(|| keys_now.clone()));
            }
            ui.add_space(space::LG);
        }
        // With the folders on, it sits under the head that says whose the weights are.
        if !folders {
            only_mine(ui, cx);
        }
    });
    if let Some(v) = cx.view {
        bf_ui_kit::gap(ui, space::SM);
        super::works_weights::show(ui, cx, v);
        bf_ui_kit::gap(ui, space::SM);
    }
    bf_ui_kit::gap(ui, space::XS);

    let cols = Columns::new(width);
    if rows.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("works-none"));
    } else {
        // Header.
        let (head, _) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
        let mut x = head.left() + cols.num;
        let muted = ink(ui).text_muted;
        name_cell(
            ui,
            head.top(),
            x,
            cols.building,
            &i18n.tr("works-col-building"),
            muted,
        );
        x += cols.building;
        name_cell(
            ui,
            head.top(),
            x,
            cols.state,
            &i18n.tr("works-col-state"),
            muted,
        );
        x += cols.state;
        cell(
            ui,
            head.top(),
            x,
            cols.progress,
            &i18n.tr("works-col-progress"),
            muted,
            false,
        );
        x += cols.progress;
        cell(
            ui,
            head.top(),
            x,
            cols.ready,
            &i18n.tr("works-col-ready"),
            muted,
            false,
        );
    }
    let mut cancel: Option<WorkKey> = None;
    for (i, r) in rows.iter().enumerate() {
        let (line, _) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
        if i % 2 == 0 {
            ui.painter()
                .rect_filled(line, 0.0, ink(ui).hover.gamma_multiply(0.5));
        }
        let top = line.top();
        let mut x = line.left();
        let tint = ink(ui).text;
        cell(
            ui,
            top,
            x,
            cols.num - space::SM,
            &(i + 1).to_string(),
            ink(ui).text_muted,
            true,
        );
        x += cols.num;
        let mut building = super::monuments::work_name(i18n, world, &r.building, r.state);
        if r.fixed {
            building = i18n.tr_args("works-fixed", &[("building", arg(building))]);
        }
        name_cell(ui, top, x, cols.building - space::SM, &building, tint);
        x += cols.building;
        name_cell(
            ui,
            top,
            x,
            cols.state - space::SM,
            &state_name(i18n, world, r.state),
            tint,
        );
        x += cols.state;
        // Progress: a bar and the share done.
        let bar = Rect::from_min_size(egui::pos2(x, line.center().y - 3.0), vec2(BAR, 6.0));
        if bf_ui_kit::on_paper(ui) {
            super::gov_ui::share_bar(ui, bar, r.progress as f32, ink(ui).accent, true);
        } else {
            ui.painter().rect_filled(bar, radius::SM, ink(ui).hover);
            ui.painter().rect_filled(
                Rect::from_min_size(bar.min, vec2(BAR * r.progress.clamp(0.0, 1.0) as f32, 6.0)),
                radius::SM,
                ink(ui).accent,
            );
        }
        cell(
            ui,
            top,
            x + BAR + space::SM,
            cols.progress - BAR - space::SM,
            &share(i18n, r.progress),
            tint,
            false,
        );
        ui.interact(
            Rect::from_min_size(egui::pos2(x, top), vec2(cols.progress, ROW)),
            ui.make_persistent_id(("works-progress", i)),
            Sense::hover(),
        )
        .on_hover_text(i18n.tr_args(
            "works-progress-tip",
            &[
                ("done", arg(i18n.int(r.points.0.round() as i64))),
                ("points", arg(i18n.int(r.points.1.round() as i64))),
            ],
        ));
        x += cols.progress;
        let when = if r.stopped {
            i18n.tr("works-stopped-occupied")
        } else {
            ready(i18n, today, r.weeks)
        };
        cell(ui, top, x, cols.ready, &when, tint, false);
        let tip = i18n.tr_args(
            "works-ready-tip",
            &[
                ("weeks", arg(r.weeks.to_string())),
                ("full", arg(r.weeks_full.to_string())),
                ("cost", arg(money(i18n, r.cost_left))),
            ],
        );
        ui.interact(
            Rect::from_min_size(egui::pos2(x, top), vec2(cols.ready, ROW)),
            ui.make_persistent_id(("works-ready", i)),
            Sense::hover(),
        )
        .on_hover_text(tip);
        // Up, down, cancel.
        let buttons = Rect::from_min_max(
            egui::pos2(line.right() - Columns::BUTTONS, top),
            line.right_bottom(),
        );
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(buttons)
                .layout(Layout::right_to_left(Align::Center)),
            |ui| {
                ui.spacing_mut().item_spacing.x = space::XS;
                let id = |d: &str| format!("works.{d}.{i}");
                let n = (i + 1).to_string();
                let label = i18n.tr("works-cancel");
                let x_btn = bf_ui_kit::close_button(ui, &label, &label);
                if x_btn.clicked() || keys::item(ui, 'C', id("cancel"), &n, x_btn.rect) {
                    cx.works.cancel = Some(r.key);
                }
                let down = Button::ghost("↓")
                    .size(ButtonSize::Small)
                    .enabled(i + 1 < rows.len())
                    .show(ui);
                let up = Button::ghost("↑")
                    .size(ButtonSize::Small)
                    .enabled(i > 0)
                    .show(ui);
                let moved = if i > 0 && (up.clicked() || keys::item(ui, 'U', id("up"), &n, up.rect))
                {
                    Some(i - 1)
                } else if i + 1 < rows.len()
                    && (down.clicked() || keys::item(ui, 'J', id("down"), &n, down.rect))
                {
                    Some(i + 1)
                } else {
                    None
                };
                if let Some(j) = moved {
                    let mut order = keys_now.clone();
                    order.swap(i, j);
                    new_order = Some(Some(order));
                }
            },
        );
        if cx.works.cancel == Some(r.key) {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(cols.num);
                ui.label(
                    RichText::new(i18n.tr("works-cancel-explain"))
                        .font(bf_ui_kit::theme::sans(size::SMALL))
                        .color(ink(ui).danger),
                );
                let yes = Button::danger(&i18n.tr("works-cancel-yes"))
                    .size(ButtonSize::Small)
                    .show(ui);
                if yes.clicked() || keys::single(ui, "works.cancel.yes", 'Y', yes.rect) {
                    cancel = Some(r.key);
                }
                let no = Button::ghost(&i18n.tr("works-keep"))
                    .size(ButtonSize::Small)
                    .show(ui);
                if no.clicked() || keys::single(ui, "works.cancel.no", 'N', no.rect) {
                    cx.works.cancel = None;
                }
            });
        }
    }
    if let Some(work) = cancel {
        cx.commands.push(GameCommand::CancelWork {
            tag: cx.tag.to_owned(),
            work,
        });
        cx.works.cancel = None;
    }
    if let Some(order) = new_order {
        cx.commands.push(GameCommand::SetWorksOrder {
            tag: cx.tag.to_owned(),
            order: order.clone(),
        });
        cx.drafts.touch(cx.snap.tick);
        cx.drafts.works_order = Some(order);
    }

    // 3. The private works, read only.
    if !view.private.is_empty() {
        bf_ui_kit::gap(ui, space::SM);
        let label = i18n.tr_args(
            if cx.works.private_open {
                "works-private-hide"
            } else {
                "works-private-show"
            },
            &[("n", arg(view.private.len().to_string()))],
        );
        let b = Button::ghost(&label).size(ButtonSize::Small).show(ui);
        if b.clicked() || keys::single(ui, "works.private", 'P', b.rect) {
            cx.works.private_open = !cx.works.private_open;
        }
        if cx.works.private_open {
            bf_ui_kit::small(ui, &i18n.tr("works-private-note"));
            for p in &view.private {
                let (line, _) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
                let top = line.top();
                let mut x = line.left() + cols.num;
                let tint = ink(ui).text_muted;
                name_cell(
                    ui,
                    top,
                    x,
                    cols.building - space::SM,
                    &super::monuments::work_name(i18n, world, &p.building, p.state),
                    tint,
                );
                x += cols.building;
                name_cell(
                    ui,
                    top,
                    x,
                    cols.state - space::SM,
                    &state_name(i18n, world, p.state),
                    tint,
                );
                x += cols.state;
                cell(
                    ui,
                    top,
                    x,
                    cols.progress,
                    &share(i18n, p.progress),
                    tint,
                    false,
                );
                x += cols.progress;
                cell(
                    ui,
                    top,
                    x,
                    cols.ready,
                    &if p.stopped {
                        i18n.tr("works-stopped-occupied")
                    } else {
                        ready(i18n, today, p.weeks)
                    },
                    tint,
                    false,
                );
            }
        }
    }

    // 4. Ordering a work: the building, then the state.
    bf_ui_kit::gap(ui, space::MD);
    bf_ui_kit::divider(ui);
    bf_ui_kit::heading(ui, &i18n.tr("works-new"));
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "works-new-note",
            &[
                ("weeks", arg(view.new_weeks.to_string())),
                ("ready", arg(ready(i18n, today, view.new_weeks))),
            ],
        ),
    );
    // The state chosen on the map: only what fits there is listed, until every state is asked
    // for again.
    if let Some(s) = cx.works.state {
        ui.horizontal(|ui| {
            bf_ui_kit::body(
                ui,
                &i18n.tr_args(
                    "works-new-here",
                    &[("state", arg(state_name(i18n, world, s)))],
                ),
            );
            let all = Button::ghost(&i18n.tr("works-new-everywhere"))
                .size(ButtonSize::Small)
                .show(ui);
            if all.clicked() || keys::single(ui, "works.everywhere", 'Z', all.rect) {
                cx.works.state = None;
            }
        });
    }
    // Public works or the state's own factories (E0 to E4), when the rule is on.
    if !view.factories.is_empty() {
        let options = [
            (false, i18n.tr("works-new-public")),
            (true, i18n.tr("works-new-factories")),
        ];
        let tips = [
            keys::Tip::Item('I', "works.new.public".into(), "1"),
            keys::Tip::Item('I', "works.new.factories".into(), "2"),
        ];
        if keys::segmented(ui, &mut cx.works.factories, &options, &tips) {
            cx.works.kind = None;
        }
        if cx.works.factories {
            bf_ui_kit::small(ui, &i18n.tr("works-new-factories-note"));
        }
    } else {
        cx.works.factories = false;
    }
    let list = if cx.works.factories {
        &view.factories
    } else {
        &view.buildable
    };
    if list.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("works-nothing-buildable"));
        return;
    }
    bf_ui_kit::caption(ui, &i18n.tr("works-new-step-building"));
    kinds_by_sector(ui, i18n, cx, list, width);
    let Some(b) = cx
        .works
        .kind
        .and_then(|k| list.iter().find(|b| b.kind == k))
    else {
        return;
    };
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(
        ui,
        &i18n.tr_args(
            "works-new-step-state",
            &[(
                "building",
                arg(i18n.tr(&format!("building-{}", b.building))),
            )],
        ),
    );
    if super::map_pick::button(ui, i18n, "work", "1") {
        cx.works.pick = Some(super::map_pick::Request::states(
            super::map_pick::Purpose::Work {
                kind: b.kind,
                factories: cx.works.factories,
            },
            cx.works.state,
        ));
    }
    let state_w = (width - 3.0 * 130.0 - 170.0).max(180.0);
    let (head, _) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
    let muted = ink(ui).text_muted;
    let mut x = head.left();
    name_cell(
        ui,
        head.top(),
        x,
        state_w,
        &i18n.tr("works-col-state"),
        muted,
    );
    x += state_w;
    cell(
        ui,
        head.top(),
        x,
        120.0,
        &i18n.tr("works-col-has"),
        muted,
        true,
    );
    x += 130.0;
    cell(
        ui,
        head.top(),
        x,
        120.0,
        &i18n.tr("works-col-cost"),
        muted,
        true,
    );
    x += 130.0;
    cell(
        ui,
        head.top(),
        x + space::MD,
        120.0,
        &i18n.tr("works-col-ready"),
        muted,
        false,
    );
    // The state chosen on the map first, then the rest, cheapest first.
    let here = cx.works.state;
    let (first, rest): (Vec<_>, Vec<_>) = b.regions.iter().partition(|o| Some(o.state) == here);
    for (k, o) in first.into_iter().chain(rest).enumerate() {
        let (line, _) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
        if k % 2 == 0 {
            ui.painter()
                .rect_filled(line, 0.0, ink(ui).hover.gamma_multiply(0.5));
        }
        if Some(o.state) == here {
            ui.painter()
                .rect_filled(line, radius::ROW, ink(ui).accent.gamma_multiply(0.22));
        }
        let top = line.top();
        let mut x = line.left();
        let tint = ink(ui).text;
        name_cell(
            ui,
            top,
            x,
            state_w - space::SM,
            &state_name(i18n, world, o.state),
            tint,
        );
        x += state_w;
        let has = if o.queued > 0 {
            i18n.tr_args(
                "works-levels-queued",
                &[
                    ("levels", arg(o.levels.to_string())),
                    ("queued", arg(o.queued.to_string())),
                ],
            )
        } else {
            o.levels.to_string()
        };
        cell(ui, top, x, 120.0, &has, tint, true);
        x += 130.0;
        cell(ui, top, x, 120.0, &money(i18n, o.cost), tint, true);
        x += 130.0;
        cell(
            ui,
            top,
            x + space::MD,
            120.0,
            &ready(i18n, today, view.new_weeks),
            tint,
            false,
        );
        let button = Rect::from_min_max(egui::pos2(line.right() - 160.0, top), line.right_bottom());
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(button)
                .layout(Layout::right_to_left(Align::Center)),
            |ui| {
                let btn = Button::secondary(&i18n.tr("works-order"))
                    .size(ButtonSize::Small)
                    .show(ui);
                if btn.clicked()
                    || keys::item(
                        ui,
                        'A',
                        format!("works.add.{}", o.region),
                        &(k + 1).to_string(),
                        btn.rect,
                    )
                {
                    cx.commands.push(GameCommand::AddWork {
                        tag: cx.tag.to_owned(),
                        region: o.region,
                        kind: b.kind,
                    });
                }
            },
        );
    }
}

/// Step 1 of a new work: a search, then the buildings by sector (folding headers), one line per
/// building with the states it fits in and the cost of a level, in columns.
fn kinds_by_sector(
    ui: &mut Ui,
    i18n: &I18n,
    cx: &mut TabContext<'_>,
    list: &[crate::works_view::BuildKind],
    width: f32,
) {
    ui.horizontal(|ui| {
        let field = ui.add(
            egui::TextEdit::singleline(&mut cx.works.search)
                .hint_text(i18n.tr("works-search"))
                .desired_width(260.0)
                .event_filter(bf_ui_kit::ESCAPE_KEPT),
        );
        bf_ui_kit::leave_on_escape(ui, &field);
        if keys::single(ui, "works.search", 'F', field.rect) {
            field.request_focus();
        }
    });
    let needle = crate::text::folded(cx.works.search.trim());
    let name = |b: &crate::works_view::BuildKind| i18n.tr(&format!("building-{}", b.building));
    let groups = bf_sim::economy::BUILDING_GROUPS;
    let here = cx.works.state;
    let fits_here = |b: &crate::works_view::BuildKind| {
        here.is_none_or(|s| b.regions.iter().any(|o| o.state == s))
    };
    let mut shown = 0usize;
    // Columns: the building, the states it fits in, the cost of a level.
    let (fits_w, cost_w) = (130.0, 190.0);
    let name_w = (width - fits_w - cost_w - 2.0 * space::MD).max(160.0);
    let font = bf_ui_kit::theme::sans(size::SMALL);
    for (gi, key) in groups.iter().enumerate() {
        let mut kinds: Vec<(&crate::works_view::BuildKind, String)> = list
            .iter()
            .filter(|b| usize::from(b.group) == gi && fits_here(b))
            .map(|b| (b, name(b)))
            .filter(|(_, n)| needle.is_empty() || crate::text::folded(n).contains(&needle))
            .collect();
        if kinds.is_empty() {
            continue;
        }
        kinds.sort_by_key(|(_, n)| crate::text::folded(n));
        let folded = needle.is_empty() && cx.works.folded.contains(&(gi as u8));
        let header = i18n.tr_args(
            "works-sector",
            &[
                ("marker", arg(if folded { "+" } else { "−" }.into())),
                ("sector", arg(i18n.tr(&format!("building-group-{key}")))),
                ("n", Arg::Num(kinds.len() as f64)),
            ],
        );
        bf_ui_kit::gap(ui, space::XS);
        let h = Button::ghost(&header).size(ButtonSize::Small).show(ui);
        if h.clicked()
            || keys::item(
                ui,
                'G',
                format!("works.sector.{key}"),
                &(gi + 1).to_string(),
                h.rect,
            )
        {
            if folded {
                cx.works.folded.retain(|&g| g != gi as u8);
            } else if needle.is_empty() {
                cx.works.folded.push(gi as u8);
            }
        }
        if folded {
            continue;
        }
        for (b, n) in kinds {
            shown += 1;
            let picked = cx.works.kind == Some(b.kind);
            let cheapest = b.regions.first().map_or(0.0, |o| o.cost);
            let fits = i18n.tr_args(
                "works-fits",
                &[("states", Arg::Num(b.regions.len() as f64))],
            );
            let cost = i18n.tr_args("works-from", &[("cost", arg(money(i18n, cheapest)))]);
            let label = i18n.tr_args(
                "works-kind",
                &[
                    ("building", arg(n.clone())),
                    ("states", Arg::Num(b.regions.len() as f64)),
                    ("cost", arg(money(i18n, cheapest))),
                ],
            );
            let (rect, resp) = ui.allocate_exact_size(vec2(width, ROW), Sense::click());
            resp.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::Button, true, picked, &label)
            });
            let fill = if picked {
                ink(ui).accent.gamma_multiply(0.22)
            } else if resp.hovered() {
                ink(ui).hover
            } else {
                egui::Color32::TRANSPARENT
            };
            let painter = ui.painter();
            painter.rect_filled(rect, radius::ROW, fill);
            let y = rect.center().y;
            let tint = if picked { ink(ui).accent } else { ink(ui).text };
            painter.text(
                egui::pos2(rect.left() + space::MD, y),
                egui::Align2::LEFT_CENTER,
                &n,
                font.clone(),
                tint,
            );
            let right = rect.left() + space::MD + name_w;
            painter.text(
                egui::pos2(right + fits_w, y),
                egui::Align2::RIGHT_CENTER,
                &fits,
                font.clone(),
                ink(ui).text_muted,
            );
            painter.text(
                egui::pos2(rect.right() - space::MD, y),
                egui::Align2::RIGHT_CENTER,
                &cost,
                font.clone(),
                ink(ui).text,
            );
            if resp.clicked()
                || keys::item(
                    ui,
                    'K',
                    format!("works.kind.{}", b.building),
                    &shown.to_string(),
                    rect,
                )
            {
                cx.works.kind = if picked { None } else { Some(b.kind) };
            }
        }
    }
    if shown == 0 && !needle.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("works-search-none"));
    } else if here.is_some() && !list.iter().any(fits_here) {
        bf_ui_kit::muted(ui, &i18n.tr("works-new-here-none"));
    }
}

/// "Only my list": every priority at zero, the rule proposes nothing.
pub(super) fn only_mine(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let i18n = cx.i18n;
    let priority = cx
        .drafts
        .priority
        .or_else(|| cx.view.map(|v| v.budget.priority))
        .unwrap_or_default();
    let mut only_mine = priority.iter().all(|w| *w == 0);
    let t = bf_ui_kit::toggle(ui, &mut only_mine);
    let typed = keys::single(ui, "works.only_mine", 'L', t.rect);
    if typed {
        only_mine = !only_mine;
    }
    if t.changed() || typed {
        let weights = if only_mine {
            cx.works.saved_priority = Some(priority);
            [0; PUBLIC_CATEGORIES]
        } else {
            cx.works
                .saved_priority
                .take()
                .unwrap_or(bf_sim::econ::public::DEFAULT_PRIORITY)
        };
        cx.commands.push(GameCommand::SetPublicPriority {
            tag: cx.tag.to_owned(),
            weights,
        });
        cx.drafts.touch(cx.snap.tick);
        cx.drafts.priority = Some(weights);
        cx.drafts.weights_taken = Some(true);
    }
    ui.label(
        RichText::new(i18n.tr("works-only-mine"))
            .font(bf_ui_kit::theme::sans(size::SMALL))
            .color(ink(ui).text),
    );
}
