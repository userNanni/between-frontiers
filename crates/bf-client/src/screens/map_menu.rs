//! The menu of a still right click on the map (`docs/ui-refinement`, P2): what can be done with
//! the state, or the sea zone, under the pointer. Each line opens the window that already does
//! it, filled in; nothing is sent from here. A line that does not apply stays, greyed, with the
//! reason in its tip, read from the same views the windows' lists are made of.

use std::collections::BTreeSet;

use bf_i18n::I18n;
use bf_ui_kit::{Button, ButtonSize, tooltip_text};
use egui::{Pos2, Rect, Ui};

use super::map_pick::liberation_option;
use super::{fleet, fronts, government, journal, resettle, treaty_table, war};
use crate::keys;
use crate::map::StillClick;
use crate::map::sea::SeaLayer;
use crate::sim::Snapshot;
use crate::text::{country_name, state_name};
use crate::world::World;

const WIDTH: f32 = 280.0;

/// The rule behind the line is off in this campaign (or its view has not come yet).
const NO_RULE: &str = "map-menu-no-rule";

/// What the menu is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Index into the map's states.
    State(usize),
    /// A sea zone (`assets/map/seas.ron`).
    Zone(u16),
}

/// Where the click fell: the zone of a point of water is known only once the zones are read.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    State(usize),
    Water(Pos2),
}

/// The open menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Menu {
    pos: Pos2,
    spot: Spot,
    /// Not drawn yet: the click that opened it does not close it.
    fresh: bool,
}

impl Menu {
    /// The menu for a still right click; `None` on land that belongs to no country.
    pub fn at(click: &StillClick, world: &World) -> Option<Self> {
        let spot = match click.province {
            Some(id) => {
                let p = world.provinces.get(usize::from(id).checked_sub(1)?)?;
                p.owner?;
                Spot::State(p.state?)
            }
            None => Spot::Water(click.texel),
        };
        Some(Self {
            pos: click.pos,
            spot,
            fresh: true,
        })
    }

    /// It is about the sea: the map needs the zones.
    pub fn at_sea(&self) -> bool {
        matches!(self.spot, Spot::Water(_))
    }

    /// The state or the zone; `None` before the zones are read, and on water of no zone.
    pub fn place(&self, zones: Option<&SeaLayer>) -> Option<Place> {
        match self.spot {
            Spot::State(s) => Some(Place::State(s)),
            Spot::Water(texel) => match u16::from(zones?.zone_at(texel)) {
                0 => None,
                z => Some(Place::Zone(z)),
            },
        }
    }
}

/// One line of the menu: the action whose window it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Build,
    Buildings,
    Liberate,
    Resettle,
    Country,
    Treaty,
    Tariff,
    Embargo,
    Demand,
    FrontAdd,
    FrontRemove,
    Objective,
    Peace,
    Fleet,
}

impl Line {
    fn label(self) -> &'static str {
        match self {
            Line::Build => "map-menu-build",
            Line::Buildings => "map-menu-buildings",
            Line::Liberate => "map-menu-liberate",
            Line::Resettle => "map-menu-resettle",
            Line::Country => "map-menu-country",
            Line::Treaty => "map-menu-treaty",
            Line::Tariff => "map-menu-tariff",
            Line::Embargo => "map-menu-embargo",
            Line::Demand => "map-menu-demand",
            Line::FrontAdd => "map-menu-front-add",
            Line::FrontRemove => "map-menu-front-remove",
            Line::Objective => "map-menu-objective",
            Line::Peace => "map-menu-peace",
            Line::Fleet => "map-menu-fleet",
        }
    }
}

/// What ties the player's country to the one a demand would go to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bond {
    Ally,
    Subject,
}

impl Bond {
    fn label(self) -> &'static str {
        match self {
            Bond::Ally => "map-menu-against-ally",
            Bond::Subject => "map-menu-against-subject",
        }
    }

    /// What the demand and a war after it do to the bond.
    fn tip(self) -> &'static str {
        match self {
            Bond::Ally => "map-menu-against-ally-tip",
            Bond::Subject => "map-menu-against-subject-tip",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub line: Line,
    /// Why it cannot be done here now (a text's key).
    pub blocked: Option<&'static str>,
    /// The demand goes against an ally or a subject.
    pub against: Option<Bond>,
}

impl Row {
    fn new(line: Line, blocked: Option<&'static str>) -> Self {
        Self {
            line,
            blocked,
            against: None,
        }
    }

    fn free(line: Line) -> Self {
        Self::new(line, None)
    }
}

/// The lines for a place, in order; none when nothing can be done with it.
pub fn rows(place: Place, snap: &Snapshot, world: &World) -> Vec<Row> {
    let me = snap.player.as_deref();
    let state = match place {
        Place::Zone(z) => {
            return me
                .map(|_| Row::new(Line::Fleet, zone_blocked(snap, z)))
                .into_iter()
                .collect();
        }
        Place::State(s) => s,
    };
    let Some((s, owner)) = world
        .states
        .get(state)
        .and_then(|s| Some((s, s.owner?)))
        .filter(|(_, o)| *o < world.countries.len())
    else {
        return Vec::new();
    };
    let id = s.def.id;
    let tag = world.countries[owner].tag();
    let Some((me, mine)) =
        me.and_then(|t| Some((t, world.countries.iter().position(|c| c.tag() == t)?)))
    else {
        return vec![Row::free(Line::Country)];
    };
    let front = front_line(snap, id);
    if owner == mine {
        let mut out = vec![
            Row::new(
                Line::Build,
                build_blocked(snap, id, "map-menu-nothing-to-build"),
            ),
            Row::free(Line::Buildings),
        ];
        out.extend(front.map(Row::free));
        if world.countries[mine].colonial_states.contains(&state) {
            out.push(Row::new(
                Line::Liberate,
                if snap.liberation.is_none() {
                    Some(NO_RULE)
                } else if liberation_option(snap, &s.def.key).is_none() {
                    Some("map-menu-cannot-free")
                } else {
                    None
                },
            ));
        }
        if let Some((_, region)) = resettlement(snap, id) {
            let ordered = region.is_none().then_some("map-menu-resettle-ordered");
            out.push(Row::new(Line::Resettle, ordered));
        }
        return out;
    }
    if enemy_leader(snap, me, tag).is_some() {
        let mut out = vec![
            Row::new(
                front.unwrap_or(Line::FrontAdd),
                match (&snap.fronts, front) {
                    (None, _) => Some(NO_RULE),
                    (Some(_), None) => Some("map-menu-not-on-line"),
                    (Some(_), Some(_)) => None,
                },
            ),
            Row::new(
                Line::Objective,
                if snap.fronts.is_none() {
                    Some(NO_RULE)
                } else if front_aiming(snap, id).is_none() {
                    Some("map-menu-no-front-near")
                } else {
                    None
                },
            ),
            Row::new(Line::Peace, snap.treaty_table.is_none().then_some(NO_RULE)),
            Row::free(Line::Country),
        ];
        let held = snap.control.as_deref().and_then(|c| c.occupier(id));
        if held == Some(me) {
            out.push(Row::new(
                Line::Build,
                build_blocked(snap, id, "map-menu-occupied-build"),
            ));
        }
        return out;
    }
    let trade = [
        Row::new(Line::Treaty, snap.treaty_table.is_none().then_some(NO_RULE)),
        Row::new(
            Line::Tariff,
            match snap.tariffs.as_deref() {
                None => Some(NO_RULE),
                Some(v) if v.partners.iter().all(|p| p.tag != tag) => Some("map-menu-no-partner"),
                Some(_) => None,
            },
        ),
        Row::new(Line::Embargo, snap.tariffs.is_none().then_some(NO_RULE)),
    ];
    let against = if world.countries[owner].overlord == Some(mine) {
        Some(Bond::Subject)
    } else if allied(snap, me, tag) {
        Some(Bond::Ally)
    } else {
        None
    };
    let demand = Row {
        line: Line::Demand,
        blocked: demand_blocked(snap, me, tag),
        against,
    };
    let country = Row::free(Line::Country);
    let mut out = Vec::new();
    if against.is_some() {
        out.push(country);
        out.extend(trade);
        out.push(demand);
    } else {
        out.push(demand);
        out.extend(trade);
        out.push(country);
    }
    out
}

fn zone_blocked(snap: &Snapshot, zone: u16) -> Option<&'static str> {
    match snap.fleet.as_deref() {
        None => Some("map-menu-no-navy"),
        Some(v) if !v.zones.contains(&zone) => Some("map-menu-zone-out"),
        Some(_) => None,
    }
}

/// Whether a public work, or else a factory of the State, fits in the state: `Some(true)` for
/// factories only.
fn fits(snap: &Snapshot, id: u16) -> Option<bool> {
    let v = snap.works.as_deref()?;
    let holds = |list: &[crate::works_view::BuildKind]| {
        list.iter().any(|b| b.regions.iter().any(|o| o.state == id))
    };
    if holds(&v.buildable) {
        Some(false)
    } else {
        holds(&v.factories).then_some(true)
    }
}

fn build_blocked(snap: &Snapshot, id: u16, reason: &'static str) -> Option<&'static str> {
    if snap.works.is_none() {
        Some(NO_RULE)
    } else {
        fits(snap, id).is_none().then_some(reason)
    }
}

/// The player's war over the state's resettlement (its id), and the region to resettle; no
/// region when it is ordered already. `None` out of a unit in a colonial war.
fn resettlement(snap: &Snapshot, id: u16) -> Option<(u32, Option<u32>)> {
    resettle::wars(snap.war.as_deref()?)
        .into_iter()
        .find_map(|(war, r)| {
            let free = r.candidates.iter().find(|c| c.state == id);
            let ordered = r.orders.iter().any(|o| o.state == id);
            (free.is_some() || ordered).then(|| (war, free.map(|c| c.region)))
        })
}

/// The front's line for a state the player holds on the line: put in or take out.
fn front_line(snap: &Snapshot, id: u16) -> Option<Line> {
    let l = snap
        .fronts
        .as_deref()?
        .line
        .iter()
        .find(|l| l.state == id)?;
    Some(if l.front.is_some() {
        Line::FrontRemove
    } else {
        Line::FrontAdd
    })
}

/// The front that may aim at the enemy state: the first one against who holds it, else the first
/// one it touches.
fn front_aiming(snap: &Snapshot, id: u16) -> Option<u32> {
    let v = snap.fronts.as_deref()?;
    v.fronts
        .iter()
        .filter(|f| f.targets.contains(&id))
        .min_by_key(|f| f.others.iter().any(|(s, _)| *s == id))
        .map(|f| f.id)
}

/// The leader of the side `tag` fights the player on; `None` at peace with it.
fn enemy_leader<'a>(snap: &'a Snapshot, me: &str, tag: &str) -> Option<&'a str> {
    let has = |side: &[String], t: &str| side.iter().any(|x| x == t);
    let war = snap
        .war
        .iter()
        .flat_map(|v| &v.wars)
        .find(|w| has(&w.theirs, tag))
        .and_then(|w| w.theirs.first());
    war.or_else(|| {
        snap.crises
            .iter()
            .flat_map(|v| &v.wars)
            .find_map(|w| {
                if has(&w.side_a, me) && has(&w.side_b, tag) {
                    Some(&w.side_b)
                } else if has(&w.side_b, me) && has(&w.side_a, tag) {
                    Some(&w.side_a)
                } else {
                    None
                }
            })
            .and_then(|side| side.first())
    })
    .map(String::as_str)
}

/// An agreement in force makes one of the two fight for the other.
fn allied(snap: &Snapshot, me: &str, tag: &str) -> bool {
    let has = |side: &[String], t: &str| side.iter().any(|x| x == t);
    snap.agreements
        .iter()
        .flat_map(|v| &v.in_force)
        .flat_map(|a| &a.clauses)
        .filter(|c| matches!(c.key, "defence" | "offence"))
        .any(|c| {
            (has(&c.givers, me) && has(&c.receivers, tag))
                || (has(&c.givers, tag) && has(&c.receivers, me))
        })
}

fn demand_blocked(snap: &Snapshot, me: &str, tag: &str) -> Option<&'static str> {
    let Some(v) = snap.crises.as_deref() else {
        return Some(NO_RULE);
    };
    v.crises
        .iter()
        .any(|c| (c.by == me && c.target == tag) || (c.by == tag && c.target == me))
        .then_some("crisis-blocked-open")
}

/// What became of the menu this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Open,
    Closed,
    Chosen(Line),
}

/// Draws the menu about `place` where the click fell, inside the screen. A press anywhere else
/// closes it.
pub fn show(
    ui: &mut Ui,
    screen: Rect,
    i18n: &I18n,
    snap: &Snapshot,
    world: &World,
    zones: Option<&SeaLayer>,
    menu: &mut Menu,
) -> Shown {
    let Some(place) = menu.place(zones) else {
        return Shown::Closed;
    };
    let rows = rows(place, snap, world);
    if rows.is_empty() {
        return Shown::Closed;
    }
    let (title, of) = names(i18n, world, zones, place);
    let mut out = Shown::Open;
    let area = egui::Area::new(ui.make_persistent_id("map-menu"))
        .fixed_pos(menu.pos)
        .constrain_to(screen.shrink(crate::hud::GAP))
        .show(ui.ctx(), |ui| {
            bf_ui_kit::slip(ui, |ui| {
                ui.set_width(WIDTH);
                ui.spacing_mut().item_spacing.y = 0.0;
                bf_ui_kit::heading(ui, &title);
                if let Some(of) = &of {
                    bf_ui_kit::small(ui, of);
                }
                bf_ui_kit::divider(ui);
                for (k, row) in rows.iter().enumerate() {
                    if line(ui, i18n, k, row) {
                        out = Shown::Chosen(row.line);
                    }
                }
            });
        });
    // A press outside ends it; the press that opened it is over when it is first drawn.
    let pressed = ui.input(|i| {
        i.pointer
            .any_pressed()
            .then(|| i.pointer.interact_pos())
            .flatten()
    });
    let outside = pressed.is_some_and(|p| !area.response.rect.contains(p));
    if out == Shown::Open && outside && !menu.fresh {
        out = Shown::Closed;
    }
    menu.fresh = false;
    out
}

/// The menu's title, and the country the state is of.
fn names(
    i18n: &I18n,
    world: &World,
    zones: Option<&SeaLayer>,
    place: Place,
) -> (String, Option<String>) {
    match place {
        Place::State(s) => {
            let s = &world.states[s];
            let of = s.owner.and_then(|o| world.countries.get(o));
            (
                state_name(i18n, &s.def),
                of.map(|c| country_name(i18n, c.tag())),
            )
        }
        Place::Zone(z) => {
            let key = zones
                .and_then(|l| l.graph.file.zones.get(usize::from(z).checked_sub(1)?))
                .map_or_else(String::new, |z| i18n.tr(&format!("sea-zone-{}", z.key)));
            (key, None)
        }
    }
}

/// One line; true when chosen.
fn line(ui: &mut Ui, i18n: &I18n, k: usize, row: &Row) -> bool {
    let against = row.against.map(|b| i18n.tr(b.label()));
    let on = row.blocked.is_none();
    let label = i18n.tr(row.line.label());
    let b = Button::ghost(&label)
        .size(ButtonSize::Small)
        .width(f32::INFINITY)
        .align_left()
        .enabled(on)
        .detail(against.as_deref())
        .show(ui);
    let tip = row.blocked.or(row.against.map(Bond::tip));
    let b = match tip {
        Some(key) => b.on_hover_text(tooltip_text(&i18n.tr(key))),
        None => b,
    };
    let typed = on
        && keys::item(
            ui,
            'M',
            format!("map.menu.{}", row.line.label()),
            &(k + 1).to_string(),
            b.rect,
        );
    on && (b.clicked() || typed)
}

/// What a line opens: a window filled in, or a selection on the map. Made once, at a click.
#[allow(clippy::large_enum_variant)]
pub enum Opened {
    War(war::Window),
    Government(government::Window),
    Journal(journal::Window),
    /// The country's panel, or the state's with one.
    Select {
        country: usize,
        state: Option<usize>,
    },
}

/// The window of `line` filled in for `place`, as if picked from its lists. `None` when what it
/// needs is gone since the menu was drawn.
pub fn open(line: Line, place: Place, snap: &Snapshot, world: &World) -> Option<Opened> {
    let me = snap.player.clone();
    let state = match place {
        Place::Zone(zone) => {
            let v = snap.fleet.as_deref()?;
            // Holding the zone is the plainest of the missions that take one.
            let draft = fleet::Draft {
                kind: fleet::Kind::Control,
                zone: Some(zone),
                ..fleet::Draft::new(v)
            };
            let mut w = war::Window {
                tab: war::Tab::Fleet,
                ..Default::default()
            };
            w.fleet.draft = Some(draft);
            return Some(Opened::War(w));
        }
        Place::State(s) => s,
    };
    let s = world.states.get(state)?;
    let (id, owner) = (s.def.id, s.owner?);
    let tag = world.countries.get(owner)?.tag().to_owned();
    let agendas = |picked: String| journal::Window {
        picked: Some(picked),
        ..Default::default()
    };
    Some(match line {
        Line::Build => {
            let mut w = government::Window {
                tab: government::Tab::Works,
                ..Default::default()
            };
            w.works.state = Some(id);
            w.works.factories = fits(snap, id)?;
            Opened::Government(w)
        }
        Line::Buildings => Opened::Select {
            country: owner,
            state: Some(state),
        },
        Line::Country => Opened::Select {
            country: owner,
            state: None,
        },
        Line::Liberate => {
            let mut w = agendas(journal::LIBERATE.to_owned());
            w.liberate.option = Some(liberation_option(snap, &s.def.key)?);
            Opened::Journal(w)
        }
        Line::Resettle => {
            let (war, region) = resettlement(snap, id)?;
            let mut w = agendas(format!("{}{war}", journal::RESETTLE));
            w.resettle.confirming = Some(region?);
            Opened::Journal(w)
        }
        Line::Treaty => {
            let mut w = agendas(journal::TABLE.to_owned());
            w.table = treaty_table::TableUi::with(&me?, &tag);
            Opened::Journal(w)
        }
        Line::Peace => {
            let me = me?;
            let leader = enemy_leader(snap, &me, &tag)?;
            let mut w = agendas(journal::TABLE.to_owned());
            w.table = treaty_table::TableUi::peace(&me, leader);
            Opened::Journal(w)
        }
        Line::Tariff => {
            let mut w = government::Window {
                tab: government::Tab::Trade,
                ..Default::default()
            };
            w.tariffs.picked.push(tag);
            Opened::Government(w)
        }
        Line::Embargo => {
            let mut w = agendas(journal::EMBARGO.to_owned());
            w.embargo.target = Some(tag);
            Opened::Journal(w)
        }
        Line::Demand => {
            let mut w = agendas(journal::CRISIS_DEMAND.to_owned());
            w.crisis_demand.target = Some(tag.clone());
            w.crisis_demand.chosen = Some(tag);
            w.crisis_demand.states = BTreeSet::from([s.def.key.clone()]);
            Opened::Journal(w)
        }
        Line::FrontAdd | Line::FrontRemove => {
            let mut w = war::Window {
                tab: war::Tab::Fronts,
                ..Default::default()
            };
            w.fronts.draft = Some(front_draft(snap, id)?);
            Opened::War(w)
        }
        Line::Objective => {
            let mut w = war::Window {
                tab: war::Tab::Fronts,
                ..Default::default()
            };
            w.fronts.objective = Some((front_aiming(snap, id)?, id));
            Opened::War(w)
        }
        // The task force goes to a zone, never to a state.
        Line::Fleet => return None,
    })
}

/// The front to save with the state put in or taken out: its own front without it, or a front
/// against an enemy it touches with it, or a new one.
fn front_draft(snap: &Snapshot, id: u16) -> Option<fronts::Draft> {
    let v = snap.fronts.as_deref()?;
    let l = v.line.iter().find(|l| l.state == id)?;
    let own = l.front.and_then(|f| v.front(f));
    let near = || v.fronts.iter().find(|f| l.enemies.contains(&f.enemy));
    Some(match own.or_else(near) {
        Some(f) => {
            let mut states: BTreeSet<u16> = f.states.iter().copied().collect();
            if !states.remove(&id) {
                states.insert(id);
            }
            fronts::Draft {
                front: Some(f.id),
                enemy: f.enemy.clone(),
                states,
            }
        }
        None => fronts::Draft {
            front: None,
            enemy: l.enemies.first()?.clone(),
            states: BTreeSet::from([id]),
        },
    })
}
