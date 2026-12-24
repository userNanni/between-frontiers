//! "Escolher no mapa": one mode for every action that asks for a place (`docs/ui-refinement`,
//! P2). The window that asks steps aside, the map lights only what may be chosen, and a bar at
//! the top says what is being chosen, with "Concluir" and "Cancelar" (Enter and Escape).
//!
//! Nothing is sent from the map: what was chosen goes back to the window that asked, filled in
//! as if it had been picked from its list, and the order is given there. What may be chosen is
//! read from the same views the windows' lists are made of, every frame, so a place that stops
//! being valid goes dark and leaves the choice.

use std::collections::{BTreeMap, BTreeSet};

use bf_i18n::{Arg, I18n};
use bf_ui_kit::palette::sea;
use bf_ui_kit::{Button, ButtonSize};
use egui::{Rect, Ui};

use crate::keys::{self, id};
use crate::map::Camera;
use crate::map::sea::SeaLayer;
use crate::sim::Snapshot;
use crate::text::with_article;
use crate::war_view::Resettle;
use crate::world::{LivePick, World};

/// Width of the bar over the map, on a screen with room for it.
const BAR: f32 = 520.0;

/// Something to choose on the map.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// Map state id (1-based, `World::states[id - 1]`).
    State(u16),
    /// A country, by tag: any of its states on the map stands for it.
    Country(String),
    /// A sea zone (`assets/map/seas.ron`).
    Zone(u16),
}

/// The actions that ask for another country.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountryFor {
    Demand,
    Treaty,
    Embargo,
    Tariff,
}

impl CountryFor {
    fn title(self) -> &'static str {
        match self {
            CountryFor::Demand => "pick-title-demand",
            CountryFor::Treaty => "pick-title-treaty",
            CountryFor::Embargo => "pick-title-embargo",
            CountryFor::Tariff => "pick-title-tariff",
        }
    }
}

/// What the choice is for: the action, with what it needs to know which places are valid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// The states of a front: the one redrawn, or a new one against `enemy`.
    FrontStates { front: Option<u32>, enemy: String },
    /// The objective of the front with this id.
    FrontObjective(u32),
    /// The state of a new work of this building kind: a public work, or a factory of the State.
    Work { kind: u16, factories: bool },
    /// The other country of an action.
    Country(CountryFor),
    /// The states demanded of this country.
    DemandStates(String),
    /// The states of a clause on the negotiation table: its place in the draft, its key, and who
    /// gives it.
    ClauseStates {
        clause: usize,
        kind: String,
        giver: String,
    },
    /// The land to free: a country of the catalogue or a state alone, by any state of it.
    Liberate,
    /// The state to resettle in the war with this colony.
    Resettle(String),
    /// The sea zone of a task force's mission.
    Zone,
    /// The enemy's coastal state a bombardment from this zone aims at.
    Coast(u16),
}

impl Purpose {
    /// The action takes several places: clicks put in and take out, and "Concluir" ends. With
    /// one place only, the click itself goes back to the window.
    pub fn many(&self) -> bool {
        matches!(
            self,
            Purpose::FrontStates { .. } | Purpose::DemandStates(_) | Purpose::ClauseStates { .. }
        )
    }
}

/// A window asked for a choice on the map; `chosen` is what it had already.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub purpose: Purpose,
    pub chosen: BTreeSet<Place>,
}

impl Request {
    /// A choice that starts empty.
    pub fn new(purpose: Purpose) -> Self {
        Self {
            purpose,
            chosen: BTreeSet::new(),
        }
    }

    /// A choice that starts from these states.
    pub fn states(purpose: Purpose, states: impl IntoIterator<Item = u16>) -> Self {
        Self {
            purpose,
            chosen: states.into_iter().map(Place::State).collect(),
        }
    }
}

/// A choice under way.
#[derive(Clone, Debug)]
pub struct Pick {
    pub purpose: Purpose,
    /// What may be chosen now.
    pub valid: BTreeSet<Place>,
    pub chosen: BTreeSet<Place>,
}

impl Pick {
    pub fn start(r: Request, snap: &Snapshot, world: &World) -> Self {
        let mut p = Self {
            purpose: r.purpose,
            valid: BTreeSet::new(),
            chosen: r.chosen,
        };
        p.refresh(snap, world);
        p
    }

    /// Reads again what may be chosen; what no longer may leaves the choice.
    pub fn refresh(&mut self, snap: &Snapshot, world: &World) {
        self.valid = valid(&self.purpose, snap, world);
        let valid = &self.valid;
        self.chosen.retain(|p| valid.contains(p));
    }

    /// The choice falls on the sea: the map needs the zones.
    pub fn at_sea(&self) -> bool {
        self.purpose == Purpose::Zone
    }

    /// The place of this action under a state of the map (index into the map's states).
    pub fn place_at(&self, world: &World, state: usize) -> Option<Place> {
        let s = world.states.get(state)?;
        match self.purpose {
            Purpose::Country(_) => {
                let owner = world.countries.get(s.owner?)?;
                Some(Place::Country(owner.tag().to_owned()))
            }
            Purpose::Zone => None,
            Purpose::FrontStates { .. }
            | Purpose::FrontObjective(_)
            | Purpose::Work { .. }
            | Purpose::DemandStates(_)
            | Purpose::ClauseStates { .. }
            | Purpose::Liberate
            | Purpose::Resettle(_)
            | Purpose::Coast(_) => Some(Place::State(s.def.id)),
        }
    }

    /// A click on `place`: puts it in or takes it out. True when the choice is over with it (an
    /// action that takes one place). A place that is not valid does nothing.
    pub fn click(&mut self, place: Place) -> bool {
        if !self.valid.contains(&place) {
            return false;
        }
        if !self.purpose.many() {
            self.chosen = BTreeSet::from([place]);
            return true;
        }
        if !self.chosen.remove(&place) {
            self.chosen.insert(place);
        }
        false
    }

    /// The chosen states, by map id.
    pub fn states(&self) -> BTreeSet<u16> {
        self.chosen
            .iter()
            .filter_map(|p| match p {
                Place::State(s) => Some(*s),
                Place::Country(_) | Place::Zone(_) => None,
            })
            .collect()
    }

    /// The zones that may be chosen, and the ones already chosen.
    pub fn zones(&self) -> (BTreeSet<u16>, BTreeSet<u16>) {
        let zones = |set: &BTreeSet<Place>| {
            set.iter()
                .filter_map(|p| match p {
                    Place::Zone(z) => Some(*z),
                    Place::State(_) | Place::Country(_) => None,
                })
                .collect()
        };
        (zones(&self.valid), zones(&self.chosen))
    }

    /// The states the map lights: a country, by all of its own.
    pub fn live(&self, snap: &Snapshot, world: &World) -> LivePick {
        let states = |set: &BTreeSet<Place>| -> BTreeSet<u16> {
            let mut out = BTreeSet::new();
            for p in set {
                match p {
                    Place::State(s) => {
                        out.insert(*s);
                    }
                    Place::Country(tag) => {
                        out.extend(world.states_of(tag).iter().map(|s| s.def.id));
                    }
                    Place::Zone(_) => {}
                }
            }
            out
        };
        // The line's states other fronts hold, in those fronts' colours.
        let mut held = BTreeMap::new();
        if let (Purpose::FrontStates { front, .. }, Some(v)) =
            (&self.purpose, snap.fronts.as_deref())
        {
            for f in v.fronts.iter().filter(|f| Some(f.id) != *front) {
                held.extend(f.states.iter().map(|s| (*s, f.colour)));
            }
        }
        LivePick {
            valid: states(&self.valid),
            chosen: states(&self.chosen),
            held,
        }
    }

    /// The states to frame when the choice begins; `None` leaves the camera where it is, for the
    /// choices that may fall anywhere.
    pub fn frame(&self, snap: &Snapshot) -> Option<Vec<u16>> {
        let states: Vec<u16> = match &self.purpose {
            Purpose::FrontStates { front, enemy } => {
                let v = snap.fronts.as_deref()?;
                let mut states: Vec<u16> = self.states().into_iter().collect();
                match front.and_then(|id| v.front(id)) {
                    Some(f) => states.extend(&f.targets),
                    // A new front: the line against that enemy.
                    None => states.extend(
                        v.line
                            .iter()
                            .filter(|l| l.enemies.contains(enemy))
                            .map(|l| l.state),
                    ),
                }
                states
            }
            Purpose::FrontObjective(id) => {
                let f = snap.fronts.as_deref()?.front(*id)?;
                f.states.iter().chain(&f.targets).copied().collect()
            }
            Purpose::DemandStates(_)
            | Purpose::ClauseStates { .. }
            | Purpose::Resettle(_)
            | Purpose::Coast(_) => self
                .valid
                .iter()
                .filter_map(|p| match p {
                    Place::State(s) => Some(*s),
                    Place::Country(_) | Place::Zone(_) => None,
                })
                .collect(),
            Purpose::Work { .. } | Purpose::Country(_) | Purpose::Liberate | Purpose::Zone => {
                return None;
            }
        };
        (!states.is_empty()).then_some(states)
    }
}

/// What the action accepts now, from the views its window lists.
fn valid(purpose: &Purpose, snap: &Snapshot, world: &World) -> BTreeSet<Place> {
    let states: Vec<u16> = match purpose {
        Purpose::FrontStates { .. } => snap
            .fronts
            .as_deref()
            .map(|v| v.line.iter().map(|l| l.state).collect())
            .unwrap_or_default(),
        Purpose::FrontObjective(id) => snap
            .fronts
            .as_deref()
            .and_then(|v| v.front(*id))
            .map(|f| f.targets.clone())
            .unwrap_or_default(),
        Purpose::Work { kind, factories } => snap
            .works
            .as_deref()
            .map(|v| {
                if *factories {
                    &v.factories
                } else {
                    &v.buildable
                }
            })
            .and_then(|list| list.iter().find(|b| b.kind == *kind))
            .map(|b| b.regions.iter().map(|o| o.state).collect())
            .unwrap_or_default(),
        Purpose::Country(_) => {
            let me = snap.player.as_deref().unwrap_or_default();
            return super::country_find::listed(world, me)
                .map(|c| Place::Country(c.tag().to_owned()))
                .collect();
        }
        Purpose::DemandStates(of) | Purpose::ClauseStates { giver: of, .. } => {
            world.states_of(of).iter().map(|s| s.def.id).collect()
        }
        Purpose::Liberate => {
            let keys: BTreeSet<&str> = snap
                .liberation
                .iter()
                .flat_map(|v| &v.options)
                .flat_map(|o| o.states.iter().map(String::as_str))
                .collect();
            world
                .states
                .iter()
                .filter(|s| keys.contains(s.def.key.as_str()))
                .map(|s| s.def.id)
                .collect()
        }
        Purpose::Resettle(colony) => resettle(snap, colony)
            .map(|r| r.candidates.iter().map(|c| c.state).collect())
            .unwrap_or_default(),
        Purpose::Zone => {
            return snap
                .fleet
                .iter()
                .flat_map(|v| v.zones.iter().map(|z| Place::Zone(*z)))
                .collect();
        }
        Purpose::Coast(zone) => snap
            .fleet
            .as_deref()
            .map(|v| super::fleet::coast_of(v, *zone).map(|c| c.0).collect())
            .unwrap_or_default(),
    };
    states.into_iter().map(Place::State).collect()
}

/// The resettlement of the player's war with this colony.
fn resettle<'a>(snap: &'a Snapshot, colony: &str) -> Option<&'a Resettle> {
    super::resettle::wars(snap.war.as_deref()?)
        .into_iter()
        .map(|(_, r)| r)
        .find(|r| r.colony == colony)
}

/// The land a state stands for among what may be freed: the first in the list that holds it, a
/// country of the catalogue before the state alone.
pub fn liberation_option(snap: &Snapshot, state_key: &str) -> Option<usize> {
    snap.liberation
        .as_deref()?
        .options
        .iter()
        .position(|o| o.states.iter().any(|s| s == state_key))
}

/// The open windows a choice is asked from and goes back to.
pub struct Windows<'a> {
    pub war: Option<&'a mut super::war::Window>,
    pub government: Option<&'a mut super::government::Window>,
    pub journal: Option<&'a mut super::journal::Window>,
}

/// Takes the choice a window asked for this frame, if any.
pub fn asked(w: Windows<'_>) -> Option<Request> {
    let war = w
        .war
        .and_then(|w| w.fronts.pick.take().or_else(|| w.fleet.pick.take()));
    let government = w
        .government
        .and_then(|w| w.works.pick.take().or_else(|| w.tariffs.pick.take()));
    let journal = w.journal.and_then(|w| {
        w.crisis_demand
            .pick
            .take()
            .or_else(|| w.table.pick.take())
            .or_else(|| w.embargo.pick.take())
            .or_else(|| w.liberate.pick.take())
            .or_else(|| w.resettle.pick.take())
    });
    war.or(government).or(journal)
}

/// Puts what was chosen in the window that asked, as if picked from its list.
pub fn conclude(pick: Pick, snap: &Snapshot, world: &World, w: Windows<'_>) {
    let states = pick.states();
    let keys = |ids: &BTreeSet<u16>| -> Vec<String> {
        world
            .states
            .iter()
            .filter(|s| ids.contains(&s.def.id))
            .map(|s| s.def.key.clone())
            .collect()
    };
    match pick.purpose {
        Purpose::FrontStates { front, enemy } => {
            if let Some(w) = w.war {
                w.tab = super::war::Tab::Fronts;
                w.fronts.draft = Some(super::fronts::Draft {
                    front,
                    enemy,
                    states,
                });
            }
        }
        Purpose::FrontObjective(front) => {
            if let (Some(w), Some(s)) = (w.war, states.first()) {
                w.tab = super::war::Tab::Fronts;
                w.fronts.objective = Some((front, *s));
            }
        }
        Purpose::Work { kind, factories } => {
            if let (Some(w), Some(s)) = (w.government, states.first()) {
                w.tab = super::government::Tab::Works;
                w.works.kind = Some(kind);
                w.works.factories = factories;
                w.works.state = Some(*s);
            }
        }
        Purpose::Country(for_) => {
            let Some(Place::Country(tag)) = pick.chosen.into_iter().next() else {
                return;
            };
            match for_ {
                CountryFor::Tariff => {
                    if let Some(w) = w.government {
                        w.tab = super::government::Tab::Trade;
                        if !w.tariffs.picked.contains(&tag) {
                            w.tariffs.picked.push(tag);
                        }
                    }
                }
                CountryFor::Demand => {
                    if let Some(w) = w.journal {
                        w.crisis_demand.chosen = Some(tag);
                    }
                }
                CountryFor::Treaty => {
                    if let (Some(w), Some(me)) = (w.journal, snap.player.as_deref()) {
                        // The country already on the table keeps its draft.
                        if w.table.draft.as_ref().is_some_and(|(t, _)| *t == tag) {
                            w.table.fixed = true;
                        } else {
                            w.table = super::treaty_table::TableUi::with(me, &tag);
                        }
                    }
                }
                CountryFor::Embargo => {
                    if let Some(w) = w.journal {
                        w.embargo.target = Some(tag);
                        w.embargo.lift = None;
                    }
                }
            }
        }
        Purpose::DemandStates(of) => {
            if let Some(w) = w.journal {
                let d = &mut w.crisis_demand;
                d.states = keys(&states).into_iter().collect();
                d.union = false;
                d.confirming = false;
                d.target = Some(of.clone());
                d.chosen = Some(of);
            }
        }
        Purpose::ClauseStates { clause, giver, .. } => {
            if let Some(w) = w.journal {
                let of_giver = world.states_of(&giver);
                let offered: Vec<&str> = of_giver.iter().map(|s| s.def.key.as_str()).collect();
                w.table.set_states(clause, &offered, keys(&states));
            }
        }
        Purpose::Liberate => {
            if let (Some(w), Some(key)) = (w.journal, keys(&states).first()) {
                w.liberate.option = liberation_option(snap, key);
                w.liberate.confirming = false;
            }
        }
        Purpose::Resettle(colony) => {
            let region = resettle(snap, &colony)
                .and_then(|r| r.candidates.iter().find(|c| states.contains(&c.state)))
                .map(|c| c.region);
            if let Some(w) = w.journal {
                w.resettle.confirming = region;
            }
        }
        Purpose::Zone => {
            let Some(Place::Zone(zone)) = pick.chosen.first() else {
                return;
            };
            if let Some(d) = w.war.and_then(|w| w.fleet.draft.as_mut())
                && d.zone != Some(*zone)
            {
                d.zone = Some(*zone);
                d.state = None;
            }
        }
        Purpose::Coast(_) => {
            if let (Some(w), Some(s)) = (w.war, states.first())
                && let Some(d) = w.fleet.draft.as_mut()
            {
                d.state = Some(*s);
            }
        }
    }
}

/// What the player asked of the bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarOut {
    pub done: bool,
    pub cancel: bool,
}

/// The bar over the map: what to choose, how much was chosen, and the two ways out. `keyboard`:
/// Enter and Escape are the bar's now (nothing else open over the map takes them).
pub fn bar(
    ui: &mut Ui,
    screen: Rect,
    i18n: &I18n,
    snap: &Snapshot,
    pick: &Pick,
    keyboard: bool,
) -> BarOut {
    let mut out = BarOut::default();
    let width = BAR.min(screen.width() - 32.0);
    let top = screen.top() + super::top_bar::LEFT_BOTTOM;
    let (enter, escape) = ui.input(|i| {
        (
            i.key_pressed(egui::Key::Enter),
            i.key_pressed(egui::Key::Escape),
        )
    });
    let escape = escape || keys::fired(ui.ctx(), id::BACK);
    egui::Area::new(ui.make_persistent_id("map-pick-bar"))
        .fixed_pos(egui::pos2(screen.center().x - width / 2.0, top))
        .show(ui.ctx(), |ui| {
            bf_ui_kit::slip(ui, |ui| {
                ui.set_width(width);
                bf_ui_kit::heading(ui, &title(i18n, snap, &pick.purpose));
                bf_ui_kit::small(ui, &help(i18n, snap, pick));
                ui.horizontal(|ui| {
                    if pick.purpose.many() {
                        let done = Button::primary(&i18n.tr("pick-done"))
                            .size(ButtonSize::Small)
                            .show(ui);
                        out.done = done.clicked() || keys::single(ui, "pick.done", 'S', done.rect);
                    }
                    let cancel = Button::ghost(&i18n.tr("pick-cancel"))
                        .size(ButtonSize::Small)
                        .show(ui);
                    out.cancel =
                        cancel.clicked() || keys::single(ui, "pick.cancel", 'X', cancel.rect);
                });
            });
        });
    if keyboard && escape {
        out.cancel = true;
    }
    // Enter on a focused "Cancelar" is a click on it, and cancelling wins.
    if keyboard && enter && pick.purpose.many() {
        out.done = true;
    }
    out.done &= !out.cancel;
    out
}

fn title(i18n: &I18n, snap: &Snapshot, purpose: &Purpose) -> String {
    let enemy = |key: &str, tag: &str| {
        i18n.tr_args(key, &[("enemy", Arg::String(with_article(i18n, tag)))])
    };
    let country = |key: &str, tag: &str| {
        i18n.tr_args(key, &[("country", Arg::String(with_article(i18n, tag)))])
    };
    match purpose {
        Purpose::FrontStates { enemy: tag, .. } => enemy("fronts-drawing", tag),
        Purpose::FrontObjective(id) => snap
            .fronts
            .as_deref()
            .and_then(|v| v.front(*id))
            .map_or_else(String::new, |f| enemy("pick-title-objective", &f.enemy)),
        Purpose::Work { kind, factories } => {
            let building = snap
                .works
                .as_deref()
                .map(|v| {
                    if *factories {
                        &v.factories
                    } else {
                        &v.buildable
                    }
                })
                .and_then(|list| list.iter().find(|b| b.kind == *kind))
                .map_or_else(String::new, |b| {
                    i18n.tr(&format!("building-{}", b.building))
                });
            i18n.tr_args(
                "works-new-step-state",
                &[("building", Arg::String(building))],
            )
        }
        Purpose::Country(for_) => i18n.tr(for_.title()),
        Purpose::DemandStates(of) => country("pick-title-demand-states", of),
        Purpose::ClauseStates { kind, giver, .. } => i18n.tr_args(
            "pick-title-clause-states",
            &[
                ("clause", Arg::String(i18n.tr(&format!("clause-{kind}")))),
                ("country", Arg::String(with_article(i18n, giver))),
            ],
        ),
        Purpose::Liberate => i18n.tr("pick-title-liberate"),
        Purpose::Resettle(colony) => country("pick-title-resettle", colony),
        Purpose::Zone => i18n.tr("pick-title-zone"),
        Purpose::Coast(zone) => i18n.tr_args(
            "pick-title-coast",
            &[(
                "zone",
                Arg::String(
                    snap.fleet
                        .as_deref()
                        .map_or_else(String::new, |v| super::fleet::zone_name(i18n, v, *zone)),
                ),
            )],
        ),
    }
}

fn help(i18n: &I18n, snap: &Snapshot, pick: &Pick) -> String {
    if let (Purpose::FrontStates { .. }, Some(v)) = (&pick.purpose, snap.fronts.as_deref()) {
        let states = pick.states();
        let km: f64 = v
            .line
            .iter()
            .filter(|l| states.contains(&l.state))
            .map(|l| l.km)
            .sum();
        return i18n.tr_args(
            "fronts-drawing-help",
            &[
                ("states", Arg::Num(states.len() as f64)),
                ("km", Arg::String(i18n.int(km.round() as i64))),
            ],
        );
    }
    if pick.valid.is_empty() {
        return i18n.tr("pick-none-valid");
    }
    if pick.purpose.many() {
        i18n.tr_args(
            "pick-help-many",
            &[("n", Arg::Num(pick.chosen.len() as f64))],
        )
    } else {
        i18n.tr(match pick.purpose {
            Purpose::Country(_) => "pick-help-country",
            Purpose::Zone => "pick-help-zone",
            _ => "pick-help-one",
        })
    }
}

/// The lit zones over the map: the ones that may be chosen, and over them the one under the
/// pointer and the ones chosen. The first is one image, built again only when what may be chosen
/// changes; the others are one image a zone, built the first time it lights, so that the pointer
/// going from zone to zone builds nothing again.
#[derive(Default)]
pub struct ZoneLight {
    valid: (BTreeSet<u16>, Tiles),
    chosen: BTreeMap<u16, Tiles>,
}

/// An image in tiles, each with the part of the map it covers, in texels.
type Tiles = Vec<(egui::TextureHandle, Rect)>;

impl ZoneLight {
    /// Lights the zones; `hovered` is the zone under the pointer (0 on land).
    pub fn show(
        &mut self,
        ui: &Ui,
        map_rect: Rect,
        camera: &Camera,
        layer: &SeaLayer,
        pick: &Pick,
        hovered: u16,
    ) {
        let (valid, mut chosen) = pick.zones();
        if valid.contains(&hovered) {
            chosen.insert(hovered);
        }
        if self.valid.0 != valid {
            self.valid.1 = layer.lit(ui.ctx(), "pick-zones", &valid, sea::LIT);
            self.valid.0 = valid;
        }
        for &z in &chosen {
            self.chosen.entry(z).or_insert_with(|| {
                let name = format!("pick-zone-{z}");
                layer.lit(ui.ctx(), &name, &BTreeSet::from([z]), sea::LIT_CHOSEN)
            });
        }
        let painter = ui.painter().with_clip_rect(map_rect);
        let over = chosen.iter().filter_map(|z| self.chosen.get(z)).flatten();
        for (texture, texels) in self.valid.1.iter().chain(over) {
            let on_screen = Rect::from_min_max(
                camera.to_screen(map_rect, texels.min),
                camera.to_screen(map_rect, texels.max),
            );
            if on_screen.intersects(map_rect) {
                painter.image(
                    texture.id(),
                    on_screen,
                    Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            }
        }
    }
}

/// The button every window puts beside its list. True when clicked, or by its key tip.
pub fn button(ui: &mut Ui, i18n: &I18n, key: &str, n: &str) -> bool {
    let b = Button::secondary(&i18n.tr("pick-on-map"))
        .size(ButtonSize::Small)
        .show(ui)
        .on_hover_text(i18n.tr("pick-on-map-tip"));
    b.clicked() || keys::item(ui, 'Q', format!("pick.{key}"), n, b.rect)
}
