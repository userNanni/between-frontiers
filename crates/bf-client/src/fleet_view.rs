//! The navy's task forces (MF1–MF6, `docs/war.pt-BR.md`, "Missões da frota"; switch
//! `fleet_missions`), for the war window's "Navy" tab: the ships by type, each task force with
//! its share of each type, its mission, where it is and its voyage (MF2), and what a mission may
//! name: the zones of the country's ports and its own gateway, each enemy and its gateway, and
//! the enemy's coastal states with the zones of their ports (MF4). Read when the forces or the
//! week change.

use bf_sim::game::GameWorld;
use bf_sim::war::Domain;
use bf_sim::war::catalogue::Military;
use bf_sim::war::sea::{FleetMission, SeaSetup, TaskForce};

/// A task force as the screen shows it: the enemy its mission names, by tag.
#[derive(Clone, Debug, PartialEq)]
pub struct ForceLine {
    pub force: TaskForce,
    pub enemy: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FleetScreen {
    /// The player's tag.
    pub me: String,
    /// At war with someone: the missions act only at war.
    pub at_war: bool,
    /// The ships by type key, the most first.
    pub ships: Vec<(String, i64)>,
    pub forces: Vec<ForceLine>,
    /// Zones a mission may name: its ports' and its own gateway, and each enemy's gateway.
    pub zones: Vec<u16>,
    pub own_gateway: Option<u16>,
    /// Each enemy: tag, its gateway zone.
    pub enemies: Vec<(String, Option<u16>)>,
    /// The enemy's coastal states: (state id, owner tag, the zones of its ports).
    pub coast: Vec<(u16, String, Vec<u16>)>,
    /// Zone keys by id (`sea-zone-<key>`), for the names.
    pub zone_keys: Vec<String>,
    /// What it was read from: the week and the task forces.
    pub signature: (i64, Vec<TaskForce>),
}

pub fn signature(world: &GameWorld, c: u16, days: i64) -> (i64, Vec<TaskForce>) {
    (
        days / 7,
        bf_sim::war::sea::forces_of(world, c).cloned().collect(),
    )
}

/// The player's navy, or `None` without the missions, a sea graph or ships.
pub fn read(
    world: &GameWorld,
    me: &str,
    sea: &SeaSetup,
    military: &Military,
    days: i64,
) -> Option<FleetScreen> {
    if !sea.missions {
        return None;
    }
    let ci = world.countries.iter().position(|(_, c)| c.tag == me)?;
    let c = ci as u16;
    let cw = world.war.countries.get(ci)?;
    let mut ships: Vec<(String, i64)> = Vec::new();
    for f in &cw.formations {
        let Some(t) = military.types.get(usize::from(f.unit)) else {
            continue;
        };
        if t.domain != Domain::Sea {
            continue;
        }
        let n = f.elements.to_int_floor();
        match ships.iter_mut().find(|(k, _)| *k == t.key) {
            Some(e) => e.1 += n,
            None => ships.push((t.key.clone(), n)),
        }
    }
    ships.retain(|(_, n)| *n > 0);
    ships.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let tag = |i: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(i))
            .map_or_else(String::new, |(_, c)| c.tag.clone())
    };
    let d = laplace_schelling::calendar::Date::from_days(days);
    let date = format!("{:04}-{:02}-{:02}", d.year, d.month, d.day);
    let v = bf_sim::war::sea::fleet_view(sea, world, c, &date);
    let enemies: Vec<(String, Option<u16>)> =
        v.gateways.iter().map(|&(e, g)| (tag(e), g)).collect();
    let mut zones: Vec<u16> = v.ports.clone();
    zones.extend(v.own_gateway);
    zones.extend(v.gateways.iter().filter_map(|g| g.1));
    for f in &v.forces {
        zones.extend(f.at);
        zones.extend(f.mission.zone());
    }
    zones.sort_unstable();
    zones.dedup();
    // The enemies' coastal states, with the zones of their ports (MF4).
    let enemy_idx: Vec<u16> = v.gateways.iter().map(|g| g.0).collect();
    let mut coast = Vec::new();
    for r in world
        .econ
        .regions
        .iter()
        .filter(|r| enemy_idx.contains(&r.market))
    {
        let ports: Vec<u16> = sea.graph.ports_of(r.state).iter().map(|p| p.0).collect();
        if !ports.is_empty() {
            coast.push((r.state, tag(r.market), ports));
        }
    }
    Some(FleetScreen {
        me: me.to_owned(),
        at_war: !v.gateways.is_empty(),
        ships,
        forces: v
            .forces
            .into_iter()
            .map(|f| {
                let enemy = match f.mission {
                    FleetMission::Blockade { enemy } | FleetMission::AttackTrade { enemy, .. } => {
                        Some(tag(enemy))
                    }
                    _ => None,
                };
                ForceLine { force: f, enemy }
            })
            .collect(),
        zones,
        own_gateway: v.own_gateway,
        enemies,
        coast,
        zone_keys: sea.graph.file.zones.iter().map(|z| z.key.clone()).collect(),
        signature: signature(world, c, days),
    })
}

impl FleetScreen {
    /// The key of zone `id` (1-based), for `sea-zone-<key>`.
    pub fn zone_key(&self, id: u16) -> Option<&str> {
        self.zone_keys
            .get(usize::from(id).checked_sub(1)?)
            .map(String::as_str)
    }
}
