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
use bf_sim::treaty::{Proposal, Side};
use bf_ui_kit::theme::sans;
use bf_ui_kit::tokens::{color, radius, size, space};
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
    /// Open at the fronts and their routes: the forces tab's link. Over once shown.
    pub to_fronts: bool,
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
    /// Open this state's panel (a line of the occupation): the window closes.
    pub goto_state: Option<u16>,
    /// Open the forces tab (the army's generation).
    pub open_forces: bool,
}

/// A label and its value, at most this wide: past it the eye loses the line between them.
const PAIR_WIDTH: f32 = 440.0;

fn pair(ui: &mut Ui, label: &str, value: &str) {
    ui.scope(|ui| {
        ui.set_max_width(ui.available_width().min(PAIR_WIDTH));
        bf_ui_kit::stat_row(ui, label, value);
    });
}

/// A small table: a muted head (none when empty) and one line per row. It scrolls sideways in a
/// window too narrow for it.
fn table(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    head: &[String],
    rows: &[Vec<String>],
) -> egui::Response {
    table_linked(ui, id, head, rows, 0, &mut |_, _, _| {})
}

/// [`table`] whose first `links` rows open something from their first cell: `link` gets the row
/// and the cell's response.
fn table_linked(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    head: &[String],
    rows: &[Vec<String>],
    links: usize,
    link: &mut dyn FnMut(&Ui, usize, &egui::Response),
) -> egui::Response {
    egui::ScrollArea::horizontal()
        .id_salt(&id)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            egui::Grid::new(ui.scope_id().with(&id))
                .spacing(vec2(space::MD, space::XS))
                .min_row_height(0.0)
                .show(ui, |ui| {
                    let cell = |ui: &mut Ui, text: &str, tint| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(text).font(sans(size::SMALL)).color(tint),
                            )
                            .wrap_mode(egui::TextWrapMode::Extend),
                        );
                    };
                    for h in head {
                        cell(ui, h, color::TEXT_MUTED);
                    }
                    if !head.is_empty() {
                        ui.end_row();
                    }
                    for (n, r) in rows.iter().enumerate() {
                        for (i, c) in r.iter().enumerate() {
                            if i == 0 && n < links {
                                let cell = ui
                                    .add(
                                        egui::Label::new(
                                            RichText::new(c).font(sans(size::SMALL)).underline(),
                                        )
                                        .wrap_mode(egui::TextWrapMode::Extend)
                                        .sense(egui::Sense::click()),
                                    )
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                link(ui, n, &cell);
                                continue;
                            }
                            let tint = if i == 0 && head.is_empty() {
                                color::TEXT_MUTED
                            } else {
                                color::TEXT
                            };
                            cell(ui, c, tint);
                        }
                        ui.end_row();
                    }
                })
                .response
        })
        .inner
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
                        let o = super::fronts::show(ui, i18n, world, fv, view, &mut window.fronts);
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
                war(
                    ui,
                    i18n,
                    world,
                    v,
                    army,
                    w,
                    fronts.is_some(),
                    window,
                    &mut out,
                );
            });
    });
    out.place_done |= super::window_grip(ui, "war", rect, place, MIN_WINDOW);
    out
}

/// What a demand asks or a peace gives, with who gives it to whom: "União (da Polônia à União
/// Soviética)". The clauses of the same two sides share the names; one of every party to the
/// others has none.
fn clauses_text(i18n: &I18n, p: &Proposal) -> String {
    let tags = |side: &Side| match side {
        Side::Senior => p.side_a.clone(),
        Side::Junior => p.side_b.clone(),
        Side::Parties(v) => v.clone(),
        Side::All => Vec::new(),
    };
    let mut groups: Vec<(Vec<String>, Vec<String>, Vec<String>)> = Vec::new();
    for c in &p.clauses {
        let (giver, receiver) = (tags(&c.giver), tags(&c.receiver));
        let clause = i18n.tr(&format!("clause-{}", c.kind.key()));
        match groups.iter_mut().find(|g| g.0 == giver && g.1 == receiver) {
            Some(g) if g.2.contains(&clause) => {}
            Some(g) => g.2.push(clause),
            None => groups.push((giver, receiver, vec![clause])),
        }
    }
    let list = |tags: &[String]| {
        let names = tags.iter().map(|t| country_name(i18n, t)).collect();
        arg(crate::text::and_list(i18n, names))
    };
    let lines: Vec<String> = groups
        .iter()
        .map(|(giver, receiver, clauses)| {
            // "and" binds the clauses the direction is said of; the dot parts one group from the next.
            let clauses = crate::text::and_list(i18n, clauses.clone());
            if giver.is_empty() || receiver.is_empty() {
                return clauses;
            }
            i18n.tr_args(
                "war-at-stake-value",
                &[
                    ("clauses", arg(clauses)),
                    ("giver", list(giver)),
                    ("receiver", list(receiver)),
                ],
            )
        })
        .collect();
    lines.join(" · ")
}

#[allow(clippy::too_many_arguments)]
fn war(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    v: &WarView,
    army: Option<&ArmyView>,
    w: &WarLine,
    drawn: bool,
    window: &mut Window,
    out: &mut Response,
) {
    bf_ui_kit::heading(
        ui,
        &i18n.tr_args(
            "war-sides",
            &[
                ("ours", arg(names(i18n, &w.ours))),
                (
                    "theirs",
                    // An article for each: "contra a Polônia e a França".
                    arg(crate::text::and_list(
                        i18n,
                        w.theirs
                            .iter()
                            .map(|t| crate::text::with_article(i18n, t))
                            .collect(),
                    )),
                ),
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
    let stake = clauses_text(i18n, &w.demand);
    if !stake.is_empty() {
        pair(ui, &i18n.tr("war-at-stake"), &stake);
    }
    // MU1: the front fights short of ammunition; the depot is in the forces tab.
    if let Some(a) = v.ammunition.as_ref().filter(|a| a.rationed) {
        let share = crate::text::pct_text(i18n, i18n.decimal((a.share * 100.0).min(99.0), 0));
        let text = i18n.tr_args("war-ammo-rationed", &[("share", arg(share))]);
        ui.add(
            egui::Label::new(
                RichText::new(text)
                    .font(sans(size::SMALL))
                    .color(bf_ui_kit::surface::ink(ui).danger),
            )
            .wrap(),
        );
        // Where to act, with the keys that lead there.
        let keys_ = [id::GOVERNMENT, id::TAB_FORCES].map(|c| keys::shortcut(ui.ctx(), c));
        let place = match keys_ {
            [Some(window), Some(tab)] => i18n.tr_args(
                "war-ammo-place-keys",
                &[("window", arg(window)), ("tab", arg(tab))],
            ),
            _ => i18n.tr("war-ammo-place"),
        };
        bf_ui_kit::small(ui, &place);
        out.open_forces |= bf_ui_kit::link(ui, &i18n.tr("journal-open-forces")).clicked();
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
    }
    // Occupation: the regions held either way, with what each yields and costs.
    bf_ui_kit::gap(ui, space::XS);
    bf_ui_kit::heading(ui, &i18n.tr("war-occupation"));
    // The player's own land under the enemy: the bar once there are people there; until then the
    // rule waits in the tip of the line that says there are none.
    let threat = v
        .overrun
        .as_ref()
        .map(|o| overrun_lines(i18n, o).join("\n\n"));
    if let Some(o) = v.overrun.as_ref().filter(|o| o.share > 0) {
        overrun(ui, i18n, o);
    }
    let none = |ui: &mut Ui, key: &str, ours_free: bool| {
        let r = bf_ui_kit::small(ui, &i18n.tr(key));
        if let (true, Some(t)) = (ours_free, &threat) {
            r.on_hover_text(bf_ui_kit::tooltip_text(t));
        }
    };
    if w.occupied.is_empty() && w.taken.is_empty() && w.lost.is_empty() {
        none(ui, "war-occupied-none", true);
    } else if w.occupied.is_empty() {
        for (list, key, empty) in [
            (&w.taken, "war-taken", "war-taken-none"),
            (&w.lost, "war-lost", "war-lost-none"),
        ] {
            if list.is_empty() {
                none(ui, empty, key == "war-lost");
                continue;
            }
            let shown: Vec<String> = list.iter().map(|s| state_name(i18n, world, *s)).collect();
            bf_ui_kit::caption(ui, &i18n.tr(key));
            ui.add(
                egui::Label::new(RichText::new(shown.join(", ")).font(sans(size::SMALL))).wrap(),
            );
        }
    } else {
        for (ours, key, empty) in [
            (true, "war-taken", "war-taken-none"),
            (false, "war-lost", "war-lost-none"),
        ] {
            let list: Vec<&Occupied> = w.occupied.iter().filter(|o| o.ours == ours).collect();
            if list.is_empty() {
                none(ui, empty, !ours);
                continue;
            }
            bf_ui_kit::caption(ui, &i18n.tr(key));
            // The lines lost are numbered on from the lines taken.
            let first = if ours {
                0
            } else {
                w.occupied.iter().filter(|o| o.ours).count()
            };
            if let Some(s) = occupied(ui, i18n, world, &list, &v.me, (key, first)) {
                out.goto_state = Some(s);
            }
        }
    }
    // The garrison each occupier keeps: the men needed, the share kept, its garrison troops and
    // its open order of them.
    if !w.garrisons.is_empty() {
        garrisons(ui, i18n, &w.garrisons);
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
            pair(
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
                        arg(crate::text::pct_read(i18n, f64::from(k.share) / 10.0)),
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
    if let Some(e) = &w.expedition {
        expedition(ui, i18n, world, v, w.id, e, &mut window.expedition, out);
    }
    // The fronts, and the generation our army fights with.
    bf_ui_kit::gap(ui, space::XS);
    let fronts = ui.scope(|ui| bf_ui_kit::heading(ui, &i18n.tr("war-fronts")));
    if std::mem::take(&mut window.to_fronts) {
        fronts.response.scroll_to_me(Some(egui::Align::TOP));
    }
    bf_ui_kit::small(ui, &i18n.tr("war-fronts-basis"));
    if let Some(a) = army {
        out.open_forces |= generation(ui, i18n, a);
    }
    for (k, f) in w.fronts.iter().enumerate() {
        front(ui, i18n, world, v, k, f, drawn, window, out);
    }
    if let Some(t) = &v.army_transport {
        army_transport(ui, i18n, world, t);
    }
    pair(ui, &i18n.tr("war-our-losses"), &i18n.int(v.losses as i64));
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
    drawn: bool,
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
                if drawn {
                    // UD1: the posture is given in the "Frentes" tab, front by front or for all of
                    // them; here it is read, with the way there.
                    let b = bf_ui_kit::link(ui, &i18n.tr("war-posture-link"));
                    if b.clicked()
                        || keys::item(
                            ui,
                            'F',
                            format!("war.fronts.{}", f.enemy),
                            &(k + 1).to_string(),
                            b.rect,
                        )
                    {
                        window.tab = Tab::Fronts;
                    }
                    if let Some(attack) = f.order() {
                        ui.strong(i18n.tr(if attack {
                            "war-attacking"
                        } else {
                            "war-holding"
                        }))
                        .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr(if attack {
                            "war-attack-note"
                        } else {
                            "war-hold-note"
                        })));
                    }
                } else if let Some(attack) = posture(
                    ui,
                    i18n,
                    (
                        'F',
                        format!("war.posture.{}", f.enemy),
                        &(k + 1).to_string(),
                    ),
                    f.order(),
                    true,
                ) {
                    out.commands.push(GameCommand::SetPosture {
                        tag: v.me.clone(),
                        enemy: f.enemy.clone(),
                        attack,
                    });
                }
                if let (None, Some((n, m))) = (f.order(), f.drawn) {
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
        supply_summary(ui, i18n, world, f, v.requisition.map(|r| r.share()));
        if f.segments.is_empty() {
            bf_ui_kit::small(ui, &i18n.tr("war-front-none"));
        } else {
            let int = |x: f64| i18n.int(x.round() as i64);
            let line = |key: &str, ours: String, theirs: String| vec![i18n.tr(key), ours, theirs];
            table(
                ui,
                ("war-front", &f.enemy),
                &[String::new(), i18n.tr("war-us"), i18n.tr("war-them")],
                &[
                    line("war-men", int(f.men(0)), int(f.men(1))),
                    line(
                        "war-power",
                        i18n.decimal(f.power(0), 1),
                        i18n.decimal(f.power(1), 1),
                    ),
                    line(
                        "war-week-losses",
                        i18n.int(f.week_losses(0) as i64),
                        i18n.int(f.week_losses(1) as i64),
                    ),
                ],
            );
            // The mean over the segments, as a front moves, and the fastest segment; a front where
            // no segment moved says only that.
            let still = f.advance_most().abs() < 0.05;
            let text = if still {
                i18n.tr("war-advance-still")
            } else {
                i18n.tr_args(
                    "war-advance-value",
                    &[
                        ("mean", arg(km(i18n, f.advance_mean()))),
                        ("most", arg(i18n.decimal(f.advance_most().abs(), 1))),
                    ],
                )
            };
            ui.label(RichText::new(text).font(sans(size::SMALL)))
                .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("war-advance-tip")));
        }
        if f.enemy_losses > 0 {
            pair(
                ui,
                &i18n.tr("war-enemy-losses"),
                &i18n.int(f.enemy_losses as i64),
            );
        }
        // Scorched earth, read only: the order is given in the Agendas.
        if let Some(sc) = &f.scorch {
            if sc.ordered {
                pair(ui, &i18n.tr("scorch-order"), &i18n.tr("scorch-order-given"));
            }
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
                                arg(crate::text::pct_read(i18n, f64::from(b.share) / 10.0)),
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
                segments(ui, i18n, world, v, f);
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
    let mut frame = bf_ui_kit::card_frame();
    if mine {
        frame = frame.stroke(egui::Stroke::new(1.0, color::ACCENT));
    }
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        support_body(ui, i18n, v, s, mine);
    });
}

fn support_body(ui: &mut Ui, i18n: &I18n, v: &WarView, s: &SupportLine, mine: bool) {
    let thresholds = v.thresholds;
    ui.spacing_mut().item_spacing.y = space::XS;
    ui.horizontal_wrapped(|ui| {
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
    // What the thresholds mean, for the AI and for the player (owner's decision A3: the countdown
    // runs for the player too): the tip of the bar, and in sight for the player near them.
    let yours = thresholds.map(|(peace, collapse)| {
        i18n.tr_args(
            "war-support-you-thresholds",
            &[
                ("peace", arg(per_mille(i18n, peace))),
                ("collapse", arg(per_mille(i18n, collapse))),
                ("weeks", arg(v.revolution_weeks.to_string())),
                ("count", Arg::Num(f64::from(v.revolution_weeks))),
            ],
        )
    });
    // The bar, with a tick at each threshold.
    let width = ui.available_width().min(320.0);
    let (rect, bar) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, radius::SM, color::SURFACE_SUNKEN);
    let mut fill = rect;
    fill.set_width(rect.width() * (s.value.clamp(0, 1000) as f32 / 1000.0));
    p.rect_filled(fill, radius::SM, color::ACCENT);
    if let Some((peace, collapse)) = thresholds {
        for (t, c) in [(peace, color::TEXT_MUTED), (collapse, color::DANGER)] {
            let x = rect.left() + rect.width() * (t as f32 / 1000.0);
            p.vline(x, rect.expand(3.0).y_range(), egui::Stroke::new(1.5, c));
        }
        let mut tip = i18n.tr_args(
            "war-support-thresholds",
            &[
                ("peace", arg(per_mille(i18n, peace))),
                ("collapse", arg(per_mille(i18n, collapse))),
            ],
        );
        if let (true, Some(y)) = (mine, &yours) {
            tip = format!("{tip}\n\n{y}");
        }
        bar.on_hover_text(bf_ui_kit::tooltip_text(&tip));
    }
    // Where it tends, and how fast: the weeks to go half the way. What the vote and the
    // censorship do to the pace is in the tip.
    let tends = i18n.tr_args(
        if s.target < s.value - 5 {
            "war-support-tends-down"
        } else if s.target > s.value + 5 {
            "war-support-tends-up"
        } else {
            "war-support-tends-still"
        },
        &[("target", arg(per_mille(i18n, s.target)))],
    );
    let moving = (s.target - s.value).abs() > 5;
    if s.speed > 0 && moving {
        let half = (0.5f64.ln() / (1.0 - s.speed as f64 / 1000.0).ln())
            .ceil()
            .max(1.0);
        let pace = i18n.tr_args(
            "war-support-pace",
            &[
                ("weeks", arg(i18n.int(half as i64))),
                ("count", Arg::Num(half)),
            ],
        );
        let mut tip = i18n.tr("war-support-speed-tip");
        let mut why = |key: &str| {
            tip.push_str("\n\n");
            tip.push_str(&i18n.tr(key));
        };
        if s.censorship >= 300 {
            why(if s.target < s.value {
                "war-support-censored-fall"
            } else {
                "war-support-censored"
            });
        }
        if s.franchise >= 500 {
            why("war-support-vote-wide");
        } else if s.franchise < 200 {
            why("war-support-vote-narrow");
        }
        pieces(ui, &[tends, pace], color::TEXT_MUTED).on_hover_text(bf_ui_kit::tooltip_text(&tip));
    } else {
        bf_ui_kit::small(ui, &tends);
    }
    // One warning: the countdown first, why it runs above the collapse, and what the fall brings.
    let mut alert: Vec<String> = Vec::new();
    let early = s.anti_war.as_ref().is_some_and(|m| m.falls_below_peace);
    if let Some(weeks) = s.countdown {
        // Opened by the movement (above the collapse, below the peace threshold), or below the
        // collapse.
        let by_movement = early && thresholds.is_some_and(|(_, collapse)| s.value >= collapse);
        alert.push(i18n.tr_args(
            if by_movement {
                "antiwar-countdown"
            } else {
                "war-support-countdown"
            },
            &[
                ("weeks", arg(weeks.to_string())),
                ("count", Arg::Num(f64::from(weeks))),
            ],
        ));
    } else if let (true, Some((peace, _))) = (early, thresholds) {
        alert.push(i18n.tr_args(
            "antiwar-falls-below-peace",
            &[("peace", arg(per_mille(i18n, peace)))],
        ));
    }
    // What the fall would bring: a new form (and the reputation cut) or the cabinet only.
    if s.countdown.is_some()
        && let Some(f) = &s.next_fall
    {
        alert.push(match f {
            Fallen::Regime { to, .. } => i18n.tr_args(
                "war-support-next-regime",
                &[("form", arg(i18n.tr(&format!("law-{to}"))))],
            ),
            Fallen::Cabinet => i18n.tr("war-support-next-cabinet"),
        });
    }
    if let Some(f) = &s.fallen {
        alert.push(match f {
            Fallen::Regime { to, .. } => i18n.tr_args(
                "war-support-fallen-regime",
                &[("form", arg(i18n.tr(&format!("law-{to}"))))],
            ),
            Fallen::Cabinet => i18n.tr("war-support-fallen-cabinet"),
        });
    }
    if !alert.is_empty() {
        ui.add(
            egui::Label::new(
                RichText::new(alert.join(" "))
                    .font(sans(size::SMALL))
                    .color(color::DANGER),
            )
            .wrap(),
        );
    } else if let (true, Some(text), Some((peace, _))) = (mine, yours, thresholds)
        && s.value < peace + NEAR_PEACE
    {
        ui.add(
            egui::Label::new(
                RichText::new(text)
                    .font(sans(size::SMALL))
                    .color(color::ACCENT),
            )
            .wrap(),
        );
    }
    // Why: each term with its points and the measure behind it, as the support read it last week.
    // A term under half a point leaves the table.
    let pm = |x: i32| crate::text::pct_read(i18n, f64::from(x) / 10.0);
    let measure = |k: &str, x: i32| -> String {
        match k {
            "casualties" => s.killed_per_thousand.map(|n| {
                i18n.tr_args(
                    "war-support-measure-killed",
                    &[("killed", arg(i18n.decimal(n, 1)))],
                )
            }),
            "deprivation" => s.killed_per_thousand.map(|_| {
                i18n.tr_args(
                    "war-support-measure-basic",
                    &[("basic", arg(pm(s.deprivation)))],
                )
            }),
            "territory" if x < 0 => s.killed_per_thousand.map(|_| {
                i18n.tr_args(
                    "war-support-measure-occupied",
                    &[("occupied", arg(pm(s.occupied)))],
                )
            }),
            // The front's course, km a week, smoothed.
            "result" => Some(i18n.tr_args(
                "war-support-measure-front",
                &[("km", arg(i18n.decimal(s.momentum_km.abs(), 1)))],
            )),
            _ => None,
        }
        .unwrap_or_default()
    };
    let terms: Vec<Vec<String>> = s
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
            vec![i18n.tr(&key), signed_whole(*x), measure(k, *x)]
        })
        .collect();
    if !terms.is_empty() {
        bf_ui_kit::gap(ui, space::XS);
        table(
            ui,
            ("war-terms", &s.country),
            &[
                "war-support-col-term",
                "war-support-col-points",
                "war-support-col-measure",
            ]
            .map(|k| i18n.tr(k)),
            &terms,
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
    let groups: Vec<Vec<String>> = s
        .groups
        .iter()
        .take(4)
        .map(|(key, v, clout)| {
            vec![
                i18n.tr(&format!("ig-{key}")),
                per_mille(i18n, *v),
                per_mille(i18n, i32::from(*clout)),
            ]
        })
        .collect();
    if !groups.is_empty() {
        bf_ui_kit::gap(ui, space::XS);
        table(
            ui,
            ("war-groups", &s.country),
            &[
                "war-support-col-group",
                "war-support-col-support",
                "war-support-col-clout",
            ]
            .map(|k| i18n.tr(k)),
            &groups,
        );
    }
    // The movement against the war: its share of the recruits and their weariness, then what it
    // does (the mobilized, the strike in the war industry, the mutiny) and what slows it (AW6),
    // each only when there is some.
    if let Some(m) = &s.anti_war {
        bf_ui_kit::gap(ui, space::XS);
        bf_ui_kit::caption(ui, &i18n.tr("antiwar-title"));
        let rows: Vec<Vec<String>> = [
            ("antiwar-movement", m.movement, true),
            ("antiwar-weariness", m.weariness, true),
            ("antiwar-mobilized", m.mobilized, false),
            ("antiwar-strike", m.strike, false),
            ("antiwar-mutiny", m.mutiny, false),
            ("antiwar-memory", m.memory, false),
            ("antiwar-brake", m.brake, false),
        ]
        .into_iter()
        .filter(|(_, x, always)| *always || *x > 0)
        .map(|(key, x, _)| vec![i18n.tr(key), pm(i32::from(x))])
        .collect();
        table(ui, ("war-antiwar", &s.country), &[], &rows)
            .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("antiwar-tip")));
    }
}

/// Within ten points of the peace threshold the player reads in sight what crossing it does.
const NEAR_PEACE: i32 = 100;

/// Hold or attack: two buttons, the one in force marked (a mixed order marks neither); the key tip
/// (`family`, `id`, `key`) switches it. `whole`: every front follows the order; with one apart the
/// order keeps its mark, as an outline, and a click on it takes that front back. Returns the order
/// asked.
pub(super) fn posture(
    ui: &mut Ui,
    i18n: &I18n,
    (family, id, key): (char, String, &str),
    order: Option<bool>,
    whole: bool,
) -> Option<bool> {
    // Hold on the left whatever side the layout fills from.
    let sides = if ui.layout().prefer_right_to_left() {
        [true, false]
    } else {
        [false, true]
    };
    let mut want = None;
    let mut area = egui::Rect::NOTHING;
    for attack in sides {
        let label = i18n.tr(if attack { "war-attack" } else { "war-hold" });
        let b = if order == Some(attack) && whole {
            Button::primary(&label)
        } else if order == Some(attack) {
            Button::secondary(&label)
        } else {
            Button::ghost(&label)
        }
        .size(ButtonSize::Small)
        .show(ui)
        .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr(if attack {
            "war-attack-note"
        } else {
            "war-hold-note"
        })));
        area = area.union(b.rect);
        if order == Some(attack) && !whole {
            let line = egui::Stroke::new(1.5, color::ACCENT);
            ui.painter()
                .rect_stroke(b.rect, radius::MD, line, egui::StrokeKind::Inside);
        }
        // With a front apart the marked one is clicked too: the order takes that front back.
        if b.clicked() && (order != Some(attack) || !whole) {
            want = Some(attack);
        }
    }
    if keys::item(ui, family, id, key, area) {
        want = Some(order != Some(true));
    }
    want
}

/// The generation our army fights with, and the readiness on a bar to the next one (or down to
/// where it falls back); the numbers in the tip. What moves it is in the forces tab: true when
/// the button that leads there is pressed.
fn generation(ui: &mut Ui, i18n: &I18n, a: &ArmyView) -> bool {
    let mut open = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(i18n.tr(if a.generation >= 3 {
                "army-short-third"
            } else {
                "army-short-second"
            }))
            .font(sans(size::SMALL)),
        );
        let (rect, _) = ui.allocate_exact_size(vec2(160.0, 8.0), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, radius::SM, color::SURFACE_SUNKEN);
        let mut fill = rect;
        fill.set_width(rect.width() * (a.total.min(1000) as f32 / 1000.0));
        p.rect_filled(fill, radius::SM, color::ACCENT);
        let mark = if a.generation >= 3 { a.down } else { a.up };
        let x = rect.left() + rect.width() * (mark.min(1000) as f32 / 1000.0);
        p.vline(
            x,
            rect.expand(3.0).y_range(),
            egui::Stroke::new(1.5, color::TEXT_MUTED),
        );
        let b = bf_ui_kit::link(ui, &i18n.tr("journal-open-forces"));
        open = b.clicked() || keys::single(ui, "war.forces", 'G', b.rect);
    })
    .response
    .on_hover_text(bf_ui_kit::tooltip_text(&format!(
        "{}\n\n{}",
        super::forces::generation_line(i18n, a),
        i18n.tr("army-war-tip")
    )));
    open
}

/// The regions one side holds: what each resists, the garrison kept and what it yields. The
/// occupier has a column only when there is more than one, or one that is not the player. The
/// state's name opens its panel: the state clicked, if any.
fn occupied(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    list: &[&Occupied],
    me: &str,
    (id, first): (&str, usize),
) -> Option<u16> {
    let by = list.iter().any(|o| o.by != me);
    let mut head = vec![i18n.tr("war-occupied-col-state")];
    if by {
        head.push(i18n.tr("war-occupied-col-by"));
    }
    head.extend(
        [
            "war-occupied-col-weeks",
            "war-occupied-col-resistance",
            "war-occupied-col-garrison",
            "war-occupied-col-share",
            "war-occupied-col-taken",
        ]
        .map(|k| i18n.tr(k)),
    );
    let mut rows: Vec<Vec<String>> = list
        .iter()
        .map(|o| {
            let mut r = vec![state_name(i18n, world, o.state)];
            if by {
                r.push(country_name(i18n, &o.by));
            }
            r.extend([
                o.weeks.to_string(),
                per_mille(i18n, o.resistance),
                per_mille(i18n, o.garrison),
                i18n.tr_args(
                    "war-occupied-share",
                    &[
                        ("extraction", arg(per_mille(i18n, o.extraction))),
                        ("cap", arg(per_mille(i18n, o.extraction_cap))),
                    ],
                ),
                crate::text::money(i18n, o.taken),
            ]);
            r
        })
        .collect();
    // What it all moves in a week.
    if list.len() > 1 {
        let mut r = vec![String::new(); head.len()];
        r[0] = i18n.tr("war-occupied-total");
        *r.last_mut().unwrap() = crate::text::money(i18n, list.iter().map(|o| o.taken).sum());
        rows.push(r);
    }
    let mut open = None;
    table_linked(ui, id, &head, &rows, list.len(), &mut |ui, n, r| {
        let state = list[n].state;
        let typed = keys::item(
            ui,
            'O',
            format!("war.occupied.{state}"),
            &(first + n + 1).to_string(),
            r.rect,
        );
        if r.clicked() || typed {
            open = Some(state);
        }
    })
    .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("war-occupied-tip")));
    open
}

/// The garrison each occupier keeps: the men needed, the share kept, where they come from (its
/// garrison troops or the field army) and its open order of them.
fn garrisons(ui: &mut Ui, i18n: &I18n, list: &[crate::war_view::Garrison]) {
    let men = |n: f64| i18n.int(n.round() as i64);
    let ordered = list.iter().any(|g| g.ordered > 0.0);
    let mut head: Vec<String> = [
        "war-garrison-col-by",
        "war-garrison-col-need",
        "war-garrison-col-kept",
        "war-garrison-col-posts",
        "war-garrison-col-field",
    ]
    .map(|k| i18n.tr(k))
    .into();
    if ordered {
        head.push(i18n.tr("war-garrison-col-ordered"));
    }
    let rows: Vec<Vec<String>> = list
        .iter()
        .map(|g| {
            let share = if g.need > 0 {
                g.kept as f64 / g.need as f64
            } else {
                1.0
            };
            let posts = g.posts.min(g.kept);
            let mut r = vec![
                country_name(i18n, &g.by),
                men(g.need as f64),
                crate::text::pct_read(i18n, share * 100.0),
                men(posts as f64),
                men((g.kept - posts) as f64),
            ];
            if ordered {
                r.push(men(g.ordered * 1000.0));
            }
            r
        })
        .collect();
    bf_ui_kit::caption(ui, &i18n.tr("war-garrison"));
    table(ui, "war-garrisons", &head, &rows)
        .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("war-garrison-tip")));
}

/// Short texts joined by " · " that wrap only between them, never inside one.
fn pieces(ui: &mut Ui, parts: &[String], tint: egui::Color32) -> egui::Response {
    // The row height comes from the spacing the wrapped layout starts with: set it before.
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, space::XXS);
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

/// A number of a segment in the table, and what is behind it, for the tip.
struct Cell {
    text: String,
    tip: String,
    tint: egui::Color32,
}

impl Cell {
    fn new(text: String, tip: String) -> Self {
        Self {
            text,
            tip,
            tint: color::TEXT,
        }
    }

    /// Nothing to say in this column.
    fn none() -> Self {
        Self {
            text: "—".into(),
            tip: String::new(),
            tint: color::TEXT_MUTED,
        }
    }
}

/// The segments of a front, one a row, ours before theirs in each pair of numbers; what makes up
/// each number is in its tip. The supply shows with the routes on (switch `supply_path`), and
/// what was taken once either side went into the other's state.
fn segments(ui: &mut Ui, i18n: &I18n, world: Option<&World>, v: &WarView, f: &Front) {
    let supplied = f.segments.iter().any(|s| s.route[0].is_some());
    let into = |s: &Segment| s.into_theirs > 0.0 || s.into_ours > 0.0;
    let taken = f.segments.iter().any(into);
    let mut head = vec![
        "war-seg-col-states",
        "war-seg-col-power",
        "war-seg-col-losses",
        "war-seg-col-advance",
        "war-seg-col-density",
        "war-seg-col-dug",
    ];
    head.extend(supplied.then_some("war-seg-col-supply"));
    head.extend(taken.then_some("war-seg-col-taken"));
    bf_ui_kit::small(ui, &i18n.tr("war-segments-hint"));
    egui::ScrollArea::horizontal()
        .id_salt(("war-segments", &f.enemy))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            egui::Grid::new(ui.scope_id().with(("war-segments", &f.enemy)))
                .num_columns(head.len())
                .spacing(vec2(space::MD, space::XS))
                .min_row_height(0.0)
                .striped(true)
                .show(ui, |ui| {
                    let cell = |ui: &mut Ui, c: Cell| {
                        let text = RichText::new(c.text).font(sans(size::SMALL)).color(c.tint);
                        let label = egui::Label::new(text).wrap_mode(egui::TextWrapMode::Extend);
                        let shown = ui.add(label);
                        if !c.tip.is_empty() {
                            shown.on_hover_text(bf_ui_kit::tooltip_text(&c.tip));
                        }
                    };
                    for h in &head {
                        let tint = color::TEXT_MUTED;
                        cell(
                            ui,
                            Cell {
                                tint,
                                ..Cell::new(i18n.tr(h), String::new())
                            },
                        );
                    }
                    ui.end_row();
                    for s in &f.segments {
                        let states = i18n.tr_args(
                            "war-segment",
                            &[
                                ("ours", arg(state_name(i18n, world, s.ours))),
                                ("theirs", arg(state_name(i18n, world, s.theirs))),
                            ],
                        );
                        cell(ui, Cell::new(states, String::new()));
                        cell(ui, segment_power(i18n, s));
                        let lost = [s.losses[0], s.losses[1]].map(|n| i18n.int(n as i64));
                        cell(ui, Cell::new(us_them(i18n, lost), String::new()));
                        cell(ui, segment_advance(i18n, s));
                        cell(ui, segment_density(i18n, v, s));
                        cell(ui, segment_dug(i18n, v, s));
                        if supplied {
                            cell(ui, segment_route(i18n, world, s));
                        }
                        if taken {
                            cell(ui, segment_taken(i18n, s));
                        }
                        ui.end_row();
                    }
                });
        });
}

/// "9,3 / 12,9": ours, then theirs.
fn us_them(i18n: &I18n, [ours, theirs]: [String; 2]) -> String {
    i18n.tr_args(
        "war-us-them",
        &[("ours", arg(ours)), ("theirs", arg(theirs))],
    )
}

/// The power of each side, and in the tip its six terms.
fn segment_power(i18n: &I18n, s: &Segment) -> Cell {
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
    let tip = format!(
        "{}\n\n{}\n{}\n\n{}\n{}",
        i18n.tr("war-segment-even"),
        i18n.tr("war-terms-ours"),
        terms(0),
        i18n.tr("war-terms-theirs"),
        terms(1)
    );
    let power = [s.power[0], s.power[1]].map(|x| i18n.decimal(x, 1));
    Cell::new(us_them(i18n, power), tip)
}

/// How far the segment moved in the week, and in the tip the pace each side moves at here: its
/// mobile class, with the share of its men in it.
fn segment_advance(i18n: &I18n, s: &Segment) -> Cell {
    let text = if s.engaged {
        km(i18n, s.advance_km)
    } else {
        i18n.tr("war-quiet")
    };
    let Some(pace) = s.pace else {
        return Cell::new(text, String::new());
    };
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
    let line = i18n.tr_args(
        "war-segment-pace",
        &[("ours", arg(side(pace[0]))), ("theirs", arg(side(pace[1])))],
    );
    Cell::new(
        text,
        format!("{line}\n\n{}", i18n.tr("war-segment-pace-tip")),
    )
}

/// How thick each side stands on the width of the segment.
fn segment_density(i18n: &I18n, v: &WarView, s: &Segment) -> Cell {
    let Some(men) = s.density() else {
        return Cell::none();
    };
    let line = i18n.tr_args(
        "war-segment-density",
        &[
            ("width", arg(i18n.int(s.width_km.round() as i64))),
            ("full", arg(i18n.int(v.full_line_men_km.round() as i64))),
        ],
    );
    Cell::new(
        us_them(i18n, men.map(|x| i18n.int(x.round() as i64))),
        format!("{line}\n\n{}", i18n.tr("war-segment-density-tip")),
    )
}

/// How dug in the defenders are, and in the tip for how long the segment has held still.
fn segment_dug(i18n: &I18n, v: &WarView, s: &Segment) -> Cell {
    if v.dig_weeks == 0 || s.still_weeks == 0 {
        return Cell::none();
    }
    Cell::new(
        super::budget::pct(i18n, s.dug * 100.0, 0),
        i18n.tr_args(
            "war-segment-dug",
            &[
                ("weeks", Arg::Num(f64::from(s.still_weeks))),
                ("full", Arg::Num(f64::from(v.dig_weeks))),
            ],
        ),
    )
}

/// How far each side went into the other's state: "+44 %" is ours into theirs, "−12 %" theirs into
/// ours.
fn segment_taken(i18n: &I18n, s: &Segment) -> Cell {
    let (mut texts, mut tips) = (Vec::new(), Vec::new());
    for (share, text, tip) in [
        (s.into_theirs, "war-seg-into-theirs", "war-into-theirs"),
        (s.into_ours, "war-seg-into-ours", "war-into-ours"),
    ] {
        if share > 0.0 {
            let a = [("share", arg(super::budget::pct(i18n, share * 100.0, 0)))];
            texts.push(i18n.tr_args(text, &a));
            tips.push(i18n.tr_args(tip, &a));
        }
    }
    if texts.is_empty() {
        return Cell::none();
    }
    let mut cell = Cell::new(texts.join(" · "), tips.join("\n"));
    if s.into_ours > 0.0 {
        cell.tint = color::DANGER;
    }
    cell
}

/// FN1: the share of its need the route carries to each side of the segment, and in the tip our
/// route, with its bottleneck or the sea leg.
fn segment_route(i18n: &I18n, world: Option<&World>, s: &Segment) -> Cell {
    let Some(r) = &s.route[0] else {
        return Cell::none();
    };
    let fill = |x: f64| super::budget::pct(i18n, x * 100.0, 0);
    let text = match &s.route[1] {
        Some(t) => us_them(i18n, [fill(r.fill), fill(t.fill)]),
        None => us_them(i18n, [fill(r.fill), "—".into()]),
    };
    let tip = format!(
        "{}\n\n{}",
        route_text(i18n, world, r),
        i18n.tr(route_tip(r))
    );
    let mut cell = Cell::new(text, tip);
    if r.fill < 0.999 {
        cell.tint = color::ACCENT;
    }
    cell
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
    let (short, tint) = if r.fill < 0.999 {
        (
            i18n.tr_args(
                "war-supply",
                &[
                    ("fill", arg(super::budget::pct(i18n, r.fill * 100.0, 0))),
                    ("state", arg(state_name(i18n, world, at))),
                ],
            ),
            color::ACCENT,
        )
    } else {
        (i18n.tr("war-supply-whole"), color::TEXT_MUTED)
    };
    let tip = format!("{text}\n\n{}", i18n.tr(route_tip(r)));
    ui.add(egui::Label::new(RichText::new(short).font(sans(size::SMALL)).color(tint)).wrap())
        .on_hover_text(bf_ui_kit::tooltip_text(&tip));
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
            let terms = clauses_text(i18n, &p.terms);
            pair(ui, &i18n.tr("war-ended-peace"), &date(p.date));
            if !terms.is_empty() {
                pair(ui, &i18n.tr("war-ended-terms"), &terms);
            }
        }
        None => {
            // Without a peace signed, the side that declared gave up (`support::withdrawn`):
            // the war ends as it began.
            pair(ui, &i18n.tr("war-ended-gone"), &date(e.gone));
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
    pair(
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
    let rows: Vec<Vec<String>> = t
        .states
        .iter()
        .take(TRANSPORT_SHOWN)
        .map(|(state, lots, met)| {
            vec![
                state_name(i18n, world, *state),
                i18n.int(lots.round() as i64),
                super::budget::pct(i18n, met * 100.0, 0),
            ]
        })
        .collect();
    table(
        ui,
        "war-transport",
        &[
            "war-transport-col-state",
            "war-transport-col-lots",
            "war-transport-col-met",
        ]
        .map(|k| i18n.tr(k)),
        &rows,
    );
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
        pair(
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
        p.rect_filled(rect, radius::SM, color::SURFACE_SUNKEN);
        if e.cap > 0 {
            let mut fill = rect;
            fill.set_width(rect.width() * (e.landed.min(e.cap) as f32 / e.cap as f32));
            p.rect_filled(fill, radius::SM, color::ACCENT);
            let x = rect.left() + rect.width() * (e.goal.min(e.cap) as f32 / e.cap as f32);
            p.vline(
                x,
                rect.expand(3.0).y_range(),
                egui::Stroke::new(1.5, color::TEXT_MUTED),
            );
        }
    }
    pair(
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
    pair(ui, &i18n.tr("war-expedition-armed"), &int(e.armed));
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
        pair(ui, &i18n.tr(key), &crate::text::money(i18n, x));
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, radius::SM, color::SURFACE_SUNKEN);
        let mut bar = rect;
        bar.set_width(rect.width() * (x.max(0.0) / max) as f32);
        p.rect_filled(bar, radius::SM, fill);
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
                    arg(crate::text::pct_read(i18n, f64::from(f.per_mille) / 10.0)),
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
    pair(ui, &i18n.tr("strike-ready"), &int(s.deliverable));
    pair(ui, &i18n.tr("strike-dead"), &int(dead));
    if !d.countervalue {
        pair(ui, &i18n.tr("strike-men"), &int(n * s.counterforce_men));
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
    pair(ui, &i18n.tr("war-fleet-ships"), &i18n.int(f.ships as i64));
    pair(
        ui,
        &i18n.tr("war-fleet-zone"),
        &i18n.tr_args("war-fleet-zone-value", &[("zone", arg(zone))]),
    );
    pair(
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
        // Against one country the caption names it: each line is the partner.
        let rows: Vec<Vec<String>> = f
            .pairs
            .iter()
            .take(PAIRS_SHOWN)
            .map(|(a, b, value)| {
                let who = match &f.blockades[..] {
                    [one] if one == a => country_name(i18n, b),
                    [one] if one == b => country_name(i18n, a),
                    _ => i18n.tr_args(
                        "war-fleet-pair",
                        &[
                            ("a", arg(country_name(i18n, a))),
                            ("b", arg(country_name(i18n, b))),
                        ],
                    ),
                };
                vec![who, pair_value(i18n, *value)]
            })
            .collect();
        table(
            ui,
            "war-blockade",
            &["war-fleet-col-partner", "war-fleet-col-trade"].map(|k| i18n.tr(k)),
            &rows,
        );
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
    let rows: Vec<Vec<String>> = cut
        .iter()
        .take(PAIRS_SHOWN)
        .map(|(partner, value)| vec![country_name(i18n, partner), pair_value(i18n, *value)])
        .collect();
    table(
        ui,
        "war-cut",
        &["war-fleet-col-partner", "war-fleet-col-trade"].map(|k| i18n.tr(k)),
        &rows,
    );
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
    pair(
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
    p.rect_filled(rect, radius::SM, color::SURFACE_SUNKEN);
    let mut fill = rect;
    fill.set_width(rect.width() * (o.share.clamp(0, 1000) as f32 / 1000.0));
    p.rect_filled(
        fill,
        radius::SM,
        if near { color::DANGER } else { color::ACCENT },
    );
    let x = rect.left() + rect.width() * (o.threshold.clamp(0, 1000) as f32 / 1000.0);
    p.vline(
        x,
        rect.expand(3.0).y_range(),
        egui::Stroke::new(1.5, color::DANGER),
    );
    for l in overrun_lines(i18n, o) {
        ui.add(egui::Label::new(RichText::new(l).font(sans(size::SMALL)).color(tint)).wrap());
    }
}

/// The share that brings the government down, and what holds it.
fn overrun_lines(i18n: &I18n, o: &crate::war_view::Overrun) -> Vec<String> {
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
    lines
}

#[cfg(test)]
mod tests {
    use bf_sim::treaty::{Clause, ClauseKind};

    use super::*;

    #[test]
    fn what_is_at_stake_says_who_gives_it_to_whom() {
        let clause = |kind, giver, receiver| Clause {
            kind,
            giver,
            receiver,
            until: None,
            note: None,
        };
        let union = || clause(ClauseKind::Union, Side::Junior, Side::Senior);
        let pact = clause(ClauseKind::NonAggression, Side::All, Side::All);
        let back = clause(
            ClauseKind::Recognition { border: false },
            Side::Parties(vec!["SOV".into()]),
            Side::Junior,
        );
        let ask = |side_b: &[&str], clauses| Proposal {
            side_a: vec!["SOV".into()],
            side_b: side_b.iter().map(|t| (*t).to_owned()).collect(),
            clauses,
            term_years: None,
            notice_years: 0,
        };
        let one = ask(&["POL"], vec![union()]);
        // The same two sides are said once, and a clause asked twice too.
        let known = clause(
            ClauseKind::Recognition { border: false },
            Side::Junior,
            Side::Senior,
        );
        let two = ask(&["POL", "FRA"], vec![union(), known, union()]);
        // A clause of all the parties has no direction; one the other way has its own.
        let mixed = ask(&["POL"], vec![pact, union(), back]);
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n");
        for (locale, texts) in [
            (
                bf_i18n::Locale::PtBr,
                [
                    "União (da Polônia à União Soviética)",
                    "União e Reconhecimento (da Polônia e da França à União Soviética)",
                    "Não agressão · União (da Polônia à União Soviética) · \
                     Reconhecimento (da União Soviética à Polônia)",
                ],
            ),
            (
                bf_i18n::Locale::En,
                [
                    "Union (from Poland to the Soviet Union)",
                    "Union and Recognition (from Poland and France to the Soviet Union)",
                    "Non-aggression · Union (from Poland to the Soviet Union) · \
                     Recognition (from the Soviet Union to Poland)",
                ],
            ),
        ] {
            let i18n = I18n::load(&dir, locale).unwrap();
            for (p, text) in [&one, &two, &mixed].into_iter().zip(texts) {
                assert_eq!(clauses_text(&i18n, p), text);
            }
        }
    }
}
