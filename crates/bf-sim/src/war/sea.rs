//! The war at sea, minimal (slice C2; `docs/war.pt-BR.md`, "Mar e ar"). Behind `Switches::war`,
//! and run only while a war is open.
//!
//! - **Fleets.** Every country at war keeps its navy in one sea zone, with the fixed mission
//!   "control" (S1, the player's missions, is the next slice). Stronger on the surface than its
//!   main enemy, it takes station at that enemy's gateway zone, the zone most of the enemy's
//!   shortest sea routes to the other countries' ports pass (Germany's is the North Sea): it
//!   blockades. Weaker, it stays at its own gateway: a fleet in being.
//! - **Battle.** A zone with fleets of countries at war with each other is fought with
//!   `naval_step`; ships sunk come off the formations.
//! - **Control.** The country with the most surface power left in a zone holds it.
//! - **Blockade, by pair.** The pair (B, X) is cut when its cheaper way is by sea
//!   (`Geography::by_sea`) and no sea route from B's ports reaches X's with the zones B's enemies
//!   hold closed. A pair by land, or with a free route (Germany and Sweden by the Baltic while
//!   the North Sea is British), stays open. The trade reads [`super::fight::blockaded_pairs`].
//!
//! Everything is integer fixed point and free of randomness.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::calc::{NavalSide, ShipGroup, naval_step};
use super::catalogue::{Domain, Military};
use crate::game::GameWorld;
use crate::sea::{RouteOptions, SeaGraph};

/// What the war at sea needs, built at load.
#[derive(Clone, Debug)]
pub struct SeaSetup {
    pub graph: Arc<SeaGraph>,
    /// For `by_sea`: the cheaper way between two markets.
    pub geo: Arc<crate::econ::trade::Geography>,
    /// The player's fleet missions are read (`Switches::fleet_missions`); off, every navy
    /// follows the natural rule.
    pub missions: bool,
    /// `data/military/fleet.ron`, with the missions.
    pub rules: Option<FleetRules>,
    /// CF1 (`Switches::fleet_fuel`): the navy's supply is the fuel its market delivered.
    pub fuel: Option<Arc<super::fleet_fuel::FleetFuel>>,
    /// FN14 (`Switches::ai_fleet`): a navy without a player and without task forces escorts its
    /// own trade when it is cut, and raids the enemy's with its submarines when weaker on the
    /// surface ([`ai_parts`]).
    pub ai_fleet: bool,
}

/// `data/military/fleet.ron` (switch `fleet_missions`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetRules {
    /// MF2: the distance a task force sails in a week.
    pub km_per_week: u32,
    /// MF4: per mille of a bombarding task force's guns (surface gun power) that joins the land
    /// segment's fire.
    pub bombard_per_mille: u32,
}

/// A task force's mission (the owner's MF1 to MF5; `GameCommand::SetFleetMission`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FleetMission {
    /// The natural rule: stronger than the main enemy, it blockades the enemy's gateway zone;
    /// weaker, it stays at its own.
    #[default]
    Natural,
    /// It holds the zone given: it fights whoever is there at war with it, and the stronger
    /// surface left controls the zone.
    Control { zone: u16 },
    /// It holds the gateway zone of the enemy given (`gateway`), stronger or not.
    Blockade { enemy: u16 },
    /// It stays in port: no battle, no loss, no control.
    InPort,
    /// MF3: it escorts its own convoys in the zone: while at least as strong on the surface as
    /// the enemy present, the zone does not close the country's own pairs.
    Escort { zone: u16 },
    /// MF4: it bombards the enemy coastal `state` from the zone: while the country controls the
    /// zone, its guns join that state's land segment.
    Bombard { zone: u16, state: u16 },
    /// MF5: its submarines raid the enemy's trade in the zone: while they are left after the
    /// enemy's escort, the enemy's pairs through the zone are cut, without surface control.
    AttackTrade { zone: u16, enemy: u16 },
}

impl FleetMission {
    /// The zone the mission names, if it names one.
    pub fn zone(self) -> Option<u16> {
        match self {
            Self::Control { zone }
            | Self::Escort { zone }
            | Self::Bombard { zone, .. }
            | Self::AttackTrade { zone, .. } => Some(zone),
            _ => None,
        }
    }
}

/// The mission as a command gives it, the enemy by tag.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FleetOrder {
    Natural,
    Control { zone: u16 },
    Blockade { enemy: String },
    InPort,
    Escort { zone: u16 },
    Bombard { zone: u16, state: u16 },
    AttackTrade { zone: u16, enemy: String },
}

/// A task force (MF1): a share of each type of a country's ships, with a mission. The ships no
/// task force takes follow the natural rule.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskForce {
    pub country: u16,
    /// The country's own number for it.
    pub id: u16,
    /// (unit type key, per mille of the country's ships of that type), sorted.
    pub share: Vec<(String, u16)>,
    pub mission: FleetMission,
    /// The zone where it is; `None` before its first station (it sails from its own gateway).
    pub at: Option<u16>,
    /// MF2: the zone it sails to and the weeks left; it does not fight on the way.
    pub sailing: Option<(u16, u16)>,
}

impl HashState for TaskForce {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u16(self.country);
        h.write_u16(self.id);
        h.write_len(self.share.len());
        for (k, v) in &self.share {
            h.write_str(k);
            h.write_u16(*v);
        }
        let (tag, a, b) = match self.mission {
            FleetMission::Natural => (0, 0, 0),
            FleetMission::Control { zone } => (1, zone, 0),
            FleetMission::Blockade { enemy } => (2, enemy, 0),
            FleetMission::InPort => (3, 0, 0),
            FleetMission::Escort { zone } => (4, zone, 0),
            FleetMission::Bombard { zone, state } => (5, zone, state),
            FleetMission::AttackTrade { zone, enemy } => (6, zone, enemy),
        };
        h.write_u8(tag);
        h.write_u16(a);
        h.write_u16(b);
        h.write_u16(self.at.unwrap_or(u16::MAX));
        let (z, w) = self.sailing.unwrap_or((u16::MAX, 0));
        h.write_u16(z);
        h.write_u16(w);
    }
}

/// The task forces of country `c`.
pub fn forces_of(world: &GameWorld, c: u16) -> impl Iterator<Item = &TaskForce> {
    world
        .war
        .fleet_missions
        .iter()
        .filter(move |t| t.country == c)
}

/// The mission of country `c`'s whole navy when one task force takes all of it, else the
/// natural rule (the screen's summary).
pub fn mission_of(world: &GameWorld, c: u16) -> FleetMission {
    forces_of(world, c)
        .next()
        .map_or(FleetMission::Natural, |t| t.mission)
}

/// Sets task force `force` of `tag`: its share of each type of ship and its mission. An empty
/// share, or the natural rule with the whole navy, takes it off the list. An enemy unknown, or a
/// zone outside the graph, leaves it as it was. A new zone starts the voyage on the next week.
pub fn set_mission(
    world: &mut GameWorld,
    tag: &str,
    force: u16,
    share: &[(String, u16)],
    order: &FleetOrder,
    zones: Option<usize>,
) {
    let index = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
    let Some(c) = index(tag) else { return };
    let c = c as u16;
    let bad_zone = |z: u16| zones.is_some_and(|n| usize::from(z) > n);
    let enemy = |e: &str| index(e).filter(|&e| e as u16 != c).map(|e| e as u16);
    let mission = match order {
        FleetOrder::Natural => FleetMission::Natural,
        FleetOrder::InPort => FleetMission::InPort,
        FleetOrder::Control { zone } if !bad_zone(*zone) => FleetMission::Control { zone: *zone },
        FleetOrder::Escort { zone } if !bad_zone(*zone) => FleetMission::Escort { zone: *zone },
        FleetOrder::Bombard { zone, state } if !bad_zone(*zone) => FleetMission::Bombard {
            zone: *zone,
            state: *state,
        },
        FleetOrder::Blockade { enemy: e } => match enemy(e) {
            Some(e) => FleetMission::Blockade { enemy: e },
            None => return,
        },
        FleetOrder::AttackTrade { zone, enemy: e } if !bad_zone(*zone) => match enemy(e) {
            Some(e) => FleetMission::AttackTrade {
                zone: *zone,
                enemy: e,
            },
            None => return,
        },
        _ => return,
    };
    let mut share: Vec<(String, u16)> = share
        .iter()
        .filter(|(_, v)| *v > 0)
        .map(|(k, v)| (k.clone(), (*v).min(1000)))
        .collect();
    share.sort();
    share.dedup_by(|a, b| a.0 == b.0);
    let list = &mut world.war.fleet_missions;
    let pos = list.binary_search_by_key(&(c, force), |t| (t.country, t.id));
    let drop = share.is_empty() || (mission == FleetMission::Natural && force == 0);
    match pos {
        Ok(i) if drop => {
            list.remove(i);
        }
        Ok(i) => {
            list[i].share = share;
            list[i].mission = mission;
        }
        Err(_) if drop => {}
        Err(i) => list.insert(
            i,
            TaskForce {
                country: c,
                id: force,
                share,
                mission,
                at: None,
                sailing: None,
            },
        ),
    }
}

/// What the screen offers country `c`: its port zones and each enemy's gateway zone.
pub fn fleet_view(setup: &SeaSetup, world: &GameWorld, c: u16, date: &str) -> FleetView {
    let o = RouteOptions::open(date);
    let ports = all_ports(&setup.graph, world);
    let enemies: Vec<u16> = (0..world.countries.len() as u16)
        .filter(|&e| world.war.conflicts.at_war(c, e))
        .collect();
    FleetView {
        mission: mission_of(world, c),
        forces: forces_of(world, c).cloned().collect(),
        ports: port_zones(&setup.graph, world, c),
        own_gateway: gateway(&setup.graph, &ports, c, &o),
        gateways: enemies
            .into_iter()
            .map(|e| (e, gateway(&setup.graph, &ports, e, &o)))
            .collect(),
    }
}

/// The fleet's command as the screen reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FleetView {
    /// The first task force's mission, or the natural rule.
    pub mission: FleetMission,
    /// The country's task forces: share, mission, where they are, and the voyage (MF2).
    pub forces: Vec<TaskForce>,
    /// The zones of its ports, and its own gateway zone (where the natural rule keeps a weaker
    /// fleet).
    pub ports: Vec<u16>,
    pub own_gateway: Option<u16>,
    /// Each enemy at war with it, and that enemy's gateway zone (where a blockade stands).
    pub gateways: Vec<(u16, Option<u16>)>,
}

/// A navy at its station this week.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fleet {
    pub country: u16,
    pub zone: u16,
    pub ships: u64,
    /// The enemy whose gateway it holds (stronger: it blockades); `None` at home (weaker).
    pub against: Option<u16>,
}

/// The war at sea of the last week (`WarState::sea`); empty in peace.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeaWar {
    pub fleets: Vec<Fleet>,
    /// (zone, holder), sorted by zone: the zones with a fleet.
    pub control: Vec<(u16, u16)>,
    /// (blockader, blockaded), sorted: who cuts pairs of whom.
    pub blockades: Vec<(u16, u16)>,
    /// The trade pairs cut, (low, high), sorted.
    pub cut: Vec<(u16, u16)>,
}

impl SeaWar {
    pub fn is_empty(&self) -> bool {
        self.fleets.is_empty()
            && self.control.is_empty()
            && self.blockades.is_empty()
            && self.cut.is_empty()
    }

    /// The holder of `zone`, if a fleet holds it.
    pub fn holder(&self, zone: u16) -> Option<u16> {
        self.control
            .binary_search_by_key(&zone, |(z, _)| *z)
            .ok()
            .map(|i| self.control[i].1)
    }
}

impl HashState for SeaWar {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.fleets.len());
        for f in &self.fleets {
            h.write_u16(f.country);
            h.write_u16(f.zone);
            h.write_u64(f.ships);
            h.write_u16(f.against.unwrap_or(u16::MAX));
        }
        for list in [&self.control, &self.blockades, &self.cut] {
            h.write_len(list.len());
            for (a, b) in list {
                h.write_u16(*a);
                h.write_u16(*b);
            }
        }
    }
}

/// What a week at sea does: the new state and the ships lost, (country, type, generation,
/// ships): the ships sunk and the damage on those afloat, as a share of a ship (a damaged ship
/// is a ship out of action until the repair, which the yards' purchases pay for). By type and
/// generation, not by formation: the week's own step may reorder the formations before the
/// loss is applied.
#[derive(Clone, Debug, Default)]
pub struct SeaWeek {
    pub sea: SeaWar,
    pub sunk: Vec<(u16, u16, u8, Fixed)>,
    /// MF4: (country, enemy state, fire) the bombarding task forces add to the land segment.
    pub bombard: Vec<(u16, u16, Fixed)>,
    /// The task forces after the week (MF2's voyages), with the missions read.
    pub forces: Option<Vec<TaskForce>>,
}

/// The zones of a country's ports, sorted: of its metropolitan states, or of all its states
/// when it has no metropolitan coast.
pub fn port_zones(graph: &SeaGraph, world: &GameWorld, c: u16) -> Vec<u16> {
    let zones = |colonies: bool| -> Vec<u16> {
        let mut z: Vec<u16> = world
            .econ
            .regions
            .iter()
            .filter(|r| r.market == c && (colonies || !r.colony))
            .flat_map(|r| graph.ports_of(r.state).iter().map(|(z, _)| *z))
            .collect();
        z.sort_unstable();
        z.dedup();
        z
    };
    let metro = zones(false);
    if metro.is_empty() { zones(true) } else { metro }
}

/// The ports of every country with a coast, by market index.
fn all_ports(graph: &SeaGraph, world: &GameWorld) -> BTreeMap<u16, Vec<u16>> {
    (0..world.countries.len() as u16)
        .map(|c| (c, port_zones(graph, world, c)))
        .filter(|(_, z)| !z.is_empty())
        .collect()
}

/// A country's gateway: the zone most of its shortest sea routes to the other countries' ports
/// pass (ties to the lower id); `None` without a coast.
pub fn gateway(
    graph: &SeaGraph,
    ports: &BTreeMap<u16, Vec<u16>>,
    c: u16,
    o: &RouteOptions,
) -> Option<u16> {
    let sources = ports.get(&c)?;
    let (dist, prev) = graph.reach(sources, &BTreeSet::new(), o);
    let mut count: BTreeMap<u16, u32> = BTreeMap::new();
    for (&x, zones) in ports {
        if x == c {
            continue;
        }
        let Some(&end) = zones
            .iter()
            .filter(|z| dist[**z as usize] != u32::MAX)
            .min_by_key(|z| (dist[**z as usize], **z))
        else {
            continue;
        };
        let mut at = Some(end);
        while let Some(z) = at {
            *count.entry(z).or_default() += 1;
            at = prev[z as usize];
        }
    }
    count
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
        .map(|(z, _)| z)
        .or_else(|| sources.first().copied())
}

/// A country's ships by formation: (formation index, group).
fn navy(mil: &Military, world: &GameWorld, c: u16) -> Vec<(usize, ShipGroup)> {
    world
        .war
        .countries
        .get(c as usize)
        .map(|cw| {
            cw.formations
                .iter()
                .enumerate()
                .filter(|(_, f)| mil.types[f.unit as usize].domain == Domain::Sea)
                .filter_map(|(i, f)| {
                    let n = f.elements.to_int_floor().max(0) as u64;
                    (n > 0).then(|| (i, mil.ship_group(f.unit, f.generation as usize, n)))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn surface(groups: &[(usize, ShipGroup)]) -> Fixed {
    groups
        .iter()
        .filter(|(_, g)| !g.submerged)
        .map(|(_, g)| (g.gun + g.torpedo) * g.count as i64)
        .sum()
}

/// A squadron this week: a task force, or the ships no task force takes (`force: None`, the
/// natural rule).
struct Squadron {
    country: u16,
    groups: Vec<(usize, ShipGroup)>,
    zone: Option<u16>,
    against: Option<u16>,
    mission: FleetMission,
}

/// Ships by formation: (formation index, group).
pub type Groups = Vec<(usize, ShipGroup)>;

/// The ships of `n` split among the country's task forces by their shares of each type, the rest
/// to the natural rule: (task force index or `None`, groups).
fn split(
    mil: &Military,
    world: &GameWorld,
    c: u16,
    n: &[(usize, ShipGroup)],
    forces: &[(usize, &TaskForce)],
) -> Vec<(Option<usize>, Groups)> {
    let mut rest: Vec<(usize, ShipGroup)> = n.to_vec();
    let mut out = Vec::new();
    for &(ti, t) in forces {
        let mut groups = Vec::new();
        for (fi, g) in rest.iter_mut() {
            let unit = world.war.countries[c as usize].formations[*fi].unit;
            let key = &mil.types[unit as usize].key;
            let Some(&(_, per)) = t.share.iter().find(|(k, _)| k == key) else {
                continue;
            };
            let orig = n.iter().find(|(f, _)| f == fi).map_or(0, |(_, x)| x.count);
            let take = (orig * u64::from(per) / 1000).min(g.count);
            if take > 0 {
                let mut x = g.clone();
                x.count = take;
                g.count -= take;
                groups.push((*fi, x));
            }
        }
        out.push((Some(ti), groups));
    }
    rest.retain(|(_, g)| g.count > 0);
    out.push((None, rest));
    out
}

/// FN14: the zone where a raid on `enemy`'s trade cuts the most of its pairs by sea (partners at
/// peace with it whose every route would pass the zone), ties to the lower zone; `None` when no
/// zone cuts any.
pub fn raid_zone(
    graph: &SeaGraph,
    geo: &crate::econ::trade::Geography,
    ports: &BTreeMap<u16, Vec<u16>>,
    world: &GameWorld,
    enemy: u16,
    o: &RouteOptions,
) -> Option<u16> {
    let sources = ports.get(&enemy)?;
    let zones = graph.reach(sources, &BTreeSet::new(), o).0.len();
    let partners: Vec<&Vec<u16>> = ports
        .iter()
        .filter(|(x, _)| {
            **x != enemy
                && !world.war.conflicts.at_war(enemy, **x)
                && geo.by_sea(enemy as usize, **x as usize)
        })
        .map(|(_, z)| z)
        .collect();
    let mut best: Option<(usize, u16)> = None;
    for z in 0..zones as u16 {
        let blocked = BTreeSet::from([z]);
        let (dist, _) = graph.reach(sources, &blocked, o);
        let n = partners
            .iter()
            .filter(|zs| zs.iter().all(|q| dist[*q as usize] == u32::MAX))
            .count();
        if n > 0 && best.is_none_or(|(m, _)| n > m) {
            best = Some((n, z));
        }
    }
    best.map(|(_, z)| z)
}

/// FN14: a navy without a player, as the AI orders it: its submarines raid the trade of its
/// strongest enemy, at the zone that cuts the most of it ([`raid_zone`]), when it is weaker on
/// the surface; its surface ships
/// escort at its own gateway when its own trade was cut last week (`SeaWar::cut`), and follow
/// the natural rule otherwise. Each part as (groups, mission), the missions taken at once.
pub fn ai_parts(
    world: &GameWorld,
    c: u16,
    n: &[(usize, ShipGroup)],
    raid: Option<(u16, u16)>,
    gate: &mut dyn FnMut(u16) -> Option<u16>,
) -> Vec<(Groups, FleetMission)> {
    let (subs, surface): (Groups, Groups) = n.iter().cloned().partition(|(_, g)| g.submerged);
    let mut out = Vec::new();
    let mut rest = surface;
    match raid {
        Some((enemy, zone)) if !subs.is_empty() => {
            out.push((subs, FleetMission::AttackTrade { zone, enemy }));
        }
        _ => rest.extend(subs),
    }
    let cut = world.war.sea.cut.iter().any(|&(a, b)| a == c || b == c);
    let mission = match gate(c) {
        Some(zone) if cut => FleetMission::Escort { zone },
        _ => FleetMission::Natural,
    };
    if !rest.is_empty() {
        out.push((rest, mission));
    }
    out
}

/// One week of the war at sea. Pure: reads the world.
pub fn sea_week(setup: &SeaSetup, mil: &Military, world: &GameWorld, date: &str) -> SeaWeek {
    let mut out = SeaWeek::default();
    let wars = &world.war.conflicts.wars;
    if wars.is_empty() {
        return out;
    }
    let at_war = |a: u16, b: u16| world.war.conflicts.at_war(a, b);
    // FN14: the player's country, whose navy the AI does not order.
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .map(|i| i as u16);
    let fighting: BTreeSet<u16> = wars
        .iter()
        .flat_map(|w| w.side_a.iter().chain(&w.side_b).copied())
        .collect();
    let graph = &*setup.graph;
    let o = RouteOptions::open(date);
    let ports = all_ports(graph, world);
    let navies: BTreeMap<u16, Vec<(usize, ShipGroup)>> = fighting
        .iter()
        .map(|&c| (c, navy(mil, world, c)))
        .filter(|(_, n)| !n.is_empty())
        .collect();
    let power: BTreeMap<u16, Fixed> = navies.iter().map(|(&c, n)| (c, surface(n))).collect();
    let mut gateways: BTreeMap<u16, Option<u16>> = BTreeMap::new();
    let mut gate = |c: u16| {
        *gateways
            .entry(c)
            .or_insert_with(|| gateway(graph, &ports, c, &o))
    };
    // The task forces after the week (MF2's voyages), when the missions are read.
    let mut forces: Vec<TaskForce> = if setup.missions {
        world.war.fleet_missions.clone()
    } else {
        Vec::new()
    };
    let km_week = setup.rules.as_ref().map_or(0, |r| r.km_per_week).max(1);
    // Stations, squadron by squadron.
    let mut squadrons: Vec<Squadron> = Vec::new();
    for (&c, n) in &navies {
        let enemy = fighting
            .iter()
            .copied()
            .filter(|&e| at_war(c, e))
            .max_by(|a, b| {
                let pa = power.get(a).copied().unwrap_or(Fixed::ZERO);
                let pb = power.get(b).copied().unwrap_or(Fixed::ZERO);
                pa.cmp(&pb).then(b.cmp(a))
            });
        let mine = power[&c];
        let natural = |gate: &mut dyn FnMut(u16) -> Option<u16>| match enemy {
            Some(e) if mine > power.get(&e).copied().unwrap_or(Fixed::ZERO) => match gate(e) {
                Some(z) => (Some(z), Some(e)),
                None => (gate(c), None),
            },
            _ => (gate(c), None),
        };
        let mine_forces: Vec<(usize, &TaskForce)> = forces
            .iter()
            .enumerate()
            .filter(|(_, t)| t.country == c)
            .collect();
        // FN14: the AI's navy, without task forces, by its own rule.
        let parts: Vec<(Option<usize>, Groups, FleetMission)> =
            if setup.ai_fleet && mine_forces.is_empty() && Some(c) != player {
                let raid = enemy
                    .filter(|e| mine < power.get(e).copied().unwrap_or(Fixed::ZERO))
                    .filter(|_| n.iter().any(|(_, g)| g.submerged))
                    .and_then(|e| Some((e, raid_zone(graph, &setup.geo, &ports, world, e, &o)?)));
                ai_parts(world, c, n, raid, &mut gate)
                    .into_iter()
                    .map(|(g, m)| (None, g, m))
                    .collect()
            } else {
                split(mil, world, c, n, &mine_forces)
                    .into_iter()
                    .map(|(fi, g)| {
                        let m = fi.map_or(FleetMission::Natural, |i| forces[i].mission);
                        (fi, g, m)
                    })
                    .collect()
            };
        for (fi, groups, mission) in parts {
            if groups.is_empty() {
                continue;
            }
            let (target, against) = match mission {
                FleetMission::Natural => natural(&mut gate),
                FleetMission::InPort => (None, None),
                FleetMission::Blockade { enemy: e } if at_war(c, e) => match gate(e) {
                    Some(z) => (Some(z), Some(e)),
                    None => natural(&mut gate),
                },
                FleetMission::Blockade { .. } => natural(&mut gate),
                FleetMission::AttackTrade { zone, enemy: e } => (Some(zone), Some(e)),
                m => (m.zone(), None),
            };
            // MF2: a task force sails to a new zone for weeks by the distance, and does not
            // fight on the way. The natural rule's ships take station at once.
            let zone = match (fi, target) {
                (Some(i), Some(z)) => {
                    let t = &forces[i];
                    let from = t.at.or_else(|| gate(c));
                    match t.sailing {
                        Some((to, w)) if to == z && w > 1 => {
                            forces[i].sailing = Some((to, w - 1));
                            None
                        }
                        Some((to, _)) if to == z => {
                            forces[i].sailing = None;
                            forces[i].at = Some(z);
                            Some(z)
                        }
                        _ if from == Some(z) => {
                            forces[i].sailing = None;
                            forces[i].at = Some(z);
                            Some(z)
                        }
                        _ => {
                            let km = from.map_or(u32::MAX, |f| {
                                graph.reach(&[f], &BTreeSet::new(), &o).0[z as usize]
                            });
                            let weeks = if km == u32::MAX {
                                1
                            } else {
                                km.div_ceil(km_week).max(1)
                            };
                            forces[i].sailing = Some((z, u16::try_from(weeks).unwrap_or(u16::MAX)));
                            None
                        }
                    }
                }
                (Some(i), None) => {
                    forces[i].sailing = None;
                    None
                }
                (None, z) => z,
            };
            squadrons.push(Squadron {
                country: c,
                groups,
                zone,
                against,
                mission,
            });
        }
    }
    for q in &squadrons {
        if let Some(zone) = q.zone {
            out.sea.fleets.push(Fleet {
                country: q.country,
                zone,
                ships: q.groups.iter().map(|(_, g)| g.count).sum(),
                against: q.against,
            });
        }
    }
    // Battle and control, zone by zone: each country's squadrons there fight as one.
    let mut by_zone: BTreeMap<u16, Vec<u16>> = BTreeMap::new();
    for q in &squadrons {
        if let Some(z) = q.zone {
            let v = by_zone.entry(z).or_default();
            if !v.contains(&q.country) {
                v.push(q.country);
            }
        }
    }
    let groups_in = |c: u16, z: u16| -> Vec<(usize, ShipGroup)> {
        squadrons
            .iter()
            .filter(|q| q.country == c && q.zone == Some(z))
            .flat_map(|q| q.groups.iter().cloned())
            .collect()
    };
    // Surface power left by (zone, country), and submarines left of the raiders.
    let mut left: BTreeMap<(u16, u16), Fixed> = BTreeMap::new();
    let mut subs_left: BTreeMap<(u16, u16), u64> = BTreeMap::new();
    for (&zone, here) in &by_zone {
        for &c in here {
            let g = groups_in(c, zone);
            left.insert((zone, c), surface(&g));
            subs_left.insert(
                (zone, c),
                g.iter()
                    .filter(|(_, x)| x.submerged)
                    .map(|(_, x)| x.count)
                    .sum(),
            );
        }
        let zp = |c: &u16| left[&(zone, *c)];
        let lead = *here
            .iter()
            .max_by(|a, b| zp(a).cmp(&zp(b)).then(b.cmp(a)))
            .unwrap();
        let foes: Vec<u16> = here.iter().copied().filter(|&x| at_war(lead, x)).collect();
        if !foes.is_empty() {
            let friends: Vec<u16> = here
                .iter()
                .copied()
                .filter(|&x| !at_war(lead, x) && foes.iter().any(|&f| at_war(x, f)))
                .collect();
            let side = |members: &[u16]| -> (NavalSide, Vec<(u16, usize, bool, u64)>) {
                let mut groups = Vec::new();
                let mut index = Vec::new();
                let (mut trained, mut ships) = (Fixed::ZERO, 0i64);
                let mut fed = Fixed::ZERO;
                for &m in members {
                    // CF1: the fuel its market delivered; full without the switch.
                    let fill = setup
                        .fuel
                        .as_ref()
                        .map_or(Fixed::ONE, |x| x.fill(mil, world, m));
                    for (fi, g) in groups_in(m, zone) {
                        let t = world.war.countries[m as usize].formations[fi].training;
                        trained += t * g.count as i64;
                        fed += fill * g.count as i64;
                        ships += g.count as i64;
                        index.push((m, fi, g.submerged, g.count));
                        groups.push(g);
                    }
                }
                let training = if ships > 0 {
                    trained / Fixed::from_int(ships)
                } else {
                    Fixed::ONE
                };
                (
                    NavalSide {
                        groups,
                        training,
                        // The fuel delivered, by ship (CF1); full without the switch.
                        supply: if ships > 0 {
                            fed / Fixed::from_int(ships)
                        } else {
                            Fixed::ONE
                        },
                    },
                    index,
                )
            };
            let (sa, ia) = side(&friends.iter().copied().chain([lead]).collect::<Vec<_>>());
            let (sb, ib) = side(&foes);
            let r = naval_step(&mil.rules, [&sa, &sb]);
            for (i, (side_groups, index)) in [(&sa, &ia), (&sb, &ib)].into_iter().enumerate() {
                for (k, (m, fi, submerged, _)) in index.iter().enumerate() {
                    let g = &side_groups.groups[k];
                    let damaged = if g.tonnage.is_positive() {
                        r.damage_t[i][k] / g.tonnage
                    } else {
                        Fixed::ZERO
                    };
                    let n = Fixed::from_int(r.sunk[i][k] as i64) + damaged;
                    if *submerged {
                        let e = subs_left.entry((zone, *m)).or_default();
                        *e = e.saturating_sub(r.sunk[i][k]);
                    }
                    if n.is_positive() {
                        let f = &world.war.countries[*m as usize].formations[*fi];
                        out.sunk.push((*m, f.unit, f.generation, n));
                        if !g.submerged {
                            let lost = (g.gun + g.torpedo) * n;
                            if let Some(p) = left.get_mut(&(zone, *m)) {
                                *p = (*p - lost).max(Fixed::ZERO);
                            }
                        }
                    }
                }
            }
        }
        let holder = here
            .iter()
            .copied()
            .filter(|c| left[&(zone, *c)].is_positive())
            .max_by(|a, b| left[&(zone, *a)].cmp(&left[&(zone, *b)]).then(b.cmp(a)));
        if let Some(h) = holder {
            out.sea.control.push((zone, h));
        }
    }
    // MF5: raiders whose submarines are left cut the enemy's pairs through their zone.
    let mut raided: Vec<(u16, u16)> = Vec::new();
    // MF3: escorts at least as strong as the enemy present keep the zone open for their country.
    let mut escorted: Vec<(u16, u16)> = Vec::new();
    for q in &squadrons {
        let Some(zone) = q.zone else { continue };
        match q.mission {
            FleetMission::AttackTrade { enemy, .. }
                if at_war(q.country, enemy)
                    && subs_left.get(&(zone, q.country)).copied().unwrap_or(0) > 0 =>
            {
                raided.push((zone, enemy));
            }
            FleetMission::Escort { .. } => {
                let mine = left.get(&(zone, q.country)).copied().unwrap_or(Fixed::ZERO);
                let worst = by_zone[&zone]
                    .iter()
                    .filter(|&&x| at_war(x, q.country))
                    .map(|x| left[&(zone, *x)])
                    .max()
                    .unwrap_or(Fixed::ZERO);
                if mine >= worst {
                    escorted.push((zone, q.country));
                }
            }
            FleetMission::Bombard { state, .. } if out.sea.holder(zone) == Some(q.country) => {
                if let Some(r) = &setup.rules {
                    let guns: Fixed = q
                        .groups
                        .iter()
                        .filter(|(_, g)| !g.submerged)
                        .map(|(_, g)| g.gun * g.count as i64)
                        .sum();
                    out.bombard.push((
                        q.country,
                        state,
                        guns.mul_ratio(i64::from(r.bombard_per_mille), 1000),
                    ));
                }
            }
            _ => {}
        }
    }
    // The pairs cut: each country at war, with the zones its enemies hold closed, those its
    // escorts keep open opened, and the zones raided against it closed.
    let mut cut = Vec::new();
    let mut blockades = Vec::new();
    for &b in &fighting {
        let Some(sources) = ports.get(&b) else {
            continue;
        };
        let mut blocked: BTreeSet<u16> = out
            .sea
            .control
            .iter()
            .filter(|&&(_, h)| at_war(h, b))
            .map(|&(z, _)| z)
            .filter(|z| !escorted.contains(&(*z, b)))
            .collect();
        blocked.extend(raided.iter().filter(|(_, e)| *e == b).map(|(z, _)| *z));
        if blocked.is_empty() {
            continue;
        }
        let (dist, _) = graph.reach(sources, &blocked, &o);
        let mut any = false;
        for (&x, zones) in &ports {
            if x == b || at_war(b, x) || !setup.geo.by_sea(b as usize, x as usize) {
                continue;
            }
            if zones.iter().all(|z| dist[*z as usize] == u32::MAX) {
                cut.push((b.min(x), b.max(x)));
                any = true;
            }
        }
        if any {
            let mut by: BTreeSet<u16> = BTreeSet::new();
            for &(_, h) in out
                .sea
                .control
                .iter()
                .filter(|&&(z, h)| blocked.contains(&z) && at_war(h, b))
            {
                by.insert(h);
            }
            for &(z, _) in raided.iter().filter(|(_, e)| *e == b) {
                for q in squadrons.iter().filter(|q| {
                    q.zone == Some(z)
                        && matches!(q.mission, FleetMission::AttackTrade { enemy, .. } if enemy == b)
                }) {
                    by.insert(q.country);
                }
            }
            for a in by {
                blockades.push((a, b));
            }
        }
    }
    cut.sort_unstable();
    cut.dedup();
    blockades.sort_unstable();
    blockades.dedup();
    out.sea.cut = cut;
    out.sea.blockades = blockades;
    out.bombard.sort_unstable();
    if setup.missions {
        out.forces = Some(forces);
    }
    out
}

/// Takes the ships sunk off the formations of their type and generation, in formation order,
/// their equipment in proportion.
pub fn sink(world: &mut GameWorld, sunk: &[(u16, u16, u8, Fixed)]) {
    for &(c, unit, generation, n) in sunk {
        let Some(cw) = world.war.countries.get_mut(c as usize) else {
            continue;
        };
        let mut left = n;
        for f in cw
            .formations
            .iter_mut()
            .filter(|f| f.unit == unit && f.generation == generation)
        {
            if !left.is_positive() {
                break;
            }
            if !f.elements.is_positive() {
                continue;
            }
            let lost = left.min(f.elements);
            let keep = (f.elements - lost) / f.elements;
            f.elements -= lost;
            left -= lost;
            for e in &mut f.equipment {
                e.1 *= keep;
            }
        }
    }
    for cw in &mut world.war.countries {
        cw.formations.retain(|f| f.elements.is_positive());
    }
}
