//! Campaigns: load, rename or delete a saved campaign and its restore points, or create one.
//!
//! The list of campaigns on the left, each with a "…" menu (rename, delete, open the folder;
//! other systems add their entries to [`MenuItem`]); on the right, the restore points of the
//! selected campaign, or the form for a new one.

use bf_i18n::Arg;
use bf_ui_kit::theme;
use bf_ui_kit::tokens::{color, control, radius, size, space};
use bf_ui_kit::{Button, ButtonSize, ListRow};
use egui::{Rect, RichText, Ui};

use super::{backdrop_map, region};
use crate::app::{Shared, Transition};
use crate::history_view::StartingRule;
use crate::keys;
use crate::points::{self, Kind, Point};
use crate::saves;
use crate::text::{country_name, date_long};

/// Entries of a campaign's "…" menu, in order. Ids are stable (`saves.menu.<id>`, Fluent
/// `saves-menu-<id>`); "play_other" is reserved for playing the campaign as another country.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItem {
    /// Play the campaign as another country (`docs/borders.pt-BR.md`, "Onde ficam as ações").
    PlayOther,
    Rename,
    Delete,
    OpenFolder,
}

impl MenuItem {
    /// In the menu's order; the destructive one last, apart.
    pub const ALL: [MenuItem; 4] = [
        MenuItem::PlayOther,
        MenuItem::Rename,
        MenuItem::OpenFolder,
        MenuItem::Delete,
    ];

    pub fn id(self) -> &'static str {
        match self {
            MenuItem::PlayOther => "saves.menu.play_other",
            MenuItem::Rename => "saves.menu.rename",
            MenuItem::Delete => "saves.menu.delete",
            MenuItem::OpenFolder => "saves.menu.open_folder",
        }
    }

    fn label(self) -> &'static str {
        match self {
            MenuItem::PlayOther => "saves-menu-play-other",
            MenuItem::Rename => "saves-menu-rename",
            MenuItem::Delete => "saves-menu-delete",
            MenuItem::OpenFolder => "saves-menu-open-folder",
        }
    }

    fn letter(self) -> char {
        match self {
            MenuItem::PlayOther => 'J',
            MenuItem::Rename => 'R',
            MenuItem::Delete => 'X',
            MenuItem::OpenFolder => 'F',
        }
    }
}

pub struct State {
    selected: Option<usize>,
    name: String,
    seed: String,
    error: Option<String>,
    confirm_delete: bool,
    /// The right side shows the new campaign form.
    creating: bool,
    /// The campaign whose "…" menu is open.
    menu: Option<usize>,
    /// The campaign's new name, while it is being renamed.
    renaming: Option<String>,
    /// The points of the selected campaign, and which campaign they belong to.
    points: Vec<Point>,
    points_of: Option<usize>,
    point: Option<usize>,
    /// The point's new name, while it is being renamed.
    renaming_point: Option<String>,
    confirm_point_delete: bool,
    /// Bytes each campaign folder takes, in list order.
    sizes: Vec<u64>,
    /// "Play another country" was picked in a campaign's menu: the country choice opens.
    play_other: Option<Box<saves::Save>>,
    /// Whether this build opens each campaign, in list order.
    readable: Vec<saves::Readable>,
    /// The selected campaign does not read: focus goes to its restore points once.
    focus_points: bool,
    /// The rules a new campaign may open with; `None` when the file does not read (the campaign
    /// then says why on opening).
    rules: Option<Rules>,
}

/// The new campaign's starting rule and the rules in force with each choice.
struct Rules {
    /// The choice: the game's files say the first one.
    historical: bool,
    without: InForce,
    with: InForce,
}

struct InForce {
    start: StartingRule,
    /// Every switch that is on, by its name in `data/rules.ron`.
    on: Vec<&'static str>,
}

impl Rules {
    fn read(shared: &Shared) -> Option<Self> {
        let switches = |h| bf_sim::data::GameData::switches_starting(&shared.paths.data, h).ok();
        let in_force = |h| {
            switches(Some(h)).map(|s| InForce {
                start: StartingRule::of(&s),
                on: s.names_on(),
            })
        };
        Some(Self {
            historical: switches(None)?.historical_pressure,
            without: in_force(false)?,
            with: in_force(true)?,
        })
    }

    fn chosen(&self) -> &InForce {
        if self.historical {
            &self.with
        } else {
            &self.without
        }
    }
}

impl State {
    pub fn new(shared: &Shared) -> Self {
        let mut n = shared.saves.len() + 1;
        let mut name;
        loop {
            name = shared.i18n.tr_args(
                "saves-new-name-default",
                &[("n", Arg::String(n.to_string()))],
            );
            if !saves::name_taken(&shared.paths.saves(), &name) {
                break;
            }
            n += 1;
        }
        Self {
            selected: if shared.saves.is_empty() {
                None
            } else {
                Some(0)
            },
            name,
            seed: random_seed().to_string(),
            error: None,
            confirm_delete: false,
            creating: shared.saves.is_empty(),
            menu: None,
            renaming: None,
            points: Vec::new(),
            points_of: None,
            point: None,
            renaming_point: None,
            confirm_point_delete: false,
            sizes: sizes(shared),
            play_other: None,
            readable: shared.saves.iter().map(saves::readable).collect(),
            focus_points: false,
            rules: Rules::read(shared),
        }
    }

    /// Selects campaign `i` and drops what belonged to the previous one.
    fn select(&mut self, i: Option<usize>) {
        if self.selected != i {
            self.selected = i;
            self.confirm_delete = false;
            self.renaming = None;
            self.points_of = None;
            self.focus_points = i
                .and_then(|i| self.readable.get(i))
                .is_some_and(|r| *r != saves::Readable::Yes);
        }
        self.creating = false;
    }

    fn reload_points(&mut self, shared: &Shared) {
        self.points = self
            .selected
            .and_then(|i| shared.saves.get(i))
            .map(points::list)
            .unwrap_or_default();
        self.points_of = self.selected;
        self.point = (!self.points.is_empty()).then_some(0);
        self.renaming_point = None;
        self.confirm_point_delete = false;
    }
}

/// This build opens campaign `i`'s current state.
fn opens(state: &State, i: usize) -> bool {
    state
        .readable
        .get(i)
        .is_none_or(|r| *r == saves::Readable::Yes)
}

/// Why the campaign does not open in this build.
fn unreadable(shared: &Shared, r: &saves::Readable) -> Option<String> {
    match r {
        saves::Readable::Yes => None,
        saves::Readable::Newer {
            written_by,
            found,
            supported,
        } => Some(shared.i18n.tr_args(
            "saves-newer",
            &[
                ("by", Arg::String(written_by.clone())),
                ("found", Arg::Num(f64::from(*found))),
                ("supported", Arg::Num(f64::from(*supported))),
                ("this", Arg::Str(saves::GAME_VERSION)),
            ],
        )),
        saves::Readable::Damaged(cause) => Some(
            shared
                .i18n
                .tr_args("saves-damaged", &[("error", Arg::String(shared.tr(cause)))]),
        ),
    }
}

fn sizes(shared: &Shared) -> Vec<u64> {
    shared
        .saves
        .iter()
        .map(|s| points::folder_bytes(&s.dir))
        .collect()
}

fn random_seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1925);
    // SplitMix64 finaliser, so consecutive clicks give unrelated seeds.
    let mut z = nanos.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) % 1_000_000_000
}

fn io_error(shared: &Shared, e: impl ToString) -> String {
    shared
        .i18n
        .tr_args("saves-error-io", &[("error", Arg::String(e.to_string()))])
}

/// When a point was written, on the player's clock.
fn written(shared: &Shared, secs: u64) -> String {
    let (day, h, m) = saves::local_time(secs);
    format!("{} {h:02}:{m:02}", date_long(&shared.i18n, day))
}

pub fn show(state: &mut State, shared: &mut Shared, ui: &mut Ui, rect: Rect) -> Option<Transition> {
    backdrop_map(shared, ui, rect, 0.35);
    let mut out = None;
    let width = 1160.0f32.min(rect.width() - 64.0);
    let outer = Rect::from_center_size(
        rect.center(),
        egui::vec2(width, (rect.height() - 64.0).min(760.0)),
    );
    let left_w = width * 0.5;
    if state.points_of != state.selected {
        state.reload_points(shared);
    }

    // Header
    let header = Rect::from_min_size(outer.min, egui::vec2(width, 80.0));
    region(ui, header, |ui| {
        bf_ui_kit::surface::set_night(ui);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = space::XS;
                bf_ui_kit::title(ui, &shared.tr("saves-title"));
                bf_ui_kit::muted(ui, &shared.tr("saves-subtitle"));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                if Button::secondary(&format!("←  {}", shared.tr("menu-back")))
                    .size(ButtonSize::Medium)
                    .show(ui)
                    .clicked()
                {
                    out = Some(Transition::Menu);
                }
                let new = Button::primary(&shared.tr("saves-new-title"))
                    .size(ButtonSize::Medium)
                    .show(ui);
                if new.clicked() || keys::single(ui, "saves.new", 'N', new.rect) {
                    state.creating = true;
                    state.menu = None;
                }
            });
        });
    });

    let body_top = header.bottom() + space::LG;
    let list_rect = Rect::from_min_max(
        egui::pos2(outer.left(), body_top),
        egui::pos2(outer.left() + left_w, outer.bottom()),
    );
    let side_rect = Rect::from_min_max(
        egui::pos2(list_rect.right() + space::XL, body_top),
        egui::pos2(outer.right(), outer.bottom()),
    );

    super::mark_frame(ui, list_rect, "campaigns");
    region(ui, list_rect, |ui| {
        bf_ui_kit::overlay(ui, |ui| {
            ui.set_width(left_w - space::XL * 2.0);
            ui.set_min_height(list_rect.height() - space::XL * 2.0);
            if shared.saves.is_empty() {
                ui.add_space(space::HUGE);
                ui.vertical_centered(|ui| {
                    bf_ui_kit::heading(ui, &shared.tr("saves-empty"));
                    bf_ui_kit::muted(ui, &shared.tr("saves-empty-hint"));
                });
                return;
            }
            campaigns(state, shared, ui, list_rect, &mut out);
        });
    });

    super::mark_frame(ui, side_rect, "campaign-side");
    region(ui, side_rect, |ui| {
        bf_ui_kit::overlay(ui, |ui| {
            let inner = side_rect.width() - space::XL * 2.0;
            ui.set_width(inner);
            ui.set_min_height(side_rect.height() - space::XL * 2.0);
            let selected = state.selected.and_then(|i| shared.saves.get(i)).cloned();
            match selected {
                Some(save) if !state.creating => {
                    points_panel(state, shared, ui, side_rect, save, &mut out)
                }
                // The rules come after the buttons, and may not fit a low window.
                _ => {
                    egui::ScrollArea::vertical()
                        .id_salt("new-campaign")
                        .max_height(ui.available_height())
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            new_form(state, shared, ui, inner, &mut out);
                            if let Some(rules) = &state.rules {
                                other_rules(shared, ui, rules.chosen());
                            }
                        });
                }
            }
        });
    });

    // The open "…" menu, over the rest.
    if let Some(i) = state.menu {
        campaign_menu(state, shared, ui, rect, i);
        if let Some(save) = state.play_other.take() {
            out = Some(Transition::SwitchCountry(*save));
        }
    }

    if keys::fired(ui.ctx(), keys::id::BACK) {
        if state.menu.is_some() || state.renaming.is_some() || state.renaming_point.is_some() {
            state.menu = None;
            state.renaming = None;
            state.renaming_point = None;
        } else {
            out = Some(Transition::Menu);
        }
    }
    out
}

/// Where each campaign's "…" button sits, for the menu to open under it.
fn menu_button_id(i: usize) -> egui::Id {
    egui::Id::unique(("saves-menu-button", i))
}

fn campaigns(
    state: &mut State,
    shared: &mut Shared,
    ui: &mut Ui,
    list_rect: Rect,
    out: &mut Option<Transition>,
) {
    // The list's head: its title, and the main action on the selected campaign, where the
    // campaign menu (opening down from a card) never covers it.
    let selected = state.selected.and_then(|i| shared.saves.get(i)).cloned();
    ui.horizontal(|ui| {
        let load_w = 150.0f32.min(ui.available_width() * 0.4);
        ui.allocate_ui_with_layout(
            egui::vec2(
                ui.available_width() - load_w - space::SM,
                control::HEIGHT_MD,
            ),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(shared.tr("saves-list-title"))
                            .font(theme::serif_medium(size::HEADING))
                            .color(color::TEXT),
                    )
                    .truncate(),
                );
            },
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let reads = state.selected.is_none_or(|i| opens(state, i));
            // A campaign that does not read: the main action goes back to its selected restore
            // point, when it has one.
            let to_point = !reads && state.point.is_some() && !state.creating;
            let label = if to_point {
                "points-load"
            } else {
                "saves-load"
            };
            let can = selected.is_some() && (reads || to_point);
            let load = Button::primary(&shared.tr(label)).enabled(can).show(ui);
            if can
                && (load.clicked() || keys::single(ui, "saves.load", 'L', load.rect))
                && let Some(mut s) = selected.clone()
            {
                *out = if to_point {
                    go_back(state, shared, &mut s)
                } else {
                    Some(open(s))
                };
            }
        });
    });
    ui.add_space(space::SM);
    // Room below the list only while it holds something: renaming, confirming, an error.
    let below = if state.renaming.is_some() || state.confirm_delete || state.error.is_some() {
        56.0
    } else {
        0.0
    };
    let list_h = (list_rect.bottom() - ui.cursor().top() - space::XL - below).max(CARD_H);
    let warn = u64::from(shared.settings.warn_mb) * 1_000_000;
    egui::ScrollArea::vertical()
        .id_salt("campaigns")
        .max_height(list_h)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = space::SM;
            for (i, save) in shared.saves.iter().enumerate() {
                let picked = card(state, shared, ui, i, save, warn);
                if picked.menu {
                    state.select(Some(i));
                    state.menu = if state.menu == Some(i) { None } else { Some(i) };
                } else if picked.select {
                    state.select(Some(i));
                    state.menu = None;
                }
                if picked.open && opens(state, i) {
                    *out = Some(open(save.clone()));
                }
            }
        });
    ui.add_space(space::MD);
    ui.horizontal(|ui| {
        let selected = state.selected.and_then(|i| shared.saves.get(i)).cloned();
        if let (Some(name), Some(save)) = (&mut state.renaming, &selected) {
            let field = bf_ui_kit::text_field(ui, name, ui.available_width() - 200.0);
            if !field.has_focus() && !field.lost_focus() {
                field.request_focus();
            }
            let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let ok = Button::primary(&shared.tr("saves-rename-ok")).show(ui);
            if ok.clicked() || enter {
                let name = name.trim().to_owned();
                let taken = !name.eq_ignore_ascii_case(&save.meta.name)
                    && saves::name_taken(&shared.paths.saves(), &name);
                if name.is_empty() || taken {
                    state.error = Some(shared.tr(if taken {
                        "saves-new-name-taken"
                    } else {
                        "saves-new-name-empty"
                    }));
                } else {
                    let mut save = save.clone();
                    if let Err(e) = saves::rename(&mut save, &name) {
                        state.error = Some(io_error(shared, e));
                    }
                    state.renaming = None;
                    shared.refresh_saves();
                    state.selected = shared.saves.iter().position(|s| s.dir == save.dir);
                }
            }
            if Button::ghost(&shared.tr("saves-cancel")).show(ui).clicked() {
                state.renaming = None;
            }
            return;
        }
        if state.confirm_delete
            && let Some(s) = &selected
        {
            bf_ui_kit::small(
                ui,
                &shared.i18n.tr_args(
                    "saves-delete-confirm",
                    &[("name", Arg::String(s.meta.name.clone()))],
                ),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let yes = Button::danger(&shared.tr("saves-delete-yes")).show(ui);
                if yes.clicked() || keys::single(ui, "saves.delete_yes", 'Y', yes.rect) {
                    if let Err(e) = saves::delete(s) {
                        state.error = Some(io_error(shared, e));
                    }
                    shared.refresh_saves();
                    state.sizes = sizes(shared);
                    state.readable = shared.saves.iter().map(saves::readable).collect();
                    state.selected = (!shared.saves.is_empty()).then_some(0);
                    state.points_of = None;
                    state.confirm_delete = false;
                    state.creating = shared.saves.is_empty();
                }
                if Button::ghost(&shared.tr("saves-delete-no"))
                    .show(ui)
                    .clicked()
                {
                    state.confirm_delete = false;
                }
            });
        }
    });
    if let Some(e) = &state.error {
        bf_ui_kit::error_text(ui, e);
    }
}

/// Height of a campaign's card.
const CARD_H: f32 = 72.0;

/// What a click on a card asked for.
#[derive(Default)]
struct Picked {
    select: bool,
    open: bool,
    menu: bool,
}

/// A label confined to `rect`, cut with an ellipsis when it does not fit (the whole text then
/// shows on hover and to screen readers).
fn text_in(ui: &mut Ui, rect: Rect, text: RichText, right: bool) -> egui::Response {
    let layout = if right {
        egui::Layout::right_to_left(egui::Align::Center)
    } else {
        egui::Layout::left_to_right(egui::Align::Center)
    };
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(layout), |ui| {
        ui.add(egui::Label::new(text).truncate())
    })
    .inner
}

/// "fev. 1925": the game's month, short.
fn month_year(shared: &Shared, d: laplace_schelling::calendar::Date) -> String {
    shared.i18n.tr_args(
        "date-month-year",
        &[
            (
                "month",
                Arg::String(shared.tr(&format!("month-short-{}", d.month))),
            ),
            ("year", Arg::String(d.year.to_string())),
        ],
    )
}

/// When a campaign was last played, short: "hoje, 11:40", "ontem" or "17 nov. 2026".
fn played_short(shared: &Shared, secs: u64) -> String {
    let (day, h, m) = saves::local_time(secs);
    let (today, _, _) = saves::local_time(saves::now());
    let (yesterday, _, _) = saves::local_time(saves::now().saturating_sub(86_400));
    if day == today {
        shared.i18n.tr_args(
            "saves-played-today",
            &[("time", Arg::String(format!("{h:02}:{m:02}")))],
        )
    } else if day == yesterday {
        shared.tr("saves-played-yesterday")
    } else {
        short_date(shared, day)
    }
}

fn short_date(shared: &Shared, d: laplace_schelling::calendar::Date) -> String {
    shared.i18n.tr_args(
        "date-short",
        &[
            ("day", Arg::String(d.day.to_string())),
            (
                "month",
                Arg::String(shared.tr(&format!("month-short-{}", d.month))),
            ),
            ("year", Arg::String(d.year.to_string())),
        ],
    )
}

/// Width of the card's right column: its longest possible text in this language (any short
/// date, "today, 23:59", "yesterday", a folder of four-digit MB).
fn right_column(ui: &Ui, shared: &Shared) -> f32 {
    let font = theme::sans(size::SMALL);
    let width = |t: String| {
        ui.painter()
            .layout_no_wrap(t, font.clone(), color::TEXT)
            .size()
            .x
    };
    let mut texts: Vec<String> = (1..=12)
        .map(|m| short_date(shared, laplace_schelling::calendar::Date::new(2026, m, 28)))
        .collect();
    texts.push(shared.i18n.tr_args(
        "saves-played-today",
        &[("time", Arg::String("23:59".into()))],
    ));
    texts.push(shared.tr("saves-played-yesterday"));
    texts.push(format!(
        "{} MB",
        super::game::mb(&shared.i18n, 9_999_900_000)
    ));
    texts.into_iter().map(width).fold(0.0, f32::max) + 2.0
}

/// One campaign: flag, name, country and date on the left; when it was played and how much it
/// takes on the right; and its options button inside the card's right edge.
fn card(
    state: &State,
    shared: &Shared,
    ui: &mut Ui,
    i: usize,
    save: &saves::Save,
    warn: u64,
) -> Picked {
    let selected = state.selected == Some(i);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), CARD_H),
        egui::Sense::click(),
    );
    let name = save.meta.name.clone();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
    let fill = if selected {
        color::ACCENT_SOFT
    } else if response.hovered() {
        color::SURFACE_HOVER
    } else {
        color::SURFACE_RAISED
    };
    let stroke = if selected {
        egui::Stroke::new(1.0, color::ACCENT.gamma_multiply(0.7))
    } else if response.has_focus() {
        egui::Stroke::new(1.0, color::ACCENT)
    } else {
        egui::Stroke::new(1.0, color::BORDER)
    };
    ui.painter()
        .rect(rect, radius::MD, fill, stroke, egui::StrokeKind::Inside);
    let inner = rect.shrink2(egui::vec2(space::MD, space::SM));

    // The options button, centred on the card's right edge, inside it.
    let side = control::HEIGHT_MD;
    let button = Rect::from_center_size(
        egui::pos2(inner.right() - side / 2.0, rect.center().y),
        egui::Vec2::splat(side),
    );
    // The flag, or the game's stand-in: the country's colour with its tag.
    let mark = Rect::from_min_size(
        egui::pos2(inner.left(), rect.center().y - 10.0),
        egui::vec2(30.0, 20.0),
    );
    let country = save.meta.player.as_ref().and_then(|tag| {
        shared
            .world
            .as_ref()
            .and_then(|w| w.countries.iter().find(|c| c.tag() == tag))
    });
    match (country, &save.meta.player) {
        (Some(c), _) => crate::flags::paint_flag(ui, mark, &shared.flags, c, color::BORDER_STRONG),
        (None, tag) => {
            ui.painter()
                .rect_filled(mark, radius::SM, color::SURFACE_SUNKEN);
            if let Some(tag) = tag {
                ui.painter().text(
                    mark.center(),
                    egui::Align2::CENTER_CENTER,
                    tag,
                    theme::serif(size::CODE),
                    color::TEXT_MUTED,
                );
            }
        }
    }
    // The right column, as wide as its longest possible text in this language: a date is never
    // cut.
    let right_w = right_column(ui, shared).min(inner.width() * 0.45);
    let right = Rect::from_min_max(
        egui::pos2(button.left() - space::MD - right_w, inner.top()),
        egui::pos2(button.left() - space::MD, inner.bottom()),
    );
    let left = Rect::from_min_max(
        egui::pos2(mark.right() + space::MD, inner.top()),
        egui::pos2(right.left() - space::MD, inner.bottom()),
    );
    let half = |r: Rect, top: bool| {
        let mid = r.center().y;
        if top {
            Rect::from_min_max(egui::pos2(r.left(), mid - 22.0), egui::pos2(r.right(), mid))
        } else {
            Rect::from_min_max(
                egui::pos2(r.left(), mid + 1.0),
                egui::pos2(r.right(), mid + 21.0),
            )
        }
    };
    // The game's date first, short, so that only the country's name is ever cut.
    let subtitle = match &save.meta.player {
        Some(tag) => format!(
            "{} · {}",
            month_year(shared, save.meta.date),
            country_name(&shared.i18n, tag)
        ),
        None => shared.tr("saves-country-pending"),
    };
    text_in(
        ui,
        half(left, true),
        RichText::new(&save.meta.name)
            .font(theme::sans_semibold(size::BODY))
            .color(color::TEXT),
        false,
    );
    // A campaign this build cannot open says so in place of its date; why, on hover and
    // beside, over its restore points.
    match state.readable.get(i).and_then(|r| unreadable(shared, r)) {
        Some(why) => {
            text_in(
                ui,
                half(left, false),
                RichText::new(shared.tr(match state.readable.get(i) {
                    Some(saves::Readable::Damaged(_)) => "saves-damaged-short",
                    _ => "saves-unreadable-short",
                }))
                .font(theme::sans(size::SMALL))
                .color(color::DANGER),
                false,
            )
            .on_hover_text(why);
        }
        None => {
            text_in(
                ui,
                half(left, false),
                RichText::new(subtitle)
                    .font(theme::sans(size::SMALL))
                    .color(color::TEXT_MUTED),
                false,
            );
        }
    }
    let (day, h, m) = saves::local_time(save.meta.last_played);
    let full = shared.i18n.tr_args(
        "saves-last-played-full",
        &[
            ("date", Arg::String(date_long(&shared.i18n, day))),
            ("time", Arg::String(format!("{h:02}:{m:02}"))),
        ],
    );
    text_in(
        ui,
        half(right, true),
        RichText::new(played_short(shared, save.meta.last_played))
            .font(theme::sans(size::SMALL))
            .color(color::TEXT_FAINT),
        true,
    )
    .on_hover_text(full);
    let size_bytes = state.sizes.get(i).copied().unwrap_or(0);
    let large = size_bytes > warn;
    let size_tip = if large {
        shared.i18n.tr_args(
            "saves-size-large",
            &[("limit", Arg::String(shared.settings.warn_mb.to_string()))],
        )
    } else {
        shared.tr("saves-size")
    };
    text_in(
        ui,
        half(right, false),
        RichText::new(format!("{} MB", super::game::mb(&shared.i18n, size_bytes)))
            .font(theme::sans(size::SMALL))
            .color(if large {
                color::DANGER
            } else {
                color::TEXT_FAINT
            }),
        true,
    )
    .on_hover_text(size_tip);

    let typed = keys::item(
        ui,
        'Z',
        format!("saves.campaign.{}", i + 1),
        &(i + 1).to_string(),
        rect,
    );
    let mut out = Picked::default();
    // The options button: a real icon button, with its key on the selected card.
    let tip = shared.tr("saves-menu");
    let menu = ui
        .scope_builder(egui::UiBuilder::new().max_rect(button), |ui| {
            bf_ui_kit::icon_button(
                ui,
                bf_ui_kit::Icon::More,
                side,
                &keys::tip(ui.ctx(), &tip, keys::id::CAMPAIGN_MENU),
                state.menu == Some(i),
            )
        })
        .inner;
    ui.ctx()
        .data_mut(|d| d.insert_temp(menu_button_id(i), menu.rect));
    out.menu = if selected {
        keys::pressed(ui, keys::id::CAMPAIGN_MENU, &menu)
    } else {
        menu.clicked()
    };
    out.select = !out.menu && (response.clicked() || typed);
    out.open = !out.menu && response.double_clicked();
    out
}

/// One entry of the campaign menu: its label on the left, its key on the right.
fn menu_entry(ui: &mut Ui, label: &str, letter: char, danger: bool, id: &str) -> bool {
    let w = ui.available_width();
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(w, control::HEIGHT_MD), egui::Sense::click());
    let text = label.to_owned();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &text));
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(
            rect,
            radius::SM,
            if danger {
                color::DANGER_SOFT
            } else {
                color::SURFACE_HOVER
            },
        );
    }
    let inner = rect.shrink2(egui::vec2(space::MD, 0.0));
    let key_w = 22.0;
    let key = Rect::from_center_size(
        egui::pos2(inner.right() - key_w / 2.0, rect.center().y),
        egui::vec2(key_w, 20.0),
    );
    ui.painter().rect(
        key,
        radius::SM,
        color::SURFACE_SUNKEN,
        egui::Stroke::new(1.0, color::BORDER),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        key.center(),
        egui::Align2::CENTER_CENTER,
        letter,
        theme::sans_medium(size::CAPTION),
        color::TEXT_MUTED,
    );
    text_in(
        ui,
        Rect::from_min_max(
            inner.min,
            egui::pos2(key.left() - space::SM, inner.bottom()),
        ),
        RichText::new(label)
            .font(theme::sans_medium(size::BODY))
            .color(if danger { color::DANGER } else { color::TEXT }),
        false,
    );
    let typed = keys::single(ui, id, letter, rect);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
        || typed
}

/// The menu of campaign `i`: anchored to its button, right edges aligned, opening down, or up
/// when there is no room below; always inside the window.
fn campaign_menu(state: &mut State, shared: &mut Shared, ui: &mut Ui, screen: Rect, i: usize) {
    let Some(save) = shared.saves.get(i).cloned() else {
        state.menu = None;
        return;
    };
    let anchor = ui
        .ctx()
        .data(|d| d.get_temp::<Rect>(menu_button_id(i)))
        .unwrap_or(Rect::from_center_size(screen.center(), egui::Vec2::ZERO));
    let items: Vec<MenuItem> = MenuItem::ALL
        .into_iter()
        // A campaign whose country is not chosen yet has no other country to switch to.
        .filter(|item| *item != MenuItem::PlayOther || save.meta.player.is_some())
        .collect();
    let w = 280.0f32.min(screen.width() - space::LG * 2.0);
    let rule = space::MD;
    let h = items.len() as f32 * (control::HEIGHT_MD + 2.0) + rule + space::SM * 2.0;
    let room = screen.shrink(space::SM);
    let below = Rect::from_min_size(
        egui::pos2(anchor.right() - w, anchor.bottom() + space::XS),
        egui::vec2(w, h),
    );
    let mut r = if below.bottom() <= room.bottom() {
        below
    } else {
        below.translate(egui::vec2(0.0, anchor.top() - space::XS - below.bottom()))
    };
    // Kept inside the window, whatever the anchor.
    r = r.translate(egui::vec2(
        (room.left() - r.left()).max(0.0) - (r.right() - room.right()).max(0.0),
        (room.top() - r.top()).max(0.0) - (r.bottom() - room.bottom()).max(0.0),
    ));
    // A click outside closes it.
    let outside = ui.interact(
        screen,
        ui.make_persistent_id("saves-menu-outside"),
        egui::Sense::click(),
    );
    keys::cover(ui, screen);
    super::frame(ui, r, "campaign-menu");
    let mut close = outside.clicked();
    region(ui, r.shrink(space::SM), |ui| {
        ui.spacing_mut().item_spacing.y = space::XXS;
        for item in items {
            let danger = item == MenuItem::Delete;
            if danger {
                // The destructive action apart, below a rule.
                let (line, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), rule),
                    egui::Sense::hover(),
                );
                ui.painter().hline(
                    line.x_range(),
                    line.center().y,
                    egui::Stroke::new(1.0, color::BORDER),
                );
            }
            if menu_entry(
                ui,
                &shared.tr(item.label()),
                item.letter(),
                danger,
                item.id(),
            ) {
                close = true;
                match item {
                    MenuItem::PlayOther => state.play_other = Some(Box::new(save.clone())),
                    MenuItem::Rename => state.renaming = Some(save.meta.name.clone()),
                    MenuItem::Delete => state.confirm_delete = true,
                    MenuItem::OpenFolder => {
                        if let Err(e) = super::keys_editor::open_folder(&save.dir) {
                            state.error = Some(io_error(shared, e));
                        }
                    }
                }
            }
        }
    });
    if close {
        state.menu = None;
    }
}

fn kind_label(shared: &Shared, p: &Point) -> String {
    match p.kind {
        Kind::Auto => shared.tr("points-kind-auto"),
        Kind::Before(r) => shared.tr(r.key()),
        Kind::Quick => shared.tr("points-kind-quick"),
        Kind::Manual => shared.tr("points-kind-manual"),
    }
}

/// The restore points of the selected campaign.
fn points_panel(
    state: &mut State,
    shared: &mut Shared,
    ui: &mut Ui,
    side: Rect,
    mut save: saves::Save,
    out: &mut Option<Transition>,
) {
    ui.spacing_mut().item_spacing.y = space::SM;
    bf_ui_kit::heading(ui, &shared.tr("points-title"));
    let bytes = state
        .selected
        .and_then(|i| state.sizes.get(i))
        .copied()
        .unwrap_or(0);
    let manual = state.points.iter().filter(|p| !p.kind.automatic()).count();
    let summary = shared.i18n.tr_args(
        "points-summary",
        &[
            ("name", Arg::String(save.meta.name.clone())),
            ("count", Arg::Num(state.points.len() as f64)),
            ("manual", Arg::Num(manual as f64)),
            ("size", Arg::String(super::game::mb(&shared.i18n, bytes))),
        ],
    );
    bf_ui_kit::muted(ui, &summary);
    // H8: the rule the campaign started with, for good.
    bf_ui_kit::stat_row(
        ui,
        &shared.tr("history-rule"),
        &shared.tr(match save.meta.historical_pressure {
            Some(true) => "history-rule-value-on",
            Some(false) => "history-rule-value-off",
            None => "saves-rule-files",
        }),
    );
    if let Some(why) = state
        .selected
        .and_then(|i| state.readable.get(i))
        .and_then(|r| unreadable(shared, r))
    {
        bf_ui_kit::error_text(ui, &why);
    }
    if bytes > u64::from(shared.settings.warn_mb) * 1_000_000 {
        bf_ui_kit::error_text(
            ui,
            &shared.i18n.tr_args(
                "points-folder-large",
                &[
                    ("size", Arg::String(super::game::mb(&shared.i18n, bytes))),
                    ("limit", Arg::String(shared.settings.warn_mb.to_string())),
                ],
            ),
        );
    }
    if state.points.is_empty() {
        ui.add_space(space::LG);
        bf_ui_kit::muted(ui, &shared.tr("points-empty"));
        return;
    }
    let list_h = (side.bottom() - ui.cursor().top() - space::XL - 64.0).max(80.0);
    let mut open_now = false;
    egui::ScrollArea::vertical()
        .id_salt("points")
        .max_height(list_h)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = space::SM;
            for (k, p) in state.points.iter().enumerate() {
                let kind = kind_label(shared, p);
                let title = p.name.clone().unwrap_or_else(|| kind.clone());
                let subtitle = if p.name.is_some() {
                    format!("{} · {kind}", date_long(&shared.i18n, p.date))
                } else {
                    date_long(&shared.i18n, p.date)
                };
                let trailing = written(shared, p.written);
                let mark = match p.kind {
                    Kind::Manual => color::ACCENT,
                    Kind::Quick => color::POSITIVE,
                    Kind::Before(_) => color::DANGER,
                    Kind::Auto => color::BORDER_STRONG,
                };
                let row = ListRow {
                    image: None,
                    title: &title,
                    subtitle: &subtitle,
                    trailing: &trailing,
                    mark: Some(mark),
                    selected: state.point == Some(k),
                }
                .show(ui);
                let typed = keys::item(
                    ui,
                    'W',
                    format!("saves.point.{}", p.id),
                    &(k + 1).to_string(),
                    row.rect,
                );
                if row.clicked() || typed {
                    state.point = Some(k);
                    state.confirm_point_delete = false;
                    state.renaming_point = None;
                }
                if row.double_clicked() {
                    state.point = Some(k);
                    open_now = true;
                }
            }
        });
    if open_now {
        *out = go_back(state, shared, &mut save);
        return;
    }
    ui.add_space(space::MD);
    let Some(p) = state.point.and_then(|k| state.points.get(k)).cloned() else {
        return;
    };
    ui.horizontal(|ui| {
        if let Some(name) = &mut state.renaming_point {
            let field = bf_ui_kit::text_field(ui, name, ui.available_width() - 200.0);
            if !field.has_focus() && !field.lost_focus() {
                field.request_focus();
            }
            let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if Button::primary(&shared.tr("saves-rename-ok"))
                .show(ui)
                .clicked()
                || enter
            {
                if let Err(e) = points::rename(&save, &p.id, name) {
                    state.error = Some(io_error(shared, e));
                }
                state.points_of = None;
            }
            if Button::ghost(&shared.tr("saves-cancel")).show(ui).clicked() {
                state.renaming_point = None;
            }
            return;
        }
        if state.confirm_point_delete {
            bf_ui_kit::small(ui, &shared.tr("points-delete-confirm"));
            let yes = Button::danger(&shared.tr("points-delete-yes")).show(ui);
            if yes.clicked() || keys::single(ui, "saves.point_delete_yes", 'Y', yes.rect) {
                if let Err(e) = points::delete(&save, &p.id) {
                    state.error = Some(io_error(shared, e));
                }
                state.points_of = None;
                state.sizes = sizes(shared);
            }
            if Button::ghost(&shared.tr("saves-delete-no"))
                .show(ui)
                .clicked()
            {
                state.confirm_point_delete = false;
            }
            return;
        }
        let back = Button::primary(&shared.tr("points-load")).show(ui);
        // A campaign that does not read: the keyboard starts on its restore points.
        if state.focus_points {
            back.request_focus();
            state.focus_points = false;
        }
        if back.clicked() || keys::single(ui, "saves.point_load", 'V', back.rect) {
            *out = go_back(state, shared, &mut save);
        }
        let rename = Button::secondary(&shared.tr("points-rename")).show(ui);
        if rename.clicked() || keys::single(ui, "saves.point_rename", 'E', rename.rect) {
            state.renaming_point = Some(p.name.clone().unwrap_or_default());
        }
        let delete = Button::ghost(&shared.tr("points-delete")).show(ui);
        if delete.clicked() || keys::single(ui, "saves.point_delete", 'D', delete.rect) {
            state.confirm_point_delete = true;
        }
    });
}

/// Makes the selected point the campaign's state and opens it.
fn go_back(state: &mut State, shared: &mut Shared, save: &mut saves::Save) -> Option<Transition> {
    let p = state.point.and_then(|k| state.points.get(k))?;
    match points::restore(save, &p.id) {
        Ok(()) => Some(open(save.clone())),
        Err(e) => {
            state.error = Some(io_error(shared, e));
            None
        }
    }
}

fn new_form(
    state: &mut State,
    shared: &mut Shared,
    ui: &mut Ui,
    inner: f32,
    out: &mut Option<Transition>,
) {
    ui.spacing_mut().item_spacing.y = space::LG;
    bf_ui_kit::heading(ui, &shared.tr("saves-new-title"));
    bf_ui_kit::field(ui, &shared.tr("saves-new-name"), None, |ui| {
        bf_ui_kit::text_field(ui, &mut state.name, inner)
    });
    bf_ui_kit::field(ui, &shared.tr("saves-new-start"), None, |ui| {
        bf_ui_kit::body(ui, &shared.tr("saves-new-start-value"))
    });
    let hint = shared.tr("saves-new-seed-hint");
    bf_ui_kit::field(ui, &shared.tr("saves-new-seed"), Some(&hint), |ui| {
        let r = bf_ui_kit::text_field(ui, &mut state.seed, inner);
        state.seed.retain(|c| c.is_ascii_digit());
        state.seed.truncate(19);
        r
    });
    if let Some(rules) = &mut state.rules {
        starting_rule(shared, ui, rules);
    }
    if let Some(e) = &state.error {
        bf_ui_kit::error_text(ui, e);
    }
    bf_ui_kit::gap(ui, space::SM);
    let create = Button::primary(&shared.tr("saves-new-create"))
        .size(ButtonSize::Large)
        .width(f32::INFINITY)
        .show(ui);
    if create.clicked() || keys::single(ui, "saves.create", 'C', create.rect) {
        let name = state.name.trim().to_owned();
        let dir = shared.paths.saves();
        if name.is_empty() {
            state.error = Some(shared.tr("saves-new-name-empty"));
        } else if saves::name_taken(&dir, &name) {
            state.error = Some(shared.tr("saves-new-name-taken"));
        } else {
            let rule = state.rules.as_ref().map(|r| r.historical);
            let seed = state.seed.parse().unwrap_or_else(|_| random_seed());
            let start = shared
                .world
                .as_ref()
                .map(|w| w.start)
                .unwrap_or(laplace_schelling::calendar::Date::new(1925, 1, 1));
            match saves::create_with(&dir, &name, seed, start, rule) {
                Ok(save) => *out = Some(Transition::Pick(save)),
                Err(e) => state.error = Some(io_error(shared, e)),
            }
        }
    }
    if !shared.saves.is_empty()
        && Button::ghost(&shared.tr("saves-new-cancel"))
            .width(f32::INFINITY)
            .show(ui)
            .clicked()
    {
        state.creating = false;
        state.error = None;
    }
}

/// The choice of the starting rule, for the whole campaign, with what the chosen one promises
/// and, without it, the parts of it the game's files keep on.
fn starting_rule(shared: &Shared, ui: &mut Ui, r: &mut Rules) {
    bf_ui_kit::field(ui, &shared.tr("history-rule"), None, |ui| {
        let options = [
            (true, shared.tr("saves-new-rule-choice-on")),
            (false, shared.tr("saves-new-rule-choice-off")),
        ];
        let tips = [
            keys::Tip::Item('H', "saves.rule.on".into(), "1"),
            keys::Tip::Item('H', "saves.rule.off".into(), "2"),
        ];
        keys::segmented(ui, &mut r.historical, &options, &tips);
        let promise = if r.historical {
            shared.tr("saves-new-rule-on")
        } else {
            super::history::starting_rule(&shared.i18n, &r.without.start)
                .unwrap_or_else(|| shared.tr("saves-new-rule-off"))
        };
        bf_ui_kit::small(ui, &promise);
        bf_ui_kit::small(ui, &shared.tr("saves-new-rule-fixed"));
    });
}

/// The rules the campaign opens with, folded, and where the others come from.
fn other_rules(shared: &Shared, ui: &mut Ui, r: &InForce) {
    ui.spacing_mut().item_spacing.y = space::SM;
    bf_ui_kit::divider(ui);
    bf_ui_kit::small(ui, &shared.tr("saves-new-rules-shared"));
    let title = shared.i18n.tr_args(
        "saves-new-rules-advanced",
        &[("n", Arg::Num(r.on.len() as f64))],
    );
    if super::history::fold_at(ui, "saves.new_rules", "R", &title) {
        bf_ui_kit::small(ui, &r.on.join(", "));
    }
}

fn open(save: saves::Save) -> Transition {
    if save.meta.player.is_some() {
        Transition::Game(save)
    } else {
        Transition::Pick(save)
    }
}
