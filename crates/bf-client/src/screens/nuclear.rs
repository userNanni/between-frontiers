//! The "Balance of deterrence" panel (`nuclear_view`), on the crisis and the war screens: each
//! side's second strike against what the other holds as unacceptable, who is secure, how far each
//! can climb, and the risk per week of a direct war. The player's side is framed, the other
//! beside it. Read only.

use bf_i18n::{Arg, I18n};
use egui::{RichText, Ui};

use crate::nuclear_view::{Panel, PanelSide, rung_key};
use crate::text::country_name;
use bf_ui_kit::theme::sans;
use bf_ui_kit::tokens::{color, radius, size, space};

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

fn side(ui: &mut Ui, i18n: &I18n, s: &PanelSide, other: &str, mine: bool) {
    let name = country_name(i18n, &s.tag);
    ui.strong(if mine {
        i18n.tr_args("war-support-you", &[("country", arg(name))])
    } else {
        name
    });
    let warheads = if s.opaque {
        i18n.tr_args(
            "nuclear-warheads-opaque",
            &[("n", arg(i18n.int(s.warheads as i64)))],
        )
    } else {
        i18n.tr_args(
            "nuclear-warheads",
            &[("n", arg(i18n.int(s.warheads as i64)))],
        )
    };
    bf_ui_kit::small(ui, &warheads);
    // N9: the armed allies a defence clause would call in if the other attacked, and apart
    // those without the bomb.
    if !s.protectors.is_empty() {
        let who: Vec<String> = s
            .protectors
            .iter()
            .map(|t| {
                if s.joining {
                    crate::text::with_article(i18n, t)
                } else {
                    crate::text::of_country(i18n, t)
                }
            })
            .collect();
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                if s.joining {
                    "nuclear-joining"
                } else {
                    "nuclear-umbrella"
                },
                &[
                    ("who", arg(who.join(", "))),
                    ("foe", arg(crate::text::with_article(i18n, other))),
                ],
            ),
        );
    }
    // NU1: attacking with no ally joining, the umbrella of those who only defend does not count.
    if s.joining && s.protectors.is_empty() && s.unarmed_allies.is_empty() {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "nuclear-joining-none",
                &[("foe", arg(crate::text::with_article(i18n, other)))],
            ),
        );
    }
    if !s.unarmed_allies.is_empty() {
        let who: Vec<String> = s
            .unarmed_allies
            .iter()
            .map(|t| crate::text::with_article(i18n, t))
            .collect();
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                if s.joining {
                    "nuclear-unarmed-joining"
                } else {
                    "nuclear-unarmed-allies"
                },
                &[("who", arg(who.join(", ")))],
            ),
        );
    }
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "nuclear-second-strike",
            &[
                ("delivered", arg(i18n.int(s.delivered.round() as i64))),
                (
                    "needed",
                    arg(i18n.int(s.unacceptable_to_other.round() as i64)),
                ),
            ],
        ),
    );
    let (key, c) = if s.secure {
        ("nuclear-secure", color::TEXT)
    } else {
        ("nuclear-not-secure", color::TEXT_MUTED)
    };
    ui.label(RichText::new(i18n.tr(key)).font(sans(size::SMALL)).color(c));
    if s.first_strike_incentive {
        ui.label(
            RichText::new(i18n.tr("nuclear-first-strike"))
                .font(sans(size::SMALL))
                .color(color::DANGER),
        );
    }
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "nuclear-ceiling",
            &[("rung", arg(i18n.tr(rung_key(s.ceiling))))],
        ),
    );
    reach(ui, i18n, s, other);
}

/// FN3: the launchers that reach the other's capital, by kind, and where they launch from.
fn reach(ui: &mut Ui, i18n: &I18n, s: &PanelSide, other: &str) {
    use bf_sim::war::nuclear::Basing;
    if s.reach.is_empty() {
        return;
    }
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "nuclear-reach",
            &[
                ("capital", arg(i18n.tr(&format!("country-{other}-capital")))),
                ("country", arg(country_name(i18n, other))),
                (
                    "country_article",
                    arg(crate::text::country_article(i18n, other)),
                ),
            ],
        ),
    );
    for l in &s.reach {
        let kind = match l.basing {
            Basing::Submarine => "nuclear-reach-submarine",
            Basing::Silo => "nuclear-reach-missile",
            Basing::Bomber => "nuclear-reach-bomber",
            Basing::Mobile => "nuclear-reach-mobile",
        };
        let all = l.reaching >= l.armed;
        ui.label(
            RichText::new(i18n.tr_args(
                kind,
                &[
                    ("reaching", arg(i18n.int(l.reaching as i64))),
                    ("armed", arg(i18n.int(l.armed as i64))),
                    ("count", Arg::Num(l.armed as f64)),
                ],
            ))
            .font(sans(size::SMALL))
            .color(if all { color::TEXT } else { color::ACCENT }),
        );
    }
    let from = if s.bases_in.is_empty() {
        i18n.tr("nuclear-reach-from-home")
    } else {
        let who: Vec<String> = s.bases_in.iter().map(|t| country_name(i18n, t)).collect();
        i18n.tr_args(
            "nuclear-reach-from-bases",
            &[("hosts", arg(who.join(", ")))],
        )
    };
    bf_ui_kit::small(ui, &from);
}

/// The panel, under a heading.
pub fn show(ui: &mut Ui, i18n: &I18n, p: &Panel) {
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(ui, &i18n.tr("nuclear-balance"));
    // The player's side first, framed as in the war support; the other beside it when there
    // is room, under it when not.
    let mine = |ui: &mut Ui| {
        egui::Frame::new()
            .stroke(egui::Stroke::new(1.0, color::ACCENT))
            .corner_radius(radius::ROW)
            .inner_margin(egui::Margin::same(space::SM as i8))
            .show(ui, |ui| side(ui, i18n, &p.sides[0], &p.sides[1].tag, true));
    };
    if ui.available_width() >= 680.0 {
        bf_ui_kit::columns(ui, 2, |cols| {
            mine(&mut cols[0]);
            side(&mut cols[1], i18n, &p.sides[1], &p.sides[0].tag, false);
        });
    } else {
        mine(ui);
        side(ui, i18n, &p.sides[1], &p.sides[0].tag, false);
    }
    let summary = if p.mutual {
        i18n.tr_args(
            "nuclear-mutual",
            &[(
                "risk",
                arg(i18n.decimal(f64::from(p.risk_per_week) / 10.0, 1)),
            )],
        )
    } else {
        i18n.tr("nuclear-not-mutual")
    };
    bf_ui_kit::small(ui, &summary);
    // N-IA: the chance of escalation the AI weighs before it declares or joins.
    if let Some(e) = p.escalation {
        let pm = |x: u32| i18n.decimal(f64::from(x) / 10.0, 1);
        let line = i18n.tr_args(
            "nuclear-escalation",
            &[
                ("chance", arg(pm(e.chance))),
                ("weeks", arg(e.weeks.to_string())),
                ("max", arg(pm(e.max))),
            ],
        );
        ui.add(
            egui::Label::new(RichText::new(line).font(sans(size::SMALL)).color(
                if e.chance > e.max {
                    color::ACCENT
                } else {
                    color::TEXT_MUTED
                },
            ))
            .wrap(),
        );
    }
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "nuclear-opacity-note",
            &[(
                "share",
                arg(i18n.decimal(f64::from(p.opaque_weight) / 10.0, 0)),
            )],
        ),
    );
}
