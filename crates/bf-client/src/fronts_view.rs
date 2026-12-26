//! The player's drawn fronts and divisions (switch `fronts`, the owner's FR1 to FR11;
//! `docs/war.pt-BR.md`, "Frentes desenhadas e divisões uma a uma"), read for the war window's
//! "Frentes" tab and the map's "Frentes" lens: each front with its states, km of line, men per
//! km, posture, objective and the enemy states it may aim at; each division with its kind, men,
//! place and weeks in transit; the line's states no front covers (FR8) and the weeks by rail
//! between every two places, so that the screen says them before the player sends anything.
//! Read again when the player's fronts change or a week goes by.

use std::collections::{BTreeMap, BTreeSet};

use bf_sim::game::GameWorld;
use bf_sim::war::fight::FightSetup;
use bf_sim::war::fronts::{CountryFronts, Place};
use bf_sim::war::{Domain, Military};
use laplace_schelling::Fixed;

#[derive(Clone, Debug, PartialEq)]
pub struct FrontRow {
    pub id: u32,
    /// The enemy it was made for (tag).
    pub enemy: String,
    /// Its own states on the line (map state ids), sorted.
    pub states: Vec<u16>,
    /// Km of line it holds: the width of its segments.
    pub km: f64,
    /// Men of its divisions ready on it.
    pub men: u64,
    pub attack: bool,
    /// Its posture differs from the war tab's order against its enemy (`SetPosture`): set by
    /// hand after it, until the next order.
    pub exception: bool,
    pub objective: Option<u16>,
    /// Enemy states next to its states: what it may aim at, those of its own enemy first.
    pub targets: Vec<u16>,
    /// Of `targets`, the states another enemy holds, with its tag: a front fights every enemy its
    /// states touch.
    pub others: Vec<(u16, String)>,
    /// Its divisions, ready or on the way.
    pub divisions: usize,
    /// Divisions on the way to it: (id, weeks left).
    pub incoming: Vec<(u32, u16)>,
    /// Index into `palette::map::FRONTS`.
    pub colour: usize,
}

impl FrontRow {
    pub fn men_per_km(&self) -> Option<f64> {
        (self.km > 0.0).then_some(self.men as f64 / self.km)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DivisionRow {
    pub id: u32,
    /// Unit key (`unit-<key>` in the Fluent files).
    pub unit: String,
    pub generation: u8,
    pub called_up: bool,
    pub men: u64,
    pub place: Place,
    /// Weeks left in transit (0: there).
    pub transit: u16,
}

/// A state of the player's on the line of contact.
#[derive(Clone, Debug, PartialEq)]
pub struct LineState {
    pub state: u16,
    /// The enemies it touches (tags).
    pub enemies: Vec<String>,
    /// The front that covers it.
    pub front: Option<u32>,
    /// Km of line it holds.
    pub km: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FrontsView {
    pub tag: String,
    /// What it was read from: read again when it changes.
    pub source: CountryFronts,
    /// The week it was read in (days / 7).
    pub week: i64,
    /// The enemies (tags), for a new front.
    pub enemies: Vec<String>,
    pub fronts: Vec<FrontRow>,
    pub divisions: Vec<DivisionRow>,
    pub line: Vec<LineState>,
    /// States of the line no front covers, with their km (FR8).
    pub uncovered: Vec<(u16, u32)>,
    /// The front the reserve reinforced last week.
    pub reinforced: Option<u32>,
    /// The places a division may be sent to (the fronts and the reserve), and the weeks by rail
    /// from each to each, in that order (`weeks[from][to]`).
    pub places: Vec<Place>,
    pub weeks: Vec<Vec<u16>>,
}

impl FrontsView {
    pub fn uncovered_km(&self) -> u32 {
        self.uncovered.iter().map(|u| u.1).sum()
    }

    pub fn front(&self, id: u32) -> Option<&FrontRow> {
        self.fronts.iter().find(|f| f.id == id)
    }

    /// Weeks by rail from `from` to `to` (a division sent nowhere leaves from the capital).
    pub fn weeks(&self, from: Place, to: Place) -> Option<u16> {
        let ix = |p: Place| {
            let p = if p == Place::Idle { Place::Reserve } else { p };
            self.places.iter().position(|x| *x == p)
        };
        if from == to {
            return Some(0);
        }
        Some(self.weeks[ix(from)?][ix(to)?])
    }

    /// Men of the divisions at `place`.
    pub fn men_at(&self, place: Place) -> u64 {
        self.divisions
            .iter()
            .filter(|d| d.place == place)
            .map(|d| d.men)
            .sum()
    }

    /// Km of line that sending `ids` away would leave without a division (FR8): the fronts that
    /// would have none left.
    pub fn bared_km(&self, ids: &BTreeSet<u32>, to: Place) -> f64 {
        self.fronts
            .iter()
            .filter(|f| to != Place::Front(f.id))
            .filter(|f| {
                let on = self
                    .divisions
                    .iter()
                    .filter(|d| d.place == Place::Front(f.id));
                let mut any = false;
                let mut all_sent = true;
                for d in on {
                    any = true;
                    all_sent &= ids.contains(&d.id);
                }
                any && all_sent
            })
            .map(|f| f.km)
            .sum()
    }
}

/// Whether the view read for `tag` still holds.
pub fn fresh(v: &FrontsView, world: &GameWorld, tag: &str, days: i64) -> bool {
    let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == tag) else {
        return false;
    };
    v.tag == tag
        && v.week == days / 7
        && world
            .war
            .fronts
            .of(ci as u16)
            .is_some_and(|cf| *cf == v.source)
}

pub fn read(
    world: &GameWorld,
    tag: &str,
    setup: &FightSetup,
    military: &Military,
    days: i64,
) -> Option<FrontsView> {
    let ci = world.countries.iter().position(|(_, c)| c.tag == tag)? as u16;
    let cf = world.war.fronts.of(ci)?;
    let rules = setup.fronts.as_deref()?;
    let tag_of = |c: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(c))
            .map_or_else(String::new, |(_, x)| x.tag.clone())
    };
    let line = bf_sim::war::fronts::contact(world, &world.war.fighting, &setup.neighbours, ci);
    // Who holds each state, for the enemy states next to a front.
    let regions = &world.econ.regions;
    let by_state: BTreeMap<u16, usize> = regions
        .iter()
        .enumerate()
        .map(|(i, r)| (r.state, i))
        .collect();
    let holder = |s: u16| {
        by_state
            .get(&s)
            .map(|&r| world.war.fighting.controller(r as u32, regions[r].market))
    };
    let enemies: BTreeSet<u16> = line.values().flatten().copied().collect();
    let width = |a: u16, b: u16| {
        setup
            .width_km
            .get(&(a.min(b), a.max(b)))
            .copied()
            .unwrap_or(Fixed::ONE)
            .to_f64_lossy()
    };
    // Km each own state of the line holds: its borders with enemy-held states.
    let state_km = |s: u16| -> f64 {
        setup.neighbours.get(&s).map_or(0.0, |near| {
            near.iter()
                .filter(|n| holder(**n).is_some_and(|h| enemies.contains(&h)))
                .map(|n| width(s, *n))
                .sum()
        })
    };
    // With who holds each, the front's own enemy first.
    let targets_of = |states: &[u16], enemy: u16| -> Vec<(u16, u16)> {
        let mut out: BTreeSet<(bool, u16, u16)> = BTreeSet::new();
        for s in states {
            for n in setup.neighbours.get(s).into_iter().flatten() {
                if let Some(h) = holder(*n).filter(|h| enemies.contains(h)) {
                    out.insert((h != enemy, *n, h));
                }
            }
        }
        out.into_iter().map(|(_, n, h)| (n, h)).collect()
    };
    // Men of a division: its share of its kind's formations.
    let cw = world.war.countries.get(usize::from(ci));
    let mut kind_men: BTreeMap<bf_sim::war::fronts::Kind, (i64, Fixed)> = BTreeMap::new();
    if let Some(cw) = cw {
        for f in &cw.formations {
            if military.types[f.unit as usize].domain != Domain::Land || f.colonial {
                continue;
            }
            let e = kind_men
                .entry(bf_sim::war::fronts::Kind::of(f))
                .or_insert((0, Fixed::ZERO));
            e.0 += bf_sim::war::state::men(military, f);
            e.1 += f.elements;
        }
    }
    let men_of = |d: &bf_sim::war::fronts::Division| -> u64 {
        kind_men.get(&d.kind).map_or(0, |&(men, el)| {
            if el.is_positive() {
                (Fixed::from_int(men) * (d.elements / el).min(Fixed::ONE))
                    .to_int_round()
                    .max(0) as u64
            } else {
                0
            }
        })
    };
    let mut places: Vec<Place> = cf.fronts.iter().map(|f| Place::Front(f.id)).collect();
    places.push(Place::Reserve);
    let capital = setup.capitals.get(tag).copied();
    let weeks = places
        .iter()
        .map(|from| {
            places
                .iter()
                .map(|to| {
                    if from == to {
                        0
                    } else {
                        bf_sim::war::fronts::transit_weeks(
                            rules,
                            cf,
                            &setup.centre_km,
                            capital,
                            *from,
                            *to,
                        )
                    }
                })
                .collect()
        })
        .collect();
    // The weeks of a division sent are in the world from the click (`SendDivisionsTimed`); a
    // command logged before them waits for the weekly step (`u16::MAX`), shown as unknown (0).
    let transit_of = |d: &bf_sim::war::fronts::Division| -> u16 {
        if d.transit == u16::MAX { 0 } else { d.transit }
    };
    let divisions: Vec<DivisionRow> = cf
        .divisions
        .iter()
        .map(|d| DivisionRow {
            id: d.id,
            unit: military
                .types
                .get(usize::from(d.kind.unit))
                .map_or_else(String::new, |t| t.key.clone()),
            generation: d.kind.generation,
            called_up: d.kind.called_up,
            men: men_of(d),
            place: d.place,
            transit: transit_of(d),
        })
        .collect();
    let fronts: Vec<FrontRow> = cf
        .fronts
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let on: Vec<&DivisionRow> = divisions
                .iter()
                .filter(|d| d.place == Place::Front(f.id))
                .collect();
            let targets = targets_of(&f.states, f.enemy);
            FrontRow {
                id: f.id,
                enemy: tag_of(f.enemy),
                states: f.states.clone(),
                km: f.states.iter().map(|s| state_km(*s)).sum(),
                men: on.iter().filter(|d| d.transit == 0).map(|d| d.men).sum(),
                attack: f.attack,
                exception: f.attack != world.war.fighting.posture(ci, f.enemy).unwrap_or(false),
                objective: f.objective,
                targets: targets.iter().map(|(s, _)| *s).collect(),
                others: targets
                    .iter()
                    .filter(|(_, h)| *h != f.enemy)
                    .map(|(s, h)| (*s, tag_of(*h)))
                    .collect(),
                divisions: on.len(),
                incoming: on
                    .iter()
                    .filter(|d| d.transit > 0)
                    .map(|d| (d.id, d.transit))
                    .collect(),
                colour: i % bf_ui_kit::palette::map::FRONTS.len(),
            }
        })
        .collect();
    let line_states: Vec<LineState> = line
        .iter()
        .map(|(s, es)| LineState {
            state: *s,
            enemies: es.iter().map(|e| tag_of(*e)).collect(),
            front: cf.front_of(*s),
            km: state_km(*s),
        })
        .collect();
    Some(FrontsView {
        tag: tag.to_owned(),
        source: cf.clone(),
        week: days / 7,
        enemies: enemies.iter().map(|e| tag_of(*e)).collect(),
        fronts,
        divisions,
        line: line_states,
        uncovered: cf.uncovered.clone(),
        reinforced: cf.reinforced,
        places,
        weeks,
    })
}
