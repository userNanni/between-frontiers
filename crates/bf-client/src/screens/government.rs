//! Government: one window over the map with a tab per area the player governs (budget, money
//! and debt, laws). Each tab is a function in its own module that draws into the window's body
//! and pushes the commands the player gave; this module owns the window (a paper folder, see
//! `bf_ui_kit::dossier`), the tabs and the hand-off of the commands to the simulation.

use bf_i18n::I18n;
use bf_sim::game::GameCommand;
use bf_ui_kit::{dossier, tokens::space};
use egui::{Rect, Ui, Vec2};

use super::region;
use crate::government::GovernmentView;
use crate::keys::{self, Tip, id};
use crate::sim::Snapshot;
use crate::world::World;
use bf_sim::econ::Catalogue;
use bf_sim::econ::migration::MigrationLaw;
use bf_sim::econ::money::CentralBank;
use bf_sim::econ::state::{PUBLIC_CATEGORIES, TAX_CLASSES};

/// The window's tabs, in the order they show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Budget,
    Money,
    Laws,
    /// Debts between governments.
    Ledger,
    Forces,
    /// The public works' queue (D8).
    Works,
    /// The tariff by good and by partner (CT1, CT2).
    Trade,
}

impl Tab {
    pub const ALL: [Tab; 7] = [
        Tab::Budget,
        Tab::Works,
        Tab::Money,
        Tab::Ledger,
        Tab::Trade,
        Tab::Laws,
        Tab::Forces,
    ];

    /// The command that opens the window on this tab.
    pub fn command(self) -> &'static str {
        match self {
            Tab::Budget => id::TAB_BUDGET,
            Tab::Money => id::TAB_MONEY,
            Tab::Laws => id::TAB_LAWS,
            Tab::Ledger => id::TAB_LEDGER,
            Tab::Forces => id::TAB_FORCES,
            Tab::Works => id::TAB_WORKS,
            Tab::Trade => id::TAB_TRADE,
        }
    }

    fn label_key(self) -> &'static str {
        match self {
            Tab::Budget => "gov-tab-budget",
            Tab::Money => "gov-tab-money",
            Tab::Laws => "gov-tab-laws",
            Tab::Ledger => "gov-tab-ledger",
            Tab::Forces => "gov-tab-forces",
            Tab::Works => "gov-tab-works",
            Tab::Trade => "gov-tab-trade",
        }
    }
}

/// What the player changed and the simulation has not applied yet: commands apply at the start
/// of the next tick, so a paused game would otherwise show the old value. Cleared once a later
/// tick is published.
#[derive(Clone, Debug, Default)]
pub struct Drafts {
    /// Tick the drafts were made on.
    pub tick: u64,
    pub tax: Option<Option<[u16; TAX_CLASSES]>>,
    pub priority: Option<[u8; PUBLIC_CATEGORIES]>,
    pub migration: Option<MigrationLaw>,
    pub rate: Option<Option<u16>>,
    pub bank: Option<CentralBank>,
    /// The player is at the confirmation step of starting or stopping the literacy campaign.
    /// Survives the ticks: a confirmation is not a draft.
    pub campaign_confirm: bool,
    /// The budget levers as the player set them this tick (shown before the tick applies them).
    pub levers: Option<bf_sim::econ::levers::Levers>,
    /// Where the treasury issues, as the player set it this tick (`Some(None)`: the rule).
    pub issuance: Option<Option<[u16; 3]>>,
    /// The order of the public works the player set this tick (`Some(None)`: back to arrival).
    pub works_order: Option<Option<Vec<bf_sim::econ::levers::WorkKey>>>,
    /// The player's tariff table as set this tick.
    pub tariffs: Option<bf_sim::econ::customs::TariffTable>,
    /// Whether the points by partner are the player's, as set this tick.
    pub points_taken: Option<bool>,
    /// Whether the military share of the purchases is the player's, as set this tick.
    pub military_taken: Option<bool>,
    /// Whether the orders of January are the player's, as set this tick.
    pub orders_taken: Option<bool>,
    /// Whether the deficit cap is the player's, as set this tick.
    pub cap_taken: Option<bool>,
    /// Whether the state's purchases are the player's, as set this tick.
    pub purchases_taken: Option<bool>,
    /// Whether the months of service are the player's, as set this tick.
    pub service_taken: Option<bool>,
    /// Whether the weights of the public works are the player's, as set this tick.
    pub weights_taken: Option<bool>,
    /// The posture on gold and the capital controls as set this tick.
    pub posture: Option<bf_sim::econ::gold::Posture>,
    /// (`Some(None)`: back to the folder).
    pub controls: Option<Option<bool>>,
    /// The player is at the second step of turning capital controls on or off; survives the
    /// ticks, as the campaign's.
    pub controls_confirm: bool,
    /// Paid propaganda as set this tick (`Some(None)`: back to the rule).
    pub propaganda: Option<Option<u16>>,
    /// The war economy's share as set this tick (`Some(None)`: back to the rule).
    pub war_economy: Option<Option<u16>>,
}

impl Drafts {
    /// Records a draft made on `tick`.
    pub fn touch(&mut self, tick: u64) {
        if self.tick != tick {
            *self = Self {
                tick,
                campaign_confirm: self.campaign_confirm,
                controls_confirm: self.controls_confirm,
                ..Self::default()
            };
        }
    }
}

/// The open window: its tab and the player's pending changes.
#[derive(Clone, Debug, Default)]
pub struct Window {
    pub tab: Tab,
    pub drafts: Drafts,
    /// The debts tab's selected line.
    pub ledger: super::ledger::LedgerUi,
    /// The forces tab's order being made and the cancellation being confirmed.
    pub orders: super::forces::OrdersUi,
    /// The works tab's cancellation and new work.
    pub works: super::works::WorksUi,
    /// The trade tab's open category and partners picked by name.
    pub tariffs: super::tariffs::TariffUi,
}

/// What a tab gets to draw with.
pub struct TabContext<'a> {
    pub i18n: &'a I18n,
    pub snap: &'a Snapshot,
    /// The player's treasury, currency and debt; `None` without an economy.
    pub view: Option<&'a GovernmentView>,
    pub catalogue: &'a Catalogue,
    /// Map states and countries, for names; `None` before the map loads.
    pub world: Option<&'a World>,
    pub drafts: &'a mut Drafts,
    /// Tag of the player's country.
    pub tag: &'a str,
    /// Commands for the simulation; they apply at the start of the next tick.
    pub commands: &'a mut Vec<GameCommand>,
    /// The debts tab's selection.
    pub ledger: &'a mut super::ledger::LedgerUi,
    pub orders: &'a mut super::forces::OrdersUi,
    pub works: &'a mut super::works::WorksUi,
    pub tariffs: &'a mut super::tariffs::TariffUi,
    /// The principal each 1925 debt was signed with.
    pub signed: &'a crate::ledger_view::Signed,
    /// The debts tab asked to renegotiate a debt: the other party and the proposal to put on
    /// the negotiation table.
    pub renegotiate: &'a mut Option<(String, bf_sim::treaty::Proposal)>,
    /// A link to another tab was pressed.
    pub goto: &'a mut Option<Tab>,
    /// The link to the technology tree was pressed.
    pub open_research: &'a mut bool,
    /// The link to the routes of the fronts, in the war window, was pressed.
    pub open_routes: &'a mut bool,
}

#[derive(Default)]
pub struct GovernmentResponse {
    pub close: bool,
    /// The player finished moving or resizing the window.
    pub place_done: bool,
    pub commands: Vec<GameCommand>,
    /// Open the negotiation table with this proposal (the debts tab's "Renegotiate").
    pub renegotiate: Option<(String, bf_sim::treaty::Proposal)>,
    /// Open the technology tree in place of this window.
    pub open_research: bool,
    /// Open the war window at the fronts, with their routes, in place of this one.
    pub open_routes: bool,
}

/// Space kept clear of the scroll bar on the right of the window's body.
pub(super) const SCROLL_GUTTER: f32 = 16.0;
/// Window size: wide enough for two columns of figures, short enough for 1600 × 900. It grows down
/// to hold a longer page, as far as the screen goes.
const WINDOW: Vec2 = Vec2::new(1040.0, 700.0);

/// The smallest the player may make the window.
const MIN_WINDOW: Vec2 = Vec2::new(720.0, 420.0);

/// What the window reads from the campaign.
pub struct Sources<'a> {
    pub i18n: &'a I18n,
    pub catalogue: &'a Catalogue,
    pub world: Option<&'a World>,
    pub snap: &'a Snapshot,
    /// Tag of the player's country, from the campaign.
    pub tag: Option<&'a str>,
    /// The principal each 1925 debt was signed with.
    pub signed: &'a crate::ledger_view::Signed,
}

pub fn show(
    ui: &mut Ui,
    screen: Rect,
    src: Sources<'_>,
    window: &mut Window,
    place: &mut crate::hud::WindowPlace,
) -> GovernmentResponse {
    let Sources {
        i18n,
        catalogue,
        world,
        snap,
        tag,
        signed,
    } = src;
    let mut out = GovernmentResponse::default();
    let top = screen.top() + super::top_bar::LEFT_BOTTOM;
    // How tall the open tab wants the window, as of the last frame.
    let want_id = ui.make_persistent_id(("gov-want", window.tab as u8));
    let want: f32 = ui.data(|d| d.get_temp(want_id)).unwrap_or(WINDOW.y);
    let size = Vec2::new(WINDOW.x, want.max(WINDOW.y)).min(Vec2::new(
        screen.width() - 32.0,
        screen.bottom() - top - space::LG,
    ));
    let default = Rect::from_min_size(egui::pos2(screen.center().x - size.x / 2.0, top), size);
    let (rect, folder, moved) =
        super::window_folder(ui, "government", default, screen, place, MIN_WINDOW);
    out.place_done |= moved;
    // A later tick carries what the player changed.
    if snap.tick > window.drafts.tick {
        window.drafts = Drafts {
            campaign_confirm: window.drafts.campaign_confirm,
            controls_confirm: window.drafts.controls_confirm,
            ..Drafts::default()
        };
    }
    let Window {
        tab,
        drafts,
        ledger,
        orders,
        works,
        tariffs,
    } = window;
    let options: Vec<(Tab, String)> = Tab::ALL
        .iter()
        .map(|t| (*t, i18n.tr(t.label_key())))
        .collect();
    let tips = Tab::ALL.map(|t| Tip::Command(t.command()));
    let badges = Tab::ALL.map(|t| keys::badge_size(ui, t.command()));
    let shown = *tab;
    let row = dossier::tabs(ui, folder.tabs, tab, &options, &badges);
    keys::tips_over(ui, tab, &options, &tips, row.rects, row.keys);
    dossier::page_begin(ui);
    let page = folder.page();
    let mut goto = None;
    region(ui, page, |ui| {
        ui.horizontal(|ui| {
            bf_ui_kit::title(ui, &i18n.tr("gov-title"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = i18n.tr("gov-close");
                let tip = keys::tip(ui.ctx(), &label, id::BACK);
                let close = bf_ui_kit::close_button(ui, &label, &tip);
                if close.clicked() || keys::single(ui, "gov.close", 'X', close.rect) {
                    out.close = true;
                }
            });
        });
        let Some(tag) = tag else {
            bf_ui_kit::muted(ui, &i18n.tr("gov-no-player"));
            return;
        };
        let mut cx = TabContext {
            i18n,
            snap,
            view: snap.government.as_deref(),
            catalogue,
            world,
            drafts,
            tag,
            commands: &mut out.commands,
            ledger,
            orders,
            works,
            tariffs,
            signed,
            renegotiate: &mut out.renegotiate,
            goto: &mut goto,
            open_research: &mut out.open_research,
            open_routes: &mut out.open_routes,
        };
        // What stays while the tab scrolls.
        match *tab {
            Tab::Budget => super::budget::head(ui, &mut cx),
            Tab::Ledger => {
                super::ledger::show(ui, &mut cx);
                return;
            }
            _ => {}
        }
        // Each tab keeps its own place.
        // The laws fit their columns to the height left; the columns say what they hold.
        let grows = *tab != Tab::Laws;
        dossier::scroll(ui, ("gov-tab", *tab as u8), grows, |ui| {
            // Room on the right for the scroll bar.
            let width = ui.available_width() - SCROLL_GUTTER;
            ui.set_max_width(width);
            super::scroll_keys(ui);
            match *tab {
                Tab::Budget => super::budget::show(ui, &mut cx),
                Tab::Money => super::money::show(ui, &mut cx),
                Tab::Laws => super::laws::show(ui, &mut cx),
                Tab::Ledger => {}
                Tab::Forces => super::forces::show(ui, &mut cx),
                Tab::Works => super::works::show(ui, &mut cx),
                Tab::Trade => super::tariffs::show(ui, &mut cx),
            }
        });
    });
    if let Some(to) = goto {
        *tab = to;
    }
    // A page opened in this frame is measured in the next one, under its own name.
    if let Some(bottom) = dossier::page_need(ui).filter(|_| *tab == shown) {
        let now = (bottom - page.top() + rect.height() - page.height()).ceil();
        if (now - want).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(want_id, now));
            ui.ctx().request_repaint();
        }
    }
    out.place_done |= super::window_grip_in(
        ui,
        "government",
        rect,
        place,
        MIN_WINDOW,
        &bf_ui_kit::surface::PAPER,
    );
    out
}

/// What a tab says when the simulation has no figures for the player yet: before the first
/// day of a new campaign the player is not in the world yet.
pub fn waiting_key(snap: &Snapshot) -> &'static str {
    if snap.player.is_none() {
        "gov-waiting"
    } else {
        "gov-no-economy"
    }
}
