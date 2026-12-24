//! H4, the casus belli (switch `casus_belli`; `docs/history-rails.pt-BR.md`, HR1 and HR2): a
//! demand comes with a casus belli when the side that demands holds one of three against the
//! target:
//! - a **cause**, a breach the target committed against it (`TreatyState::cause`, as before);
//! - an **open claim** of `claims.ron` (HR1);
//! - a **war milestone** of an open historical entry (`history_entries`, a milestone with
//!   `casus_belli`) not reached yet.
//!
//! A demand without one is still allowed (W1), but it costs (HR2):
//! - the general reputation of the side that demands grows by `reputation` per mille of its GDP
//!   of last year, as a breach would (only with `Switches::reputation`, which keeps it);
//! - the others' grudge against it grows by `grudge` (0 to 1000) and falls by `decay` of itself
//!   a month; it enters the relations as its own term (`relations.ron`, `weights.pretext`).
//!
//! The pairs with a casus belli are gathered once a month (the causes, the claims and the
//! entries), so the AI (IA13) reads them without going over the causes for every pair; a
//! demand reads the causes of the day too, as before. With the switch off nothing is kept and a
//! demand's casus belli is the cause alone.

use std::collections::BTreeMap;
use std::sync::Arc;

use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use laplace_schelling::{Date, Fixed};
use serde::{Deserialize, Serialize};

use crate::game::GameWorld;

/// `data/diplomacy/relations.ron`, `casus_belli`. DESIGN VALUES.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasusBelliRules {
    /// The general reputation a demand without a casus belli costs, per mille of the
    /// demander's GDP of last year.
    pub reputation: u32,
    /// The others' grudge (0 to 1000) it adds against the demander.
    pub grudge: u16,
    /// Share of the grudge lost a month, per mille; at least one.
    pub decay: u32,
}

/// The rules with what the monthly step reads.
#[derive(Clone, Debug)]
pub struct CasusBelliSetup {
    pub rules: CasusBelliRules,
    /// The territorial claims (`RelationsSetup::claims`): (claimant, holder, from, until).
    pub claims: Vec<(u16, u16, i32, Option<i32>)>,
    /// The land behind them (`Switches::claim_land`).
    pub claim_land: Arc<crate::relations::ClaimLand>,
    /// The historical entries, with `history_entries` on.
    pub entries: Option<Arc<crate::history_entries::EntriesSetup>>,
}

/// Where a casus belli comes from, in the order it is looked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Source {
    Cause,
    Claim,
    Entry,
}

/// What the switch keeps; empty with it off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasusBelliState {
    /// The switch, set when the world is made (as `TreatyState::reputation_on`).
    pub on: bool,
    /// The pairs (holder, against) with a casus belli on the first of the month, sorted, each
    /// with its first source.
    pub open: Vec<(u16, u16, Source)>,
    /// The demands without a casus belli not yet charged: (by, target).
    pub pending: Vec<(u16, u16)>,
    /// The others' grudge against each country (market index), 0 to 1000.
    pub grudge: Vec<u16>,
}

impl CasusBelliState {
    pub fn is_empty(&self) -> bool {
        !self.on && self.open.is_empty() && self.pending.is_empty() && self.grudge.is_empty()
    }

    /// The casus belli of `by` against `to` gathered this month.
    pub fn of(&self, by: u16, to: u16) -> Option<Source> {
        self.open
            .binary_search_by_key(&(by, to), |&(a, b, _)| (a, b))
            .ok()
            .map(|i| self.open[i].2)
    }

    /// The others' grudge against `c`, 0 to 1000.
    pub fn grudge(&self, c: u16) -> u16 {
        self.grudge.get(usize::from(c)).copied().unwrap_or(0)
    }
}

impl HashState for CasusBelliState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u8(u8::from(self.on));
        h.write_len(self.open.len());
        for &(a, b, s) in &self.open {
            h.write_u16(a);
            h.write_u16(b);
            h.write_u8(s as u8);
        }
        h.write_len(self.pending.len());
        for &(a, b) in &self.pending {
            h.write_u16(a);
            h.write_u16(b);
        }
        h.write_len(self.grudge.len());
        for &g in &self.grudge {
            h.write_u16(g);
        }
    }
}

fn tag(world: &GameWorld, c: u16) -> String {
    world
        .countries
        .iter()
        .nth(usize::from(c))
        .map(|(_, x)| x.tag.clone())
        .unwrap_or_default()
}

/// The casus belli of `by` against `to` now: a cause of the day, or one gathered this month
/// (none with the switch off).
pub fn source(world: &GameWorld, by: u16, to: u16) -> Option<Source> {
    if world
        .treaties
        .cause(&tag(world, by), &tag(world, to))
        .is_positive()
    {
        return Some(Source::Cause);
    }
    world.casus_belli.of(by, to)
}

/// The pairs with a casus belli on `date`: the causes, the open claims, and the war milestones
/// of the open entries not reached yet; sorted, the first source of each pair.
pub fn gather(setup: &CasusBelliSetup, world: &GameWorld, date: Date) -> Vec<(u16, u16, Source)> {
    let index: BTreeMap<&str, u16> = world
        .countries
        .iter()
        .enumerate()
        .map(|(i, (_, c))| (c.tag.as_str(), i as u16))
        .collect();
    let mut out: Vec<(u16, u16, Source)> = Vec::new();
    for c in &world.treaties.causes {
        if c.value.is_positive()
            && let (Some(&a), Some(&b)) =
                (index.get(c.holder.as_str()), index.get(c.against.as_str()))
        {
            out.push((a, b, Source::Cause));
        }
    }
    let year = date.year;
    for &(a, b, from, until) in &setup.claims {
        if from <= year && until.is_none_or(|u| year <= u) && setup.claim_land.weighs(world, a, b) {
            out.push((a, b, Source::Claim));
        }
    }
    if let Some(e) = &setup.entries {
        for (def, st) in e.entries.iter().zip(&world.history_entries.entries) {
            if st.opened.is_none() || st.closed.is_some() {
                continue;
            }
            for (target, reached) in def.casus_belli.iter().zip(&st.milestones) {
                if let Some(t) = target
                    && reached.is_none()
                {
                    out.push((def.country as u16, *t, Source::Entry));
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup_by_key(|x| (x.0, x.1));
    out
}

/// One casus belli in detail, for a screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detail {
    Cause,
    /// The claim: its last year (`None`: without an end) and the claimed states the target
    /// holds, by id; empty when `claims.ron` names none.
    Claim {
        until: Option<i32>,
        states: Vec<u16>,
    },
    /// The war milestone: indices of the entry and of its milestone in
    /// `data/history/entries.ron`.
    Entry {
        entry: usize,
        milestone: usize,
    },
}

/// Every casus belli `by` holds on `date`, with its target, by target and in the order of
/// [`Source`]: what [`gather`] keeps only the first of. Without `setup` (the switch off) the
/// causes alone. A pure reading: no system uses it.
pub fn details(
    setup: Option<&CasusBelliSetup>,
    world: &GameWorld,
    date: Date,
    by: u16,
) -> Vec<(u16, Detail)> {
    let me = tag(world, by);
    let mut out: Vec<(u16, Detail)> = Vec::new();
    for c in &world.treaties.causes {
        if c.holder == me
            && c.value.is_positive()
            && let Some(to) = world.countries.iter().position(|(_, x)| x.tag == c.against)
            && !out.contains(&(to as u16, Detail::Cause))
        {
            out.push((to as u16, Detail::Cause));
        }
    }
    let year = date.year;
    if let Some(setup) = setup {
        let land = &setup.claim_land;
        for &(a, b, from, until) in &setup.claims {
            let open = from <= year && until.is_none_or(|u| year <= u);
            if a != by || !open || !land.weighs(world, a, b) {
                continue;
            }
            let mut states = land.states.get(&(a, b)).cloned().unwrap_or_default();
            states.retain(|s| {
                let mut regions = world.econ.regions.iter();
                regions.any(|r| r.market == b && r.state == *s)
            });
            out.push((b, Detail::Claim { until, states }));
        }
    }
    if let Some(e) = setup.and_then(|s| s.entries.as_ref()) {
        for (entry, (def, st)) in e
            .entries
            .iter()
            .zip(&world.history_entries.entries)
            .enumerate()
        {
            if def.country != usize::from(by) || st.opened.is_none() || st.closed.is_some() {
                continue;
            }
            for (milestone, (target, reached)) in
                def.casus_belli.iter().zip(&st.milestones).enumerate()
            {
                if let Some(t) = target
                    && reached.is_none()
                {
                    out.push((*t, Detail::Entry { entry, milestone }));
                }
            }
        }
    }
    // Stable: the order of the sources stays within each target.
    out.sort_by_key(|x| x.0);
    out
}

/// What a month changes: the pairs, the grudges (old ones decayed, then the new demands'), the
/// reputation each new demand costs, and how many demands it charged.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CasusBelliMonthChanges {
    pub open: Vec<(u16, u16, Source)>,
    pub grudge: Vec<u16>,
    pub reputation: Vec<(String, Fixed)>,
    pub charged: usize,
}

pub fn month(setup: &CasusBelliSetup, world: &GameWorld, date: Date) -> CasusBelliMonthChanges {
    let r = &setup.rules;
    let s = &world.casus_belli;
    let n = world.countries.iter().count();
    let mut grudge = s.grudge.clone();
    grudge.resize(n, 0);
    for g in &mut grudge {
        if *g > 0 {
            let lost = (u32::from(*g) * r.decay / 1000).max(1);
            *g = (u32::from(*g).saturating_sub(lost)) as u16;
        }
    }
    let mut reputation = Vec::new();
    for &(by, _) in &s.pending {
        if let Some(g) = grudge.get_mut(usize::from(by)) {
            *g = g.saturating_add(r.grudge).min(1000);
        }
        let gdp = world
            .econ
            .markets
            .get(usize::from(by))
            .map_or(Fixed::ZERO, |m| m.gdp_last_year);
        if gdp.is_positive() {
            reputation.push((tag(world, by), gdp.mul_ratio(i64::from(r.reputation), 1000)));
        }
    }
    if grudge.iter().all(|&g| g == 0) {
        grudge.clear();
    }
    CasusBelliMonthChanges {
        open: gather(setup, world, date),
        grudge,
        reputation,
        charged: s.pending.len(),
    }
}

/// The monthly step (`Switches::casus_belli`).
pub struct CasusBelliMonth {
    pub setup: Arc<CasusBelliSetup>,
}

impl System<GameWorld> for CasusBelliMonth {
    type Changes = CasusBelliMonthChanges;

    fn name(&self) -> &'static str {
        "casus_belli"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::polity::POLITY)
            .write(super::state::WAR)
            .write(crate::treaty_system::TREATIES)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        month(&self.setup, world, ctx.date)
    }

    fn apply(&self, _ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        let s = &mut world.casus_belli;
        s.open = changes.open;
        s.grudge = changes.grudge;
        let k = changes.charged.min(s.pending.len());
        s.pending.drain(..k);
        for (t, value) in changes.reputation {
            world.treaties.pretext(&t, value);
        }
    }
}
