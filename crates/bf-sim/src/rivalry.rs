//! The rivalry of two great powers of opposed regimes (GF1, `docs/relations.pt-BR.md`, "A
//! rivalidade entre potências"; switch `power_rivalry`).
//!
//! Two powers near in size, of opposed regimes, with no alliance and no common enemy, become
//! rivals after a shock: a war between great powers that ended, or a great power that fell. The
//! rivalry is a stock per pair that moves one step a year: up while the condition holds, once a
//! shock opened it, and down when it fails (the regime changes, one falls behind, they sign and
//! keep an agreement). It is kept in the world, for the measures of the day say that two powers
//! could be rivals, not for how long they have been.
//!
//! No pair is named: which powers become rivals comes from the world of the campaign, and a world
//! without a shock has none.

use std::sync::Arc;

use laplace_schelling::{Access, Cadence, HashState, StateHasher, System, TickCtx};
use serde::{Deserialize, Serialize};

use crate::game::GameWorld;
use crate::relations::{Relations, RelationsSetup};

/// `rivalry` of `data/diplomacy/relations.ron`. DESIGN VALUES.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RivalryRules {
    /// The regime term above which two powers are opposed, per mille.
    pub regime: i32,
    /// The least the smaller holds of the larger's power (CINC), per mille.
    pub near: u32,
    /// The years a shock leaves open.
    pub shock_years: i32,
    /// The step of a year, up or down, per mille.
    pub step: u16,
    /// What a great power keeps of its power from one January to the next, per mille; below it,
    /// it fell.
    pub fall: u32,
}

#[derive(Clone, Debug)]
pub struct RivalrySetup {
    pub rules: RivalryRules,
    pub relations: RelationsSetup,
    pub cat: Arc<crate::econ::Catalogue>,
    pub table: Option<Arc<crate::demography::communities::CommunityTable>>,
}

/// What the world keeps; empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rivalry {
    /// (a, b, rivalry 1 to 1000), a < b, sorted, each pair once.
    pub pairs: Vec<(u16, u16, u16)>,
    /// The great powers of the last January and their power (CINC), by country.
    pub powers: Vec<(u16, u32)>,
    /// The pairs of them at war last month, a < b, sorted.
    pub wars: Vec<(u16, u16)>,
    /// The year of the last shock.
    pub shock: Option<i32>,
}

impl Rivalry {
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
            && self.powers.is_empty()
            && self.wars.is_empty()
            && self.shock.is_none()
    }

    /// The rivalry of two countries, 0 to 1000.
    pub fn of(&self, a: u16, b: u16) -> i32 {
        let k = (a.min(b), a.max(b));
        self.pairs
            .binary_search_by_key(&k, |&(x, y, _)| (x, y))
            .map_or(0, |i| i32::from(self.pairs[i].2))
    }
}

impl HashState for Rivalry {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.pairs.len());
        for &(a, b, v) in &self.pairs {
            h.write_u16(a);
            h.write_u16(b);
            h.write_u16(v);
        }
        h.write_len(self.powers.len());
        for &(c, v) in &self.powers {
            h.write_u16(c);
            h.write_u32(v);
        }
        h.write_len(self.wars.len());
        for &(a, b) in &self.wars {
            h.write_u16(a);
            h.write_u16(b);
        }
        h.write_i64(self.shock.map_or(i64::MIN, i64::from));
    }
}

/// The pairs of the known great powers at war now.
fn wars_of(world: &GameWorld, powers: &[(u16, u32)]) -> Vec<(u16, u16)> {
    let great = |c: u16| powers.binary_search_by_key(&c, |p| p.0).is_ok();
    let mut out: Vec<(u16, u16)> = world
        .war
        .conflicts
        .wars
        .iter()
        .flat_map(|w| {
            w.side_a
                .iter()
                .flat_map(|&a| w.side_b.iter().map(move |&b| (a.min(b), a.max(b))))
        })
        .filter(|&(a, b)| great(a) && great(b))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// A month: whether a war between great powers ended.
pub fn month(world: &GameWorld, year: i32) -> Rivalry {
    let mut r = world.rivalry.clone();
    let wars = wars_of(world, &r.powers);
    if r.wars.iter().any(|w| wars.binary_search(w).is_err()) {
        r.shock = Some(year);
    }
    r.wars = wars;
    r
}

/// January, after the month: whether a great power fell since the last one, the year's step of
/// every pair, and the great powers of the year.
pub fn january(rules: &RivalryRules, mut r: Rivalry, rel: &Relations, year: i32) -> Rivalry {
    let cinc = |c: u16| {
        rel.countries
            .iter()
            .find(|x| x.country == c)
            .map_or(0, |x| x.cinc)
    };
    let fell = |&(c, before): &(u16, u32)| {
        u64::from(cinc(c)) * 1000 < u64::from(before) * u64::from(rules.fall)
    };
    if r.powers.iter().any(fell) {
        r.shock = Some(year);
    }
    let open = r.shock.is_some_and(|y| year - y <= rules.shock_years);
    let powers: Vec<(u16, u32)> = rel
        .countries
        .iter()
        .filter(|c| c.great_power)
        .map(|c| (c.country, c.cinc))
        .collect();
    let mut pairs = Vec::new();
    // A pair of powers with no term at all has no regime against the other either; one that
    // already has a rivalry is always in the measures, by the rivalry's own term.
    for p in &rel.pairs {
        let had = r.of(p.a, p.b) as u16;
        let power = |c: u16| {
            powers
                .binary_search_by_key(&c, |x| x.0)
                .map_or(0, |i| powers[i].1)
        };
        let (x, y) = (power(p.a), power(p.b));
        let holds = x > 0
            && y > 0
            && u64::from(x.min(y)) * 1000 >= u64::from(x.max(y)) * u64::from(rules.near)
            && p.terms.regime > rules.regime
            && p.terms.agreement == 0
            && p.terms.common_enemy == 0;
        let now = if holds && (open || had > 0) {
            had.saturating_add(rules.step).min(1000)
        } else {
            had.saturating_sub(rules.step)
        };
        if now > 0 {
            pairs.push((p.a, p.b, now));
        }
    }
    pairs.sort_unstable();
    r.pairs = pairs;
    r.powers = powers;
    r
}

/// The monthly step (`Switches::power_rivalry`); the measures are read once a year.
pub struct RivalryMonth {
    pub setup: Arc<RivalrySetup>,
}

impl System<GameWorld> for RivalryMonth {
    type Changes = Rivalry;

    fn name(&self) -> &'static str {
        "power_rivalry"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::demography::DEMOGRAPHY)
            .read(crate::polity::POLITY)
            .write(crate::war::state::WAR)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        let r = month(world, ctx.date.year);
        if ctx.date.month != 1 {
            return r;
        }
        let s = &self.setup;
        let rel = crate::relations::measure(
            &s.relations,
            &s.cat,
            world,
            s.table.as_deref(),
            ctx.date.year,
        );
        // The great powers of this January are at war this month too.
        let mut r = january(&s.rules, r, &rel, ctx.date.year);
        r.wars = wars_of(world, &r.powers);
        r
    }

    fn apply(&self, _ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        world.rivalry = changes;
    }
}
