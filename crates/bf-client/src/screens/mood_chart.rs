//! The mood of the share market in the money tab, under the confidence and folded by default: the
//! mood with its zero in the middle and, below it on the same years, the price of the shares over
//! their value. The crises are marked, a reading in a fixed place says the month under the pointer
//! (the last one without it) and what weighed most in it, and another country can be drawn beside
//! the player's.

use bf_i18n::{Arg, I18n};
use bf_sim::econ::mood::MoodCause;
use bf_ui_kit::surface::Ink;
use bf_ui_kit::theme::{sans, sans_medium};
use bf_ui_kit::tokens::{radius, size, space};
use bf_ui_kit::{Button, ButtonSize, ink};
use egui::{Align2, Color32, Id, Pos2, Rect, Sense, Shape, Stroke, Ui, pos2, vec2};

use super::budget::pct;
use super::money::mood as word;
use crate::keys;
use crate::mood_view::{MoodAt, MoodSeries, MoodView};
use crate::text::country_name;

const ROW_H: f32 = 24.0;
const MOOD_H: f32 = 92.0;
const PRICE_H: f32 = 64.0;
const AXIS_H: f32 = 16.0;
/// Room above the mood for the years of the crises.
const MARK_H: f32 = 16.0;
/// The column of the scale, left of both charts.
const SCALE_W: f32 = 44.0;
const LIST_HEIGHT: f32 = 240.0;
/// The reading's column beside the charts, and the width from which it goes there; in a narrower
/// window it goes under them, in a height that holds its longest text.
const READING_W: f32 = 260.0;
const WIDE: f32 = 760.0;
const READING_H: f32 = 150.0;
/// How near the pointer takes a crisis' month.
const NEAR: f32 = 5.0;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// Folded or open, and the country drawn beside, while the program runs.
#[derive(Clone, Debug, Default)]
struct State {
    open: bool,
    beside: Option<String>,
}

fn signed(i18n: &I18n, v: i32) -> String {
    let n = i18n.int(i64::from(v));
    if v > 0 { format!("+{n}") } else { n }
}

/// "−62 · pânico".
fn mood_text(i18n: &I18n, v: i32) -> String {
    i18n.tr_args(
        "conf-level-value",
        &[
            ("level", arg(signed(i18n, v))),
            ("mood", arg(i18n.tr(word(v * 10)))),
        ],
    )
}

fn cause_text(i18n: &I18n, c: MoodCause) -> String {
    i18n.tr(match c {
        MoodCause::News => "mood-cause-news",
        MoodCause::Herd => "mood-cause-herd",
        MoodCause::Others => "mood-cause-others",
    })
}

fn date(i18n: &I18n, p: &MoodAt) -> String {
    let (year, month) = p.date();
    i18n.tr_args(
        "population-month",
        &[
            ("month", arg(i18n.tr(&format!("month-{month}")))),
            ("year", arg(year.to_string())),
        ],
    )
}

/// The summary, with the section folded: the month, the price, the cause and the last crisis.
fn summary(i18n: &I18n, v: &MoodView) -> String {
    let last = v.home.last();
    let mut lines = vec![
        i18n.tr("mood-tip"),
        point_text(i18n, &last),
        i18n.tr_args(
            "mood-weighed",
            &[("cause", arg(cause_text(i18n, last.cause)))],
        ),
    ];
    if let Some(at) = v.home.crises.last() {
        lines.push(i18n.tr_args(
            "mood-last-crisis",
            &[
                ("year", arg(at.div_euclid(12).to_string())),
                ("fall", arg(pct(i18n, v.crash as f64, 0))),
            ],
        ));
    }
    lines.join("\n")
}

/// "março de 1941: humor −62 · pânico, ação a 143 % do valor".
fn point_text(i18n: &I18n, p: &MoodAt) -> String {
    i18n.tr_args(
        "mood-point",
        &[
            ("date", arg(date(i18n, p))),
            ("mood", arg(mood_text(i18n, p.mood))),
            ("price", arg(pct(i18n, f64::from(p.price), 0))),
        ],
    )
}

pub fn show(ui: &mut Ui, i18n: &I18n, v: &MoodView) {
    let id = Id::unique("market-mood");
    let mut state: State = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    if header(ui, i18n, v, state.open) {
        state.open = !state.open;
    }
    if state.open {
        let beside = state
            .beside
            .as_ref()
            .and_then(|t| v.others.iter().find(|s| s.tag == *t));
        legend(ui, i18n, v, beside, &mut state.beside);
        let width = ui.available_width();
        let wide = width >= WIDE;
        let layout = if wide {
            egui::Layout::left_to_right(egui::Align::TOP)
        } else {
            egui::Layout::top_down(egui::Align::LEFT)
        };
        ui.with_layout(layout, |ui| {
            ui.spacing_mut().item_spacing = vec2(space::LG, space::XS);
            let part = if wide {
                width - READING_W - space::LG
            } else {
                width
            };
            let q = ui
                .vertical(|ui| {
                    ui.set_width(part);
                    charts(ui, i18n, v, beside)
                })
                .inner;
            ui.vertical(|ui| {
                ui.set_width(if wide { READING_W } else { width });
                ui.set_min_height(READING_H);
                reading(ui, i18n, v, beside, &q);
            });
        });
    }
    ui.data_mut(|d| d.insert_temp(id, state));
}

/// The section's row: the triangle, the name and the month's mood. True when clicked.
fn header(ui: &mut Ui, i18n: &I18n, v: &MoodView, open: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    let name = i18n.tr("mood-heading");
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, &name));
    let i = ink(ui);
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect.expand2(vec2(4.0, 0.0)), radius::SM, i.hover);
    }
    let c = rect.left_center() + vec2(5.0, 0.0);
    let tri = if open {
        [(-5.0, -3.0), (5.0, -3.0), (0.0, 4.0)]
    } else {
        [(-3.0, -5.0), (4.0, 0.0), (-3.0, 5.0)]
    };
    p.add(Shape::convex_polygon(
        tri.map(|(x, y)| c + vec2(x, y)).to_vec(),
        i.text_muted,
        Stroke::NONE,
    ));
    let name = p.text(
        rect.left_center() + vec2(16.0, 0.0),
        Align2::LEFT_CENTER,
        &name,
        sans_medium(size::BODY),
        i.text,
    );
    let now = v.home.last().mood;
    p.text(
        pos2(name.right() + space::LG, rect.center().y),
        Align2::LEFT_CENTER,
        mood_text(i18n, now),
        sans_medium(size::BODY),
        i.text,
    );
    let key = keys::item(ui, 'H', "gov.mood.open".into(), "mood", rect);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(bf_ui_kit::tooltip_text(&summary(i18n, v)))
        .clicked()
        || key
}

/// The two lines' names, and the button that chooses the second.
fn legend(
    ui: &mut Ui,
    i18n: &I18n,
    v: &MoodView,
    beside: Option<&MoodSeries>,
    chosen: &mut Option<String>,
) {
    ui.horizontal_wrapped(|ui| {
        sample(ui, &country_name(i18n, &v.home.tag), false);
        if let Some(b) = beside {
            sample(ui, &country_name(i18n, &b.tag), true);
        }
        if v.others.is_empty() {
            return;
        }
        let ask = i18n.tr("mood-compare");
        let b = Button::ghost(&ask).size(ButtonSize::Small).show(ui);
        if keys::item(ui, 'H', "gov.mood.compare".into(), "compare", b.rect) {
            // The key goes through the list and ends with none.
            let at = chosen
                .as_ref()
                .and_then(|t| v.others.iter().position(|s| s.tag == *t));
            *chosen = v.others.get(at.map_or(0, |i| i + 1)).map(|s| s.tag.clone());
        }
        egui::Popup::menu(&b).show(|ui| {
            egui::ScrollArea::vertical()
                .max_height(LIST_HEIGHT)
                .show(ui, |ui| {
                    let none = i18n.tr("mood-compare-none");
                    if beside.is_some()
                        && Button::ghost(&none)
                            .size(ButtonSize::Small)
                            .show(ui)
                            .clicked()
                    {
                        *chosen = None;
                    }
                    for s in &v.others {
                        let name = country_name(i18n, &s.tag);
                        let on = chosen.as_deref() == Some(s.tag.as_str());
                        let entry = if on {
                            Button::secondary(&name)
                        } else {
                            Button::ghost(&name)
                        };
                        if entry.size(ButtonSize::Small).show(ui).clicked() {
                            *chosen = Some(s.tag.clone());
                        }
                    }
                });
        });
    });
}

/// A stretch of line and the country's name.
fn sample(ui: &mut Ui, name: &str, dashed: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(22.0, ROW_H), Sense::hover());
    let ends = [rect.left_center(), rect.right_center()];
    if dashed {
        ui.painter()
            .extend(Shape::dashed_line(&ends, beside_stroke(ink(ui)), 4.0, 3.0));
    } else {
        ui.painter().line_segment(ends, home_stroke(ink(ui)));
    }
    bf_ui_kit::small(ui, name);
}

fn home_stroke(i: &Ink) -> Stroke {
    Stroke::new(1.6, i.accent)
}

fn beside_stroke(i: &Ink) -> Stroke {
    Stroke::new(1.2, i.text)
}

/// Years between the marks of the axis, so that they stay some 60 points apart.
fn year_step(years: f32, width: f32) -> i32 {
    let most = (width / 60.0).max(1.0);
    [1, 2, 5, 10, 20, 25, 50]
        .into_iter()
        .find(|s| years / *s as f32 <= most)
        .unwrap_or(100)
}

/// The top of the price's scale: the next half of the value above every price, 150 % at least.
fn price_top(most: u16) -> f32 {
    // In `u32`: the next step after the largest `u16` does not fit in one.
    (u32::from(most).max(150).div_ceil(50) * 50) as f32
}

/// Both charts with their scale, the years, the crises and the month under the pointer, which
/// comes back for the reading; the last month without a pointer.
fn charts(ui: &mut Ui, i18n: &I18n, v: &MoodView, beside: Option<&MoodSeries>) -> MoodAt {
    let first = v.home.points[0].at;
    let last = v.home.last().at;
    let caption = |ui: &mut Ui, key: &str| {
        bf_ui_kit::small(ui, &i18n.tr(key));
    };
    caption(ui, "mood-chart-mood");
    let width = ui.available_width();
    let (rect, mood_resp) = ui.allocate_exact_size(vec2(width, MARK_H + MOOD_H), Sense::hover());
    let mood = Rect::from_min_max(rect.min + vec2(SCALE_W, MARK_H), rect.max);
    caption(ui, "mood-chart-price");
    let (rect, price_resp) = ui.allocate_exact_size(vec2(width, PRICE_H + AXIS_H), Sense::hover());
    let price = Rect::from_min_max(rect.min + vec2(SCALE_W, 0.0), rect.max - vec2(0.0, AXIS_H));
    let span = (last - first).max(1) as f32;
    let x = |at: i32| mood.left() + mood.width() * (at - first) as f32 / span;
    let i = ink(ui);
    let p = ui.painter().clone();
    for r in [mood, price] {
        p.rect_filled(r, radius::SM, i.sunken);
    }

    // The years, the same under both.
    let step = year_step(span / 12.0, mood.width());
    let hair = Stroke::new(1.0, i.border);
    let mut year = first.div_euclid(12) + 1;
    year += (step - year.rem_euclid(step)) % step;
    while year * 12 <= last {
        let at = x(year * 12);
        for r in [mood, price] {
            p.vline(at, r.y_range(), hair);
        }
        if at + 14.0 <= price.right() && at - 14.0 >= rect.left() {
            p.text(
                pos2(at, price.bottom() + 2.0),
                Align2::CENTER_TOP,
                year.to_string(),
                sans(size::CAPTION),
                i.text_muted,
            );
        }
        year += step;
    }

    // The mood: the hope above the zero and the fear below it.
    let half = mood.height() / 2.0 - 4.0;
    let my = |m: f32| mood.center().y - half * m / 100.0;
    for (value, tone) in [(100, i.positive), (0, i.text_muted), (-100, i.danger)] {
        scale(&p, mood, my(value as f32), &signed(i18n, value), tone);
    }
    p.hline(mood.x_range(), my(0.0), Stroke::new(1.0, i.border_strong));
    let line: Vec<(f32, f32)> = v
        .home
        .points
        .iter()
        .map(|q| (x(q.at), q.mood as f32))
        .collect();
    fill(i, &p, &line, my);
    if let Some(b) = beside {
        draw(
            i,
            &p,
            mood,
            points(b, first, x, |q| my(q.mood as f32)),
            true,
        );
    }
    draw(
        i,
        &p,
        mood,
        points(&v.home, first, x, |q| my(q.mood as f32)),
        false,
    );

    // The price over the value: from zero, with the line of 100 %, where it is worth its profit.
    let top = std::iter::once(&v.home)
        .chain(beside)
        .flat_map(|s| s.points.iter().map(|q| q.price))
        .max()
        .unwrap_or(100);
    let top = price_top(top);
    let py = |v: f32| price.bottom() - 4.0 - (price.height() - 8.0) * v / top;
    for value in [top, 100.0] {
        scale(
            &p,
            price,
            py(value),
            &pct(i18n, f64::from(value), 0),
            i.text_muted,
        );
    }
    p.hline(
        price.x_range(),
        py(100.0),
        Stroke::new(1.0, i.border_strong),
    );
    if let Some(b) = beside {
        draw(
            i,
            &p,
            price,
            points(b, first, x, |q| py(f32::from(q.price))),
            true,
        );
    }
    draw(
        i,
        &p,
        price,
        points(&v.home, first, x, |q| py(f32::from(q.price))),
        false,
    );

    // The crises, through both charts, with the year where there is room.
    let mut free = f32::NEG_INFINITY;
    for at in &v.home.crises {
        let cx = x(*at);
        for r in [mood, price] {
            p.vline(cx, r.y_range(), Stroke::new(1.0, i.danger));
        }
        let c = pos2(cx, mood.top() - 4.0);
        p.add(Shape::convex_polygon(
            vec![
                c + vec2(-4.0, -4.0),
                c + vec2(4.0, -4.0),
                c + vec2(0.0, 3.0),
            ],
            i.danger,
            Stroke::NONE,
        ));
        let right = cx + 40.0 > mood.right();
        let (anchor, dx) = if right {
            (Align2::RIGHT_CENTER, -7.0)
        } else {
            (Align2::LEFT_CENTER, 7.0)
        };
        if cx + dx > free {
            let r = p.text(
                pos2(cx + dx, mood.top() - 7.0),
                anchor,
                at.div_euclid(12).to_string(),
                sans(size::CAPTION),
                i.text,
            );
            free = r.right() + 8.0;
            ui.interact(
                r.union(Rect::from_center_size(c, vec2(10.0, 10.0))),
                ui.scope_id().with(("mood-crisis", *at)),
                Sense::hover(),
            )
            .on_hover_text(bf_ui_kit::tooltip_text(&crisis_text(i18n, v)));
        }
    }
    let label = i18n.tr("mood-chart-mood");
    mood_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &label));
    let label = i18n.tr("mood-chart-price");
    price_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &label));

    // The month under the pointer, on both charts.
    let both = mood_resp.union(price_resp);
    let Some(at) = both.hover_pos() else {
        return v.home.last();
    };
    let month = first + ((at.x - mood.left()) / mood.width() * span).round() as i32;
    let crisis = v.home.crises.iter().find(|c| (x(**c) - at.x).abs() <= NEAR);
    let q = v.home.nearest(crisis.copied().unwrap_or(month));
    for (r, y) in [(mood, my(q.mood as f32)), (price, py(f32::from(q.price)))] {
        p.vline(x(q.at), r.y_range(), Stroke::new(1.0, i.text_muted));
        p.circle_filled(pos2(x(q.at), y), 3.0, i.accent);
    }
    q
}

fn crisis_text(i18n: &I18n, v: &MoodView) -> String {
    i18n.tr_args(
        "mood-crisis",
        &[("fall", arg(pct(i18n, v.crash as f64, 0)))],
    )
}

/// The month `q`: the mood and the price of each country, what weighed most, and the crisis.
fn reading(ui: &mut Ui, i18n: &I18n, v: &MoodView, beside: Option<&MoodSeries>, q: &MoodAt) {
    bf_ui_kit::body(ui, &date(i18n, q));
    let line = |ui: &mut Ui, tag: &str, p: &MoodAt| {
        let text = i18n.tr_args(
            "mood-country",
            &[
                ("country", arg(country_name(i18n, tag))),
                ("mood", arg(mood_text(i18n, p.mood))),
                ("price", arg(pct(i18n, f64::from(p.price), 0))),
            ],
        );
        bf_ui_kit::small(ui, &text);
    };
    line(ui, &v.home.tag, q);
    if let Some(b) = beside {
        line(ui, &b.tag, &b.nearest(q.at));
    }
    bf_ui_kit::small(
        ui,
        &i18n.tr_args("mood-weighed", &[("cause", arg(cause_text(i18n, q.cause)))]),
    );
    if v.home.crises.contains(&q.at) {
        bf_ui_kit::small(ui, &crisis_text(i18n, v));
    }
    if q.at < v.home.monthly_from() {
        bf_ui_kit::small(ui, &i18n.tr("mood-yearly"));
    }
}

/// A number of the scale, left of the chart `r` at the height `y`.
fn scale(p: &egui::Painter, r: Rect, y: f32, text: &str, tone: Color32) {
    p.text(
        pos2(r.left() - space::XS, y),
        Align2::RIGHT_CENTER,
        text,
        sans(size::CAPTION),
        tone,
    );
}

/// Paints between the mood and its zero, split where the line crosses it.
fn fill(i: &Ink, p: &egui::Painter, line: &[(f32, f32)], y: impl Fn(f32) -> f32) {
    let mut mesh = egui::Mesh::default();
    let mut piece = |a: (f32, f32), b: (f32, f32)| {
        let tone = if a.1 + b.1 >= 0.0 {
            i.positive
        } else {
            i.danger
        }
        .gamma_multiply(0.35);
        let n = mesh.vertices.len() as u32;
        for (x, v) in [(a.0, 0.0), a, b, (b.0, 0.0)] {
            mesh.colored_vertex(Pos2::new(x, y(v)), tone);
        }
        mesh.add_triangle(n, n + 1, n + 2);
        mesh.add_triangle(n, n + 2, n + 3);
    };
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        if a.1 * b.1 < 0.0 {
            let zero = (a.0 + (b.0 - a.0) * a.1 / (a.1 - b.1), 0.0);
            piece(a, zero);
            piece(zero, b);
        } else {
            piece(a, b);
        }
    }
    p.add(Shape::mesh(mesh));
}

/// The recorded months of a country from `first` on, placed on the chart.
fn points(
    s: &MoodSeries,
    first: i32,
    x: impl Fn(i32) -> f32,
    y: impl Fn(&MoodAt) -> f32,
) -> Vec<Pos2> {
    s.points
        .iter()
        .filter(|q| q.at >= first)
        .map(|q| pos2(x(q.at), y(q)))
        .collect()
}

/// The line of the player's country, whole, or of the one beside it, dashed.
fn draw(i: &Ink, p: &egui::Painter, r: Rect, line: Vec<Pos2>, dashed: bool) {
    let p = p.with_clip_rect(r.intersect(p.clip_rect()));
    if dashed {
        p.extend(Shape::dashed_line(&line, beside_stroke(i), 4.0, 3.0));
    } else {
        p.add(Shape::line(line, home_stroke(i)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_holds_every_price() {
        assert_eq!(price_top(0), 150.0);
        assert_eq!(price_top(150), 150.0);
        assert_eq!(price_top(151), 200.0);
        assert_eq!(price_top(321), 350.0);
        assert_eq!(price_top(u16::MAX), 65_550.0);
    }

    #[test]
    fn the_years_of_the_axis_keep_their_distance() {
        for years in [1.0f32, 5.0, 10.0, 26.0, 101.0] {
            for width in [240.0f32, 480.0, 900.0] {
                let step = year_step(years, width);
                assert!(
                    width * step as f32 / years >= 55.0,
                    "{years} {width}: {step}"
                );
            }
        }
    }
}
