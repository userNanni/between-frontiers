//! The economy window's methods tab: for each building the country has, its production
//! methods, side by side. On the left the buildings; on the right a table with a column for each
//! method of the one picked: the technology it needs, its owners' profit per level at this
//! month's prices, how many levels run it, and what a level uses, makes and employs in a year, a
//! line for each good and profession; and which method the owners would pick now. Who picks: the market ("historical rule") or the government, which may fix
//! the method of the kind for the whole country (`SetMethod`, owner's decisions M1 and M2),
//! outside laissez-faire.

use bf_i18n::{Arg, I18n};
use bf_sim::game::GameCommand;
use bf_ui_kit::tokens::{color, size, space};
use bf_ui_kit::{Button, ButtonSize};
use egui::{RichText, Ui};

use crate::keys;
use crate::methods_view::{KindMethods, MethodRow, MethodsView};
use crate::text::money_short;

/// Width of the buildings' list.
const LIST: f32 = 240.0;
/// Widths of the table: the lines' names, and the least and the most of a method's column.
const NAMES: f32 = 150.0;
const COL_MIN: f32 = 100.0;
const COL_MAX: f32 = 190.0;

/// Shows the tab; returns the command of a fixed method or of a hand-back to the market.
pub fn show(
    ui: &mut Ui,
    i18n: &I18n,
    v: &MethodsView,
    picked: &mut Option<u16>,
) -> Option<GameCommand> {
    let mut out = None;
    show_in(ui, i18n, v, picked, &mut out);
    out
}

fn show_in(
    ui: &mut Ui,
    i18n: &I18n,
    v: &MethodsView,
    picked: &mut Option<u16>,
    out: &mut Option<GameCommand>,
) {
    bf_ui_kit::small(ui, &i18n.tr("methods-basis"));
    if let Some((now, next, states)) = v.gradual {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "methods-gradual",
                &[
                    ("now", Arg::Num(now as f64)),
                    ("next", Arg::Num(next as f64)),
                    ("states", Arg::Num(states as f64)),
                ],
            ),
        );
    }
    bf_ui_kit::gap(ui, space::SM);
    if v.kinds.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("methods-none"));
        return;
    }
    if picked.is_none_or(|k| !v.kinds.iter().any(|x| x.kind == k)) {
        *picked = v.kinds.first().map(|k| k.kind);
    }
    let height = ui.available_height();
    ui.horizontal_top(|ui| {
        // The buildings.
        ui.allocate_ui_with_layout(
            egui::vec2(LIST, height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("methods-kinds")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = space::XS;
                        for (i, k) in v.kinds.iter().enumerate() {
                            let on = *picked == Some(k.kind);
                            let label = i18n.tr_args(
                                "methods-kind",
                                &[
                                    (
                                        "building",
                                        Arg::String(i18n.tr(&format!("building-{}", k.key))),
                                    ),
                                    ("levels", Arg::String(i18n.int(k.levels))),
                                ],
                            );
                            let b = if on {
                                Button::primary(&label)
                            } else {
                                Button::ghost(&label)
                            }
                            .size(ButtonSize::Small)
                            .show(ui);
                            if b.clicked()
                                || keys::item(
                                    ui,
                                    'B',
                                    format!("methods.kind.{}", k.key),
                                    &(i + 1).to_string(),
                                    b.rect,
                                )
                            {
                                *picked = Some(k.kind);
                            }
                        }
                    });
            },
        );
        ui.add_space(space::LG);
        // Its methods.
        let Some(k) = picked.and_then(|p| v.kinds.iter().find(|k| k.kind == p)) else {
            return;
        };
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("methods-detail")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        super::scroll_keys(ui);
                        bf_ui_kit::heading(ui, &i18n.tr(&format!("building-{}", k.key)));
                        // Who picks the method: the owners by the market, or the government.
                        let can = v.rule_on && v.may_fix;
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(i18n.tr("methods-who"))
                                    .font(bf_ui_kit::theme::sans(size::SMALL))
                                    .color(color::TEXT_MUTED),
                            );
                            ui.add_enabled_ui(can || k.fixed.is_some(), |ui| {
                                let mut fixed = k.fixed.is_some();
                                let options = [
                                    (false, i18n.tr("methods-rule")),
                                    (true, i18n.tr("methods-fixed")),
                                ];
                                let tips = [
                                    keys::Tip::Item('R', "methods.who.rule".into(), "1"),
                                    keys::Tip::Item('R', "methods.who.fixed".into(), "2"),
                                ];
                                if keys::segmented(ui, &mut fixed, &options, &tips) {
                                    // Fixing starts from the method most levels run now.
                                    let method = fixed
                                        .then(|| {
                                            k.methods
                                                .iter()
                                                .filter(|m| m.available)
                                                .max_by_key(|m| {
                                                    (m.levels, std::cmp::Reverse(m.index))
                                                })
                                                .map(|m| m.index)
                                        })
                                        .flatten();
                                    if !fixed || method.is_some() {
                                        *out = Some(GameCommand::SetMethod {
                                            tag: v.tag.clone(),
                                            kind: k.kind,
                                            method,
                                        });
                                    }
                                }
                            });
                        });
                        let note = match k.fixed.and_then(|f| k.methods.get(usize::from(f))) {
                            _ if !v.rule_on => i18n.tr("methods-fixed-off"),
                            Some(m) if v.may_fix => i18n.tr_args(
                                "methods-fixed-now",
                                &[
                                    ("method", Arg::String(i18n.tr(&format!("method-{}", m.key)))),
                                    ("on", Arg::Num(k.states_on_fixed as f64)),
                                    ("states", Arg::Num(k.states as f64)),
                                ],
                            ),
                            Some(_) => i18n.tr("methods-fixed-resting"),
                            None if v.may_fix => i18n.tr("methods-fixed-can"),
                            None => i18n.tr("methods-fixed-laissez"),
                        };
                        bf_ui_kit::small(ui, &note);
                        let best = k
                            .best
                            .and_then(|b| k.methods.get(usize::from(b)))
                            .map_or_else(
                                || i18n.tr("methods-best-none"),
                                |m| {
                                    i18n.tr_args(
                                        "methods-best",
                                        &[(
                                            "method",
                                            Arg::String(i18n.tr(&format!("method-{}", m.key))),
                                        )],
                                    )
                                },
                            );
                        bf_ui_kit::small(ui, &best);
                        bf_ui_kit::gap(ui, space::SM);
                        if let Some(method) = table(ui, i18n, k, can) {
                            *out = Some(GameCommand::SetMethod {
                                tag: v.tag.clone(),
                                kind: k.kind,
                                method: Some(method),
                            });
                        }
                    });
            },
        );
    });
}

/// The methods of `k` in columns; those that do not fit go in further tables below. Returns the
/// method the government fixes instead of the one it had fixed (`can`: it may fix one).
fn table(ui: &mut Ui, i18n: &I18n, k: &KindMethods, can: bool) -> Option<u8> {
    let width = ui.available_width() - space::MD;
    let fit = (((width - NAMES) / COL_MIN).floor() as usize).max(1);
    // Tables of about the same number of columns: never one method alone under five.
    let per = k
        .methods
        .len()
        .div_ceil(k.methods.len().div_ceil(fit).max(1));
    let mut fix = None;
    for (t, methods) in k.methods.chunks(per.max(1)).enumerate() {
        if t > 0 {
            bf_ui_kit::gap(ui, space::LG);
        }
        let col = ((width - NAMES) / per as f32).clamp(COL_MIN, COL_MAX);
        fix = band(ui, i18n, k, methods, (t * per, col), can).or(fix);
    }
    fix
}

fn words(ui: &mut Ui, text: String, font: egui::FontId, tint: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text).font(font).color(tint)).wrap());
}

/// One line: its name, then a cell for each method, aligned to the right.
fn line(ui: &mut Ui, name: &str, (n, col): (usize, f32), mut cell: impl FnMut(&mut Ui, usize)) {
    let top = ui.cursor().min;
    let mut height: f32 = 0.0;
    for i in 0..=n {
        let (x, w, align) = if i == 0 {
            (0.0, NAMES, egui::Align::Min)
        } else {
            (NAMES + col * (i - 1) as f32, col, egui::Align::Max)
        };
        let rect = egui::Rect::from_min_size(
            top + egui::vec2(x, 0.0),
            egui::vec2(w - space::SM, ui.available_height()),
        );
        let mut ui = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("methods-cell", name, i))
                .max_rect(rect)
                .layout(egui::Layout::top_down(align)),
        );
        if i == 0 {
            if !name.is_empty() {
                let font = bf_ui_kit::theme::sans(size::SMALL);
                words(&mut ui, name.to_owned(), font, color::TEXT_MUTED);
            }
        } else {
            cell(&mut ui, i - 1);
        }
        height = height.max(ui.min_rect().height());
    }
    ui.allocate_space(egui::vec2(NAMES + col * n as f32, height));
}

/// `methods` side by side, the first of them the method `from` of the building.
fn band(
    ui: &mut Ui,
    i18n: &I18n,
    k: &KindMethods,
    methods: &[MethodRow],
    (from, col): (usize, f32),
    can: bool,
) -> Option<u8> {
    use bf_ui_kit::theme::{sans, sans_semibold};
    let dims = (methods.len(), col);
    let mut fix = None;
    ui.spacing_mut().item_spacing.y = space::XS;
    line(ui, "", dims, |ui, i| {
        let m = &methods[i];
        let tint = if m.available {
            color::TEXT
        } else {
            color::TEXT_MUTED
        };
        let name = i18n.tr(&format!("method-{}", m.key));
        words(ui, name, sans_semibold(size::SMALL), tint);
    });
    // Where each stands: fixed, the owners' pick, or the technology it waits for.
    let fixed = |m: &MethodRow| k.fixed == Some(m.index);
    let best = |m: &MethodRow| k.best == Some(m.index);
    if methods.iter().any(|m| fixed(m) || best(m) || !m.available) {
        line(ui, "", dims, |ui, i| {
            let m = &methods[i];
            let font = || sans(size::SMALL);
            if fixed(m) {
                words(ui, i18n.tr("methods-fixed-badge"), font(), color::ACCENT);
            }
            if best(m) {
                words(ui, i18n.tr("methods-owners-pick"), font(), color::ACCENT);
            }
            if !m.available {
                let needs = m.tech.as_ref().map_or_else(
                    || i18n.tr("methods-not-yet"),
                    |t| {
                        i18n.tr_args(
                            "methods-needs",
                            &[("tech", Arg::String(i18n.tr(&format!("tech-{t}"))))],
                        )
                    },
                );
                words(ui, needs, font(), color::TEXT_MUTED);
            }
        });
    }
    // With a method fixed, another known one can be fixed instead.
    let other = |m: &MethodRow| can && k.fixed.is_some_and(|f| f != m.index) && m.available;
    if methods.iter().any(other) {
        line(ui, "", dims, |ui, i| {
            let m = &methods[i];
            if !other(m) {
                return;
            }
            let b = Button::secondary(&i18n.tr("methods-fix-this"))
                .size(ButtonSize::Small)
                .show(ui);
            let typed = keys::item(
                ui,
                'M',
                format!("methods.fix.{}", m.key),
                &(from + i + 1).to_string(),
                b.rect,
            );
            if b.clicked() || typed {
                fix = Some(m.index);
            }
        });
    }
    bf_ui_kit::divider(ui);
    let figure_line = |ui: &mut Ui, name: &str, value: &dyn Fn(&MethodRow) -> Option<String>| {
        line(ui, name, dims, |ui, i| {
            let (text, tint) = match value(&methods[i]) {
                Some(v) => (v, color::TEXT),
                None => ("—".into(), color::TEXT_FAINT),
            };
            let font = bf_ui_kit::figure(ui, sans(size::SMALL));
            words(ui, text, font, tint);
        });
    };
    line(ui, &i18n.tr("methods-profit"), dims, |ui, i| {
        let m = &methods[i];
        let tint = if m.profit < 0.0 {
            color::DANGER
        } else {
            color::TEXT
        };
        let font = bf_ui_kit::figure(ui, sans(size::SMALL));
        words(ui, money_short(i18n, m.profit), font, tint);
    });
    figure_line(ui, &i18n.tr("economy-col-levels"), &|m| {
        (m.levels > 0).then(|| i18n.int(m.levels))
    });
    figure_line(ui, &i18n.tr("economy-col-states"), &|m| {
        (m.states > 0).then(|| i18n.int(m.states as i64))
    });
    // What a level uses, makes and employs: the lines of all the methods of the building, so
    // that the tables below keep them in the same place.
    let sections: [(&str, &str, Quantities); 3] = [
        ("methods-inputs", "good", |m| pairs(&m.inputs)),
        ("methods-outputs", "good", |m| pairs(&m.outputs)),
        ("methods-jobs", "profession", |m| {
            m.jobs.iter().map(|(p, n)| (&**p, *n as f64)).collect()
        }),
    ];
    for (title, prefix, of) in sections {
        let mut keys: Vec<&str> = Vec::new();
        for (key, _) in k.methods.iter().flat_map(of) {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        if keys.is_empty() {
            continue;
        }
        bf_ui_kit::gap(ui, space::XS);
        bf_ui_kit::caption(ui, &i18n.tr(title));
        for key in keys {
            figure_line(ui, &i18n.tr(&format!("{prefix}-{key}")), &|m| {
                of(m)
                    .into_iter()
                    .find(|(k, q)| *k == key && *q != 0.0)
                    // In full: "9.000" and "15,0 mil" on one line do not compare.
                    .map(|(_, q)| {
                        if q.abs() >= 1000.0 {
                            i18n.int(q.round() as i64)
                        } else {
                            i18n.compact_short(q)
                        }
                    })
            });
        }
    }
    fix
}

/// What a method takes, makes or employs: the key of the text and the amount per level.
type Quantities = fn(&MethodRow) -> Vec<(&str, f64)>;

fn pairs(items: &[(String, f64)]) -> Vec<(&str, f64)> {
    items.iter().map(|(k, q)| (&**k, *q)).collect()
}
