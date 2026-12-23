//! The tension an agenda that rearms against a country makes between the two (GV1,
//! `docs/relations.pt-BR.md`, "A tensão das agendas"; switch `agenda_tension`, with
//! `history_agendas`).
//!
//! A government that wants land or a sphere at another's cost raises the hostility between them
//! before any formal claim. Only an agenda with `rearm` and a positive weight counts: one that
//! only watches a country, or holds itself back, makes no tension. The tension of a pair goes to
//! the agendas' weight a step a month while they hold, and fades by a share of itself a month
//! once they do not. It is kept in the world, for the condition alone says that an agenda holds,
//! not for how long.

use std::collections::BTreeMap;
use std::sync::Arc;

use laplace_schelling::{Access, Cadence, HashState, StateHasher, System, TickCtx};
use serde::{Deserialize, Serialize};

use crate::agendas::AgendasSetup;
use crate::claim_memory::faded;
use crate::game::GameWorld;

/// One per mille of an agenda's weight, in the unit the tension is kept in.
const POINT: u32 = 1000;

/// `agenda_tension` of `data/diplomacy/relations.ron`, per million a month.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TensionRules {
    /// The step up, a share of the agendas' weight.
    pub rise: u32,
    /// The share lost of what is above the weight.
    pub fall: u32,
}

#[derive(Clone, Debug)]
pub struct TensionSetup {
    pub rules: TensionRules,
    pub agendas: Arc<AgendasSetup>,
}

/// (country, target of its agendas, tension in thousandths of a point), sorted, each pair once;
/// empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgendaTension {
    pub pairs: Vec<(u16, u16, u32)>,
}

impl AgendaTension {
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// The tension the agendas of `a` make with `b`, 0 to 1000.
    pub fn of(&self, a: u16, b: u16) -> i32 {
        self.pairs
            .binary_search_by_key(&(a, b), |&(x, y, _)| (x, y))
            .map_or(0, |i| (self.pairs[i].2 / POINT).min(1000) as i32)
    }
}

impl HashState for AgendaTension {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.pairs.len());
        for &(a, b, v) in &self.pairs {
            h.write_u16(a);
            h.write_u16(b);
            h.write_u32(v);
        }
    }
}

/// The weight each (country, target) is under now, whole.
fn targets(setup: &TensionSetup, world: &GameWorld) -> BTreeMap<(u16, u16), u32> {
    let active = setup.agendas.active(world);
    let mut out = BTreeMap::new();
    for (a, _) in setup
        .agendas
        .agendas
        .iter()
        .zip(active)
        .filter(|(a, on)| *on && a.makes_tension())
    {
        for &t in &a.against {
            *out.entry((a.country, t)).or_insert(0u32) += a.weight.unsigned_abs().min(1000) * POINT;
        }
    }
    out
}

/// The tension of the start: whole for the agendas that already hold, whose governments have
/// been there for years.
pub fn start(setup: &TensionSetup, world: &GameWorld) -> AgendaTension {
    AgendaTension {
        pairs: targets(setup, world)
            .into_iter()
            .map(|((a, b), v)| (a, b, v))
            .collect(),
    }
}

/// The tension after a month.
pub fn month(setup: &TensionSetup, world: &GameWorld) -> AgendaTension {
    let goal = targets(setup, world);
    let mut now: BTreeMap<(u16, u16), u32> = world
        .agenda_tension
        .pairs
        .iter()
        .map(|&(a, b, v)| ((a, b), v))
        .collect();
    for &k in goal.keys() {
        now.entry(k).or_insert(0);
    }
    let pairs = now
        .into_iter()
        .filter_map(|((a, b), v)| {
            let to = goal.get(&(a, b)).copied().unwrap_or(0);
            let v = if v < to {
                let step = (u64::from(to) * u64::from(setup.rules.rise)).div_ceil(1_000_000);
                (u64::from(v) + step).min(u64::from(to)) as u32
            } else {
                to + faded(v - to, setup.rules.fall)
            };
            (v > 0).then_some((a, b, v))
        })
        .collect();
    AgendaTension { pairs }
}

/// The monthly step (`Switches::agenda_tension`).
pub struct AgendaTensionMonth {
    pub setup: Arc<TensionSetup>,
}

impl System<GameWorld> for AgendaTensionMonth {
    type Changes = AgendaTension;

    fn name(&self) -> &'static str {
        "agenda_tension"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::polity::POLITY)
            .write(crate::war::state::WAR)
    }

    fn compute(&self, _ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        month(&self.setup, world)
    }

    fn apply(&self, _ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        world.agenda_tension = changes;
    }
}
