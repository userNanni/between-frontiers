//! Country choice for a new campaign: the world map, a sidebar with the selected country and the
//! button that starts the campaign.

use bf_ui_kit::{
    Button, ButtonSize,
    tokens::{color, size, space},
};
use egui::{Rect, Sense, Ui};

use super::{country_panel, region};
use crate::app::{Shared, Transition};
use crate::map::MapMode;
use crate::saves::{self, Save};
use crate::text::country_name;

const SIDEBAR_W: f32 = 400.0;
const FOOTER_H: f32 = 96.0;
const BANNER_W: f32 = 700.0;
/// Under this width the banner goes below the buttons instead of beside them.
const BANNER_MIN_W: f32 = 420.0;
const BANNER_PAD: egui::Vec2 = egui::vec2(space::XL, space::MD);

/// Where the title banner goes on `screen`: centred on the map left of the sidebar (`sidebar`
/// wide, 0 without one), never over the `buttons`. `text_h` measures its text at a width.
fn banner_rect(screen: Rect, buttons: Rect, sidebar: f32, text_h: impl Fn(f32) -> f32) -> Rect {
    let right = screen.right() - sidebar - space::LG;
    let beside = buttons.right() + space::LG;
    let (left, top) = if right - beside >= BANNER_MIN_W {
        (beside, screen.top() + 20.0)
    } else {
        (screen.left() + space::LG, buttons.bottom() + space::MD)
    };
    let width = BANNER_W.min(right - left);
    let middle = (screen.left() + screen.right() - sidebar) / 2.0;
    let x = middle.clamp(left + width / 2.0, right - width / 2.0) - width / 2.0;
    let height = text_h(width - 2.0 * BANNER_PAD.x) + 2.0 * BANNER_PAD.y;
    Rect::from_min_size(egui::pos2(x, top), egui::vec2(width, height))
}

pub struct State {
    save: Save,
    selected: Option<usize>,
    /// Choosing another country in a saved campaign: the map shows the save's borders, and the
    /// choice is written to the campaign instead of starting one.
    switching: bool,
    /// The list of countries, to choose by keyboard, while it is open; and what is typed in it.
    finding: bool,
    query: String,
}

impl State {
    pub fn new(save: Save) -> Self {
        Self {
            save,
            selected: None,
            switching: false,
            finding: false,
            query: String::new(),
        }
    }

    /// Another country for a saved campaign: reads the borders of the save into the world, so
    /// that every country that exists there can be chosen.
    pub fn switching(save: Save, shared: &mut Shared) -> Self {
        let path = save.dir.join(saves::WORLD_FILE);
        if let (Ok(bytes), Some(world)) = (std::fs::read(&path), shared.world.as_mut())
            && let Ok(session) = bf_sim::game::Session::load(&bytes, 1, None)
        {
            world.apply_owners(&owners_of(session.world(), world));
            // The save's own figures, not 1925's: a country born in the campaign has people.
            world.live = crate::live::read(session.world(), session.clock().date)
                .map(|f| crate::world::FigureTable::live(&world.countries, &f));
        }
        Self {
            save,
            selected: None,
            switching: true,
            finding: false,
            query: String::new(),
        }
    }

    /// Selects a country as if the player had clicked it (used by tests and screenshots).
    pub fn select(&mut self, country: Option<usize>) {
        self.selected = country;
    }
}

pub fn show(state: &mut State, shared: &mut Shared, ui: &mut Ui, rect: Rect) -> Option<Transition> {
    let mut out = None;
    let i18n = &shared.i18n;
    let Some((map, view, world)) = (match (&shared.map, &mut shared.map_view, &shared.world) {
        (Some(m), Some(v), Some(w)) => Some((m, v, w)),
        _ => None,
    }) else {
        let msg = shared.load_error.clone().unwrap_or_default();
        region(ui, rect.shrink(48.0), |ui| {
            bf_ui_kit::surface::set_night(ui);
            bf_ui_kit::title(ui, &shared.tr("pick-title"));
            bf_ui_kit::error_text(ui, &msg);
            if Button::secondary(&shared.tr("pick-back"))
                .show(ui)
                .clicked()
            {
                out = Some(Transition::Saves);
            }
        });
        return out;
    };

    view.selected_owner = state.selected;
    let names = |c: usize| country_name(i18n, world.countries[c].tag());
    let response = view.show(ui, rect, map, world, &names, MapMode::Interactive);
    if let Some(id) = response.clicked_province {
        state.selected = world.provinces[id as usize - 1].owner;
    }
    if response.clicked_sea {
        state.selected = None;
    }

    // Tooltip with the state and country under the pointer.
    if let (Some(id), Some(pos)) = (
        response.hovered_province,
        ui.input(|i| i.pointer.hover_pos()),
    ) && let Some((state_name, owner)) = world.place_name(&shared.i18n, id)
    {
        let owner = owner
            .map(names)
            .unwrap_or_else(|| shared.i18n.tr("map-unowned"));
        let extra = world.provinces[id as usize - 1].state.and_then(|s| {
            super::lens_panel::tooltip_line(&shared.i18n, world, s, view.lens, world.start.year)
        });
        paint_tip(ui, pos, &state_name, &owner, extra.as_deref());
    }
    let size = super::lens_panel::size(ui.ctx(), view.lens, rect.height() * 0.6);
    let origin = egui::pos2(rect.left() + 12.0, rect.bottom() - 12.0 - size.y);
    super::lens_panel::show(
        ui,
        Rect::from_min_size(origin, size),
        &shared.i18n,
        world,
        view,
        world.start.year,
        None,
    );

    // Back
    let back = Rect::from_min_size(
        rect.min + egui::vec2(space::LG, space::LG + 16.0),
        egui::vec2(240.0, 40.0),
    );
    let buttons = region(ui, back, |ui| {
        ui.horizontal(|ui| {
            if Button::secondary(&format!("←  {}", shared.i18n.tr("pick-back")))
                .show(ui)
                .clicked()
            {
                out = Some(Transition::Saves);
            }
            let label = shared.i18n.tr("pick-find");
            let find = Button::secondary(&label).show(ui);
            let find = find.on_hover_text(crate::keys::tip(
                ui.ctx(),
                &label,
                crate::keys::id::PICK_FIND,
            ));
            if crate::keys::pressed(ui, crate::keys::id::PICK_FIND, &find) {
                state.finding = !state.finding;
                state.query.clear();
            }
        })
        .response
        .rect
    });
    // Title banner, clear of the buttons and of the sidebar: beside the buttons, or under them
    // where the row has no room for it.
    let (title, hint) = if state.switching {
        ("pick-switch-title", "pick-switch-hint")
    } else {
        ("pick-title", "pick-hint")
    };
    let (title, hint) = (shared.i18n.tr(title), shared.i18n.tr(hint));
    let sidebar = if state.selected.is_some() {
        SIDEBAR_W + space::LG
    } else {
        0.0
    };
    let banner = banner_rect(rect, buttons, sidebar, |width| {
        let line = |text: &str, font| {
            let color = egui::Color32::PLACEHOLDER;
            ui.painter().layout(text.to_owned(), font, color, width)
        };
        use bf_ui_kit::theme;
        line(&title, theme::serif_medium(size::HEADING)).size().y
            + 2.0
            + line(&hint, theme::sans(size::SMALL)).size().y
    });
    // The open list of countries hangs from the buttons, where the banner may be.
    if !state.finding || banner.top() < buttons.bottom() {
        bf_ui_kit::paint_overlay(ui, banner);
        ui.interact(
            banner,
            ui.make_persistent_id("banner"),
            Sense::click_and_drag(),
        );
        region(ui, banner.shrink2(BANNER_PAD), |ui| {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = space::XXS;
                bf_ui_kit::heading(ui, &title);
                bf_ui_kit::small(ui, &hint);
            });
        });
    }

    if crate::keys::fired(ui.ctx(), crate::keys::id::PICK_FIND) {
        state.finding = !state.finding;
        state.query.clear();
    }

    // The list of countries, to choose by keyboard: type part of a name or the tag, Enter takes
    // the first; each line has its key tip.
    if state.finding {
        let list = Rect::from_min_size(
            back.left_bottom() + egui::vec2(0.0, space::SM),
            egui::vec2(
                320.0f32.min(rect.width() - 2.0 * space::LG),
                (rect.height() * 0.55).min(480.0),
            ),
        );
        super::frame(ui, list, "pick-countries");
        crate::keys::cover(ui, list);
        let owners: std::collections::BTreeSet<usize> =
            world.provinces.iter().filter_map(|p| p.owner).collect();
        let q = state.query.trim().to_lowercase();
        let mut found: Vec<(usize, String)> = owners
            .iter()
            .map(|&c| (c, names(c)))
            .filter(|(c, name)| {
                q.is_empty()
                    || name.to_lowercase().contains(&q)
                    || world.countries[*c].tag().to_lowercase() == q
            })
            .collect();
        found.sort_by(|a, b| a.1.cmp(&b.1));
        region(ui, list.shrink(space::MD), |ui| {
            ui.spacing_mut().item_spacing.y = space::XS;
            let field = bf_ui_kit::text_field(ui, &mut state.query, ui.available_width());
            if !field.has_focus() && !field.lost_focus() {
                field.request_focus();
            }
            let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if enter && let Some((c, _)) = found.first() {
                state.selected = Some(*c);
                state.finding = false;
            }
            bf_ui_kit::caption(
                ui,
                &shared.i18n.tr_args(
                    "pick-find-count",
                    &[("n", bf_i18n::Arg::Num(found.len() as f64))],
                ),
            );
            egui::ScrollArea::vertical()
                .id_salt("pick-countries")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (k, (c, name)) in found.iter().enumerate() {
                        let row = ui.add(
                            egui::Button::selectable(state.selected == Some(*c), name.as_str())
                                .truncate(),
                        );
                        let typed = crate::keys::item(
                            ui,
                            'Z',
                            format!("pick.country.{}", world.countries[*c].tag()),
                            &(k + 1).to_string(),
                            row.rect,
                        );
                        if row.clicked() || typed {
                            state.selected = Some(*c);
                            state.finding = false;
                        }
                    }
                });
        });
    }

    // Sidebar
    if let Some(country) = state.selected {
        let side = Rect::from_min_max(
            egui::pos2(rect.right() - SIDEBAR_W - space::LG, rect.top() + space::LG),
            egui::pos2(rect.right() - space::LG, rect.bottom() - space::LG),
        );
        bf_ui_kit::paint_overlay(ui, side);
        ui.interact(
            side,
            ui.make_persistent_id("sidebar"),
            Sense::click_and_drag(),
        );
        let body = Rect::from_min_max(
            side.min + egui::vec2(space::XL, space::XL),
            egui::pos2(side.right() - space::XL, side.bottom() - FOOTER_H),
        );
        region(ui, body, |ui| {
            country_panel::head(shared, ui, country);
            ui.add_space(space::XS);
            egui::ScrollArea::vertical()
                .id_salt(("pick-country", country))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Room on the right for the scroll bar.
                    ui.set_max_width(ui.available_width() - space::MD);
                    country_panel::show(shared, ui, country, None);
                });
        });
        bf_ui_kit::paint_rule(ui, side, side.bottom() - FOOTER_H + space::SM);
        let footer = Rect::from_min_max(
            egui::pos2(
                side.left() + space::XL,
                side.bottom() - FOOTER_H + space::LG + space::SM,
            ),
            egui::pos2(side.right() - space::XL, side.bottom() - space::LG),
        );
        region(ui, footer, |ui| {
            let label = if state.switching {
                "pick-switch"
            } else {
                "pick-start"
            };
            let start = Button::primary(&shared.i18n.tr(label))
                .size(ButtonSize::Large)
                .width(f32::INFINITY)
                .show(ui);
            if start.clicked() || crate::keys::single(ui, "pick.start", 'S', start.rect) {
                let tag = shared
                    .world
                    .as_ref()
                    .map(|w| w.countries[country].tag().to_owned());
                state.save.meta.player = tag;
                state.save.meta.last_played = saves::now();
                match saves::write(&state.save) {
                    // A new country for a saved campaign goes back to the campaigns: the game
                    // takes it when the campaign opens.
                    Ok(()) if state.switching => out = Some(Transition::Saves),
                    Ok(()) => {
                        shared.first_tips = !shared.settings.first_tips_done;
                        out = Some(Transition::Game(state.save.clone()));
                    }
                    Err(e) => {
                        let now = ui.input(|i| i.time);
                        let msg = shared.i18n.tr_args(
                            "saves-error-io",
                            &[("error", bf_i18n::Arg::String(e.to_string()))],
                        );
                        shared.toast(msg, now);
                    }
                }
            }
        });
    }

    if crate::keys::fired(ui.ctx(), crate::keys::id::BACK) {
        if state.finding {
            state.finding = false;
        } else if state.selected.is_some() {
            state.selected = None;
        } else {
            out = Some(Transition::Saves);
        }
    }
    out
}

/// Where a tip of this size goes: below the pointer and to its right, or on the other side of it
/// where the screen ends, and whole on the screen either way.
fn tip_rect(screen: Rect, pointer: egui::Pos2, size: egui::Vec2) -> Rect {
    let side = |at: f32, gap: f32, len: f32, lo: f32, hi: f32| {
        let after = at + gap;
        let min = if after + len <= hi {
            after
        } else {
            at - gap - len
        };
        min.min(hi - len).max(lo)
    };
    let x = side(pointer.x, 18.0, size.x, screen.left(), screen.right());
    let y = side(pointer.y, 20.0, size.y, screen.top(), screen.bottom());
    Rect::from_min_size(egui::pos2(x, y), size)
}

/// Small tooltip next to the pointer: the state in bold, its country below, and a line from
/// the current map mode when there is one. An empty `detail` leaves no line.
pub fn paint_tip(ui: &Ui, pointer: egui::Pos2, title: &str, detail: &str, extra: Option<&str>) {
    let painter = ui.ctx().layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::unique("map-tip"),
    ));
    let t = painter.layout_no_wrap(
        title.to_owned(),
        bf_ui_kit::theme::sans_semibold(size::LABEL),
        color::TEXT,
    );
    let d = painter.layout_no_wrap(
        detail.to_owned(),
        bf_ui_kit::theme::sans(size::NOTE),
        color::TEXT_MUTED,
    );
    let e = extra.map(|x| {
        painter.layout_no_wrap(
            x.to_owned(),
            bf_ui_kit::theme::sans_medium(size::NOTE),
            color::ACCENT,
        )
    });
    let e_h = e.as_ref().map_or(0.0, |g| g.size().y + 3.0);
    let d_h = if detail.is_empty() {
        0.0
    } else {
        d.size().y + 2.0
    };
    let e_w = e.as_ref().map_or(0.0, |g| g.size().x);
    let size = egui::vec2(t.size().x.max(d.size().x).max(e_w), t.size().y + d_h + e_h)
        + egui::vec2(20.0, 14.0);
    let r = tip_rect(ui.ctx().content_rect(), pointer, size);
    painter.rect(
        r,
        bf_ui_kit::tokens::radius::MD,
        color::SURFACE_OVERLAY,
        egui::Stroke::new(1.0, color::BORDER_STRONG),
        egui::StrokeKind::Inside,
    );
    let th = t.size().y;
    painter.galley(r.min + egui::vec2(10.0, 7.0), t, color::TEXT);
    painter.galley(r.min + egui::vec2(10.0, 9.0 + th), d, color::TEXT_MUTED);
    if let Some(e) = e {
        painter.galley(r.min + egui::vec2(10.0, 10.0 + th + d_h), e, color::ACCENT);
    }
}

/// The owners of a saved world, read without the rules: the subjects of the scenario stand
/// until a border operation ran.
fn owners_of(
    w: &bf_sim::game::GameWorld,
    client: &crate::world::World,
) -> bf_sim::borders::op::OwnersView {
    let n = client.states.len();
    let mut owners = vec![(u16::MAX, false); n];
    let mut people = vec![0i64; n];
    for r in &w.econ.regions {
        if let Some(i) = usize::from(r.state).checked_sub(1).filter(|&i| i < n) {
            owners[i] = (r.market, r.colony);
            people[i] = r.population();
        }
    }
    let tags: Vec<String> = w.countries.iter().map(|(_, c)| c.tag.clone()).collect();
    let overlords = (0..tags.len())
        .map(|c| match w.borders.subjects.get(c) {
            Some(s) if !w.borders.subjects.is_empty() => s.as_ref().map(|s| s.overlord),
            _ => client
                .countries
                .get(c)
                .and_then(|k| k.overlord)
                .map(|o| o as u16),
        })
        .collect();
    let bonds = (0..tags.len())
        .map(|c| match w.borders.subjects.get(c) {
            Some(s) => s.as_ref().map(|s| s.kind.clone()),
            None => client.countries.get(c).and_then(|k| match &k.def.status {
                bf_sim::scenario::Status::Subject { kind, .. } => Some(kind.clone()),
                bf_sim::scenario::Status::Sovereign => None,
            }),
        })
        .collect();
    bf_sim::borders::op::OwnersView {
        changes: w.borders.changes.len(),
        tags,
        owners,
        overlords,
        bonds,
        people,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_banner_stays_clear_of_the_buttons_and_the_sidebar() {
        let buttons = Rect::from_min_size(egui::pos2(16.0, 32.0), egui::vec2(330.0, 40.0));
        for (w, h) in [(1024.0, 600.0), (1280.0, 720.0), (1920.0, 1080.0)] {
            let screen = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h));
            for sidebar in [0.0, SIDEBAR_W + space::LG] {
                let b = banner_rect(screen, buttons, sidebar, |_| 44.0);
                assert!(!b.intersects(buttons), "{w}: {b:?}");
                assert!(b.right() <= w - sidebar && b.left() >= 0.0, "{w}: {b:?}");
                assert!(b.width() >= BANNER_MIN_W, "{w}: {b:?}");
            }
        }
    }

    #[test]
    fn a_tip_is_whole_on_the_screen_at_every_edge() {
        for (w, h) in [(1280.0, 720.0), (1920.0, 1080.0)] {
            let screen = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h));
            // A monument's, and a trade zone's, which is the tallest.
            for size in [egui::vec2(160.0, 48.0), egui::vec2(430.0, 96.0)] {
                for x in [0.0, 3.0, w * 0.5, w - 3.0, w] {
                    for y in [0.0, 3.0, h * 0.5, h - 3.0, h] {
                        let pointer = egui::pos2(x, y);
                        let r = tip_rect(screen, pointer, size);
                        assert!(screen.contains_rect(r), "{w}: {pointer:?} {r:?}");
                        assert!(!r.contains(pointer), "{w}: {pointer:?} {r:?}");
                    }
                }
                // Where there is room it stays where it was: below, to the right.
                let r = tip_rect(screen, screen.center(), size);
                assert_eq!(r.min, screen.center() + egui::vec2(18.0, 20.0));
            }
        }
    }
}
