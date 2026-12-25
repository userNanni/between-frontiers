//! Screens. Each one draws with `bf_ui_kit` components only and returns a transition.

pub mod agreements;
pub mod budget;
pub mod country_find;
pub mod country_panel;
pub mod crisis;
pub mod defence_folder;
pub mod demand;
pub mod economy;
pub mod embargo;
pub mod fleet;
pub mod folder_offer;
pub mod folders_overview;
pub mod forces;
pub mod fronts;
pub mod game;
pub mod gold;
pub mod gold_decision;
pub mod goods_table;
pub mod gov_ui;
pub mod government;
pub mod history;
pub mod hud_edit;
pub mod influence;
pub mod issuance;
pub mod journal;
pub mod keys_editor;
pub mod keys_sheet;
pub mod laws;
pub mod ledger;
pub mod lens_panel;
pub mod levers;
pub mod liberate;
pub mod map_menu;
pub mod map_pick;
pub mod menu;
pub mod methods;
pub mod migration_law;
pub mod money;
pub mod money_folder;
pub mod monuments;
pub mod mood_chart;
pub mod nuclear;
pub mod outliner;
pub mod pen;
pub mod pick;
pub mod population;
pub mod propaganda;
pub mod relations;
pub mod research;
pub mod research_folder;
pub mod resettle;
pub mod saves;
pub mod scorch;
pub mod sea_lens;
pub mod settings;
pub mod shortcuts_chip;
pub mod state_panel;
pub mod states_table;
pub mod status;
pub mod tariffs;
pub mod tech_unlocks;
pub mod tiles;
pub mod top_bar;
pub mod trade;
pub mod trade_folder;
pub mod treasury_folder;
pub mod treaty_table;
pub mod war;
pub mod war_economy;
pub mod works;
pub mod works_folder;
pub mod works_weights;
pub mod year_chart;

use egui::{Rect, Ui, UiBuilder};

use crate::app::{Shared, Transition};
use crate::map::MapMode;

pub enum Screen {
    Menu,
    Settings(Box<Screen>),
    Saves(saves::State),
    Pick(pick::State),
    Game(Box<game::State>),
}

pub fn show(
    screen: &mut Screen,
    shared: &mut Shared,
    ui: &mut Ui,
    rect: Rect,
) -> Option<Transition> {
    match screen {
        Screen::Menu => menu::show(shared, ui, rect),
        Screen::Settings(back) => {
            // Settings open over whatever was behind them; only the map backdrop is redrawn.
            let backdrop = !matches!(**back, Screen::Game(_));
            if backdrop {
                backdrop_map(shared, ui, rect, 0.0);
            }
            let done = settings::show(shared, ui, rect);
            if done {
                let back = std::mem::replace(&mut **back, Screen::Menu);
                *screen = back;
                if let Some(v) = &mut shared.map_view {
                    v.camera = None;
                }
            }
            None
        }
        Screen::Saves(state) => saves::show(state, shared, ui, rect),
        Screen::Pick(state) => pick::show(state, shared, ui, rect),
        Screen::Game(state) => game::show(state, shared, ui, rect),
    }
}

/// The world map drifting behind menus, darkened toward the left where the menu sits.
pub fn backdrop_map(shared: &mut Shared, ui: &mut Ui, rect: Rect, extra_dim: f32) {
    let i18n = &shared.i18n;
    if let Some((map, view, world)) = match (&shared.map, &mut shared.map_view, &shared.world) {
        (Some(m), Some(v), Some(w)) => Some((m, v, w)),
        _ => None,
    } {
        let names = |c: usize| crate::text::country_name(i18n, world.countries[c].tag());
        view.show(ui, rect, map, world, &names, MapMode::Backdrop);
    }
    // Left-to-right shade so text on the left stays readable over any country colour.
    let mut mesh = egui::Mesh::default();
    let a = bf_ui_kit::tokens::color::backdrop_shade;
    let mid = rect.left() + rect.width() * 0.62;
    for (x0, x1, c0, c1) in [
        (rect.left(), mid, a(0.92), a(0.25 + extra_dim)),
        (mid, rect.right(), a(0.25 + extra_dim), a(0.15 + extra_dim)),
    ] {
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(egui::pos2(x0, rect.top()), c0);
        mesh.colored_vertex(egui::pos2(x1, rect.top()), c1);
        mesh.colored_vertex(egui::pos2(x1, rect.bottom()), c1);
        mesh.colored_vertex(egui::pos2(x0, rect.bottom()), c0);
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    ui.painter().add(mesh);
}

/// A child Ui confined to `rect`.
/// Scrolls the enclosing scroll area by most of a page when the player asks by key
/// (`window.scroll_down`, `window.scroll_up`). Call it inside the scroll area's body.
pub fn scroll_keys(ui: &mut Ui) {
    let page = ui.clip_rect().height() * 0.8;
    if crate::keys::fired(ui.ctx(), crate::keys::id::SCROLL_DOWN) {
        ui.scroll_with_delta(egui::vec2(0.0, -page));
    }
    if crate::keys::fired(ui.ctx(), crate::keys::id::SCROLL_UP) {
        ui.scroll_with_delta(egui::vec2(0.0, page));
    }
}

pub fn region<R>(ui: &mut Ui, rect: Rect, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope_builder(UiBuilder::new().max_rect(rect), add).inner
}

/// Rectangle of `size` centred in `outer`.
pub fn centered(outer: Rect, size: egui::Vec2) -> Rect {
    Rect::from_center_size(
        outer.center(),
        size.min(outer.size() - egui::vec2(32.0, 32.0)),
    )
}

/// Height of a window's title strip, the part it is moved by.
const WINDOW_TITLE_H: f32 = 64.0;
const WINDOW_GRIP: f32 = 18.0;

/// A window the player moves by its title strip: paints its background, blocks the map under
/// it and returns its rectangle. Call [`window_grip`] after the window's content.
pub fn window_frame(
    ui: &mut Ui,
    key: &str,
    default: Rect,
    screen: Rect,
    place: &mut crate::hud::WindowPlace,
    min: egui::Vec2,
) -> (Rect, bool) {
    let rect = place.rect(default, screen, min);
    crate::keys::cover(ui, rect);
    sheet(ui, rect, key);
    let moved = window_hold(ui, key, rect, rect.min, place);
    (rect, moved)
}

/// [`window_frame`] drawn as a paper folder: the tabs go over its card, and the window is moved by
/// the head of its sheet. The map shows, and takes the pointer, beside the tabs.
pub fn window_folder(
    ui: &mut Ui,
    key: &str,
    default: Rect,
    screen: Rect,
    place: &mut crate::hud::WindowPlace,
    min: egui::Vec2,
) -> (Rect, bf_ui_kit::dossier::Folder, bool) {
    let rect = place.rect(default, screen, min);
    crate::keys::cover(ui, rect);
    let folder = bf_ui_kit::dossier::Folder::of(rect);
    folder.paint(ui);
    mark_frame(ui, rect, key);
    let moved = window_hold(ui, key, folder.card, folder.card.min, place);
    (rect, folder, moved)
}

/// Blocks the map under `body`, and moves the window by the title strip at `title`; true when a
/// move just ended.
fn window_hold(
    ui: &mut Ui,
    key: &str,
    body: Rect,
    title: egui::Pos2,
    place: &mut crate::hud::WindowPlace,
) -> bool {
    ui.interact(
        body,
        ui.make_persistent_id((key, "block")),
        egui::Sense::click_and_drag(),
    );
    let title = Rect::from_min_size(title, egui::vec2(body.width(), WINDOW_TITLE_H));
    let moved = ui
        .interact(
            title,
            ui.make_persistent_id((key, "move")),
            egui::Sense::drag(),
        )
        .on_hover_cursor(egui::CursorIcon::Grab);
    if moved.dragged() {
        let d = moved.drag_delta();
        place.offset = [place.offset[0] + d.x, place.offset[1] + d.y];
    }
    moved.drag_stopped()
}

/// The corner a window is resized from; true when a resize just ended.
pub fn window_grip(
    ui: &mut Ui,
    key: &str,
    rect: Rect,
    place: &mut crate::hud::WindowPlace,
    min: egui::Vec2,
) -> bool {
    let ink = bf_ui_kit::ink(ui);
    window_grip_in(ui, key, rect, place, min, ink)
}

/// [`window_grip`] in the colours of the surface at the window's corner.
pub fn window_grip_in(
    ui: &mut Ui,
    key: &str,
    rect: Rect,
    place: &mut crate::hud::WindowPlace,
    min: egui::Vec2,
    ink: &bf_ui_kit::surface::Ink,
) -> bool {
    let grip = Rect::from_min_max(rect.max - egui::Vec2::splat(WINDOW_GRIP), rect.max);
    let r = ui
        .interact(
            grip,
            ui.make_persistent_id((key, "resize")),
            egui::Sense::drag(),
        )
        .on_hover_cursor(egui::CursorIcon::ResizeNwSe);
    let tint = if r.hovered() || r.dragged() {
        ink.accent
    } else {
        ink.border_strong
    };
    for k in [5.0, 10.0] {
        ui.painter().line_segment(
            [
                egui::pos2(rect.right() - 4.0 - k, rect.bottom() - 4.0),
                egui::pos2(rect.right() - 4.0, rect.bottom() - 4.0 - k),
            ],
            egui::Stroke::new(1.2, tint),
        );
    }
    if r.dragged() {
        let size = (rect.size() + r.drag_delta()).max(min);
        place.size = Some([size.x, size.y]);
    }
    r.drag_stopped()
}

/// Paints an overlay panel and names it for accessibility as a window, so that checks (and
/// screen readers) know which elements it holds. `name` is stable, not shown.
pub fn frame(ui: &mut Ui, rect: Rect, name: &str) {
    bf_ui_kit::paint_overlay(ui, rect);
    mark_frame(ui, rect, name);
}

/// [`frame`] of a window: a sheet on its card.
pub fn sheet(ui: &mut Ui, rect: Rect, name: &str) {
    bf_ui_kit::paint_sheet(ui, rect);
    mark_frame(ui, rect, name);
}

/// Names `rect` as a window for accessibility, for frames painted another way. Returns its id, the
/// `accessibility_parent` of what lies in it.
pub fn mark_frame(ui: &mut Ui, rect: Rect, name: &str) -> egui::Id {
    let r = ui.interact(
        rect,
        ui.make_persistent_id(("bf-frame", name)),
        egui::Sense::hover(),
    );
    let name = name.to_owned();
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Window, true, name.clone()));
    r.id
}
