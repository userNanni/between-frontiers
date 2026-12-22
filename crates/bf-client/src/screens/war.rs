//! The war window (phase 5, slice C; `docs/war.pt-BR.md`, "A guerra no tick"): the player's
//! wars, each with its sides, the demand at stake and the states occupied either way; one front
//! per enemy country with the player's posture (hold or attack, by key), the men and the power
//! of both sides, the losses and the advance of the last week, and each segment with the six
//! terms of each side's power, how far the front has gone into each state, its width, each
//! side's men per km and how dug in it is. Above the fronts, each side's war support (its terms,
//! its interest groups, how fast the vote and the censorship let it move, the countdown and the
//! fall), the regions occupied either way with their resistance, garrison and what they yield,
//! and the devastation. Peace goes through the negotiation table.

use bf_i18n::{Arg, I18n};
use bf_sim::game::GameCommand;
use bf_ui_kit::theme::sans;
use bf_ui_kit::tokens::{color, size, space};
use bf_ui_kit::{Button, ButtonSize};
use egui::{Rect, RichText, Ui, vec2};

use super::region;
use crate::army_view::ArmyView;
use crate::keys::{self, Tip, id};
use crate::text::{country_article, country_name, date_long};
use crate::war_view::{Fallen, Front, Occupied, Segment, SupportLine, WarLine, WarView};
use crate::world::World;

const WINDOW: egui::Vec2 = egui::vec2(980.0, 660.0);
const MIN_WINDOW: egui::Vec2 = egui::vec2(560.0, 360.0);
/// A region's devastation is listed from 1 % of its buildings or 100 civilians killed, at most
/// five; the rest are counted.
const WRECK_FLOOR_SHARE: i32 = 10;
const WRECK_FLOOR_CIVILIANS: u64 = 100;
const WRECKS_SHOWN: usize = 5;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// The window's tabs: the war, the drawn fronts (switch `fronts`) and the navy's task forces
/// (switch `fleet_missions`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    War,
    Fronts,
    Fleet,
}

#[derive(Clone, Debug, Default)]
pub struct Window {
    /// The war shown (its id); the first when none.
    pub war: Option<u32>,
    pub tab: Tab,
    /// The "Frentes" tab: the selection, the front being drawn, an act waiting for its second
    /// step.
    pub fronts: super::fronts::FrontsUi,
    /// The fronts whose segments are open, by enemy tag.
    pub open: Vec<String>,
    /// The expedition's goal the player set, by war, until the tick applies it (`None` inside:
    /// back to the rule).
    pub expedition: Option<(u32, Option<u64>)>,
    /// IU1: the share of the transport the player set, until the tick applies it (`None`
    /// inside: back to the rule).
    pub requisition: Option<Option<u16>>,
    /// The nuclear use being drafted (step 4).
    pub strike: StrikeDraft,
    /// The "Navy" tab: the task force being set.
    pub fleet: super::fleet::FleetUi,
}

/// A use being drafted: the aim, the warheads, and whether the first click asked.
#[derive(Clone, Debug)]
pub struct StrikeDraft {
    pub countervalue: bool,
    pub warheads: u32,
    pub asked: bool,
}

impl Default for StrikeDraft {
    fn default() -> Self {
        Self {
            countervalue: false,
            warheads: 1,
            asked: false,
        }
    }
}

#[derive(Default)]
pub struct Response {
    pub close: bool,
    pub place_done: bool,
    pub commands: Vec<GameCommand>,
    /// Propose peace to this country at the negotiation table.
    pub peace: Option<String>,
    /// A nuclear use confirmed: a restore point first, then the command.
    pub nuclear_use: Option<GameCommand>,
    /// An act that leaves line uncovered was confirmed (the "Frentes" tab): a restore point
    /// before its commands.
    pub gap: bool,
    /// Frame these states on the map (a front, from its name).
    pub frame: Option<Vec<u16>>,
}

fn names(i18n: &I18n, tags: &[String]) -> String {
    tags.iter()
        .map(|t| country_name(i18n, t))
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn state_name(i18n: &I18n, world: Option<&World>, id: u16) -> String {
    world
        .and_then(|w| w.states.get(usize::from(id).checked_sub(1)?))
        .map_or_else(|| id.to_string(), |s| crate::text::state_name(i18n, &s.def))
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    screen: Rect,
    i18n: &I18n,
    world: Option<&World>,
    view: Option<&WarView>,
    army: Option<&ArmyView>,
    fronts: Option<&crate::fronts_view::FrontsView>,
    fleet: Option<&crate::fleet_view::FleetScreen>,
    window: &mut Window,
    place: &mut crate::hud::WindowPlace,
) -> Response {
    let mut out = Response::default();
    // A front drawn on the map: the window steps aside for a bar, and the map takes the clicks.
    if let Some(fv) = fronts
        && window.fronts.draft.as_ref().is_some_and(|d| d.on_map)
    {
        let top = screen.top() + super::top_bar::LEFT_BOTTOM;
        egui::Area::new(ui.make_persistent_id("fronts-drawing-bar"))
            .fixed_pos(egui::pos2(screen.center().x - 260.0, top))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(520.0f32.min(screen.width() - 32.0));
                    let o = super::fronts::drawing_bar(ui, i18n, fv, &mut window.fronts);
                    out.commands.extend(o.commands);
                    out.gap |= o.gap;
                });
            });
        return out;
    }
    let top = screen.top() + super::top_bar::LEFT_BOTTOM;
    let size = WINDOW.min(vec2(
        screen.width() - 32.0,
        screen.bottom() - top - space::LG,
    ));
    let default = Rect::from_min_size(egui::pos2(screen.center().x - size.x / 2.0, top), size);
    let (rect, moved) = super::window_frame(ui, "war", default, screen, place, MIN_WINDOW);
    out.place_done |= moved;
    region(ui, rect.shrink(space::XL), |ui| {
        ui.horizontal(|ui| {
            bf_ui_kit::title(ui, &i18n.tr("war-title"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = i18n.tr("gov-close");
                let tip = keys::tip(ui.ctx(), &label, id::BACK);
                let close = bf_ui_kit::close_button(ui, &label, &tip);
                if close.clicked() || keys::single(ui, "war.close", 'X', close.rect) {
                    out.close = true;
                }
            });
        });
        bf_ui_kit::divider(ui);
        // The drawn fronts (switch `fronts`) and the navy (switch `fleet_missions`), each in its
        // own tab.
        if fronts.is_some() || fleet.is_some() {
            let mut options = vec![(Tab::War, i18n.tr("war-tab-war"))];
            let mut tips = vec![Tip::Item('T', "war.tab.war".into(), "1")];
            if fronts.is_some() {
                options.push((Tab::Fronts, i18n.tr("war-tab-fronts")));
                tips.push(Tip::Item('T', "war.tab.fronts".into(), "2"));
            }
            if fleet.is_some() {
                options.push((Tab::Fleet, i18n.tr("war-tab-fleet")));
                tips.push(Tip::Item('T', "war.tab.fleet".into(), "3"));
            }
            if !options.iter().any(|(t, _)| *t == window.tab) {
                window.tab = Tab::War;
            }
            keys::segmented(ui, &mut window.tab, &options, &tips);
            if let (Tab::Fleet, Some(f)) = (window.tab, fleet) {
                egui::ScrollArea::vertical()
                    .id_salt("war-fleet")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(ui.available_width() - space::LG);
                        super::scroll_keys(ui);
                        super::fleet::show(
                            ui,
                            i18n,
                            world,
                            f,
                            &mut window.fleet,
                            &mut out.commands,
                        );
                    });
                return;
            }
            if let (Tab::Fronts, Some(fv)) = (window.tab, fronts) {
                egui::ScrollArea::vertical()
                    .id_salt("war-fronts")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(ui.available_width() - space::LG);
                        super::scroll_keys(ui);
                        let o = super::fronts::show(ui, i18n, world, fv, &mut window.fronts);
                        out.commands.extend(o.commands);
                        out.gap |= o.gap;
                        out.frame = o.frame;
                    });
                return;
            }
        } else {
            window.tab = Tab::War;
        }
        let Some(v) = view else {
            bf_ui_kit::muted(ui, &i18n.tr("war-off"));
            return;
        };
        if v.wars.is_empty() {
            // A war that ended reads as ended, with its record, never as a war of zeros.
            for e in v.ended.iter().rev() {
                ended(ui, i18n, e);
            }
            bf_ui_kit::gap(ui, space::XS);
            bf_ui_kit::muted(ui, &i18n.tr("war-none"));
            return;
        }
        // More than one war: pick it.
        if v.wars.len() > 1 {
            let options: Vec<(u32, String)> = v
                .wars
                .iter()
                .map(|w| (w.id, names(i18n, &w.theirs)))
                .collect();
            let keys_: Vec<String> = (1..=options.len()).map(|k| k.to_string()).collect();
            let tips: Vec<Tip<'_>> = options
                .iter()
                .zip(&keys_)
                .map(|((id, _), k)| Tip::Item('Z', format!("war.pick.{id}"), k))
                .collect();
            let mut picked = window.war.unwrap_or(v.wars[0].id);
            if keys::segmented(ui, &mut picked, &options, &tips) {
                window.war = Some(picked);
            }
        }
        let w = window
            .war
            .and_then(|id| v.wars.iter().find(|w| w.id == id))
            .unwrap_or(&v.wars[0]);
        egui::ScrollArea::vertical()
            .id_salt("war")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() - space::LG);
                super::scroll_keys(ui);
                ui.spacing_mut().item_spacing.y = space::SM;
                war(ui, i18n, world, v, army, w, window, &mut out);
            });
    });
    out.place_done |= super::window_grip(ui, "war", rect, place, MIN_WINDOW);
    out
}

#[allow(clippy::too_many_arguments)]
fn war(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    v: &WarView,
    army: Option<&ArmyView>,
    w: &WarLine,
    window: &mut Window,
    out: &mut Response,
) {
    bf_ui_kit::heading(
        ui,
        &i18n.tr_args(
            "war-sides",
            &[
                ("ours", arg(names(i18n, &w.ours))),
                ("theirs", arg(names(i18n, &w.theirs))),
            ],
        ),
    );
    let since = laplace_schelling::calendar::Date::new(w.since.0, w.since.1, w.since.2);
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            if w.declared {
                "war-since-declared"
            } else {
                "war-since-declared-on"
            },
            &[
                ("date", arg(date_long(i18n, since))),
                ("weeks", arg(w.weeks.to_string())),
                ("count", Arg::Num(w.weeks as f64)),
            ],
        ),
    );
    let at_stake: Vec<String> = w
        .demand
        .clauses
        .iter()
        .map(|c| i18n.tr(&format!("clause-{}", c.kind.key())))
        .collect();
    if !at_stake.is_empty() {
        bf_ui_kit::stat_row(ui, &i18n.tr("war-at-stake"), &at_stake.join(" · "));
    }
    // The war's support decides the peace (G4): the first block, each side's.
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(ui, &i18n.tr("war-support"));
    if w.support.iter().all(Option::is_none) {
        bf_ui_kit::small(ui, &i18n.tr("war-support-soon"));
    } else {
        let wide = ui.available_width() >= 680.0;
        // The player's side first, framed; the enemy leader's beside it.
        let side = |ui: &mut Ui, s: &Option<SupportLine>, mine: bool| {
            if let Some(s) = s {
                support(ui, i18n, v, s, mine);
            }
        };
        if wide {
            bf_ui_kit::columns(ui, 2, |cols| {
                side(&mut cols[0], &w.support[0], true);
                side(&mut cols[1], &w.support[1], false);
            });
        } else {
            side(ui, &w.support[0], true);
            side(ui, &w.support[1], false);
        }
        if let Some((peace, collapse)) = v.thresholds {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "war-support-thresholds",
                    &[
                        ("peace", arg(per_mille(i18n, peace))),
                        ("collapse", arg(per_mille(i18n, collapse))),
                    ],
                ),
            );
        }
    }
    // Occupation: the regions held either way, with what each yields and costs.
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(ui, &i18n.tr("war-occupation"));
    if let Some(o) = &v.overrun {
        overrun(ui, i18n, o);
    }
    if w.occupied.is_empty() {
        for (list, key) in [(&w.taken, "war-taken"), (&w.lost, "war-lost")] {
            let shown: Vec<String> = list.iter().map(|s| state_name(i18n, world, *s)).collect();
            let value = if shown.is_empty() {
                i18n.tr("war-states-none")
            } else {
                shown.join(", ")
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(i18n.tr(key))
                        .font(sans(size::SMALL))
                        .color(color::TEXT_MUTED),
                );
                ui.add(egui::Label::new(RichText::new(value).font(sans(size::SMALL))).wrap());
            });
        }
    } else {
        // What the occupation moves in a week, each way.
        let week = |ours: bool| -> f64 {
            w.occupied
                .iter()
                .filter(|o| o.ours == ours)
                .map(|o| o.taken)
                .sum()
        };
        if !w.occupied.is_empty() {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "war-occupation-week",
                    &[
                        ("ours", arg(crate::text::money(i18n, week(true)))),
                        ("theirs", arg(crate::text::money(i18n, week(false)))),
                    ],
                ),
            );
        }
        for (ours, key) in [(true, "war-taken"), (false, "war-lost")] {
            let list: Vec<&Occupied> = w.occupied.iter().filter(|o| o.ours == ours).collect();
            bf_ui_kit::caption(ui, &i18n.tr(key));
            if list.is_empty() {
                bf_ui_kit::small(ui, &i18n.tr("war-states-none"));
            }
            for o in list {
                let line = i18n.tr_args(
                    "war-occupied-line",
                    &[
                        ("state", arg(state_name(i18n, world, o.state))),
                        ("by", arg(country_name(i18n, &o.by))),
                        ("weeks", arg(o.weeks.to_string())),
                        ("count", Arg::Num(f64::from(o.weeks))),
                        ("resistance", arg(per_mille(i18n, o.resistance))),
                        ("garrison", arg(per_mille(i18n, o.garrison))),
                        ("taken", arg(crate::text::money(i18n, o.taken))),
                        ("extraction", arg(per_mille(i18n, o.extraction))),
                        ("cap", arg(per_mille(i18n, o.extraction_cap))),
                    ],
                );
                ui.add(egui::Label::new(RichText::new(line).font(sans(size::SMALL))).wrap())
                    .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("war-occupied-tip")));
            }
        }
    }
    // The garrison each occupier keeps: the men needed, the share kept, its garrison troops and
    // its open order of them.
    for g in &w.garrisons {
        let share = if g.need > 0 {
            g.kept as f64 / g.need as f64
        } else {
            1.0
        };
        let source = if g.kept == 0 {
            i18n.tr("war-garrison-short")
        } else if g.posts >= g.kept {
            i18n.tr("war-garrison-posts")
        } else if g.posts == 0 {
            i18n.tr("war-garrison-field")
        } else {
            i18n.tr_args(
                "war-garrison-mixed",
                &[
                    ("posts", arg(i18n.int(g.posts as i64))),
                    ("field", arg(i18n.int((g.kept - g.posts) as i64))),
                ],
            )
        };
        let mut line = i18n.tr_args(
            "war-garrison-line",
            &[
                ("by", arg(country_name(i18n, &g.by))),
                ("need", arg(i18n.int(g.need as i64))),
                ("kept", arg(super::budget::pct(i18n, share * 100.0, 1))),
                ("source", arg(source)),
            ],
        );
        if g.ordered > 0.0 {
            line.push(' ');
            line.push_str(&i18n.tr_args(
                "war-garrison-ordered",
                &[("n", arg(i18n.int((g.ordered * 1000.0).round() as i64)))],
            ));
        }
        ui.add(egui::Label::new(RichText::new(line).font(sans(size::SMALL))).wrap())
            .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("war-garrison-tip")));
    }
    // Devastation: each side's total, then the regions past a floor, the worst first, and how
    // many more lost less.
    let hit: Vec<&crate::war_view::Wreck> = w
        .wrecks
        .iter()
        .filter(|k| k.share > 0 || k.civilians > 0)
        .collect();
    if !hit.is_empty() {
        bf_ui_kit::caption(ui, &i18n.tr("war-devastation"));
        for ours in [true, false] {
            let side: Vec<&&crate::war_view::Wreck> =
                hit.iter().filter(|k| k.ours == ours).collect();
            if side.is_empty() {
                continue;
            }
            let civilians: u64 = side.iter().map(|k| k.civilians).sum();
            bf_ui_kit::stat_row(
                ui,
                &i18n.tr(if ours {
                    "war-devastation-ours"
                } else {
                    "war-devastation-theirs"
                }),
                &i18n.tr_args(
                    "war-devastation-total",
                    &[
                        ("civilians", arg(i18n.int(civilians as i64))),
                        ("count", Arg::Num(civilians as f64)),
                        ("regions", arg(i18n.int(side.len() as i64))),
                        ("n", Arg::Num(side.len() as f64)),
                    ],
                ),
            );
        }
        let mut worst: Vec<&&crate::war_view::Wreck> = hit
            .iter()
            .filter(|k| k.share >= WRECK_FLOOR_SHARE || k.civilians >= WRECK_FLOOR_CIVILIANS)
            .collect();
        worst.sort_by(|a, b| b.share.cmp(&a.share).then(b.civilians.cmp(&a.civilians)));
        let more = hit.len() - worst.len().min(WRECKS_SHOWN);
        for k in worst.into_iter().take(WRECKS_SHOWN) {
            // A share under 0.05 % would read "0.0 %": the line keeps only the civilians.
            let key = match (k.ours, f64::from(k.share) / 10.0 < 0.05) {
                (true, false) => "war-wreck-ours",
                (false, false) => "war-wreck-theirs",
                (true, true) => "war-wreck-ours-civilians",
                (false, true) => "war-wreck-theirs-civilians",
            };
            let line = i18n.tr_args(
                key,
                &[
                    ("state", arg(state_name(i18n, world, k.state))),
                    (
                        "share",
                        arg(super::budget::pct(i18n, f64::from(k.share) / 10.0, 1)),
                    ),
                    ("civilians", arg(i18n.int(k.civilians as i64))),
                    ("count", Arg::Num(k.civilians as f64)),
                ],
            );
            ui.add(egui::Label::new(RichText::new(line).font(sans(size::SMALL))).wrap());
        }
        if more > 0 {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "war-devastation-more",
                    &[
                        ("n", arg(i18n.int(more as i64))),
                        ("count", Arg::Num(more as f64)),
                    ],
                ),
            );
        }
    }
    // The reconstruction of the wrecked land, by building: destroyed and come back.
    for (side, key) in [(0, "war-rebuild-ours"), (1, "war-rebuild-theirs")] {
        // A building with every level back reads "rebuilt" in a count, not as "3 of 3"; nothing
        // destroyed, no line.
        let all = &w.rebuild[side];
        let rows: Vec<&crate::war_view::RebuildRow> = all
            .iter()
            .filter(|r| r.destroyed > 0 && r.back < r.destroyed)
            .collect();
        let rebuilt = all
            .iter()
            .filter(|r| r.destroyed > 0 && r.back >= r.destroyed)
            .count();
        if rows.is_empty() && rebuilt == 0 {
            continue;
        }
        let mut parts: Vec<String> = rows
            .iter()
            .take(WRECKS_SHOWN)
            .map(|r| {
                i18n.tr_args(
                    "war-rebuild-building",
                    &[
                        (
                            "building",
                            arg(i18n.tr(&format!("building-{}", r.building))),
                        ),
                        ("back", arg(i18n.int(i64::from(r.back)))),
                        ("destroyed", arg(i18n.int(i64::from(r.destroyed)))),
                    ],
                )
            })
            .collect();
        if rebuilt > 0 {
            parts.push(i18n.tr_args(
                "war-rebuild-done",
                &[
                    ("n", arg(i18n.int(rebuilt as i64))),
                    ("count", Arg::Num(rebuilt as f64)),
                ],
            ));
        }
        bf_ui_kit::caption(ui, &i18n.tr(key));
        pieces(ui, &parts, color::TEXT);
        if rows.len() > WRECKS_SHOWN {
            let more = rows.len() - WRECKS_SHOWN;
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "war-rebuild-more",
                    &[
                        ("n", arg(i18n.int(more as i64))),
                        ("count", Arg::Num(more as f64)),
                    ],
                ),
            );
        }
    }
    if !w.fallout.is_empty() || w.late.is_some() {
        fallout(ui, i18n, world, &w.fallout, w.late.as_ref());
    }
    if let Some(p) = &w.nuclear {
        super::nuclear::show(ui, i18n, p);
        if let Some(s) = &p.strike {
            strike(ui, i18n, v, s, &mut window.strike, out);
        }
    }
    if let Some(f) = &v.fleet {
        fleet(ui, i18n, f);
    }
    let raiders = v.against_us.as_deref().filter(|r| !r.is_empty());
    if !v.cut_ours.is_empty() {
        cut_ours(ui, i18n, &v.cut_ours, raiders);
    } else if let Some(r) = raiders {
        against_us(ui, i18n, r, true);
    }
    if let Some(r) = &v.requisition {
        requisition(ui, i18n, v, r, &mut window.requisition, out);
    }
    if let Some(t) = &v.army_transport {
        army_transport(ui, i18n, world, t);
    }
    if let Some(e) = &w.expedition {
        expedition(ui, i18n, world, v, w.id, e, &mut window.expedition, out);
    }
    // The fronts, and the generation our army fights with.
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(ui, &i18n.tr("war-fronts"));
    bf_ui_kit::small(ui, &i18n.tr("war-fronts-basis"));
    if let Some(a) = army {
        ui.add(
            egui::Label::new(
                RichText::new(super::forces::generation_line(i18n, a)).font(sans(size::SMALL)),
            )
            .wrap(),
        )
        .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("army-war-tip")));
    }
    for (k, f) in w.fronts.iter().enumerate() {
        front(ui, i18n, world, v, k, f, window, out);
    }
    bf_ui_kit::stat_row(ui, &i18n.tr("war-our-losses"), &i18n.int(v.losses as i64));
    // Peace, at the negotiation table, with the other side's leader.
    bf_ui_kit::gap(ui, space::SM);
    if let Some(leader) = w.theirs.first() {
        let b = Button::secondary(&i18n.tr_args(
            "war-peace",
            &[
                ("country", arg(country_name(i18n, leader))),
                (
                    "article",
                    arg(country_article(i18n, leader).trim().to_owned()),
                ),
            ],
        ))
        .size(ButtonSize::Medium)
        .show(ui);
        if b.clicked() || keys::single(ui, "war.peace", 'Q', b.rect) {
            out.peace = Some(leader.clone());
        }
        bf_ui_kit::small(ui, &i18n.tr("war-peace-note"));
    }
}

#[allow(clippy::too_many_arguments)]
fn front(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    v: &WarView,
    k: usize,
    f: &Front,
    window: &mut Window,
    out: &mut Response,
) {
    bf_ui_kit::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = space::XS;
        ui.horizontal(|ui| {
            ui.strong(i18n.tr_args(
                "war-front",
                &[("country", arg(crate::text::with_article(i18n, &f.enemy)))],
            ));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Hold or attack: two buttons, the one in force marked; F + the front's number
                // switches it.
                let (hold, attack) = (i18n.tr("war-hold"), i18n.tr("war-attack"));
                // The order in force; mixed (fronts set one by one) marks neither.
                let order = f.order();
                let a = if order == Some(true) {
                    Button::primary(&attack)
                } else {
                    Button::ghost(&attack)
                }
                .size(ButtonSize::Small)
                .show(ui);
                let h = if order == Some(false) {
                    Button::primary(&hold)
                } else {
                    Button::ghost(&hold)
                }
                .size(ButtonSize::Small)
                .show(ui);
                let typed = keys::item(
                    ui,
                    'F',
                    format!("war.posture.{}", f.enemy),
                    &(k + 1).to_string(),
                    a.rect.union(h.rect),
                );
                let want = if typed {
                    Some(order != Some(true))
                } else if a.clicked() && order != Some(true) {
                    Some(true)
                } else if h.clicked() && order != Some(false) {
                    Some(false)
                } else {
                    None
                };
                if let Some(attack) = want {
                    out.commands.push(GameCommand::SetPosture {
                        tag: v.me.clone(),
                        enemy: f.enemy.clone(),
                        attack,
                    });
                }
                if let (None, Some((n, m))) = (order, f.drawn) {
                    bf_ui_kit::small(
                        ui,
                        &i18n.tr_args(
                            "war-posture-mixed",
                            &[
                                ("n", arg(i18n.int(n as i64))),
                                ("m", arg(i18n.int(m as i64))),
                            ],
                        ),
                    );
                } else {
                    bf_ui_kit::small(ui, &i18n.tr("war-posture"));
                }
            });
        });
        match f.order() {
            Some(true) => bf_ui_kit::small(ui, &i18n.tr("war-attack-note")),
            Some(false) => bf_ui_kit::small(ui, &i18n.tr("war-hold-note")),
            None => bf_ui_kit::small(ui, &i18n.tr("war-mixed-note")),
        };
        if f.drawn.is_some() && f.order().is_some() {
            bf_ui_kit::small(ui, &i18n.tr("war-posture-fronts-note"));
        }
        supply_summary(ui, i18n, world, f, v.requisition.map(|r| r.share()));
        if f.segments.is_empty() {
            bf_ui_kit::small(ui, &i18n.tr("war-front-none"));
        } else {
            let both = |a: String, b: String| {
                i18n.tr_args("war-both", &[("ours", arg(a)), ("theirs", arg(b))])
            };
            let int = |x: f64| i18n.int(x.round() as i64);
            bf_ui_kit::stat_row(ui, &i18n.tr("war-men"), &both(int(f.men(0)), int(f.men(1))));
            bf_ui_kit::stat_row(
                ui,
                &i18n.tr("war-power"),
                &both(i18n.decimal(f.power(0), 1), i18n.decimal(f.power(1), 1)),
            );
            bf_ui_kit::stat_row(
                ui,
                &i18n.tr("war-week-losses"),
                &both(
                    i18n.int(f.week_losses(0) as i64),
                    i18n.int(f.week_losses(1) as i64),
                ),
            );
            // The mean over the segments, as a front moves, and the fastest segment.
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(i18n.tr("war-advance"))
                        .font(sans(size::BODY))
                        .color(color::TEXT_MUTED),
                )
                .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("war-advance-tip")));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(i18n.tr_args(
                            "war-advance-value",
                            &[
                                ("mean", arg(km(i18n, f.advance_mean()))),
                                ("most", arg(i18n.decimal(f.advance_most().abs(), 1))),
                            ],
                        ))
                        .font(bf_ui_kit::theme::sans_medium(size::BODY))
                        .color(color::TEXT),
                    )
                    .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("war-advance-tip")));
                });
            });
        }
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("war-enemy-losses"),
            &i18n.int(f.enemy_losses as i64),
        );
        // Scorched earth, read only: the order is given in the Agendas.
        if let Some(sc) = &f.scorch {
            bf_ui_kit::stat_row(
                ui,
                &i18n.tr("scorch-front"),
                &i18n.tr(if sc.ordered {
                    "scorch-front-ordered"
                } else {
                    "scorch-front-none"
                }),
            );
            for b in &sc.burned {
                bf_ui_kit::small(
                    ui,
                    &i18n.tr_args(
                        "scorch-burned-line",
                        &[
                            ("state", arg(state_name(i18n, world, b.state))),
                            ("to", arg(country_name(i18n, &b.to))),
                            ("levels", arg(i18n.int(b.levels))),
                            (
                                "share",
                                arg(super::budget::pct(i18n, f64::from(b.share) / 10.0, 1)),
                            ),
                            (
                                "date",
                                arg(date_long(
                                    i18n,
                                    laplace_schelling::calendar::Date::from_days(b.day),
                                )),
                            ),
                        ],
                    ),
                );
            }
        }
        if !f.segments.is_empty() {
            let open = window.open.contains(&f.enemy);
            let label = i18n.tr_args(
                if open {
                    "war-segments-hide"
                } else {
                    "war-segments-show"
                },
                &[
                    ("n", arg(f.segments.len().to_string())),
                    ("count", Arg::Num(f.segments.len() as f64)),
                ],
            );
            let b = Button::ghost(&label).size(ButtonSize::Small).show(ui);
            if b.clicked()
                || keys::item(
                    ui,
                    'S',
                    format!("war.segments.{}", f.enemy),
                    &(k + 1).to_string(),
                    b.rect,
                )
            {
                if open {
                    window.open.retain(|e| *e != f.enemy);
                } else {
                    window.open.push(f.enemy.clone());
                }
            }
            if open {
                for s in &f.segments {
                    segment(ui, i18n, world, v, s);
                }
            }
        }
    });
}

/// A per-mille value as a percentage.
fn per_mille(i18n: &I18n, x: i32) -> String {
    super::budget::pct(i18n, f64::from(x) / 10.0, 0)
}

/// One side's support: the value on a bar marked at the peace and the collapse, where the terms
/// pull it, the groups that weigh most, and the government's fall when it comes.
fn support(ui: &mut Ui, i18n: &I18n, v: &WarView, s: &SupportLine, mine: bool) {
    if mine {
        egui::Frame::new()
            .stroke(egui::Stroke::new(1.0, color::ACCENT))
            .corner_radius(4.0)
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| support_body(ui, i18n, v, s, true));
    } else {
        support_body(ui, i18n, v, s, false);
    }
}

fn support_body(ui: &mut Ui, i18n: &I18n, v: &WarView, s: &SupportLine, mine: bool) {
    let thresholds = v.thresholds;
    ui.spacing_mut().item_spacing.y = space::XS;
    ui.horizontal(|ui| {
        let name = country_name(i18n, &s.country);
        ui.strong(if mine {
            i18n.tr_args("war-support-you", &[("country", arg(name))])
        } else {
            name
        });
        ui.label(
            RichText::new(per_mille(i18n, s.value))
                .font(bf_ui_kit::theme::sans_medium(size::BODY))
                .color(match thresholds {
                    Some((_, collapse)) if s.value < collapse => color::DANGER,
                    Some((peace, _)) if s.value < peace => color::ACCENT,
                    _ => color::POSITIVE,
                }),
        );
    });
    // The bar, with a tick at each threshold.
    let width = ui.available_width().min(320.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 3.0, color::SURFACE_SUNKEN);
    let mut fill = rect;
    fill.set_width(rect.width() * (s.value.clamp(0, 1000) as f32 / 1000.0));
    p.rect_filled(fill, 3.0, color::ACCENT);
    if let Some((peace, collapse)) = thresholds {
        for (t, c) in [(peace, color::TEXT_MUTED), (collapse, color::DANGER)] {
            let x = rect.left() + rect.width() * (t as f32 / 1000.0);
            p.vline(x, rect.expand(3.0).y_range(), egui::Stroke::new(1.5, c));
        }
    }
    // Where it tends and why, each part named for the player.
    let terms: Vec<String> = s
        .terms
        .iter()
        .filter(|(_, x)| x.abs() >= 5)
        .map(|(k, x)| {
            let key = match (*k, *x < 0) {
                ("result", true) => "war-support-why-result-down".to_owned(),
                ("result", false) => "war-support-why-result-up".to_owned(),
                ("territory", true) => "war-support-why-territory-lost".to_owned(),
                ("territory", false) => "war-support-why-territory-won".to_owned(),
                (k, _) => format!("war-support-why-{k}"),
            };
            i18n.tr_args(
                "war-support-term",
                &[
                    ("term", arg(i18n.tr(&key))),
                    ("value", arg(signed_whole(*x))),
                ],
            )
        })
        .collect();
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            if s.target < s.value - 5 {
                "war-support-tends-down"
            } else if s.target > s.value + 5 {
                "war-support-tends-up"
            } else {
                "war-support-tends-still"
            },
            &[("target", arg(per_mille(i18n, s.target)))],
        ),
    );
    pieces(ui, &terms, color::TEXT);
    // The measures behind the terms, as the support read them last week.
    if let Some(k) = s.killed_per_thousand {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "war-support-measures",
                &[
                    ("killed", arg(i18n.decimal(k, 1))),
                    (
                        "basic",
                        arg(super::budget::pct(i18n, f64::from(s.deprivation) / 10.0, 1)),
                    ),
                    (
                        "occupied",
                        arg(super::budget::pct(i18n, f64::from(s.occupied) / 10.0, 1)),
                    ),
                ],
            ),
        );
    }
    // The measure behind the front's term: its course, km a week.
    if s.momentum_km.abs() >= 0.05 {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                if s.momentum_km < 0.0 {
                    "war-support-momentum-back"
                } else {
                    "war-support-momentum-forward"
                },
                &[("km", arg(i18n.decimal(s.momentum_km.abs(), 1)))],
            ),
        );
    }
    // When the other side last proposed peace, and when it may again. With the first proposal
    // waiting (2a) and none made yet, the weeks are the war's: say when it may first propose,
    // if its side proposes at all.
    if !mine && s.first_wait {
        if s.proposes && s.asked < s.ask_weeks {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "war-support-first-ask",
                    &[("again", Arg::Num(f64::from(s.ask_weeks - s.asked)))],
                ),
            );
        }
    } else if !mine && s.ask_weeks > 0 && s.asked < s.ask_weeks {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "war-support-asked",
                &[
                    ("weeks", Arg::Num(f64::from(s.asked))),
                    ("again", Arg::Num(f64::from(s.ask_weeks - s.asked))),
                ],
            ),
        );
    }
    let groups: Vec<String> = s
        .groups
        .iter()
        .take(4)
        .map(|(key, v, clout)| {
            i18n.tr_args(
                "war-support-group",
                &[
                    ("group", arg(i18n.tr(&format!("ig-{key}")))),
                    ("value", arg(per_mille(i18n, *v))),
                    ("clout", arg(per_mille(i18n, i32::from(*clout)))),
                ],
            )
        })
        .collect();
    // One group per piece, so a line breaks between groups and never inside one's numbers.
    pieces(ui, &groups, color::TEXT);
    // How fast it moves, in weeks to go half the way; the vote and the censorship in words.
    if s.speed > 0 {
        let half = (0.5f64.ln() / (1.0 - s.speed as f64 / 1000.0).ln())
            .ceil()
            .max(1.0);
        let mut parts = vec![i18n.tr_args(
            "war-support-pace",
            &[
                ("weeks", arg(i18n.int(half as i64))),
                ("count", Arg::Num(half)),
            ],
        )];
        if s.censorship >= 300 {
            parts.push(i18n.tr(if s.target < s.value {
                "war-support-censored-fall"
            } else {
                "war-support-censored"
            }));
        }
        if s.franchise >= 500 {
            parts.push(i18n.tr("war-support-vote-wide"));
        } else if s.franchise < 200 {
            parts.push(i18n.tr("war-support-vote-narrow"));
        }
        pieces(ui, &parts, color::TEXT_MUTED)
            .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("war-support-speed-tip")));
    }
    // What each threshold means for the player (owner's decision A3: the countdown runs for the
    // player too).
    if mine && let Some((peace, collapse)) = thresholds {
        ui.add(
            egui::Label::new(
                RichText::new(i18n.tr_args(
                    "war-support-you-thresholds",
                    &[
                        ("peace", arg(per_mille(i18n, peace))),
                        ("collapse", arg(per_mille(i18n, collapse))),
                        ("weeks", arg(v.revolution_weeks.to_string())),
                        ("count", Arg::Num(f64::from(v.revolution_weeks))),
                    ],
                ))
                .font(sans(size::SMALL))
                .color(color::ACCENT),
            )
            .halign(egui::Align::LEFT)
            .wrap(),
        );
    }
    // The movement against the war: its share of the recruits, the mobilized, the strike in the
    // war industry, the mutiny, and the fall of the government below the peace threshold once
    // enough are mobilized.
    if let Some(m) = &s.anti_war {
        let pm = |x: u16| super::budget::pct(i18n, f64::from(x) / 10.0, 1);
        ui.add(
            egui::Label::new(
                RichText::new(i18n.tr_args(
                    "antiwar-line",
                    &[
                        ("movement", arg(pm(m.movement))),
                        ("weariness", arg(pm(m.weariness))),
                        ("mobilized", arg(pm(m.mobilized))),
                        ("strike", arg(pm(m.strike))),
                        ("mutiny", arg(pm(m.mutiny))),
                    ],
                ))
                .font(sans(size::SMALL)),
            )
            .halign(egui::Align::LEFT)
            .wrap(),
        )
        .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("antiwar-tip")));
        if m.memory > 0 {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args("antiwar-memory", &[("memory", arg(pm(m.memory)))]),
            );
        }
        // AW6: the laws in force slow it.
        if m.brake > 0 {
            bf_ui_kit::small(
                ui,
                &i18n.tr_args("antiwar-brake", &[("brake", arg(pm(m.brake)))]),
            );
        }
        if m.falls_below_peace
            && let Some((peace, _)) = thresholds
        {
            ui.add(
                egui::Label::new(
                    RichText::new(i18n.tr_args(
                        "antiwar-falls-below-peace",
                        &[("peace", arg(per_mille(i18n, peace)))],
                    ))
                    .font(sans(size::SMALL))
                    .color(color::DANGER),
                )
                .wrap(),
            );
        }
    }
    if let Some(weeks) = s.countdown {
        // Opened by the movement (above the collapse, below the peace threshold), or below the
        // collapse.
        let by_movement = s.anti_war.as_ref().is_some_and(|m| m.falls_below_peace)
            && thresholds.is_some_and(|(_, collapse)| s.value >= collapse);
        let text = i18n.tr_args(
            if by_movement {
                "antiwar-countdown"
            } else {
                "war-support-countdown"
            },
            &[
                ("weeks", arg(weeks.to_string())),
                ("count", Arg::Num(f64::from(weeks))),
            ],
        );
        ui.add(
            egui::Label::new(
                RichText::new(text)
                    .font(sans(size::SMALL))
                    .color(color::DANGER),
            )
            .wrap(),
        );
        // What the fall would bring: a new form (and the reputation cut) or the cabinet only.
        if let Some(f) = &s.next_fall {
            let next = match f {
                Fallen::Regime { to, .. } => i18n.tr_args(
                    "war-support-next-regime",
                    &[("form", arg(i18n.tr(&format!("law-{to}"))))],
                ),
                Fallen::Cabinet => i18n.tr("war-support-next-cabinet"),
            };
            ui.add(
                egui::Label::new(
                    RichText::new(next)
                        .font(sans(size::SMALL))
                        .color(color::DANGER),
                )
                .wrap(),
            );
        }
    }
    if let Some(f) = &s.fallen {
        let text = match f {
            Fallen::Regime { to, .. } => i18n.tr_args(
                "war-support-fallen-regime",
                &[("form", arg(i18n.tr(&format!("law-{to}"))))],
            ),
            Fallen::Cabinet => i18n.tr("war-support-fallen-cabinet"),
        };
        ui.add(
            egui::Label::new(
                RichText::new(text)
                    .font(sans(size::SMALL))
                    .color(color::DANGER),
            )
            .wrap(),
        );
    }
}

/// Short texts joined by " · " that wrap only between them, never inside one.
fn pieces(ui: &mut Ui, parts: &[String], tint: egui::Color32) -> egui::Response {
    // The row height comes from the spacing the wrapped layout starts with: set it before.
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
        ui.spacing_mut().interact_size.y = 0.0;
        ui.horizontal_wrapped(|ui| pieces_in(ui, parts, tint))
    })
    .response
}

fn pieces_in(ui: &mut Ui, parts: &[String], tint: egui::Color32) {
    {
        let last = parts.len().saturating_sub(1);
        for (i, part) in parts.iter().enumerate() {
            let text = if i < last {
                format!("{part} · ")
            } else {
                part.clone()
            };
            ui.add(
                egui::Label::new(RichText::new(text).font(sans(size::SMALL)).color(tint))
                    .wrap_mode(egui::TextWrapMode::Extend),
            );
        }
    }
}

/// Per-mille points with a sign, as whole percentage points ("+40", "−9").
fn signed_whole(x: i32) -> String {
    let n = (f64::from(x) / 10.0).round() as i64;
    if n < 0 {
        format!("−{}", -n)
    } else {
        format!("+{n}")
    }
}

/// Kilometres with a sign: positive when the player's side advanced.
fn km(i18n: &I18n, x: f64) -> String {
    let n = i18n.decimal(x.abs(), 1);
    let key = if x > 0.05 {
        "war-km-gained"
    } else if x < -0.05 {
        "war-km-lost"
    } else {
        "war-km-none"
    };
    i18n.tr_args(key, &[("km", arg(n))])
}

fn segment(ui: &mut Ui, i18n: &I18n, world: Option<&World>, v: &WarView, s: &Segment) {
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(i18n.tr_args(
                "war-segment",
                &[
                    ("ours", arg(state_name(i18n, world, s.ours))),
                    ("theirs", arg(state_name(i18n, world, s.theirs))),
                ],
            ))
            .font(sans(size::BODY)),
        );
        if !s.engaged {
            bf_ui_kit::small(ui, &i18n.tr("war-quiet"));
        }
    });
    // The power of each side and its six terms, on hover.
    let terms = |side: usize| {
        s.terms[side]
            .iter()
            .map(|(k, x)| {
                i18n.tr_args(
                    "war-term",
                    &[
                        ("term", arg(i18n.tr(&format!("war-term-{k}")))),
                        ("value", arg(i18n.decimal(*x, 2))),
                    ],
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let line = i18n.tr_args(
        "war-segment-line",
        &[
            ("ours", arg(i18n.decimal(s.power[0], 1))),
            ("theirs", arg(i18n.decimal(s.power[1], 1))),
            ("lost", arg(i18n.int(s.losses[0] as i64))),
            ("killed", arg(i18n.int(s.losses[1] as i64))),
            ("advance", arg(km(i18n, s.advance_km))),
        ],
    );
    let tip = format!(
        "{}\n\n{}\n{}\n\n{}\n{}",
        i18n.tr("war-segment-even"),
        i18n.tr("war-terms-ours"),
        terms(0),
        i18n.tr("war-terms-theirs"),
        terms(1)
    );
    ui.add(egui::Label::new(RichText::new(line).font(sans(size::SMALL))).wrap())
        .on_hover_text(bf_ui_kit::tooltip_text(&tip));
    let width = ui.available_width().min(320.0);
    for (share, key, tint) in [
        (s.into_theirs, "war-into-theirs", color::ACCENT),
        (s.into_ours, "war-into-ours", color::DANGER),
    ] {
        if share <= 0.0 {
            continue;
        }
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                key,
                &[("share", arg(super::budget::pct(i18n, share * 100.0, 0)))],
            ),
        );
        super::journal::bar(ui, share as f32, tint, width);
    }
    // The pace of the segment: how thick each side stands on its width, and how dug in it is.
    if let Some([ours, theirs]) = s.density() {
        ui.add(
            egui::Label::new(
                RichText::new(i18n.tr_args(
                    "war-segment-density",
                    &[
                        ("width", arg(i18n.int(s.width_km.round() as i64))),
                        ("ours", arg(i18n.int(ours.round() as i64))),
                        ("theirs", arg(i18n.int(theirs.round() as i64))),
                        ("full", arg(i18n.int(v.full_line_men_km.round() as i64))),
                    ],
                ))
                .font(sans(size::SMALL))
                .color(color::TEXT_MUTED),
            )
            .wrap(),
        )
        .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("war-segment-density-tip")));
    }
    // The pace each side moved at here: its mobile class, with the share of its men in it.
    if let Some(pace) = s.pace {
        let side = |(m, share): (bf_sim::war::Mobility, f64)| {
            use bf_sim::war::Mobility;
            let key = match m {
                Mobility::Static => "war-pace-static",
                Mobility::Foot => "war-pace-foot",
                Mobility::Light => "war-pace-light",
                Mobility::Horse => "war-pace-horse",
                Mobility::Wheeled => "war-pace-wheeled",
                Mobility::Tracked => "war-pace-tracked",
                Mobility::Ship => "war-pace-ship",
                Mobility::Aircraft => "war-pace-aircraft",
            };
            if matches!(m, Mobility::Static | Mobility::Foot) || share <= 0.0 {
                i18n.tr(key)
            } else {
                i18n.tr_args(
                    "war-pace-share",
                    &[
                        ("pace", arg(i18n.tr(key))),
                        ("share", arg(super::budget::pct(i18n, share * 100.0, 0))),
                    ],
                )
            }
        };
        ui.add(
            egui::Label::new(
                RichText::new(i18n.tr_args(
                    "war-segment-pace",
                    &[("ours", arg(side(pace[0]))), ("theirs", arg(side(pace[1])))],
                ))
                .font(sans(size::SMALL))
                .color(color::TEXT_MUTED),
            )
            .wrap(),
        )
        .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("war-segment-pace-tip")));
    }
    segment_route(ui, i18n, world, s);
    if v.dig_weeks > 0 && s.still_weeks > 0 {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "war-segment-dug",
                &[
                    ("share", arg(super::budget::pct(i18n, s.dug * 100.0, 0))),
                    ("weeks", Arg::Num(f64::from(s.still_weeks))),
                    ("full", Arg::Num(f64::from(v.dig_weeks))),
                ],
            ),
        );
        super::journal::bar(ui, s.dug as f32, color::TEXT_MUTED, width);
    }
}

/// FN1: the share of its need the route carries to our side of the segment, with its bottleneck
/// or the sea leg, and the enemy's share; nothing with the switch off.
fn segment_route(ui: &mut Ui, i18n: &I18n, world: Option<&World>, s: &Segment) {
    let Some(r) = &s.route[0] else {
        return;
    };
    let text = route_text(i18n, world, r);
    let theirs = s.route[1].as_ref().map(|t| {
        i18n.tr_args(
            "war-route-theirs",
            &[("fill", arg(super::budget::pct(i18n, t.fill * 100.0, 0)))],
        )
    });
    let line = match theirs {
        Some(t) => format!("{text} {t}"),
        None => text,
    };
    let tint = if r.fill < 0.999 {
        color::ACCENT
    } else {
        color::TEXT_MUTED
    };
    ui.add(egui::Label::new(RichText::new(line).font(sans(size::SMALL)).color(tint)).wrap())
        .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr(route_tip(r))));
}

/// What the supply and its route are; with MU1 the supply counts the depot's ammunition.
fn route_tip(r: &crate::war_view::RouteLine) -> &'static str {
    if r.depot {
        "war-route-tip-depot"
    } else {
        "war-route-tip"
    }
}

/// "Rota: 74 % da necessidade, gargalo em X" (or cut off, or full).
fn route_text(i18n: &I18n, world: Option<&World>, r: &crate::war_view::RouteLine) -> String {
    let fill = arg(super::budget::pct(i18n, r.fill * 100.0, 0));
    if r.cut {
        return i18n.tr_args("war-route-cut", &[("fill", fill)]);
    }
    let path = route_path(i18n, r);
    match r.bottleneck.filter(|_| r.fill < 0.999) {
        Some(b) => i18n.tr_args(
            "war-route-short",
            &[
                ("fill", fill),
                ("path", arg(path)),
                ("state", arg(state_name(i18n, world, b))),
            ],
        ),
        None if r.fill < 0.999 => i18n.tr_args(
            "war-route-short-sea",
            &[("fill", fill), ("path", arg(path))],
        ),
        None => i18n.tr_args("war-route-full", &[("path", arg(path))]),
    }
}

/// "3.135 km de mar, depois 1 estado, 555 km por terra".
fn route_path(i18n: &I18n, r: &crate::war_view::RouteLine) -> String {
    let sea = r.sea_km.map_or_else(String::new, |km| {
        i18n.tr_args("war-route-sea", &[("km", arg(i18n.int(km)))])
    });
    i18n.tr_args(
        "war-route-path",
        &[
            ("states", Arg::Num(r.states as f64)),
            ("n", arg(i18n.int(r.states as i64))),
            ("km", arg(i18n.int(r.land_km))),
            ("sea", arg(sea)),
        ],
    )
}

/// FN1: the front's supply by its routes, at a glance: the worst-served of our states on it,
/// and the tonnes a week the front asks; nothing with the switch off.
fn supply_summary(ui: &mut Ui, i18n: &I18n, world: Option<&World>, f: &Front, share: Option<f64>) {
    let mut seen: Vec<u16> = Vec::new();
    let mut need = 0.0;
    let mut worst: Option<(&crate::war_view::RouteLine, u16)> = None;
    for s in &f.segments {
        let Some(r) = &s.route[0] else {
            continue;
        };
        if seen.contains(&s.ours) {
            continue;
        }
        seen.push(s.ours);
        need += r.need_t;
        if worst.is_none_or(|(w, _)| r.fill < w.fill) {
            worst = Some((r, s.ours));
        }
    }
    let Some((r, at)) = worst else {
        return;
    };
    let text = if r.fill >= 0.999 {
        i18n.tr_args(
            "war-supply-full",
            &[
                ("need", arg(i18n.int(need.round() as i64))),
                ("n", arg(i18n.int(seen.len() as i64))),
                ("count", Arg::Num(seen.len() as f64)),
            ],
        )
    } else {
        let base = || {
            vec![
                ("need", arg(i18n.int(need.round() as i64))),
                ("state", arg(state_name(i18n, world, at))),
                ("fill", arg(super::budget::pct(i18n, r.fill * 100.0, 0))),
            ]
        };
        if r.cut {
            i18n.tr_args("war-supply-cut", &base())
        } else {
            let mut a = base();
            a.push(("path", arg(route_path(i18n, r))));
            match r.bottleneck {
                Some(b) => {
                    a.push(("bottleneck", arg(state_name(i18n, world, b))));
                    // IU1: why the state is the bottleneck, in words.
                    a.push((
                        "share",
                        arg(super::budget::pct(i18n, share.unwrap_or(0.0) * 100.0, 0)),
                    ));
                    i18n.tr_args("war-supply-short", &a)
                }
                None => i18n.tr_args("war-supply-short-sea", &a),
            }
        }
    };
    let tint = if r.fill < 0.999 {
        color::ACCENT
    } else {
        color::TEXT_MUTED
    };
    ui.add(egui::Label::new(RichText::new(text).font(sans(size::SMALL)).color(tint)).wrap())
        .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr(route_tip(r))));
}

/// IU1: a step of the share of the transport, per mille.
const REQUISITION_STEP: u16 = 50;

/// IU1: the share of each state's transport the army may take for its fronts, as a lever: the
/// rule's or the government's, in steps of 5 %; more for the front is less for the factories.
fn requisition(
    ui: &mut Ui,
    i18n: &I18n,
    v: &WarView,
    r: &crate::war_view::Requisition,
    draft: &mut Option<Option<u16>>,
    out: &mut Response,
) {
    let now = r.fixed.map(|x| (x * 1000.0).round() as u16);
    // What the player set wins over the view until the tick applies it.
    if *draft == Some(now) {
        *draft = None;
    }
    let wanted = draft.unwrap_or(now);
    let rule = (r.rule * 1000.0).round() as u16;
    let pc = |x: u16| super::budget::pct(i18n, f64::from(x) / 10.0, 0);
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(ui, &i18n.tr("war-requisition"));
    let mut fixed = wanted.is_some();
    let (changed, rects) = bf_ui_kit::lever_header(
        ui,
        &i18n.tr("war-requisition-lever"),
        &mut fixed,
        &i18n.tr("lever-rule"),
        &i18n.tr("lever-fixed"),
    );
    let mut typed = false;
    for (rect, (key, on)) in rects.into_iter().zip([("rule", false), ("fixed", true)]) {
        if keys::item(ui, 'F', format!("war.requisition.{key}"), key, rect) && fixed != on {
            fixed = on;
            typed = true;
        }
    }
    if changed || typed {
        let share = fixed.then_some(wanted.unwrap_or(rule));
        *draft = Some(share);
        out.commands.push(GameCommand::SetRequisition {
            tag: v.me.clone(),
            share,
        });
    }
    bf_ui_kit::lever_rule_line(
        ui,
        &if fixed {
            i18n.tr("war-requisition-rule-line-fixed")
        } else {
            i18n.tr_args("war-requisition-rule-line", &[("share", arg(pc(rule)))])
        },
        fixed.then(|| i18n.tr("war-requisition-ordered")).as_deref(),
    );
    if fixed {
        let now = wanted.unwrap_or(rule);
        let d = super::gov_ui::control_row(ui, &i18n.tr("war-requisition-share"), |ui| {
            super::gov_ui::stepper_typed(
                ui,
                &pc(now),
                super::gov_ui::step_width(ui, &[pc(1000)]),
                &i18n.tr("war-requisition-step-tip"),
                now > 0,
                now < 1000,
                super::gov_ui::StepTips {
                    family: 'F',
                    id: "war.requisition.share",
                    row: 0,
                },
                super::gov_ui::typed_int(i18n, i64::from(now / 10), 0, 100),
            )
        });
        let share = match d {
            super::gov_ui::StepOut::Step(d) if d < 0 => Some(now.saturating_sub(REQUISITION_STEP)),
            super::gov_ui::StepOut::Step(_) => Some((now + REQUISITION_STEP).min(1000)),
            super::gov_ui::StepOut::Set(x) => Some(((x.max(0.0) * 10.0) as u16).min(1000)),
            super::gov_ui::StepOut::None => None,
        };
        if let Some(share) = share {
            *draft = Some(Some(share));
            out.commands.push(GameCommand::SetRequisition {
                tag: v.me.clone(),
                share: Some(share),
            });
        }
    }
    bf_ui_kit::small(ui, &i18n.tr("war-requisition-note"));
}

/// A war of the player's that ended: against whom, since when, how it ended (the peace signed
/// at the table, its date and clauses) and the states held at the end.
fn ended(ui: &mut Ui, i18n: &I18n, e: &crate::war_view::EndedWar) {
    let date =
        |d: (i32, u8, u8)| date_long(i18n, laplace_schelling::calendar::Date::new(d.0, d.1, d.2));
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::heading(
        ui,
        &i18n.tr_args("war-ended", &[("theirs", arg(names(i18n, &e.theirs)))]),
    );
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            if e.declared {
                "war-ended-declared"
            } else {
                "war-ended-declared-on"
            },
            &[
                ("date", arg(date(e.since))),
                ("weeks", arg(e.weeks.to_string())),
                ("count", Arg::Num(e.weeks as f64)),
            ],
        ),
    );
    match &e.peace {
        Some(p) => {
            let terms: Vec<String> = p
                .clauses
                .iter()
                .map(|k| i18n.tr(&format!("clause-{k}")))
                .collect();
            bf_ui_kit::stat_row(ui, &i18n.tr("war-ended-peace"), &date(p.date));
            if !terms.is_empty() {
                bf_ui_kit::stat_row(ui, &i18n.tr("war-ended-terms"), &terms.join(" · "));
            }
        }
        None => {
            // Without a peace signed, the side that declared gave up (`support::withdrawn`):
            // the war ends as it began.
            bf_ui_kit::stat_row(ui, &i18n.tr("war-ended-gone"), &date(e.gone));
            bf_ui_kit::small(
                ui,
                &i18n.tr(if e.declared {
                    "war-ended-withdrawn-ours"
                } else {
                    "war-ended-withdrawn-theirs"
                }),
            );
        }
    }
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("war-ended-states"),
        &i18n.tr_args(
            "war-ended-states-value",
            &[
                ("lost", arg(i18n.int(e.lost as i64))),
                ("taken", arg(i18n.int(e.taken as i64))),
            ],
        ),
    );
}

/// States of the army's transport listed by name.
const TRANSPORT_SHOWN: usize = 5;

/// FN1b: the transport the army buys this week in the player's states, what it costs, and the
/// share of the freight those states' other buyers got.
fn army_transport(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    t: &crate::war_view::ArmyTransportLine,
) {
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(ui, &i18n.tr("war-transport"));
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "war-transport-basis",
            &[
                ("lots", arg(i18n.int(t.lots.round() as i64))),
                ("n", arg(i18n.int(t.states.len() as i64))),
                ("count", Arg::Num(t.states.len() as f64)),
                ("cost", arg(crate::text::money(i18n, t.cost))),
                (
                    "share",
                    arg(super::budget::pct(i18n, t.requisition * 100.0, 0)),
                ),
            ],
        ),
    );
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "war-transport-taken",
            &[("lots", arg(i18n.int(t.taken.round() as i64)))],
        ),
    );
    for (state, lots, met) in t.states.iter().take(TRANSPORT_SHOWN) {
        bf_ui_kit::stat_row(
            ui,
            &state_name(i18n, world, *state),
            &i18n.tr_args(
                "war-transport-state",
                &[
                    ("lots", arg(i18n.int(lots.round() as i64))),
                    ("met", arg(super::budget::pct(i18n, met * 100.0, 0))),
                ],
            ),
        );
    }
    if t.states.len() > TRANSPORT_SHOWN {
        let more = t.states.len() - TRANSPORT_SHOWN;
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "war-transport-more",
                &[
                    ("n", arg(i18n.int(more as i64))),
                    ("count", Arg::Num(more as f64)),
                ],
            ),
        );
    }
}

/// Men a step of the expedition's order moves.
const EXPEDITION_STEP: u64 = 10_000;

/// The expedition to a colony in revolt (G6): the men landed on a bar against the cap with the
/// goal ticked, the men tied there, the irregulars, where the sea cuts the route, and the goal as
/// a lever: the AI's rule (the cover of O3) or fixed by the government in steps up to the cap.
#[allow(clippy::too_many_arguments)]
fn expedition(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    v: &WarView,
    war: u32,
    e: &crate::war_view::Expedition,
    draft: &mut Option<(u32, Option<u64>)>,
    out: &mut Response,
) {
    // What the player set wins over the view until the tick applies it.
    if let Some((w, wanted)) = *draft
        && (w != war || wanted == e.wanted)
    {
        *draft = None;
    }
    let wanted = draft.map_or(e.wanted, |(_, x)| x);
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(
        ui,
        &i18n.tr_args(
            "war-expedition",
            &[("country", arg(country_name(i18n, &e.colony)))],
        ),
    );
    let int = |x: u64| i18n.int(x as i64);
    if e.by_land {
        bf_ui_kit::small(ui, &i18n.tr("war-expedition-by-land"));
    } else {
        // Landed against the cap, as a stock that fills week by week toward the goal.
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("war-expedition-landed"),
            &i18n.tr_args(
                "war-expedition-landed-value",
                &[("landed", arg(int(e.landed))), ("cap", arg(int(e.cap)))],
            ),
        );
        let width = ui.available_width().min(420.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 3.0, color::SURFACE_SUNKEN);
        if e.cap > 0 {
            let mut fill = rect;
            fill.set_width(rect.width() * (e.landed.min(e.cap) as f32 / e.cap as f32));
            p.rect_filled(fill, 3.0, color::ACCENT);
            let x = rect.left() + rect.width() * (e.goal.min(e.cap) as f32 / e.cap as f32);
            p.vline(
                x,
                rect.expand(3.0).y_range(),
                egui::Stroke::new(1.5, color::TEXT_MUTED),
            );
        }
    }
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("war-expedition-tied"),
        &i18n.tr_args(
            "war-expedition-tied-value",
            &[
                ("men", arg(int(e.tied))),
                ("share", arg(i18n.decimal(f64::from(e.share) / 10.0, 1))),
            ],
        ),
    );
    bf_ui_kit::stat_row(ui, &i18n.tr("war-expedition-armed"), &int(e.armed));
    if e.by_land {
        return;
    }
    // Stopped by the sea (slice C2): where the route is cut.
    if let Some((from, to, zone)) = &e.cut {
        ui.add(
            egui::Label::new(
                RichText::new(i18n.tr_args(
                    "war-expedition-cut",
                    &[
                        ("from", arg(state_name(i18n, world, *from))),
                        ("to", arg(state_name(i18n, world, *to))),
                        ("zone", arg(i18n.tr(&format!("sea-zone-{zone}")))),
                    ],
                ))
                .font(sans(size::SMALL))
                .color(color::DANGER),
            )
            .wrap(),
        );
    }
    // The goal as a lever: the rule's (the AI's cover) or the government's, in steps of ten
    // thousand men up to the cap.
    bf_ui_kit::gap(ui, space::XS);
    let mut fixed = wanted.is_some();
    let (changed, rects) = bf_ui_kit::lever_header(
        ui,
        &i18n.tr("war-expedition-goal"),
        &mut fixed,
        &i18n.tr("lever-rule"),
        &i18n.tr("lever-fixed"),
    );
    let mut typed = false;
    for (r, (key, on)) in rects.into_iter().zip([("rule", false), ("fixed", true)]) {
        if keys::item(ui, 'E', format!("war.expedition.{key}"), key, r) && fixed != on {
            fixed = on;
            typed = true;
        }
    }
    if changed || typed {
        let men = fixed.then_some(e.goal);
        *draft = Some((war, men));
        out.commands.push(GameCommand::SetExpedition {
            tag: v.me.clone(),
            war,
            men,
        });
    }
    bf_ui_kit::lever_rule_line(
        ui,
        // Fixed, this week's goal is the government's: the rule is said without its number.
        &if fixed {
            i18n.tr("war-expedition-rule-line-fixed")
        } else {
            i18n.tr_args("war-expedition-rule-line", &[("goal", arg(int(e.goal)))])
        },
        fixed.then(|| i18n.tr("war-expedition-ordered")).as_deref(),
    );
    if fixed {
        let now = wanted.unwrap_or(e.goal);
        let d = super::gov_ui::control_row(ui, &i18n.tr("war-expedition-men"), |ui| {
            super::gov_ui::stepper_typed(
                ui,
                &int(now),
                super::gov_ui::step_width(ui, &[int(e.cap.max(now))]),
                &i18n.tr("war-expedition-step-tip"),
                now > 0,
                now < e.cap,
                super::gov_ui::StepTips {
                    family: 'E',
                    id: "war.expedition.men",
                    row: 0,
                },
                super::gov_ui::typed_int(i18n, now as i64, 0, e.cap as i64),
            )
        });
        let men = match d {
            super::gov_ui::StepOut::Step(d) if d < 0 => Some(now.saturating_sub(EXPEDITION_STEP)),
            super::gov_ui::StepOut::Step(_) => Some((now + EXPEDITION_STEP).min(e.cap)),
            super::gov_ui::StepOut::Set(v) => Some((v.max(0.0) as u64).min(e.cap)),
            super::gov_ui::StepOut::None => None,
        };
        if let Some(men) = men {
            *draft = Some((war, Some(men)));
            out.commands.push(GameCommand::SetExpedition {
                tag: v.me.clone(),
                war,
                men: Some(men),
            });
        }
    }
    bf_ui_kit::small(ui, &i18n.tr("war-expedition-note"));
    if let Some(a) = &e.account {
        colony_account(ui, i18n, a);
    }
}

/// FN20 and FN20b: the colony's value a year against the war's cost, as two bars on one scale,
/// the value's terms below, and what an AI government would do.
fn colony_account(ui: &mut Ui, i18n: &I18n, a: &crate::war_view::ColonyAccount) {
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::caption(ui, &i18n.tr("war-colony-account"));
    let max = a.value.max(a.cost).max(1.0);
    let width = ui.available_width().min(420.0);
    for (key, x, fill) in [
        ("war-colony-value", a.value, color::ACCENT),
        ("war-colony-cost", a.cost, color::DANGER),
    ] {
        bf_ui_kit::stat_row(ui, &i18n.tr(key), &crate::text::money(i18n, x));
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 3.0, color::SURFACE_SUNKEN);
        let mut bar = rect;
        bar.set_width(rect.width() * (x.max(0.0) / max) as f32);
        p.rect_filled(bar, 3.0, fill);
    }
    if let Some(t) = a.terms {
        let parts: Vec<String> = ["tribute", "trade", "capital", "settlers"]
            .iter()
            .zip(t)
            .map(|(k, x)| {
                i18n.tr_args(
                    "war-colony-term",
                    &[
                        ("term", arg(i18n.tr(&format!("war-colony-term-{k}")))),
                        ("value", arg(crate::text::money(i18n, x))),
                    ],
                )
            })
            .collect();
        bf_ui_kit::small(ui, &parts.join(" · "));
    }
    bf_ui_kit::small(
        ui,
        &i18n.tr(if a.cost > a.value {
            "war-colony-costlier"
        } else {
            "war-colony-worth"
        }),
    );
}

/// N8: the fallout, state by state: the productivity lost, a stock that halves in 30 years.
/// N11: with the late deaths on, each state's deaths committed, and each side's committed and
/// late dead, apart from the strikes' dead.
fn fallout(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    list: &[crate::war_view::Fallout],
    late: Option<&crate::war_view::LateLine>,
) {
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(ui, &i18n.tr("war-fallout"));
    bf_ui_kit::small(ui, &i18n.tr("war-fallout-basis"));
    if let Some(l) = late {
        for (side, key) in [(0, "war-late-ours"), (1, "war-late-theirs")] {
            if l.committed[side] + l.dead[side] == 0 {
                continue;
            }
            let line = i18n.tr_args(
                key,
                &[
                    ("committed", arg(i18n.int(l.committed[side] as i64))),
                    ("dead", arg(i18n.int(l.dead[side] as i64))),
                ],
            );
            ui.add(
                egui::Label::new(
                    RichText::new(line)
                        .font(sans(size::SMALL))
                        .color(color::DANGER),
                )
                .wrap(),
            );
        }
        bf_ui_kit::small(ui, &i18n.tr("war-late-basis"));
    }
    for f in list.iter().take(WRECKS_SHOWN) {
        let line = i18n.tr_args(
            if f.ours {
                "war-fallout-ours"
            } else {
                "war-fallout-theirs"
            },
            &[
                ("state", arg(state_name(i18n, world, f.state))),
                (
                    "share",
                    arg(super::budget::pct(i18n, f64::from(f.per_mille) / 10.0, 1)),
                ),
                ("half", arg(i18n.int(i64::from(f.half_years)))),
                ("n", Arg::Num(f64::from(f.half_years))),
                ("year", arg(f.under_1pc.to_string())),
            ],
        );
        let line = match f.committed.filter(|n| *n > 0) {
            Some(n) => i18n.tr_args(
                "war-late-state",
                &[("line", arg(line)), ("committed", arg(i18n.int(n as i64)))],
            ),
            None => line,
        };
        ui.add(egui::Label::new(RichText::new(line).font(sans(size::SMALL))).wrap());
    }
    if list.len() > WRECKS_SHOWN {
        let more = list.len() - WRECKS_SHOWN;
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "war-devastation-more",
                &[
                    ("n", arg(i18n.int(more as i64))),
                    ("count", Arg::Num(more as f64)),
                ],
            ),
        );
    }
}

/// The nuclear use (step 4; N5–N7): a rare decision. The aim and the warheads, what it would do
/// (the dead, the stain, the answer, the taboo), and two steps to launch, with a restore point.
fn strike(
    ui: &mut Ui,
    i18n: &I18n,
    v: &WarView,
    s: &crate::nuclear_view::StrikeView,
    d: &mut StrikeDraft,
    out: &mut Response,
) {
    use bf_sim::war::nuclear_use::Mode;
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(ui, &i18n.tr("strike-title"));
    let int = |x: u64| i18n.int(x as i64);
    d.warheads = d.warheads.clamp(1, s.deliverable.max(1) as u32);
    ui.horizontal(|ui| {
        for (cv, key, k) in [
            (false, "strike-counterforce", "f"),
            (true, "strike-countervalue", "v"),
        ] {
            let label = i18n.tr(key);
            let b = if d.countervalue == cv {
                Button::primary(&label)
            } else {
                Button::ghost(&label)
            }
            .size(ButtonSize::Small)
            .show(ui);
            if b.clicked() || keys::item(ui, 'N', format!("war.strike.{k}"), k, b.rect) {
                d.countervalue = cv;
                d.asked = false;
            }
        }
    });
    let step = super::gov_ui::control_row(ui, &i18n.tr("strike-warheads"), |ui| {
        super::gov_ui::stepper_typed(
            ui,
            &int(u64::from(d.warheads)),
            super::gov_ui::STEP_VALUE_W,
            &i18n.tr("strike-warheads-tip"),
            d.warheads > 1,
            u64::from(d.warheads) < s.deliverable,
            super::gov_ui::StepTips {
                family: 'N',
                id: "war.strike.warheads",
                row: 0,
            },
            super::gov_ui::typed_int(i18n, i64::from(d.warheads), 1, s.deliverable as i64),
        )
    });
    let to = match step {
        super::gov_ui::StepOut::Step(k) => Some(d.warheads as i64 + i64::from(k)),
        super::gov_ui::StepOut::Set(v) => Some(v.round() as i64),
        super::gov_ui::StepOut::None => None,
    };
    if let Some(to) = to {
        d.warheads = to.clamp(1, (s.deliverable as i64).max(1)) as u32;
        d.asked = false;
    }
    let n = u64::from(d.warheads);
    // No strike kills more than the target's people.
    let dead = (n * if d.countervalue {
        s.per_countervalue
    } else {
        s.per_counterforce
    })
    .min(s.target_people);
    bf_ui_kit::stat_row(ui, &i18n.tr("strike-ready"), &int(s.deliverable));
    bf_ui_kit::stat_row(ui, &i18n.tr("strike-dead"), &int(dead));
    if !d.countervalue {
        bf_ui_kit::stat_row(ui, &i18n.tr("strike-men"), &int(n * s.counterforce_men));
    }
    let small = |ui: &mut Ui, text: String| {
        ui.add(egui::Label::new(RichText::new(text).font(sans(size::SMALL))).wrap());
    };
    small(
        ui,
        i18n.tr_args(
            "strike-stain",
            &[("years", arg(i18n.decimal(f64::from(s.stain) / 1000.0, 1)))],
        ),
    );
    small(ui, i18n.tr("strike-answer"));
    small(
        ui,
        match s.years_since {
            Some(y) => i18n.tr_args(
                "strike-taboo-since",
                &[
                    (
                        "taboo",
                        arg(super::budget::pct(i18n, f64::from(s.taboo) / 10.0, 0)),
                    ),
                    ("years", arg(i18n.int(y))),
                    ("n", Arg::Num(y as f64)),
                ],
            ),
            None => i18n.tr_args(
                "strike-taboo-never",
                &[(
                    "taboo",
                    arg(super::budget::pct(i18n, f64::from(s.taboo) / 10.0, 0)),
                )],
            ),
        },
    );
    let mode = if d.countervalue {
        Mode::Countervalue
    } else {
        Mode::Counterforce
    };
    if d.asked {
        ui.label(
            RichText::new(i18n.tr_args(
                "strike-confirm-line",
                &[
                    ("n", Arg::Num(n as f64)),
                    ("warheads", arg(int(n))),
                    ("country", arg(country_name(i18n, &s.target))),
                    ("dead", arg(int(dead))),
                ],
            ))
            .font(sans(size::SMALL))
            .color(color::DANGER),
        );
        ui.horizontal(|ui| {
            let yes = Button::danger(&i18n.tr("strike-confirm"))
                .size(ButtonSize::Small)
                .show(ui);
            if yes.clicked() || keys::single(ui, "war.strike.yes", 'Y', yes.rect) {
                out.nuclear_use = Some(GameCommand::NuclearUse {
                    tag: v.me.clone(),
                    target: s.target.clone(),
                    mode,
                    warheads: d.warheads,
                });
                d.asked = false;
            }
            let no = Button::ghost(&i18n.tr("journal-decision-cancel"))
                .size(ButtonSize::Small)
                .show(ui);
            if no.clicked() || keys::single(ui, "war.strike.no", 'N', no.rect) {
                d.asked = false;
            }
        });
    } else {
        let b = Button::danger(&i18n.tr("strike-launch"))
            .size(ButtonSize::Small)
            .show(ui);
        if b.clicked() || keys::item(ui, 'N', "war.strike.launch".into(), "l", b.rect) {
            d.asked = true;
        }
    }
}

/// Pairs of a blockade listed by name, the largest first; the rest are counted.
const PAIRS_SHOWN: usize = 6;

/// The player's navy (slice C2): where it is, with the fixed mission "control", why there, and
/// what it blockades.
fn fleet(ui: &mut Ui, i18n: &I18n, f: &crate::war_view::FleetLine) {
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(ui, &i18n.tr("war-fleet"));
    let zone = i18n.tr(&format!("sea-zone-{}", f.zone));
    bf_ui_kit::stat_row(ui, &i18n.tr("war-fleet-ships"), &i18n.int(f.ships as i64));
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("war-fleet-zone"),
        &i18n.tr_args("war-fleet-zone-value", &[("zone", arg(zone))]),
    );
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("war-fleet-week"),
        &i18n.tr(if f.holds {
            "war-fleet-holds-short"
        } else {
            "war-fleet-contested-short"
        }),
    );
    let why = match (&f.against, &f.stronger) {
        (Some(e), _) => i18n.tr_args(
            "war-fleet-blockading",
            &[
                ("country", arg(country_name(i18n, e))),
                ("article", arg(crate::text::country_article(i18n, e))),
            ],
        ),
        (None, Some(e)) => i18n.tr_args(
            "war-fleet-home",
            &[
                ("country", arg(country_name(i18n, e))),
                ("article", arg(crate::text::country_article(i18n, e))),
            ],
        ),
        (None, None) => i18n.tr("war-fleet-home-alone"),
    };
    bf_ui_kit::small(ui, &why);
    if !f.blockades.is_empty() {
        let who: Vec<String> = f.blockades.iter().map(|t| country_name(i18n, t)).collect();
        bf_ui_kit::caption(
            ui,
            &i18n.tr_args(
                "war-fleet-blockade-head",
                &[
                    ("countries", arg(who.join(", "))),
                    ("pairs", arg(i18n.int(f.cut as i64))),
                    ("count", Arg::Num(f.cut as f64)),
                ],
            ),
        );
        for (a, b, value) in f.pairs.iter().take(PAIRS_SHOWN) {
            bf_ui_kit::stat_row(
                ui,
                &i18n.tr_args(
                    "war-fleet-pair",
                    &[
                        ("a", arg(country_name(i18n, a))),
                        ("b", arg(country_name(i18n, b))),
                    ],
                ),
                &pair_value(i18n, *value),
            );
        }
        if f.pairs.len() > PAIRS_SHOWN {
            let more = f.pairs.len() - PAIRS_SHOWN;
            bf_ui_kit::small(
                ui,
                &i18n.tr_args(
                    "war-fleet-pairs-more",
                    &[
                        ("n", arg(i18n.int(more as i64))),
                        ("count", Arg::Num(more as f64)),
                    ],
                ),
            );
        }
        bf_ui_kit::small(ui, &i18n.tr("war-fleet-blockade-note"));
    }
}

/// What a pair traded in a year, both ways; a dash when nothing.
fn pair_value(i18n: &I18n, value: f64) -> String {
    if value > 0.0 {
        i18n.tr_args(
            "war-fleet-pair-value",
            &[("value", arg(crate::text::money(i18n, value)))],
        )
    } else {
        "—".into()
    }
}

/// The player's trade cut at sea by an enemy's blockade: each partner and what they traded.
/// FN14: the enemy navies against the player: a blockade at its gateway, or submarines raiding
/// its trade where its routes pass. Under the blockade's heading, or under its own when nothing
/// is cut (an escort holds the zone open).
fn against_us(ui: &mut Ui, i18n: &I18n, list: &[crate::war_view::Raider], heading: bool) {
    if heading {
        bf_ui_kit::gap(ui, space::XS);
        bf_ui_kit::heading(ui, &i18n.tr("war-against-us"));
    }
    for r in list {
        let args = [
            ("country", arg(country_name(i18n, &r.country))),
            ("zone", arg(i18n.tr(&format!("sea-zone-{}", r.zone)))),
            ("ships", arg(i18n.int(r.ships as i64))),
            ("count", Arg::Num(r.ships as f64)),
        ];
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                if r.at_gate {
                    "war-against-us-blockade"
                } else {
                    "war-against-us-raid"
                },
                &args,
            ),
        );
    }
    if heading {
        bf_ui_kit::small(ui, &i18n.tr("war-against-us-held"));
    }
}

fn cut_ours(
    ui: &mut Ui,
    i18n: &I18n,
    cut: &[(String, f64)],
    raiders: Option<&[crate::war_view::Raider]>,
) {
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(ui, &i18n.tr("war-blockaded"));
    let total: f64 = cut.iter().map(|(_, v)| v).sum();
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "war-blockaded-basis",
            &[
                ("pairs", arg(i18n.int(cut.len() as i64))),
                ("count", Arg::Num(cut.len() as f64)),
                ("total", arg(crate::text::money(i18n, total))),
            ],
        ),
    );
    // FN14: whose navies cut it, and how.
    if let Some(r) = raiders {
        against_us(ui, i18n, r, false);
    }
    for (partner, value) in cut.iter().take(PAIRS_SHOWN) {
        bf_ui_kit::stat_row(ui, &country_name(i18n, partner), &pair_value(i18n, *value));
    }
    if cut.len() > PAIRS_SHOWN {
        let more = cut.len() - PAIRS_SHOWN;
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "war-fleet-pairs-more",
                &[
                    ("n", arg(i18n.int(more as i64))),
                    ("count", Arg::Num(more as f64)),
                ],
            ),
        );
    }
}

/// How near the player's government is to falling by occupation: the people under the enemy on
/// a bar against the share that brings it down, in red near it, and what happens past it.
fn overrun(ui: &mut Ui, i18n: &I18n, o: &crate::war_view::Overrun) {
    let near = o.share * 10 >= i64::from(o.threshold) * 8;
    let tint = if near { color::DANGER } else { color::TEXT };
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("war-overrun"),
        &i18n.tr_args(
            "war-overrun-value",
            &[
                ("share", arg(per_mille(i18n, o.share as i32))),
                ("threshold", arg(per_mille(i18n, o.threshold))),
            ],
        ),
    );
    let width = ui.available_width().min(420.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 3.0, color::SURFACE_SUNKEN);
    let mut fill = rect;
    fill.set_width(rect.width() * (o.share.clamp(0, 1000) as f32 / 1000.0));
    p.rect_filled(fill, 3.0, if near { color::DANGER } else { color::ACCENT });
    let x = rect.left() + rect.width() * (o.threshold.clamp(0, 1000) as f32 / 1000.0);
    p.vline(
        x,
        rect.expand(3.0).y_range(),
        egui::Stroke::new(1.5, color::DANGER),
    );
    let capital = i18n.tr_args(
        if o.capital_taken {
            "war-overrun-capital-taken"
        } else {
            "war-overrun-capital-held"
        },
        &[
            ("capital", arg(per_mille(i18n, o.capital_threshold))),
            ("plain", arg(per_mille(i18n, o.plain_threshold))),
        ],
    );
    let mut lines = vec![capital];
    if o.colony_held {
        lines.push(i18n.tr("war-overrun-colony"));
    } else if o.ally_fights {
        lines.push(i18n.tr("war-overrun-ally"));
    } else {
        lines.push(i18n.tr("war-overrun-fall"));
    }
    for l in lines {
        ui.add(egui::Label::new(RichText::new(l).font(sans(size::SMALL)).color(tint)).wrap());
    }
}
