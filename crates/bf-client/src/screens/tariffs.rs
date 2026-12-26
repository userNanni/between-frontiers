//! Government tab: trade, the tariff by good and by partner (`docs/trade.pt-BR.md`, section 13;
//! owner's decisions CT1 and CT2). The goods, by category, each on the historical rule (the
//! trade law, from the 1925 tariff) or at a rate the government fixed; and the partners, the
//! largest sellers first, each with the agreements in force for the pair and the points the
//! government adds or takes off every good's tariff. The agreements hold the result: the
//! screen says when they cut what the player asked. Read from `crate::tariff_view`.

use bf_i18n::{Arg, I18n};
use bf_sim::econ::customs::TariffTable;
use bf_sim::game::GameCommand;
use bf_ui_kit::theme::{sans, sans_medium};
use bf_ui_kit::tokens::{control, radius, size, space};
use bf_ui_kit::{Button, ButtonSize, figure, ink};
use egui::{Align, Layout, RichText, Sense, Ui, vec2};
use laplace_schelling::Fixed;

use super::budget::{WEEKS, pct, with_gdp};
use super::country_find::{self, FindUi};
use super::gov_ui::{StepOut, StepTips, Typed, step_width, stepper_typed, typed_range};
use super::government::TabContext;
use super::map_pick::{self, CountryFor, Purpose, Request};
use super::trade_folder;
use crate::keys::{self, Tip};
use crate::tariff_view::{Category, PartnerLine, TOP_PARTNERS, TariffView, good_rate};
use crate::text::{country_name, money, money_short};

/// The trade tab's state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TariffUi {
    /// The category open, by key: one at a time, so the page stays short.
    pub open: Option<String>,
    /// The rate "Apply to the group" sets, per mille; the open category's mean until moved.
    pub group: Option<u16>,
    pub find: FindUi,
    /// Partners picked by name, listed after the largest.
    pub picked: Vec<String>,
    /// Points asked for a partner past what the agreement allows, waiting for the player to
    /// confirm the breach of the clause: `(partner, per_mille)`.
    pub confirm: Option<(String, i16)>,
    /// A partner asked for on the map.
    pub pick: Option<Request>,
}

/// A good's rate: steps of one percentage point, from zero to 200 %.
const RATE_STEP: i32 = 10;
const RATE_MAX: i32 = 2000;
/// A partner's points: steps of one point, from −100 to +100.
const POINT_STEP: i32 = 10;
const POINT_MAX: i32 = 1000;

const ROW_H: f32 = 28.0;
const GAP: f32 = 8.0;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// A rate, a fraction, as "26,0 %".
pub(super) fn rate(i18n: &I18n, r: Fixed) -> String {
    pct(i18n, r.to_f64_lossy() * 100.0, 1)
}

/// A per-mille rate rounded to the step, inside the limits.
fn to_step(r: Fixed) -> u16 {
    let v = (r.to_f64_lossy() * 1000.0 / f64::from(RATE_STEP)).round() as i32 * RATE_STEP;
    v.clamp(0, RATE_MAX) as u16
}

/// "+10 pontos", "−5 pontos", "sem ajuste".
/// A rate typed in a stepper: whole percentage points from 0 to 200 %.
fn rate_typed(i18n: &I18n, per_mille: i32) -> Typed {
    Typed {
        current: f64::from(per_mille) / 10.0,
        min: 0.0,
        max: f64::from(RATE_MAX) / 10.0,
        decimals: 0,
        range: typed_range(
            i18n,
            &pct(i18n, 0.0, 0),
            &pct(i18n, f64::from(RATE_MAX) / 10.0, 0),
        ),
        hint: i18n.tr("step-typed-hint"),
    }
}

pub(super) fn points(i18n: &I18n, per_mille: i32) -> String {
    if per_mille == 0 {
        return i18n.tr("tariff-points-none");
    }
    let sign = if per_mille > 0 { "+" } else { "−" };
    let n = f64::from(per_mille.abs()) / 10.0;
    i18n.tr_args(
        "tariff-points",
        &[("sign", arg(sign.into())), ("n", Arg::Num(n))],
    )
}

fn good_name(i18n: &I18n, key: &str) -> String {
    i18n.tr(&format!("good-{key}"))
}

/// A cell of a row: `width` wide, its content aligned left or right.
fn cell<R>(ui: &mut Ui, width: f32, right: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    let layout = if right {
        Layout::right_to_left(Align::Center)
    } else {
        Layout::left_to_right(Align::Center)
    };
    ui.allocate_ui_with_layout(vec2(width, ROW_H), layout, |ui| {
        // The cell keeps its width even when its content is narrower, so columns line up.
        ui.set_min_size(vec2(width, ROW_H));
        add(ui)
    })
    .inner
}

fn text_cell(ui: &mut Ui, width: f32, right: bool, text: RichText) {
    cell(ui, width, right, |ui| {
        ui.add(egui::Label::new(text).truncate());
    });
}

fn faint(ui: &Ui, text: String) -> RichText {
    RichText::new(text)
        .font(sans(size::CAPTION))
        .color(ink(ui).text_faint)
}

fn body(ui: &Ui, text: String) -> RichText {
    RichText::new(text)
        .font(sans(size::BODY))
        .color(ink(ui).text)
}

/// A number of a row.
fn number(ui: &Ui, text: String) -> RichText {
    RichText::new(text)
        .font(figure(ui, sans(size::BODY)))
        .color(ink(ui).text)
}

/// Widths of the goods' columns, from the right: imports, rate, the stepper, the rule's
/// choice; the name takes what is left. The two sums keep a margin, so that "US$ 3,3 bi" and
/// "US$ 65,7 mi" read as two columns.
struct GoodCols {
    revenue: f32,
    imports: f32,
    rate: f32,
    step_value: f32,
    stepper: f32,
    choice: f32,
    name: f32,
}

fn text_w(ui: &Ui, t: &str, font: egui::FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(t.to_owned(), font, ink(ui).text)
        .size()
        .x
}

/// The width of a column of sums under the heading `head`: the longest short sum of every
/// size, since "US$ 58,7 mil" is longer than "US$ 999 bi", and a margin.
fn money_col(ui: &Ui, i18n: &I18n, head: &str) -> f32 {
    let font = figure(ui, sans(size::BODY));
    [88_800.0, 888_000.0, 88.8e6, 888e6, 88.8e9, 888e9]
        .into_iter()
        .map(|v| text_w(ui, &money_short(i18n, v), font.clone()))
        .fold(text_w(ui, &i18n.tr(head), sans(size::CAPTION)), f32::max)
        .ceil()
        + space::MD
}

/// Whose a good's rate is while the government fixes none: its folder's, or the rule's.
fn rule_key(folders: bool) -> &'static str {
    if folders {
        "folder-goods-rule"
    } else {
        "lever-rule"
    }
}

fn good_cols(ui: &Ui, i18n: &I18n, folders: bool) -> GoodCols {
    let small = |t: &str| text_w(ui, t, figure(ui, sans(size::BODY)));
    let imports = money_col(ui, i18n, "tariff-col-net-imports");
    let revenue = money_col(ui, i18n, "tariff-col-revenue");
    let rate = [
        small(&pct(i18n, 200.0, 1)),
        text_w(ui, &i18n.tr("tariff-col-rate"), sans(size::CAPTION)),
    ]
    .into_iter()
    .fold(0.0, f32::max)
    .ceil()
        + 4.0;
    let step_value = step_width(ui, &[pct(i18n, 200.0, 0)]);
    // − and + are small buttons beside the value.
    let stepper = step_value + 2.0 * (control::HEIGHT_SM + space::XS) + 4.0;
    let seg = |t: String| text_w(ui, &t, sans_medium(size::LABEL)) + space::LG * 2.0;
    let choice = seg(i18n.tr(rule_key(folders))) + seg(i18n.tr("lever-fixed")) + 12.0;
    let used = revenue + imports + rate + stepper + choice + 5.0 * GAP;
    GoodCols {
        revenue,
        imports,
        rate,
        step_value,
        stepper,
        choice,
        name: (ui.available_width() - used).max(96.0),
    }
}

pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let i18n = cx.i18n;
    let Some(v) = cx.snap.tariffs.clone() else {
        bf_ui_kit::muted(ui, &i18n.tr(super::government::waiting_key(cx.snap)));
        return;
    };
    if v.tag != cx.tag {
        bf_ui_kit::muted(ui, &i18n.tr("gov-waiting"));
        return;
    }
    // What the player set this tick wins over the view until the tick applies it.
    let mut table = cx.drafts.tariffs.clone().unwrap_or_else(|| v.table.clone());
    let mut out: Vec<GameCommand> = Vec::new();
    ui.spacing_mut().item_spacing = vec2(GAP, space::XS);

    // Who holds each lever here (`folder_delegation`).
    let folder = cx.view.and_then(|g| g.folder.as_ref());
    let folders = folder.is_some();
    if let Some(f) = folder {
        trade_folder::strip(ui, cx, &v, f, &mut table, &mut out);
        bf_ui_kit::gap(ui, space::SM);
    }
    summary(ui, i18n, &v, &table, folders);
    if folder.is_some() {
        trade_folder::goods(ui, cx, &v, &mut table, &mut out);
    }
    bf_ui_kit::gap(ui, space::SM);
    let tag = cx.tag.to_owned();
    let mut set = |table: &mut TariffTable, goods: Vec<u16>, per_mille: Option<u16>| {
        if goods.is_empty() {
            return;
        }
        for &g in &goods {
            table.set_good(g, per_mille);
        }
        out.push(GameCommand::SetGoodsTariff {
            tag: tag.clone(),
            goods,
            per_mille,
        });
    };
    let cols = good_cols(ui, i18n, folders);
    goods_header(ui, i18n, &cols);
    for c in &v.categories {
        category(ui, cx, &v, c, &cols, folders, &mut table, &mut set);
    }

    bf_ui_kit::gap(ui, space::MD);
    let mut partner_out = partners(ui, cx, &v, &mut table);
    out.append(&mut partner_out);

    if !out.is_empty() {
        // A draft of an older tick is dropped before this one is kept.
        let points = cx.drafts.points_taken;
        cx.drafts.touch(cx.snap.tick);
        cx.drafts.points_taken = points;
        cx.drafts.tariffs = Some(table);
        cx.commands.extend(out);
    }
}

/// The head: the mean rate, the customs revenue and the trade law.
fn summary(ui: &mut Ui, i18n: &I18n, v: &TariffView, table: &TariffTable, folders: bool) {
    let rule = format!(
        "{}\n\n{}",
        i18n.tr(if folders {
            "folder-goods-basis"
        } else {
            "tariff-basis"
        }),
        i18n.tr("tariff-imports-only")
    );
    bf_ui_kit::small(ui, &i18n.tr("tariff-line")).on_hover_text(bf_ui_kit::tooltip_text(&rule));
    // The sum of the rows below. What the customs took in, and what the year's purchases by
    // partner would give, are other sums: they go under the pointer, each by its name.
    let yearly = v.week_total(table) * WEEKS;
    let mut tip = i18n.tr("tariff-total-tip");
    if v.on {
        tip.push_str("\n\n");
        tip.push_str(&i18n.tr_args(
            "tariff-total-collected",
            &[("amount", arg(money(i18n, v.revenue * WEEKS)))],
        ));
    }
    tip.push_str("\n\n");
    tip.push_str(&i18n.tr_args(
        if v.so_far {
            "tariff-total-partners-so-far"
        } else {
            "tariff-total-partners"
        },
        &[
            ("amount", arg(money(i18n, v.by_partner(table)))),
            ("year", arg(v.year.to_string())),
        ],
    ));
    tip.push_str("\n\n");
    tip.push_str(&i18n.tr("tariff-mean-tip"));
    let mut parts = vec![
        i18n.tr_args("tariff-mean", &[("rate", arg(rate(i18n, v.mean(table))))]),
        i18n.tr_args(
            if v.on {
                "tariff-revenue"
            } else {
                "tariff-revenue-would"
            },
            &[(
                "amount",
                arg(with_gdp(i18n, money(i18n, yearly), yearly, v.gdp)),
            )],
        ),
    ];
    if let Some(law) = &v.law {
        parts.push(i18n.tr_args(
            "tariff-law",
            &[("law", arg(i18n.tr(&format!("law-{law}"))))],
        ));
    }
    ui.add(
        egui::Label::new(
            RichText::new(parts.join(" · "))
                .font(sans_medium(size::BODY))
                .color(ink(ui).text),
        )
        .wrap(),
    )
    .on_hover_text(bf_ui_kit::tooltip_text(&tip));
    if !v.on {
        bf_ui_kit::small(ui, &i18n.tr("tariff-off"));
    }
}

fn goods_header(ui: &mut Ui, i18n: &I18n, c: &GoodCols) {
    ui.horizontal(|ui| {
        text_cell(ui, c.name, false, faint(ui, i18n.tr("tariff-col-good")));
        text_cell(ui, c.choice, false, faint(ui, i18n.tr("tariff-col-rule")));
        cell(ui, c.stepper, false, |_| {});
        text_cell(ui, c.rate, true, faint(ui, i18n.tr("tariff-col-rate")));
        cell(ui, c.imports, true, |ui| {
            ui.add(egui::Label::new(faint(ui, i18n.tr("tariff-col-net-imports"))).truncate())
                .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("tariff-imports-tip")));
        });
        cell(ui, c.revenue, true, |ui| {
            ui.add(egui::Label::new(faint(ui, i18n.tr("tariff-col-revenue"))).truncate())
                .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("tariff-revenue-col-tip")));
        });
    });
}

/// A year of a good's imports and of what its rate would collect on them.
fn good_year(v: &TariffView, table: &TariffTable, g: &crate::tariff_view::GoodLine) -> (f64, f64) {
    let (imports, revenue) = v.week_of(table, g);
    (imports * WEEKS, revenue * WEEKS)
}

fn money_or_dash(i18n: &I18n, v: f64) -> String {
    if v > 0.0 {
        money_short(i18n, v)
    } else {
        "—".into()
    }
}

/// "26,0 %" or "26,0 % a 40,0 %", and how many goods are fixed.
fn category_summary(i18n: &I18n, v: &TariffView, c: &Category, table: &TariffTable) -> String {
    let rates: Vec<Fixed> = c
        .goods
        .iter()
        .map(|g| good_rate(table, v.rule, usize::from(g.good)))
        .collect();
    let lo = rates.iter().copied().min().unwrap_or(v.rule);
    let hi = rates.iter().copied().max().unwrap_or(v.rule);
    let mut s = if lo == hi {
        rate(i18n, lo)
    } else {
        i18n.tr_args(
            "tariff-range",
            &[("low", arg(rate(i18n, lo))), ("high", arg(rate(i18n, hi)))],
        )
    };
    let fixed = c
        .goods
        .iter()
        .filter(|g| table.good(usize::from(g.good)).is_some())
        .count();
    if fixed > 0 {
        s.push_str(" · ");
        s.push_str(&i18n.tr_args(
            "tariff-fixed-count",
            &[
                ("n", Arg::Num(fixed as f64)),
                ("of", Arg::Num(c.goods.len() as f64)),
            ],
        ));
    }
    s
}

/// A category: its head (click or key to open it), and when open the group's controls and its
/// goods.
#[allow(clippy::too_many_arguments)]
fn category(
    ui: &mut Ui,
    cx: &mut TabContext<'_>,
    v: &TariffView,
    c: &Category,
    cols: &GoodCols,
    folders: bool,
    table: &mut TariffTable,
    set: &mut impl FnMut(&mut TariffTable, Vec<u16>, Option<u16>),
) {
    let i18n = cx.i18n;
    let open = cx.tariffs.open.as_deref() == Some(c.key.as_str());
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    let name = i18n.tr(&format!("good-category-{}", c.key));
    let head = format!("{name} ({})", c.goods.len());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, &head));
    let painter = ui.painter();
    if resp.hovered() {
        painter.rect_filled(rect, radius::SM, ink(ui).hover);
    }
    // The disclosure triangle: down when open, right when closed.
    let at = rect.left_center() + vec2(space::XS + 5.0, 0.0);
    let tri = if open {
        vec![
            at + vec2(-5.0, -3.0),
            at + vec2(5.0, -3.0),
            at + vec2(0.0, 4.0),
        ]
    } else {
        vec![
            at + vec2(-3.0, -5.0),
            at + vec2(4.0, 0.0),
            at + vec2(-3.0, 5.0),
        ]
    };
    painter.add(egui::Shape::convex_polygon(
        tri,
        ink(ui).text_muted,
        egui::Stroke::NONE,
    ));
    let left = painter.text(
        rect.left_center() + vec2(space::XS + 16.0, 0.0),
        egui::Align2::LEFT_CENTER,
        &head,
        sans_medium(size::BODY),
        ink(ui).text,
    );
    // The range of rates and the goods fixed end at the rate column; the year's imports and
    // revenue sit in their columns, as in the goods' rows.
    let summary = category_summary(i18n, v, c, table);
    let rate_right = rect.left() + cols.name + cols.choice + cols.stepper + cols.rate + 3.0 * GAP;
    let imports_right = rate_right + GAP + cols.imports;
    let revenue_right = imports_right + GAP + cols.revenue;
    if rate_right - left.right() > 2.0 * GAP {
        painter.text(
            egui::pos2(rate_right, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            &summary,
            sans(size::SMALL),
            ink(ui).text_muted,
        );
    }
    let (imports, revenue) = c
        .goods
        .iter()
        .map(|g| good_year(v, table, g))
        .fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
    for (x, value, tip) in [
        (imports_right, imports, "tariff-imports-tip"),
        (revenue_right, revenue, "tariff-revenue-col-tip"),
    ] {
        let at = painter.text(
            egui::pos2(x, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            money_or_dash(i18n, value),
            figure(ui, sans(size::BODY)),
            ink(ui).text,
        );
        // Under the pointer the number tells its sum; the click stays with the row.
        ui.interact(at, resp.id.with(tip), Sense::hover())
            .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr(tip)));
    }
    let typed = keys::item(ui, 'K', format!("gov.tariff.cat.{}", c.key), &c.key, rect);
    if resp.clicked() || typed {
        cx.tariffs.open = if open { None } else { Some(c.key.clone()) };
        cx.tariffs.group = None;
    }
    if !open {
        return;
    }
    let goods: Vec<u16> = c.goods.iter().map(|g| g.good).collect();
    // Apply to the group, back to the rule.
    let mean = {
        let sum: Fixed = goods
            .iter()
            .map(|&g| good_rate(table, v.rule, usize::from(g)))
            .sum();
        sum / goods.len().max(1) as i64
    };
    let mut group = cx.tariffs.group.unwrap_or_else(|| to_step(mean));
    ui.horizontal(|ui| {
        ui.add_space(space::LG);
        ui.label(
            RichText::new(i18n.tr("tariff-group-apply"))
                .font(sans(size::BODY))
                .color(ink(ui).text_muted),
        );
        match stepper_typed(
            ui,
            &pct(i18n, f64::from(group) / 10.0, 0),
            cols.step_value,
            &i18n.tr("tariff-rate-limits"),
            group > 0,
            i32::from(group) < RATE_MAX,
            StepTips {
                family: 'G',
                id: "gov.tariff.group",
                row: 0,
            },
            rate_typed(i18n, group.into()),
        ) {
            StepOut::Step(d) => {
                group = (i32::from(group) + d * RATE_STEP).clamp(0, RATE_MAX) as u16;
                cx.tariffs.group = Some(group);
            }
            StepOut::Set(v) => {
                group = (v * 10.0).round() as u16;
                cx.tariffs.group = Some(group);
            }
            StepOut::None => {}
        }
        let apply = Button::secondary(&i18n.tr("tariff-apply"))
            .size(ButtonSize::Small)
            .show(ui);
        if apply.clicked() || keys::item(ui, 'G', "gov.tariff.group.apply".into(), "a", apply.rect)
        {
            set(table, goods.clone(), Some(group));
        }
        let any_fixed = goods.iter().any(|&g| table.good(usize::from(g)).is_some());
        let back = Button::ghost(&i18n.tr(if folders {
            "folder-give-back"
        } else {
            "tariff-back-to-rule"
        }))
        .size(ButtonSize::Small)
        .enabled(any_fixed)
        .show(ui);
        let typed =
            any_fixed && keys::item(ui, 'G', "gov.tariff.group.rule".into(), "r", back.rect);
        if back.clicked() || typed {
            let fixed: Vec<u16> = goods
                .iter()
                .copied()
                .filter(|&g| table.good(usize::from(g)).is_some())
                .collect();
            set(table, fixed, None);
        }
    });
    for (row, g) in c.goods.iter().enumerate() {
        let gi = usize::from(g.good);
        let key = &cx.catalogue.goods[gi].key;
        ui.horizontal(|ui| {
            cell(ui, cols.name, false, |ui| {
                ui.add_space(space::LG);
                ui.add(egui::Label::new(body(ui, good_name(i18n, key))).truncate());
            });
            let now = table.good(gi);
            let mut fixed = now.is_some();
            cell(ui, cols.choice, false, |ui| {
                let options = [
                    (false, i18n.tr(rule_key(folders))),
                    (true, i18n.tr("lever-fixed")),
                ];
                let tips = [
                    Tip::Item('F', format!("gov.tariff.good.{key}.rule"), key),
                    Tip::Item('F', format!("gov.tariff.good.{key}.fixed"), key),
                ];
                if keys::segmented(ui, &mut fixed, &options, &tips) {
                    set(
                        table,
                        vec![g.good],
                        fixed.then(|| to_step(good_rate(table, v.rule, gi))),
                    );
                }
            });
            cell(ui, cols.stepper, false, |ui| {
                if let Some(r) = table.good(gi) {
                    let pm = (r.to_f64_lossy() * 1000.0).round() as i32;
                    let to = match stepper_typed(
                        ui,
                        &pct(i18n, f64::from(pm) / 10.0, 0),
                        cols.step_value,
                        &i18n.tr("tariff-rate-limits"),
                        pm > 0,
                        pm < RATE_MAX,
                        StepTips {
                            family: 'S',
                            id: &format!("gov.tariff.good.{key}"),
                            row,
                        },
                        rate_typed(i18n, pm),
                    ) {
                        StepOut::Step(d) => Some((pm + d * RATE_STEP).clamp(0, RATE_MAX) as u16),
                        StepOut::Set(v) => Some((v * 10.0).round() as u16),
                        StepOut::None => None,
                    };
                    if let Some(to) = to {
                        set(table, vec![g.good], Some(to));
                    }
                }
            });
            text_cell(
                ui,
                cols.rate,
                true,
                number(ui, rate(i18n, good_rate(table, v.rule, gi))),
            );
            let (imports, revenue) = good_year(v, table, g);
            text_cell(
                ui,
                cols.imports,
                true,
                number(ui, money_or_dash(i18n, imports)),
            );
            text_cell(
                ui,
                cols.revenue,
                true,
                number(ui, money_or_dash(i18n, revenue)),
            );
        });
    }
    bf_ui_kit::gap(ui, space::XS);
}

/// Widths of the partners' columns, from the right: the effective rate, the stepper, the
/// agreement, imports; the name takes what is left.
struct PartnerCols {
    imports: f32,
    terms: f32,
    step_value: f32,
    stepper: f32,
    rate: f32,
    name: f32,
}

fn partner_cols(ui: &Ui, i18n: &I18n) -> PartnerCols {
    let body_w = |t: &str| text_w(ui, t, figure(ui, sans(size::BODY)));
    let cap_w = |k: &str| text_w(ui, &i18n.tr(k), sans(size::CAPTION));
    let imports = money_col(ui, i18n, "tariff-col-imports");
    let rate = body_w(&pct(i18n, 200.0, 1))
        .max(cap_w("tariff-col-effective"))
        .ceil()
        + 4.0;
    let step_value = step_width(ui, &[points(i18n, -1000), points(i18n, 0)]);
    let stepper = step_value + 2.0 * (control::HEIGHT_SM + space::XS) + 4.0;
    let terms = 200.0;
    let used = imports + rate + stepper + terms + 4.0 * GAP;
    PartnerCols {
        imports,
        terms,
        step_value,
        stepper,
        rate,
        name: (ui.available_width() - used).max(96.0),
    }
}

/// A partner's name, with its bond when it is a subject of the player's: "Canada · Dominion".
fn partner_name(cx: &TabContext<'_>, tag: &str) -> String {
    let name = country_name(cx.i18n, tag);
    let bond = cx.world.and_then(|w| {
        let c = w.countries.iter().find(|c| c.tag() == tag)?;
        match &c.def.status {
            bf_sim::scenario::Status::Subject { overlord, kind } if overlord == cx.tag => {
                Some(cx.i18n.tr(&format!("subject-kind-{kind:?}")))
            }
            _ => None,
        }
    });
    bond.map_or_else(|| name.clone(), |b| format!("{name} · {b}"))
}

/// The partners: the largest sellers, those with points, those picked by name.
fn partners(
    ui: &mut Ui,
    cx: &mut TabContext<'_>,
    v: &TariffView,
    table: &mut TariffTable,
) -> Vec<GameCommand> {
    let i18n = cx.i18n;
    let mut out = Vec::new();
    bf_ui_kit::heading(ui, &i18n.tr("tariff-partners"));
    if let Some(f) = cx.view.and_then(|g| g.folder.as_ref()) {
        trade_folder::partners(ui, cx, f, table, &mut out);
    }
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            if v.so_far {
                "tariff-partners-basis-so-far"
            } else {
                "tariff-partners-basis"
            },
            &[
                ("n", Arg::Num(TOP_PARTNERS as f64)),
                ("year", arg(v.year.to_string())),
            ],
        ),
    );
    let shown: Vec<&PartnerLine> = v
        .partners
        .iter()
        .enumerate()
        .filter(|(k, p)| {
            (*k < TOP_PARTNERS && p.imports > 0.0)
                || table.partner(p.country) != Fixed::ZERO
                || cx.tariffs.picked.contains(&p.tag)
        })
        .map(|(_, p)| p)
        .collect();
    let c = partner_cols(ui, i18n);
    ui.horizontal(|ui| {
        text_cell(ui, c.name, false, faint(ui, i18n.tr("tariff-col-partner")));
        text_cell(
            ui,
            c.imports,
            true,
            faint(ui, i18n.tr("tariff-col-imports")),
        );
        text_cell(
            ui,
            c.terms,
            false,
            faint(ui, i18n.tr("tariff-col-agreement")),
        );
        text_cell(
            ui,
            c.stepper,
            false,
            faint(ui, i18n.tr("tariff-col-points")),
        );
        text_cell(ui, c.rate, true, faint(ui, i18n.tr("tariff-col-effective")));
    });
    for (row, p) in shown.iter().enumerate() {
        let pm = (table.partner(p.country).to_f64_lossy() * 1000.0).round() as i32;
        ui.horizontal(|ui| {
            text_cell(ui, c.name, false, body(ui, partner_name(cx, &p.tag)));
            let imports = if p.imports > 0.0 {
                money_short(i18n, p.imports)
            } else {
                "—".into()
            };
            text_cell(ui, c.imports, true, number(ui, imports));
            let terms = if p.terms.is_empty() {
                i18n.tr("tariff-agreement-none")
            } else {
                p.terms
                    .iter()
                    .map(|t| super::trade::term(i18n, *t))
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
            cell(ui, c.terms, false, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(terms)
                            .font(sans(size::SMALL))
                            .color(ink(ui).text_muted),
                    )
                    .truncate(),
                );
            });
            cell(ui, c.stepper, false, |ui| {
                let step = stepper_typed(
                    ui,
                    &points(i18n, pm),
                    c.step_value,
                    &i18n.tr("tariff-points-tip"),
                    pm > -POINT_MAX,
                    pm < POINT_MAX,
                    StepTips {
                        family: 'P',
                        id: &format!("gov.tariff.partner.{}", p.tag),
                        row,
                    },
                    Typed {
                        current: f64::from(pm) / 10.0,
                        min: -f64::from(POINT_MAX) / 10.0,
                        max: f64::from(POINT_MAX) / 10.0,
                        decimals: 0,
                        range: typed_range(
                            i18n,
                            &points(i18n, -POINT_MAX),
                            &points(i18n, POINT_MAX),
                        ),
                        hint: i18n.tr("step-typed-hint"),
                    },
                );
                let to = match step {
                    StepOut::Step(d) => Some((pm + d * POINT_STEP).clamp(-POINT_MAX, POINT_MAX)),
                    StepOut::Set(v) => Some((v * 10.0).round() as i32),
                    StepOut::None => None,
                };
                if let Some(to) = to {
                    let d = (to - pm).signum();
                    let to = to as i16;
                    let to = (to != 0).then_some(to);
                    let mut after = table.clone();
                    if let Ok(pi) = u16::try_from(p.country) {
                        after.set_partner(pi, to);
                    }
                    // Past what an agreement allows, and further than before: a breach, asked
                    // first (CT2).
                    let breaks = d > 0
                        && v.limit(&after, p).is_some()
                        && v.effective(&after, p) == v.effective(table, p);
                    if breaks {
                        cx.tariffs.confirm = to.map(|t| (p.tag.clone(), t));
                    } else {
                        *table = after;
                        // A partner edited stays listed even once its points go back to zero.
                        if !cx.tariffs.picked.contains(&p.tag) {
                            cx.tariffs.picked.push(p.tag.clone());
                        }
                        cx.drafts.points_taken = Some(true);
                        out.push(GameCommand::SetPartnerTariff {
                            tag: cx.tag.to_owned(),
                            partner: p.tag.clone(),
                            per_mille: to,
                            breach: false,
                        });
                    }
                }
            });
            text_cell(
                ui,
                c.rate,
                true,
                number(ui, rate(i18n, v.effective(table, p))),
            );
        });
        if let Some((who, to)) = cx.tariffs.confirm.clone()
            && who == p.tag
        {
            let name = country_name(i18n, &p.tag);
            let cap = v.limit(table, p).unwrap_or(Fixed::ZERO);
            let text = i18n.tr_args(
                if cap == Fixed::ZERO {
                    "tariff-breach-union"
                } else {
                    "tariff-breach-cap"
                },
                &[
                    ("partner", arg(name)),
                    ("rate", arg(rate(i18n, cap))),
                    ("points", arg(points(i18n, i32::from(to)))),
                ],
            );
            egui::Frame::new()
                .fill(ink(ui).danger_soft)
                .corner_radius(radius::SM)
                .inner_margin(space::SM)
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(text)
                                .font(sans(size::SMALL))
                                .color(ink(ui).text),
                        )
                        .wrap(),
                    );
                });
            ui.horizontal(|ui| {
                ui.add_space(space::LG);
                let yes = Button::danger(&i18n.tr("tariff-breach-confirm"))
                    .size(ButtonSize::Small)
                    .show(ui);
                if yes.clicked()
                    || keys::item(ui, 'P', "gov.tariff.breach.confirm".into(), "y", yes.rect)
                {
                    if let Ok(pi) = u16::try_from(p.country) {
                        table.set_partner(pi, Some(to));
                    }
                    cx.drafts.points_taken = Some(true);
                    out.push(GameCommand::SetPartnerTariff {
                        tag: cx.tag.to_owned(),
                        partner: p.tag.clone(),
                        per_mille: Some(to),
                        breach: true,
                    });
                    cx.tariffs.confirm = None;
                }
                let no = Button::ghost(&i18n.tr("tariff-breach-cancel"))
                    .size(ButtonSize::Small)
                    .show(ui);
                if no.clicked()
                    || keys::item(ui, 'P', "gov.tariff.breach.cancel".into(), "n", no.rect)
                {
                    cx.tariffs.confirm = None;
                }
            });
        } else if let Some(cap) = v.limit(table, p) {
            let note = if cap == Fixed::ZERO {
                i18n.tr("tariff-limit-union")
            } else {
                i18n.tr_args("tariff-limit-cap", &[("rate", arg(rate(i18n, cap)))])
            };
            ui.horizontal(|ui| {
                ui.add_space(space::LG);
                ui.label(
                    RichText::new(note)
                        .font(sans(size::SMALL))
                        .color(ink(ui).accent),
                );
            });
        }
    }
    if shown.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("tariff-partners-none"));
    }
    if let Some(world) = cx.world
        && let Some(tag) = country_find::show(
            ui,
            i18n,
            world,
            cx.tag,
            &mut cx.tariffs.find,
            "gov.tariff",
            'A',
        )
        && !cx.tariffs.picked.contains(&tag)
    {
        cx.tariffs.picked.push(tag);
    }
    if map_pick::button(ui, i18n, "gov.tariff", "1") {
        cx.tariffs.pick = Some(Request::new(Purpose::Country(CountryFor::Tariff)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "US$ 58,7 mil" once ran into the rate and the revenue beside it.
    #[test]
    fn a_sum_of_any_size_fits_its_column() {
        let assets = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n");
        for locale in [bf_i18n::Locale::PtBr, bf_i18n::Locale::En] {
            let i18n = I18n::load(&assets, locale).expect("texts");
            for night in [false, true] {
                let ctx = egui::Context::default();
                bf_ui_kit::theme::install(&ctx);
                // The fonts are there from the second frame on.
                for pass in 0..2 {
                    ctx.run_ui(egui::RawInput::default(), |ui| {
                        if pass == 0 {
                            return;
                        }
                        if night {
                            bf_ui_kit::surface::set_night(ui);
                        }
                        let col = money_col(ui, &i18n, "tariff-col-net-imports");
                        for v in [0.0, 9_999.0, 58_700.0, 433e3, 84.9e6, 939e6, 14.7e9, 999e9] {
                            let sum = money_short(&i18n, v);
                            let w = text_w(ui, &sum, figure(ui, sans(size::BODY)));
                            assert!(w + space::SM <= col, "{sum}: {w} in {col}");
                        }
                    })
                    .textures_delta
                    .clear();
                }
            }
        }
    }
}
