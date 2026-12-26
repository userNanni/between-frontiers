//! The side panel on the map, under the country figures: the construction queue, what the
//! country researches, and the journal entries the player pinned. Every section folds; the
//! whole panel folds to its title. It reads only the snapshot, which the simulation fills once a
//! month (the journal) or at every publication (research).

use crate::keys::{self, id};
use bf_i18n::{Arg, I18n};
use bf_sim::econ::Catalogue;
use bf_sim::research::TechTree;
use bf_ui_kit::dossier::hatched_bar;
use bf_ui_kit::theme::{sans, sans_medium, sans_semibold, stamp, typed_bold};
use bf_ui_kit::tokens::{color, radius, size, space};
use egui::{Pos2, Rect, Sense, Ui, Vec2};

use super::journal::{one_line, text, tone_color, value};
use crate::crisis_view::Role;
use crate::journal::{Journal, Value, WorkLine};
use crate::sim::Snapshot;
use crate::world::World;
use bf_sim::war::Stage;

pub const WIDTH: f32 = 300.0;
const HEADER_H: f32 = 30.0;
/// Height of the bar under a line.
const BAR_H: f32 = 4.0;

/// Which parts are folded; all open at first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fold {
    pub open: bool,
    pub works: bool,
    pub research: bool,
    pub pinned: bool,
}

impl Default for Fold {
    fn default() -> Self {
        Self {
            open: true,
            works: true,
            research: true,
            pinned: true,
        }
    }
}

#[derive(Default)]
pub struct Response {
    pub open_budget: bool,
    pub open_research: bool,
    /// Opens the journal, on this entry when given.
    pub open_journal: Option<Option<String>>,
    pub unpin: Option<String>,
    /// IU3: opens the journal on the forces' agenda with the mobilization asked, waiting for
    /// its confirmation.
    pub ask_mobilize: bool,
    /// Opens the war window.
    pub open_war: bool,
    /// Opens the government on the forces tab.
    pub open_forces: bool,
    /// Opens the government on the money tab.
    pub open_money: bool,
    /// Opens the journal on the historical track.
    pub open_history: bool,
}

pub struct Sources<'a> {
    pub i18n: &'a I18n,
    pub world: Option<&'a World>,
    pub catalogue: &'a Catalogue,
    pub tree: Option<&'a TechTree>,
    pub snap: &'a Snapshot,
    pub pinned: &'a [String],
    /// Sections shown, in order (`tiles::SECTIONS` keys).
    pub sections: &'a [&'static str],
    /// FN15 (`Switches::ai_agreements`): the proposals waiting for the player's answer are
    /// warned of above the sections.
    pub proposals: bool,
}

/// Shows the panel between `top` and `bottom`, at the left of `screen`.
fn id() -> egui::Id {
    egui::Id::NULL.with("bf-outliner")
}

/// The size the panel asks for: its content's height of the last frame (the first frame asks
/// for a tall panel); the HUD layout may give it less.
pub fn size(ctx: &egui::Context, fold: &Fold) -> Vec2 {
    let height = if fold.open {
        let last: f32 = ctx.data(|d| d.get_temp(id())).unwrap_or(480.0);
        last + space::MD * 2.0
    } else {
        HEADER_H + space::SM
    };
    Vec2::new(WIDTH, height)
}

/// Shows the panel in `rect`, the room the HUD layout gave it.
pub fn show(ui: &mut Ui, rect: Rect, src: Sources<'_>, fold: &mut Fold) -> Response {
    let mut out = Response::default();
    let id = id();
    let room = rect.height().max(HEADER_H + 8.0);
    let height = size(ui.ctx(), fold).y.min(room);
    let panel = Rect::from_min_size(rect.min, Vec2::new(WIDTH, height));
    super::frame(ui, panel, "overview");
    ui.interact(panel, id.with("block"), Sense::click_and_drag());
    let inner = panel.shrink2(Vec2::new(space::MD, space::SM));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
    let ui = &mut child;
    ui.spacing_mut().item_spacing.y = space::XS;
    let start = ui.cursor().top();

    // Title: folds the panel; the journal opens from its button.
    ui.horizontal(|ui| {
        if fold_header(
            ui,
            &src.i18n.tr("outliner-title"),
            fold.open,
            true,
            id::OUTLINER,
        ) {
            fold.open = !fold.open;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let r = link(ui, &src.i18n.tr("outliner-journal"));
            let r = r.on_hover_text(keys::tip(
                ui.ctx(),
                &src.i18n.tr("bar-journal"),
                id::JOURNAL,
            ));
            if keys::pressed(ui, id::JOURNAL, &r) {
                out.open_journal = Some(None);
            }
        });
    });
    if !fold.open {
        return out;
    }
    let scroll = egui::ScrollArea::vertical()
        .id_salt("outliner-scroll")
        .max_height(room - HEADER_H - space::MD * 2.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.set_max_width(inner.width() - 10.0);
            let content_top = ui.min_rect().top();
            crises(ui, &src, &mut out);
            rationed(ui, &src, &mut out);
            rival_mobilized(ui, &src, &mut out);
            against_us(ui, &src, &mut out);
            if src.proposals {
                proposals(ui, &src, &mut out);
            }
            folder_offers(ui, &src, &mut out);

            partner_left(ui, &src, &mut out);
            crowd(ui, &src, &mut out);
            characters(ui, &src, &mut out);
            // The sections the player keeps, in their order.
            for section in src.sections {
                match *section {
                    "works" => works(ui, &src, fold, &mut out),
                    "research" => research(ui, &src, fold, &mut out),
                    "pinned" => pinned(ui, &src, fold, &mut out),
                    _ => {}
                }
            }
            ui.min_rect().bottom() - content_top
        });
    // The content's whole height, not the part the scroll area shows: a panel squeezed by its
    // neighbours asks again for all of it once the room is back.
    let used =
        scroll.content_size.y.max(scroll.inner) + (scroll.inner_rect.top() - start) + space::XS;
    ui.ctx().data_mut(|d| d.insert_temp(id, used));
    out
}

/// A clickable section title with its fold mark; true when clicked.
fn fold_header(ui: &mut Ui, title: &str, open: bool, big: bool, cmd: &'static str) -> bool {
    let font = if big {
        stamp(size::BODY_LG)
    } else {
        stamp(size::SMALL)
    };
    let label = if big {
        title.to_owned()
    } else {
        title.to_uppercase()
    };
    let tint = if big { color::TEXT } else { color::TEXT_MUTED };
    let (rect, arrow) = ui.allocate_exact_size(Vec2::new(10.0, 16.0), Sense::click());
    let c = rect.center();
    let tri = if open {
        vec![
            c + Vec2::new(-4.0, -2.0),
            c + Vec2::new(4.0, -2.0),
            c + Vec2::new(0.0, 3.0),
        ]
    } else {
        vec![
            c + Vec2::new(-2.0, -4.0),
            c + Vec2::new(3.0, 0.0),
            c + Vec2::new(-2.0, 4.0),
        ]
    };
    ui.painter()
        .add(egui::Shape::convex_polygon(tri, tint, egui::Stroke::NONE));
    let r = ui.add(
        egui::Label::new(egui::RichText::new(label).font(font).color(tint))
            .sense(Sense::click())
            .selectable(false),
    );
    let arrow = arrow.on_hover_cursor(egui::CursorIcon::PointingHand);
    let tip = keys::tip(ui.ctx(), title, cmd);
    let r = r
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(bf_ui_kit::tooltip_text(&tip));
    let typed = keys::target(ui, cmd, arrow.rect.union(r.rect));
    r.clicked() || arrow.clicked() || typed
}

fn link(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Label::new(
            egui::RichText::new(text)
                .font(sans_medium(size::SMALL))
                .color(color::ACCENT),
        )
        .sense(Sense::click())
        .selectable(false),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A row that opens something: the painter draws, the whole row takes the click.
fn row(ui: &mut Ui, height: f32, label: &str) -> (Rect, egui::Response) {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());
    let label = label.to_owned();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label.clone()));
    if resp.hovered() {
        ui.painter().rect_filled(
            rect.expand2(Vec2::new(4.0, 1.0)),
            radius::SM,
            color::SURFACE_HOVER,
        );
    }
    (rect, resp.on_hover_cursor(egui::CursorIcon::PointingHand))
}

/// Left text, right text and a bar under them.
/// Draws the line; true when the left text had to be cut.
fn paint_line(
    ui: &Ui,
    rect: Rect,
    left: &str,
    right: &str,
    share: Option<f32>,
    fill: egui::Color32,
) -> bool {
    let p = ui.painter();
    // The figure is typed; words before it keep the narrower letter and leave room to the name.
    let (words, figure) = right
        .rfind(" · ")
        .map_or(("", right), |i| right.split_at(i + " · ".len()));
    let mut job = egui::text::LayoutJob::default();
    for (part, font) in [
        (words, sans(size::CAPTION)),
        (figure, typed_bold(size::CAPTION)),
    ] {
        job.append(part, 0.0, egui::TextFormat::simple(font, color::TEXT_MUTED));
    }
    let right_galley = p.layout_job(job);
    let right_w = if right.is_empty() {
        0.0
    } else {
        right_galley.size().x + space::SM
    };
    let (galley, cut) = one_line(
        p,
        left,
        sans(size::SMALL),
        color::TEXT,
        rect.width() - right_w,
    );
    p.galley(rect.min + Vec2::new(0.0, 1.0), galley, color::TEXT);
    p.galley(
        Pos2::new(rect.right() - right_galley.size().x, rect.top() + 2.0),
        right_galley,
        color::TEXT_MUTED,
    );
    if let Some(s) = share {
        let track = Rect::from_min_size(
            Pos2::new(rect.left(), rect.bottom() - 5.0),
            Vec2::new(rect.width(), BAR_H),
        );
        p.rect_filled(track, 0, color::SURFACE_SUNKEN);
        let mut done = track;
        done.set_width(track.width() * s.clamp(0.0, 1.0));
        hatched_bar(ui, done, fill);
    }
    cut
}

fn work_text(src: &Sources<'_>, w: &WorkLine) -> (String, String) {
    let i18n = src.i18n;
    let left = text(
        i18n,
        src.world,
        &crate::journal::work_label(src.catalogue, w),
    );
    let right = match w.weeks {
        Some(n) => i18n.tr_args(
            "outliner-weeks",
            &[("weeks", Arg::String(i18n.int(i64::from(n))))],
        ),
        None if w.waiting => i18n.tr("outliner-waiting"),
        None => i18n.tr_args(
            "outliner-weeks-beyond",
            &[(
                "weeks",
                Arg::String(i18n.int(i64::from(crate::journal::HORIZON_WEEKS))),
            )],
        ),
    };
    (left, right)
}

fn works(ui: &mut Ui, src: &Sources<'_>, fold: &mut Fold, out: &mut Response) {
    let i18n = src.i18n;
    bf_ui_kit::gap(ui, space::XS);
    let Some(j) = src.snap.journal.as_deref() else {
        return;
    };
    let w = &j.works;
    ui.horizontal(|ui| {
        if fold_header(
            ui,
            &i18n.tr("outliner-works"),
            fold.works,
            false,
            id::OUTLINER_WORKS,
        ) {
            fold.works = !fold.works;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(i18n.tr_args(
                    "outliner-works-count",
                    &[
                        ("public", Arg::String(i18n.int(w.public as i64))),
                        ("private", Arg::String(i18n.int(w.private as i64))),
                    ],
                ))
                .font(typed_bold(size::CAPTION))
                .color(color::TEXT_MUTED),
            );
        });
    });
    if !fold.works {
        return;
    }
    if w.first.is_empty() {
        bf_ui_kit::small(ui, &i18n.tr("outliner-works-none"));
        return;
    }
    for (n, line) in w.first.iter().enumerate() {
        let (left, right) = work_text(src, line);
        let (rect, resp) = row(ui, 24.0, &left);
        let fill = if line.public {
            color::ACCENT
        } else {
            color::TEXT_MUTED
        };
        paint_line(ui, rect, &left, &right, Some(line.done), fill);
        let tip = left.clone()
            + "\n"
            + &i18n.tr_args(
                if line.public {
                    "outliner-work-tip-public"
                } else {
                    "outliner-work-tip-private"
                },
                &[(
                    "done",
                    Arg::String(value(i18n, Value::Share(f64::from(line.done)))),
                )],
            );
        let resp = resp.on_hover_text(bf_ui_kit::tooltip_text(&tip));
        let typed = keys::item(
            ui,
            'Z',
            format!("outliner.work.{n}"),
            &format!("W{n}"),
            resp.rect,
        );
        if resp.clicked() || typed {
            out.open_budget = true;
        }
    }
    for b in &w.bottlenecks {
        ui.add(
            egui::Label::new(
                egui::RichText::new(text(i18n, src.world, b))
                    .font(sans(size::CAPTION))
                    .color(color::DANGER),
            )
            .wrap(),
        );
    }
}

fn research(ui: &mut Ui, src: &Sources<'_>, fold: &mut Fold, out: &mut Response) {
    let i18n = src.i18n;
    let Some(tree) = src.tree else {
        return;
    };
    // The focus from the latest snapshot; without one, what the journal found closest.
    let lines: Vec<(u16, bf_sim::research::Stage, f32, bool)> = match &src.snap.research {
        Some(r) if r.focus.is_some() => {
            let t = r.focus.unwrap_or(0);
            let stage = r.stages.get(usize::from(t)).copied().unwrap_or_default();
            let next = bf_sim::research::Stage::ALL
                .iter()
                .skip_while(|s| **s != stage)
                .nth(1)
                .copied();
            next.map(|n| {
                (
                    t,
                    n,
                    r.progress.get(usize::from(t)).copied().unwrap_or(0.0),
                    true,
                )
            })
            .into_iter()
            .collect()
        }
        _ => src
            .snap
            .journal
            .as_deref()
            .map(|j| {
                j.research
                    .iter()
                    .map(|l| (l.tech, l.toward, l.progress, l.chosen))
                    .collect()
            })
            .unwrap_or_default(),
    };
    bf_ui_kit::gap(ui, space::SM);
    ui.horizontal(|ui| {
        if fold_header(
            ui,
            &i18n.tr("outliner-research"),
            fold.research,
            false,
            id::OUTLINER_RESEARCH,
        ) {
            fold.research = !fold.research;
        }
        if let Some((_, _, _, chosen)) = lines.first() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(i18n.tr(if *chosen {
                        "outliner-research-focus"
                    } else {
                        "outliner-research-auto"
                    }))
                    .font(sans(size::CAPTION))
                    .color(color::TEXT_MUTED),
                )
                .on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr(if *chosen {
                    "outliner-research-focus-tip"
                } else {
                    "outliner-research-auto-tip"
                })));
            });
        }
    });
    if !fold.research {
        return;
    }
    if lines.is_empty() {
        bf_ui_kit::small(ui, &i18n.tr("outliner-research-none"));
    }
    for (t, toward, progress, _) in lines {
        let name = tree
            .techs
            .get(usize::from(t))
            .map(|t| i18n.tr(&format!("tech-{}", t.key)))
            .unwrap_or_default();
        let stage = i18n.tr(&format!("tech-stage-{}", toward.key()));
        let right = format!(
            "{} · {}",
            stage,
            value(i18n, Value::Share(f64::from(progress)))
        );
        let (rect, resp) = row(ui, 24.0, &name);
        let cut = paint_line(ui, rect, &name, &right, Some(progress), color::ACCENT);
        let resp = if cut {
            resp.on_hover_text(bf_ui_kit::tooltip_text(&name))
        } else {
            resp
        };
        let typed = keys::item(ui, 'Z', format!("outliner.research.{name}"), "R", resp.rect);
        if resp.clicked() || typed {
            out.open_research = true;
        }
    }
}

fn pinned(ui: &mut Ui, src: &Sources<'_>, fold: &mut Fold, out: &mut Response) {
    let i18n = src.i18n;
    bf_ui_kit::gap(ui, space::SM);
    let pinned_count = src.pinned.len();
    ui.horizontal(|ui| {
        if fold_header(
            ui,
            &i18n.tr("outliner-pinned"),
            fold.pinned,
            false,
            id::OUTLINER_PINNED,
        ) {
            fold.pinned = !fold.pinned;
        }
        if pinned_count > 0 {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(i18n.int(pinned_count as i64))
                        .font(typed_bold(size::CAPTION))
                        .color(color::TEXT_MUTED),
                );
            });
        }
    });
    if !fold.pinned {
        return;
    }
    if src.pinned.is_empty() {
        bf_ui_kit::small(ui, &i18n.tr("outliner-pinned-none"));
        return;
    }
    let journal: Option<&Journal> = src.snap.journal.as_deref();
    for id in src.pinned {
        match journal.and_then(|j| j.entry(id)) {
            Some(e) => {
                let title = text(i18n, src.world, &e.title);
                let (share, line) = match &e.progress {
                    Some((s, l)) => (Some(*s), text(i18n, src.world, l)),
                    None => (None, String::new()),
                };
                let height = if line.is_empty() { 24.0 } else { 40.0 };
                let (rect, resp) = row(ui, height, &title);
                let p = ui.painter();
                p.rect_filled(
                    Rect::from_min_size(rect.min + Vec2::new(0.0, 3.0), Vec2::new(3.0, 14.0)),
                    radius::HAIR,
                    tone_color(e.tone),
                );
                let body = Rect::from_min_max(rect.min + Vec2::new(10.0, 0.0), rect.max);
                let mut cut = paint_line(
                    ui,
                    Rect::from_min_size(body.min, Vec2::new(body.width(), 22.0)),
                    &title,
                    "",
                    None,
                    color::ACCENT,
                );
                if !line.is_empty() {
                    let p = ui.painter();
                    let (g, line_cut) = one_line(
                        p,
                        &line,
                        sans(size::CAPTION),
                        color::TEXT_MUTED,
                        body.width(),
                    );
                    cut |= line_cut;
                    p.galley(body.min + Vec2::new(0.0, 18.0), g, color::TEXT_MUTED);
                    if let Some(s) = share {
                        let lower = Rect::from_min_size(
                            Pos2::new(body.left(), body.bottom() - 5.0),
                            Vec2::new(body.width(), BAR_H),
                        );
                        p.rect_filled(lower, 0, color::SURFACE_SUNKEN);
                        let mut d = lower;
                        d.set_width(lower.width() * s.clamp(0.0, 1.0));
                        hatched_bar(ui, d, tone_color(e.tone));
                    }
                }
                let resp = if cut {
                    resp.on_hover_text(bf_ui_kit::tooltip_text(&format!("{title}\n{line}")))
                } else {
                    resp
                };
                let typed = keys::item(ui, 'Z', format!("outliner.pinned.{id}"), "P", resp.rect);
                if resp.clicked() || typed {
                    out.open_journal = Some(Some(id.clone()));
                }
            }
            None => {
                ui.horizontal(|ui| {
                    bf_ui_kit::small(ui, &i18n.tr("outliner-pinned-closed"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if link(ui, &i18n.tr("journal-unpin")).clicked() {
                            out.unpin = Some(id.clone());
                        }
                    });
                });
            }
        }
    }
}

/// FN15: each proposal waiting for the player's answer at the negotiation table: who proposes
/// what, and the weeks left; the click opens it in the journal.
fn proposals(ui: &mut Ui, src: &Sources<'_>, out: &mut Response) {
    let Some(table) = src.snap.treaty_table.as_deref() else {
        return;
    };
    let i18n = src.i18n;
    let today = src.snap.date;
    for l in &table.incoming {
        let mut kinds: Vec<String> = Vec::new();
        for c in &l.weighed.proposal.clauses {
            let k = i18n.tr(&format!("clause-{}", c.kind.key()));
            if !kinds.contains(&k) {
                kinds.push(k);
            }
        }
        let title = i18n.tr_args(
            "outliner-proposal",
            &[
                (
                    "country",
                    Arg::String(crate::text::country_name(i18n, &l.from)),
                ),
                (
                    "article",
                    Arg::String(crate::text::country_article(i18n, &l.from)),
                ),
                ("kinds", Arg::String(kinds.join(", "))),
            ],
        );
        let weeks = ((l.deadline.to_days() - today.to_days()).max(0) + 6) / 7;
        let line = i18n.tr_args(
            "outliner-proposal-line",
            &[
                ("weeks", Arg::String(i18n.int(weeks))),
                ("count", Arg::Num(weeks as f64)),
            ],
        );
        let resp = notice(ui, &title, &line, color::ACCENT);
        let typed = keys::item(
            ui,
            'Z',
            format!("outliner.proposal.{}", l.id),
            "A",
            resp.rect,
        );
        if resp.clicked() || typed {
            out.open_journal = Some(Some(format!("{}{}", super::journal::RECEIVED, l.id)));
        }
    }
}

/// Each act a folder of the government asks the player to sign, and why; the click opens it in the
/// journal.
fn folder_offers(ui: &mut Ui, src: &Sources<'_>, out: &mut Response) {
    let folder = src
        .snap
        .government
        .as_deref()
        .and_then(|g| g.folder.as_ref());
    for o in folder.iter().flat_map(|f| &f.offers) {
        let title = super::folder_offer::title(src.i18n, o);
        let line = src.i18n.tr("outliner-folder-offer");
        let resp = notice(ui, &title, &line, color::ACCENT);
        let id = o.id();
        let typed = keys::item(ui, 'Z', format!("outliner.offer.{id}"), "F", resp.rect);
        if resp.clicked() || typed {
            out.open_journal = Some(Some(format!("{}{id}", super::journal::OFFER)));
        }
    }
}

/// A notice above the sections: a bar in `tint`, the title and a line under it, cut to the panel
/// with the whole text in the tip.
fn notice(ui: &mut Ui, title: &str, line: &str, tint: egui::Color32) -> egui::Response {
    let (rect, resp) = row(ui, 40.0, title);
    ui.painter().rect_filled(
        Rect::from_min_size(rect.min + Vec2::new(0.0, 3.0), Vec2::new(3.0, 14.0)),
        radius::HAIR,
        tint,
    );
    let body = Rect::from_min_max(rect.min + Vec2::new(10.0, 0.0), rect.max);
    let first = Rect::from_min_size(body.min, Vec2::new(body.width(), 22.0));
    let mut cut = paint_line(ui, first, title, "", None, tint);
    let (font, width) = (sans(size::CAPTION), body.width());
    let (g, line_cut) = one_line(ui.painter(), line, font, color::TEXT_MUTED, width);
    cut |= line_cut;
    ui.painter()
        .galley(body.min + Vec2::new(0.0, 18.0), g, color::TEXT_MUTED);
    if cut {
        resp.on_hover_text(bf_ui_kit::tooltip_text(&format!("{title}\n{line}")))
    } else {
        resp
    }
}

/// A country at the head of a sentence: its name and the article, which gives the verb's number.
fn named(i18n: &I18n, key: &'static str, tag: &str) -> [(&'static str, Arg<'static>); 2] {
    [
        (key, Arg::String(crate::text::country_name(i18n, tag))),
        (
            "article",
            Arg::String(crate::text::country_article(i18n, tag)),
        ),
    ]
}

/// What a crisis or an ally asks of the player and nobody else answers: a demand on the country,
/// a refused demand of its own, which waits for as long as the player does nothing, and a call to
/// a war. Then the wars, with the way to their window.
fn crises(ui: &mut Ui, src: &Sources<'_>, out: &mut Response) {
    let Some(v) = src.snap.crises.as_deref() else {
        return;
    };
    let i18n = src.i18n;
    let danger = tone_color(crate::journal::Tone::Danger);
    let weeks = |key: &str, n: u16| {
        let n = f64::from(n);
        i18n.tr_args(key, &[("weeks", Arg::Num(n))])
    };
    for l in &v.crises {
        let (title, line) = match (l.role, l.stage) {
            (Role::Target, Stage::Waiting) => (
                "outliner-crisis-answer",
                weeks("outliner-answer-line", l.weeks_left),
            ),
            (Role::Demander, Stage::Refused) => (
                "outliner-crisis-refused",
                i18n.tr("outliner-crisis-refused-line"),
            ),
            _ => continue,
        };
        let title = i18n.tr_args(title, &named(i18n, "rival", l.rival()));
        let resp = notice(ui, &title, &line, danger);
        let typed = keys::item(ui, 'Z', format!("outliner.crisis.{}", l.id), "C", resp.rect);
        if resp.clicked() || typed {
            out.open_journal = Some(Some(format!("{}{}", super::journal::CRISIS, l.id)));
        }
    }
    for c in &v.calls {
        let title = super::crisis::call_label(i18n, c);
        let line = weeks("outliner-answer-line", c.weeks_left);
        let resp = notice(ui, &title, &line, danger);
        let typed = keys::item(ui, 'Z', format!("outliner.call.{}", c.war), "H", resp.rect);
        if resp.clicked() || typed {
            out.open_journal = Some(Some(format!("{}{}", super::journal::CALL, c.war)));
        }
    }
    for w in &v.wars {
        let (ours, theirs) = if w.side_a.contains(&v.me) {
            (&w.side_a, &w.side_b)
        } else {
            (&w.side_b, &w.side_a)
        };
        let title = i18n.tr_args(
            "outliner-war",
            &[(
                "enemy",
                Arg::String(super::journal::war_side(i18n, "b", theirs)),
            )],
        );
        let line = if ours.len() > 1 {
            let allies = Arg::Num((ours.len() - 1) as f64);
            i18n.tr_args("outliner-war-allies", &[("allies", allies)])
        } else {
            i18n.tr("outliner-war-line")
        };
        let resp = notice(ui, &title, &line, danger);
        let typed = keys::item(ui, 'Z', format!("outliner.war.{}", w.id), "G", resp.rect);
        if resp.clicked() || typed {
            out.open_war = true;
        }
    }
}

/// MU1: a warning under the wars while the front's ammunition is rationed, which opens the forces
/// tab, where the depot and its purchases are. Only with `depot_ammunition` (the view reads the
/// ammunition only then).
fn rationed(ui: &mut Ui, src: &Sources<'_>, out: &mut Response) {
    let war = src.snap.war.as_deref();
    let Some(a) = war.and_then(|v| v.ammunition.as_ref().filter(|a| a.rationed)) else {
        return;
    };
    let i18n = src.i18n;
    let share = crate::text::pct_text(i18n, i18n.decimal((a.share * 100.0).min(99.0), 0));
    let line = i18n.tr_args("outliner-ammo-line", &[("share", Arg::String(share))]);
    let title = i18n.tr("outliner-ammo");
    let resp = notice(ui, &title, &line, tone_color(crate::journal::Tone::Danger));
    let typed = keys::item(ui, 'Z', "outliner.ammo".into(), "B", resp.rect);
    if resp.clicked() || typed {
        out.open_forces = true;
    }
}

/// IU3: a warning above the sections when the rival of a crisis of the player's stands
/// mobilized and the player does not, with the way to mobilize (the journal's decision, asked
/// and waiting for its confirmation) when the country has forces or a reserve. Only with the
/// crisis switch on.
fn rival_mobilized(ui: &mut Ui, src: &Sources<'_>, out: &mut Response) {
    let Some(crises) = src.snap.crises.as_deref() else {
        return;
    };
    let i18n = src.i18n;
    // The forces' agenda holds the decision; a country without forces or reserve has none.
    let can = src
        .snap
        .journal
        .as_deref()
        .is_some_and(|j| j.entry("forces").is_some());
    for l in crises.crises.iter().filter(|l| l.rival_mobilized()) {
        let title = i18n.tr_args("outliner-rival-mobilized", &named(i18n, "rival", l.rival()));
        let line = i18n.tr(if can {
            "outliner-rival-mobilized-line"
        } else {
            "outliner-rival-mobilized-none"
        });
        let resp = notice(ui, &title, &line, tone_color(crate::journal::Tone::Warning));
        if can {
            let typed = keys::item(ui, 'Z', format!("outliner.rival.{}", l.id), "M", resp.rect);
            if resp.clicked() || typed {
                out.ask_mobilize = true;
            }
        }
    }
}

/// H5 and H6: a warning above the sections for every agenda that came to hold and every popular
/// pressure for war that began or grew against the player's country in the last twelve months,
/// which opens the historical track.
fn against_us(ui: &mut Ui, src: &Sources<'_>, out: &mut Response) {
    use crate::history_view::AlertKind;
    let Some(h) = src.snap.history.as_deref() else {
        return;
    };
    let i18n = src.i18n;
    for a in &h.alerts {
        let weight = Arg::String(super::history::signed(i18n, a.share));
        let country = Arg::String(crate::text::country_name(i18n, &a.by));
        let (title, line, letter) = match &a.what {
            AlertKind::Agenda(name) => (
                "outliner-agenda-against",
                i18n.tr_args(
                    "outliner-agenda-against-line",
                    &[
                        ("name", Arg::String(super::history::text_of(i18n, name))),
                        ("weight", weight),
                    ],
                ),
                "A",
            ),
            AlertKind::Push => (
                "outliner-push-against",
                i18n.tr_args("outliner-push-against-line", &[("weight", weight)]),
                "P",
            ),
            AlertKind::PushGrew => (
                "outliner-push-against",
                i18n.tr_args("outliner-push-against-grew", &[("weight", weight)]),
                "P",
            ),
        };
        let title = i18n.tr_args(title, &[("country", country)]);
        let resp = notice(ui, &title, &line, tone_color(crate::journal::Tone::Warning));
        let id = format!("outliner.against.{letter}.{}", a.by);
        let typed = keys::item(ui, 'Z', id, letter, resp.rect);
        if resp.clicked() || typed {
            out.open_history = true;
        }
    }
}

/// H7: a notice for every historical character who appeared or died in the last twelve months, the
/// player's first, which opens the historical track.
fn characters(ui: &mut Ui, src: &Sources<'_>, out: &mut Response) {
    use crate::characters_view::CharacterRole;
    let Some(h) = src.snap.history.as_deref() else {
        return;
    };
    let i18n = src.i18n;
    for c in &h.characters {
        let Some((_, died)) = c.news(h.month) else {
            continue;
        };
        let title = i18n.tr_args(
            if died {
                "outliner-character-died"
            } else {
                "outliner-character-appeared"
            },
            &[("name", Arg::String(c.name.clone()))],
        );
        let country = crate::text::country_name(i18n, &c.tag);
        // Short, so that the name of what it leads is not cut.
        let led = |key: &str, name: String| i18n.tr_args(key, &[("name", Arg::String(name))]);
        let role = match &c.role {
            CharacterRole::Agitator(m) => led(
                "outliner-character-movement",
                i18n.tr(&format!("movement-{m}")),
            ),
            CharacterRole::GroupLeader(g) => {
                led("outliner-character-group", i18n.tr(&format!("ig-{g}")))
            }
            CharacterRole::HeadOfGovernment => i18n.tr("history-character-head"),
        };
        let line = i18n.tr_args(
            "outliner-character-line",
            &[
                ("country", Arg::String(country)),
                ("role", Arg::String(role)),
            ],
        );
        let resp = notice(ui, &title, &line, tone_color(crate::journal::Tone::Neutral));
        let id = format!("outliner.character.{}", c.wikidata);
        let typed = keys::item(ui, 'Z', id, "H", resp.rect);
        if resp.clicked() || typed {
            out.open_history = true;
        }
    }
}

/// FN16: a warning above the sections for every pact a country left with the player's in the
/// last twelve months, which opens the agreements screen. Only with `ai_denounce` (the view
/// reads the exits only then).
fn partner_left(ui: &mut Ui, src: &Sources<'_>, out: &mut Response) {
    let Some(exits) = src
        .snap
        .agreements
        .as_deref()
        .and_then(|v| v.exits.as_deref())
    else {
        return;
    };
    let i18n = src.i18n;
    let now = src.snap.date;
    let since = laplace_schelling::Date::new(now.year - 1, now.month, now.day.min(28));
    for (k, x) in exits
        .iter()
        .filter(|x| x.ours && x.date > since)
        .enumerate()
    {
        // The treaty leads: a country's long name would cut the line.
        let treaty = super::ledger::treaty_name(i18n, &x.agreement);
        let title = i18n.tr_args("outliner-partner-left", &[("treaty", Arg::String(treaty))]);
        let line = i18n.tr_args("outliner-partner-left-line", &named(i18n, "country", &x.by));
        let resp = notice(ui, &title, &line, tone_color(crate::journal::Tone::Warning));
        let typed = keys::item(ui, 'Z', format!("outliner.left.{k}"), "D", resp.rect);
        if resp.clicked() || typed {
            out.open_journal = Some(Some(super::journal::AGREEMENTS.to_owned()));
        }
    }
}

/// ET4: the news of the first crash of the world's largest exchange, a crowd before a building,
/// for a year. Colour only: its click opens the money tab, where the chart of the shares is. Only
/// with `share_market` and `market_mood` (the view reads the chart only then).
fn crowd(ui: &mut Ui, src: &Sources<'_>, out: &mut Response) {
    let mood = src.snap.government.as_deref().and_then(|g| g.mood.as_ref());
    let Some((v, tag)) = mood.and_then(|v| Some((v, v.crowd.as_deref()?))) else {
        return;
    };
    let i18n = src.i18n;
    let title = i18n.tr("outliner-crowd");
    let line = i18n.tr("outliner-crowd-line");
    let fall = crate::text::pct_text(i18n, i18n.decimal(v.crash as f64, 0));
    let cause = [
        ("country", Arg::String(crate::text::country_name(i18n, tag))),
        ("fall", Arg::String(fall)),
    ];
    let tip = format!(
        "{}\n{}",
        i18n.tr("outliner-crowd-tip"),
        i18n.tr_args("outliner-crowd-cause", &cause)
    );
    let resp = notice(ui, &title, &line, tone_color(crate::journal::Tone::Neutral))
        .on_hover_text(bf_ui_kit::tooltip_text(&tip));
    let typed = keys::item(ui, 'Z', "outliner.crowd".into(), "N", resp.rect);
    if resp.clicked() || typed {
        out.open_money = true;
    }
}

/// The overview folded for want of room: a button with its title. True when clicked.
pub fn folded_button(ui: &mut Ui, rect: Rect, i18n: &I18n, open: bool) -> bool {
    let title = i18n.tr("outliner-title");
    super::frame(ui, rect, "overview");
    let resp = ui.interact(
        rect,
        ui.make_persistent_id("overview-folded"),
        Sense::click(),
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title.clone()));
    let p = ui.painter();
    if resp.hovered() || open {
        p.rect_filled(rect.shrink(2.0), radius::MD, color::SURFACE_HOVER);
    }
    // A fold mark, then the title.
    let c = rect.left_center() + Vec2::new(18.0, 0.0);
    let tri = if open {
        vec![
            c + Vec2::new(-4.0, -2.0),
            c + Vec2::new(4.0, -2.0),
            c + Vec2::new(0.0, 3.0),
        ]
    } else {
        vec![
            c + Vec2::new(-2.0, -4.0),
            c + Vec2::new(3.0, 0.0),
            c + Vec2::new(-2.0, 4.0),
        ]
    };
    p.add(egui::Shape::convex_polygon(
        tri,
        color::ACCENT,
        egui::Stroke::NONE,
    ));
    let (g, _) = one_line(
        p,
        &title,
        sans_semibold(size::BODY),
        color::TEXT,
        rect.width() - 44.0,
    );
    p.galley(
        Pos2::new(rect.left() + 32.0, rect.center().y - g.size().y / 2.0),
        g,
        color::TEXT,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}
