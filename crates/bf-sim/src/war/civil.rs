//! The civil war with territory (FN2; `docs/war.pt-BR.md`, "Guerra civil"). Behind
//! `Switches::civil_war`, and the colonial war's switches (`war`).
//!
//! The colonial war inside a country. When the movement for a change of regime
//! (`regime_change`, `data/politics/movements.ron`) passes `mark` in a country whose legitimacy is
//! at most `legitimacy_max`, and the country has a rebel candidate (`pairs`), the rebels proclaim
//! themselves: the states where the government has the fewest soldiers per person (never its
//! capital) secede as the rebel country, until their people are the movement's share of the
//! country's. The next week the war opens as a colonial war does (`colonial::Colonial`): the
//! government demands the union back, the rebels fight with irregulars and with the share of
//! the government's land formations that goes over (`defect` times the movement).
//!
//! Two endings, as the colonial war's:
//! - the government gives up (its support below the peace threshold): the rebels win, the
//!   country takes the movement's form of government and the rebels' states go back to it
//!   (the rebel country is the country's new regime, not a new country);
//! - the rebels lose (the union, signed at the table): the movement starts again from
//!   `after_defeat` of its support at the proclamation.
//!
//! A civil war is a colonial record whose candidate is a rebel tag of `pairs`: the save keeps
//! no new field. Everything is integer fixed point and free of randomness.

use std::collections::BTreeMap;

use laplace_schelling::Date;
use serde::{Deserialize, Serialize};

use super::catalogue::{Domain, Military};
use super::colonial::{Colonial, ColonialSetup};
use super::state::{CountryWar, Formation};
use crate::game::GameWorld;

/// `colonial.civil` in `data/military/war.ron`; `None` with the switch off.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CivilRules {
    /// Support of the movement for a change of regime at the proclamation, per mille.
    pub mark: u16,
    /// The country's legitimacy at most this, per mille: a government that still answers the
    /// movements is not fought.
    pub legitimacy_max: u16,
    /// The share of the government's land formations that goes over, per mille, times the
    /// movement's support.
    pub defect: u32,
    /// After a defeat the movement starts again from this share of its support at the
    /// proclamation, per mille.
    pub after_defeat: u32,
    /// (country, rebel candidate) by tag.
    pub pairs: Vec<(String, String)>,
}

/// What the civil war needs, built at load from the rules and the politics.
#[derive(Clone, Debug)]
pub struct CivilSetup {
    pub rules: CivilRules,
    /// The movement for a change of regime, its goal (the form of government) and the group of
    /// the forms of government.
    pub movement: usize,
    pub regime: u16,
    pub group: usize,
    /// The capital state of each 1925 country, by tag.
    pub capitals: BTreeMap<String, u16>,
}

impl CivilSetup {
    /// The rebel tag of `country`, if it has one.
    pub fn rebels_of(&self, country: &str) -> Option<&str> {
        self.rules
            .pairs
            .iter()
            .find(|(c, _)| c == country)
            .map(|(_, r)| r.as_str())
    }

    /// Whether `unit` (a colonial record's candidate) is a rebel tag.
    pub fn is_rebel(&self, unit: &str) -> bool {
        self.rules.pairs.iter().any(|(_, r)| r == unit)
    }
}

fn tag(world: &GameWorld, m: u16) -> Option<String> {
    world
        .countries
        .iter()
        .nth(usize::from(m))
        .map(|(_, c)| c.tag.clone())
}

fn index_of(world: &GameWorld, t: &str) -> Option<u16> {
    world
        .countries
        .iter()
        .position(|(_, c)| c.tag == t)
        .map(|i| i as u16)
}

/// The movement's support in `c`, per mille (0 without politics).
pub fn support(s: &CivilSetup, world: &GameWorld, c: u16) -> u16 {
    world
        .politics
        .movements
        .get(usize::from(c))
        .and_then(|m| m.get(s.movement))
        .map_or(0, |m| m.support)
}

/// The states the rebels proclaim in `owner` with the movement at `support`: its metropolitan
/// states by the government's soldiers per person (fewest first; ties by state id), never the
/// capital, until their people reach `support` of the country's; one at least. Empty when the
/// country has the capital alone.
pub fn proclaimed(world: &GameWorld, owner: u16, capital: Option<u16>, support: u16) -> Vec<u16> {
    // (people, soldiers) by state.
    let mut by_state: BTreeMap<u16, (i64, i64)> = BTreeMap::new();
    for (i, r) in world.econ.regions.iter().enumerate() {
        if r.market != owner || r.colony {
            continue;
        }
        let e = by_state.entry(r.state).or_default();
        e.0 += r.population();
        e.1 += world.war.soldiers.get(i).copied().unwrap_or(0).max(0);
    }
    let all: i64 = by_state.values().map(|v| v.0).sum();
    let mut order: Vec<(u16, i64, i64)> = by_state
        .into_iter()
        .filter(|(s, _)| Some(*s) != capital)
        .map(|(s, (p, m))| (s, p, m))
        .collect();
    // Fewest soldiers per person first: m_a / p_a < m_b / p_b, cross-multiplied.
    order.sort_by(|a, b| {
        (i128::from(a.2) * i128::from(b.1.max(1)))
            .cmp(&(i128::from(b.2) * i128::from(a.1.max(1))))
            .then(a.0.cmp(&b.0))
    });
    let want = i128::from(all) * i128::from(support) / 1000;
    let mut people = 0i128;
    let mut out = Vec::new();
    for (s, p, _) in order {
        if !out.is_empty() && people >= want {
            break;
        }
        people += i128::from(p);
        out.push(s);
    }
    out.sort_unstable();
    out
}

/// A week of the civil wars: a proclamation where the movement passed its mark, and the war
/// for every rebel country that holds states and is not yet fought. Before `colonial::week`.
pub fn week(k: &ColonialSetup, s: &CivilSetup, mil: &Military, world: &mut GameWorld, date: Date) {
    for (country, rebels) in &s.rules.pairs {
        let (Some(owner), rebel) = (index_of(world, country), index_of(world, rebels)) else {
            continue;
        };
        let holds = |w: &GameWorld, m: u16| w.econ.regions.iter().any(|r| r.market == m);
        if !holds(world, owner) {
            continue;
        }
        match rebel.filter(|&r| holds(world, r)) {
            Some(r) => open(k, s, mil, world, owner, r, date),
            None => proclaim(k, s, world, owner, country, rebels),
        }
    }
}

/// The rebels proclaim themselves in `owner` if the movement passed the mark, the legitimacy is
/// low enough, the government does not already have the movement's form of government and the
/// country is at no war.
fn proclaim(
    k: &ColonialSetup,
    s: &CivilSetup,
    world: &mut GameWorld,
    owner: u16,
    country: &str,
    rebels: &str,
) {
    let r = &s.rules;
    let c = usize::from(owner);
    let support = support(s, world, owner);
    let legitimacy = world.politics.legitimacy.get(c).copied().unwrap_or(1000);
    let regime = world
        .politics
        .laws
        .get(c)
        .and_then(|l| l.get(s.group))
        .copied()
        .flatten();
    if support < r.mark
        || legitimacy > r.legitimacy_max
        || regime == Some(s.regime)
        || super::budget::at_war(world, c)
    {
        return;
    }
    let queued =
        world.borders.pending.iter().any(
            |op| matches!(op, crate::borders::op::Operation::Secede { tag, .. } if tag == rebels),
        );
    if queued {
        return;
    }
    let states = proclaimed(world, owner, s.capitals.get(country).copied(), support);
    let names: Vec<String> = states
        .iter()
        .filter_map(|st| k.names.get(st))
        .cloned()
        .collect();
    if names.is_empty() {
        return;
    }
    world
        .borders
        .pending
        .push(crate::borders::op::Operation::Secede {
            from: country.to_owned(),
            states: names,
            tag: rebels.to_owned(),
            overlord: None,
            signatories: Vec::new(),
            terms: Default::default(),
        });
}

/// Opens the war of the rebels `rebel` against `owner`, once.
fn open(
    k: &ColonialSetup,
    s: &CivilSetup,
    mil: &Military,
    world: &mut GameWorld,
    owner: u16,
    rebel: u16,
    date: Date,
) {
    if world.war.colonial.iter().any(|c| c.colony == rebel)
        || world.war.conflicts.at_war(owner, rebel)
    {
        return;
    }
    let (Some(a), Some(b)) = (tag(world, owner), tag(world, rebel)) else {
        return;
    };
    // The whole country: the government's metropolitan regions and the rebels'.
    let regions: Vec<u32> = world
        .econ
        .regions
        .iter()
        .enumerate()
        .filter(|(_, r)| (r.market == owner && !r.colony) || r.market == rebel)
        .map(|(i, _)| i as u32)
        .collect();
    let kept: Vec<u32> = regions
        .iter()
        .copied()
        .filter(|&r| world.econ.regions[r as usize].market == owner)
        .collect();
    // The movement at the proclamation: the government's movement, copied to the rebels at
    // their birth and unchanged since.
    let mobilization = support(s, world, owner).max(support(s, world, rebel));
    let wid = super::crisis::open_war(
        world,
        vec![owner],
        vec![rebel],
        u32::MAX,
        super::colonial::union_demand(&a, &b),
        date,
        false,
    );
    defect(s, mil, world, owner, rebel, mobilization);
    super::colonial::birth_irregulars(k, mil, world, rebel, &regions, mobilization);
    let armed = world
        .war
        .countries
        .get(rebel as usize)
        .map_or(0, |cw| super::colonial::irregulars(mil, k.irregular, cw).1);
    world.war.colonial.push(Colonial {
        war: wid,
        owner,
        colony: rebel,
        unit: b,
        regions,
        kept,
        landed: 0,
        by_land: true,
        mobilization,
        peace: false,
        armed,
        tied: 0,
        commitment: 0,
        wanted: None,
        goal: 0,
        cap: 0,
        cut: None,
    });
}

/// The share of the government's land formations that goes over to the rebels: `defect` times
/// the movement, of every land formation (the colonial ones stay in the colonies).
fn defect(
    s: &CivilSetup,
    mil: &Military,
    world: &mut GameWorld,
    owner: u16,
    rebel: u16,
    mobilization: u16,
) {
    let n = world.countries.len().max(world.war.countries.len());
    world.war.countries.resize_with(n, CountryWar::default);
    let per_mille = (u64::from(s.rules.defect) * u64::from(mobilization) / 1000).min(1000);
    if per_mille == 0 {
        return;
    }
    let share = laplace_schelling::Fixed::from_ratio(per_mille as i64, 1000);
    let mut gone = Vec::new();
    if let Some(cw) = world.war.countries.get_mut(owner as usize) {
        for f in cw
            .formations
            .iter_mut()
            .filter(|f| !f.colonial && mil.types[f.unit as usize].domain == Domain::Land)
        {
            let take = f.elements * share;
            if !take.is_positive() {
                continue;
            }
            let part = take / f.elements;
            let equipment: Vec<(u16, laplace_schelling::Fixed)> =
                f.equipment.iter().map(|(g, q)| (*g, *q * part)).collect();
            for (e, (_, q)) in f.equipment.iter_mut().zip(&equipment) {
                e.1 -= *q;
            }
            f.elements -= take;
            gone.push(Formation {
                unit: f.unit,
                generation: f.generation,
                elements: take,
                colonial: false,
                called_up: f.called_up,
                equipment,
                training: f.training,
                raised: true,
            });
        }
        cw.formations.retain(|f| f.elements.is_positive());
    }
    if let Some(cw) = world.war.countries.get_mut(rebel as usize) {
        cw.formations.extend(gone);
    }
}

/// The rebels won (the government gave up): the country takes the movement's form of
/// government, and the rebels' states go back to it.
pub fn won(s: &CivilSetup, world: &mut GameWorld, c: &Colonial, date: Date) {
    let (Some(owner), Some(rebels)) = (tag(world, c.owner), tag(world, c.colony)) else {
        return;
    };
    let o = usize::from(c.owner);
    if let Some(slot) = world
        .politics
        .laws
        .get_mut(o)
        .and_then(|l| l.get_mut(s.group))
        && let Some(from) = *slot
        && from != s.regime
    {
        *slot = Some(s.regime);
        world.politics.changes.push(crate::polity::LawChangeRecord {
            date,
            country: c.owner,
            from,
            to: s.regime,
            by: crate::polity::Enactor::Movement(s.movement as u16),
        });
    }
    if world.econ.regions.iter().any(|r| r.market == c.colony) {
        world
            .borders
            .pending
            .push(crate::borders::op::Operation::Annex {
                from: rebels,
                into: owner,
                colony: false,
                terms: Default::default(),
            });
    }
}

/// The rebels lost (the union went through): the movement starts again from `after_defeat` of
/// its support at the proclamation.
pub fn lost(s: &CivilSetup, world: &mut GameWorld, c: &Colonial) {
    let support = (u32::from(c.mobilization) * s.rules.after_defeat / 1000).min(1000) as u16;
    if let Some(m) = world
        .politics
        .movements
        .get_mut(usize::from(c.owner))
        .and_then(|m| m.get_mut(s.movement))
    {
        m.support = m.support.min(support);
    }
}
