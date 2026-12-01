//! What the decision to grant the citizen's status reads (CM3, switch `community_support`,
//! `docs/borders.pt-BR.md` section 12): the player's colonial units, each with its support and
//! mobilization against the marks of `independence.ron`, and its communities with their people,
//! the support for the movement, the movement's organization and the loyal one. Read once a
//! month, and again when a grant is given.

use bf_sim::borders::independence::IndependenceSetup;
use bf_sim::game::GameWorld;
use laplace_schelling::calendar::Date;

/// One community of a unit.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusLine {
    pub id: u16,
    /// Culture and religion keys (`culture-<key>`, `religion-<key>`).
    pub culture: String,
    pub religion: String,
    pub people: i64,
    /// Citizen already: no cause, nothing to grant.
    pub citizen: bool,
    /// Granted by the player and waiting for the next January 2nd.
    pub granted: bool,
    /// Per mille: the community behind the movement, the movement's organization in it, the
    /// organization loyal to the metropole.
    pub support: u16,
    pub organization: u16,
    pub rival: u16,
}

/// One colonial unit of the player's.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusUnit {
    /// Tag of the catalogue's candidate.
    pub unit: String,
    /// Map state ids of its regions.
    pub states: Vec<u16>,
    /// Per mille: the unit's support (the sum of its communities) and mobilization.
    pub support: u16,
    pub mobilized: u16,
    /// Most people first.
    pub lines: Vec<StatusLine>,
}

impl StatusUnit {
    /// Communities the player may still grant the status to.
    pub fn grantable(&self) -> usize {
        self.lines
            .iter()
            .filter(|l| !l.citizen && !l.granted)
            .count()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StatusView {
    pub month: (i32, u8),
    pub tag: String,
    /// The strongest movement first.
    pub units: Vec<StatusUnit>,
    /// Per mille of mobilization at which a unit demands an answer, and breaks away refused.
    pub demand_mark: u16,
    pub revolt_mark: u16,
    /// The loyal organization a grant builds, per mille (`rival_on_status`).
    pub rival_on_status: u16,
    /// Years the movement's support takes to halve once its cause is gone (`persistence`).
    pub half_life: u16,
    /// The year whose January 2nd acts on a grant given now.
    pub acts_in: i32,
    /// Grants waiting when read: one more reads the view again.
    pub grants: usize,
}

impl StatusView {
    pub fn grantable(&self) -> usize {
        self.units.iter().map(StatusUnit::grantable).sum()
    }
}

/// The units of country `tag`; `None` without a player, the independence rules or the support by
/// community (the decision does not show).
pub fn read(
    world: &GameWorld,
    setup: Option<&IndependenceSetup>,
    tag: Option<&str>,
    date: Date,
) -> Option<StatusView> {
    let setup = setup?;
    let cs = setup.community.as_ref()?;
    let tag = tag?;
    if world.community_support.is_empty() {
        return None;
    }
    let owner = world.countries.iter().position(|(_, c)| c.tag == tag)? as u16;
    let table = &cs.table;
    let units = world
        .independence
        .units
        .iter()
        .filter(|u| u.owner == owner)
        .filter_map(|u| {
            let lines = world.community_support.units.get(&u.key)?;
            let people = bf_sim::borders::independence::community_support(world, &u.key);
            let mut lines: Vec<StatusLine> = lines
                .iter()
                .filter(|l| l.id != bf_sim::demography::communities::OTHERS)
                .filter_map(|l| {
                    let (cu, re) = *table.catalogue.communities.get(usize::from(l.id))?;
                    Some(StatusLine {
                        id: l.id,
                        culture: table.catalogue.cultures.get(usize::from(cu))?.key.clone(),
                        religion: table.catalogue.religions.get(usize::from(re))?.key.clone(),
                        people: people.iter().find(|p| p.0 == l.id).map_or(0, |p| p.1),
                        citizen: l.citizen,
                        granted: world
                            .community_support
                            .grants
                            .iter()
                            .any(|(k, c)| *k == u.key && *c == l.id),
                        support: l.support,
                        organization: l.organization,
                        rival: l.rival,
                    })
                })
                .collect();
            lines.sort_by(|a, b| b.people.cmp(&a.people).then(a.id.cmp(&b.id)));
            let mut states: Vec<u16> = u
                .regions
                .iter()
                .filter_map(|r| world.econ.regions.get(*r as usize).map(|r| r.state))
                .collect();
            states.sort_unstable();
            states.dedup();
            Some(StatusUnit {
                unit: u.key.clone(),
                states,
                support: u.movement.support,
                mobilized: u.mobilized,
                lines,
            })
        })
        .filter(|u: &StatusUnit| !u.lines.is_empty())
        .collect::<Vec<_>>();
    // The units where the movement is strongest first: where a grant matters.
    let mut units = units;
    units.sort_by(|a, b| {
        b.support
            .cmp(&a.support)
            .then(b.mobilized.cmp(&a.mobilized))
            .then(a.unit.cmp(&b.unit))
    });
    Some(StatusView {
        month: (date.year, date.month),
        tag: tag.to_owned(),
        units,
        demand_mark: setup.rules.demand,
        revolt_mark: setup.rules.revolt,
        rival_on_status: setup.rules.community.rival_on_status,
        half_life: setup
            .borders
            .independence
            .and_then(|k| setup.politics.movements.get(k))
            .map_or(0, |k| k.persistence),
        acts_in: if (date.month, date.day) < (1, 2) {
            date.year
        } else {
            date.year + 1
        },
        grants: world.community_support.grants.len(),
    })
}
