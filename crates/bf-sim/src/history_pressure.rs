//! The historical pressure (`Switches::history_pressure`; fatia H3 of
//! `docs/history-rails.pt-BR.md`, "Pressão histórica"): an open historical entry (H2,
//! `history_entries`) pushes the movements of its country, the term `History` of the movement's
//! pressure (H1, `polity::pressure`).
//!
//! - **Which movements.** Those whose goal is the law of a milestone still to come, and those
//!   the entry lists (`movements` in `data/history/entries.ron`).
//! - **How much.** `weight × proximity × window`, summed over the open entries of the country
//!   and capped at 1000: the factor that multiplies the margin, up to as much again (HR4).
//! - **Proximity.** How close the measured state is to the entry's preconditions (its `enter`
//!   conditions): the weakest of them, each `measured / threshold` up to 1 (a law, 1 or 0). An
//!   entry without conditions is at 1. The player who moves the conditions away lowers it.
//! - **Window.** 1 inside the entry's window, falling to 0 over the two years after it.
//!
//! It only adds: the term is the margin times the factor, so a zero margin stays zero. No draw.

use std::sync::Arc;

use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use laplace_schelling::{Date, Fixed};
use serde::{Deserialize, Serialize};

use crate::game::GameWorld;
use crate::history_entries::{AFTER_WINDOW_YEARS, EntriesSetup, Resolved};
use crate::politics::{GoalRef, Politics};

/// `data/history/pressure.ron`. DESIGN VALUE, to calibrate.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PressureRule {
    /// What one open entry at full proximity inside its window adds to the factor, per mille.
    pub weight: i64,
}

/// The rule with the entries and, for each, the movements whose goal is each milestone's law.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PressureSetup {
    pub rule: PressureRule,
    pub entries: Arc<EntriesSetup>,
    /// By entry and milestone: the movements whose goal is a law the milestone asks for.
    pushed: Vec<Vec<Vec<u16>>>,
    movements: usize,
}

impl PressureSetup {
    pub fn new(rule: PressureRule, entries: Arc<EntriesSetup>, p: &Politics) -> Self {
        let pushed = entries
            .entries
            .iter()
            .map(|e| {
                e.milestones
                    .iter()
                    .map(|conds| {
                        let mut ks: Vec<u16> = conds
                            .iter()
                            .filter_map(|c| match c {
                                Resolved::Law(l) => Some(*l),
                                _ => None,
                            })
                            .flat_map(|l| {
                                p.movements
                                    .iter()
                                    .enumerate()
                                    .filter(move |(_, m)| m.goal == GoalRef::Law(l))
                                    .map(|(k, _)| k as u16)
                            })
                            .collect();
                        ks.sort_unstable();
                        ks.dedup();
                        ks
                    })
                    .collect()
            })
            .collect();
        Self {
            rule,
            entries,
            pushed,
            movements: p.movements.len(),
        }
    }
}

/// The factor of each country's movements, per mille (0 to 1000); empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PressureState {
    pub factors: Vec<Vec<u16>>,
}

impl PressureState {
    pub fn is_empty(&self) -> bool {
        self.factors.is_empty()
    }

    /// The factor of movement `k` in country `c`.
    pub fn factor(&self, c: usize, k: usize) -> i32 {
        self.factors
            .get(c)
            .and_then(|f| f.get(k))
            .map_or(0, |&v| i32::from(v))
    }
}

impl HashState for PressureState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.factors.len());
        for f in &self.factors {
            h.write_len(f.len());
            for v in f {
                h.write_u16(*v);
            }
        }
    }
}

/// How close one condition is to holding, per mille.
fn closeness(c: Resolved, world: &GameWorld, country: usize, idle: Fixed) -> i64 {
    let s = &world.politics;
    let ratio = |now: i64, at: i64| {
        if at <= 0 {
            1000
        } else {
            (now * 1000 / at).clamp(0, 1000)
        }
    };
    match c {
        Resolved::Law(l) => 1000 * i64::from(s.laws_in_force(country).contains(&Some(l))),
        Resolved::NotLaw(l) => 1000 * i64::from(!s.laws_in_force(country).contains(&Some(l))),
        Resolved::Movement(k, at) => ratio(
            s.movements
                .get(country)
                .and_then(|m| m.get(usize::from(k)))
                .map_or(0, |m| i64::from(m.support)),
            i64::from(at),
        ),
        Resolved::Unemployment(at) => ratio(idle.raw(), i64::from(at)),
        Resolved::LegitimacyAtMost(at) => {
            let now = i64::from(s.legitimacy(country));
            if now <= i64::from(at) {
                1000
            } else {
                ratio(i64::from(at), now)
            }
        }
    }
}

/// The window's factor, per mille: 1000 inside, falling to 0 over the years after it.
fn window(w: (i32, i32), date: Date) -> i64 {
    if date.year <= w.1 {
        return 1000;
    }
    let months = i64::from(date.year - w.1 - 1) * 12 + i64::from(date.month);
    (1000 - months * 1000 / (12 * i64::from(AFTER_WINDOW_YEARS))).max(0)
}

/// The month's factors of every country's movements.
pub fn month(setup: &PressureSetup, world: &GameWorld, date: Date) -> PressureState {
    let n = world.econ.markets.len();
    let mut sum = vec![vec![0i64; setup.movements]; n];
    let idle = crate::econ::gold::unemployment(&world.econ.regions, n);
    for (i, (e, st)) in setup
        .entries
        .entries
        .iter()
        .zip(&world.history_entries.entries)
        .enumerate()
    {
        if st.opened.is_none() || st.closed.is_some() || e.country >= n {
            continue;
        }
        let u = idle.get(e.country).copied().unwrap_or(Fixed::ZERO);
        let proximity = e
            .enter
            .iter()
            .map(|c| closeness(*c, world, e.country, u))
            .min()
            .unwrap_or(1000);
        let add = setup.rule.weight * proximity / 1000 * window(e.window, date) / 1000;
        if add <= 0 {
            continue;
        }
        let mut ks: Vec<u16> = e.movements.clone();
        for (m, reached) in setup.pushed[i].iter().zip(&st.milestones) {
            if reached.is_none() {
                ks.extend(m);
            }
        }
        ks.sort_unstable();
        ks.dedup();
        for k in ks {
            if let Some(v) = sum[e.country].get_mut(usize::from(k)) {
                *v += add;
            }
        }
    }
    PressureState {
        factors: sum
            .into_iter()
            .map(|f| f.into_iter().map(|v| v.clamp(0, 1000) as u16).collect())
            .collect(),
    }
}

/// H5 (`history_war_push`): the popular pressure of each pair (country, target) with a war
/// milestone of an open entry not reached yet, 0 to 1000: the entry's weight × proximity ×
/// window, as the movements' factor, summed over the entries. Gathered once a month by the AI.
pub fn war_push(
    setup: &PressureSetup,
    world: &GameWorld,
    date: Date,
) -> std::collections::BTreeMap<(u16, u16), u32> {
    let mut out = std::collections::BTreeMap::new();
    let n = world.econ.markets.len();
    let any = setup
        .entries
        .entries
        .iter()
        .zip(&world.history_entries.entries)
        .any(|(e, st)| {
            st.opened.is_some() && st.closed.is_none() && e.casus_belli.iter().any(Option::is_some)
        });
    if !any {
        return out;
    }
    let idle = crate::econ::gold::unemployment(&world.econ.regions, n);
    for (e, st) in setup
        .entries
        .entries
        .iter()
        .zip(&world.history_entries.entries)
    {
        if st.opened.is_none() || st.closed.is_some() || e.country >= n {
            continue;
        }
        let u = idle.get(e.country).copied().unwrap_or(Fixed::ZERO);
        let proximity = e
            .enter
            .iter()
            .map(|c| closeness(*c, world, e.country, u))
            .min()
            .unwrap_or(1000);
        let add = setup.rule.weight * proximity / 1000 * window(e.window, date) / 1000;
        if add <= 0 {
            continue;
        }
        for (target, reached) in e.casus_belli.iter().zip(&st.milestones) {
            if let Some(t) = target
                && reached.is_none()
            {
                let v = out.entry((e.country as u16, *t)).or_insert(0u32);
                *v = (i64::from(*v) + add).clamp(0, 1000) as u32;
            }
        }
    }
    out
}

/// What one open entry pushes now, for a screen: the parts of the sums of [`month`] and
/// [`war_push`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// Index of the entry in `data/history/entries.ron`.
    pub entry: usize,
    pub country: u16,
    /// How close its conditions are, and the window's factor, per mille.
    pub proximity: i64,
    pub window: i64,
    /// What it adds to the factor of each of `movements` and to each pair of `wars`, per mille.
    pub add: i64,
    pub movements: Vec<u16>,
    /// The war milestones not reached yet: index in the entry and target.
    pub wars: Vec<(usize, u16)>,
}

/// Every open entry with what it pushes, those that add nothing now included. A pure reading:
/// no system uses it.
pub fn sources(setup: &PressureSetup, world: &GameWorld, date: Date) -> Vec<Source> {
    let n = world.econ.markets.len();
    let idle = crate::econ::gold::unemployment(&world.econ.regions, n);
    setup
        .entries
        .entries
        .iter()
        .zip(&world.history_entries.entries)
        .enumerate()
        .filter(|(_, (e, st))| st.opened.is_some() && st.closed.is_none() && e.country < n)
        .map(|(i, (e, st))| {
            let u = idle.get(e.country).copied().unwrap_or(Fixed::ZERO);
            let proximity = e
                .enter
                .iter()
                .map(|c| closeness(*c, world, e.country, u))
                .min()
                .unwrap_or(1000);
            let window = window(e.window, date);
            let mut movements = e.movements.clone();
            for (m, reached) in setup.pushed[i].iter().zip(&st.milestones) {
                if reached.is_none() {
                    movements.extend(m);
                }
            }
            movements.sort_unstable();
            movements.dedup();
            Source {
                entry: i,
                country: e.country as u16,
                proximity,
                window,
                add: (setup.rule.weight * proximity / 1000 * window / 1000).max(0),
                movements,
                wars: e
                    .casus_belli
                    .iter()
                    .zip(&st.milestones)
                    .enumerate()
                    .filter(|(_, (_, reached))| reached.is_none())
                    .filter_map(|(m, (t, _))| Some((m, (*t)?)))
                    .collect(),
            }
        })
        .collect()
}

/// The monthly system, after the entries.
pub struct PressureMonth {
    pub setup: Arc<PressureSetup>,
}

impl System<GameWorld> for PressureMonth {
    type Changes = Option<PressureState>;

    fn name(&self) -> &'static str {
        "history_pressure"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 8 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::polity::POLITY)
            .write(crate::polity::POLITY)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        let next = month(&self.setup, world, ctx.date);
        (next != world.history_pressure).then_some(next)
    }

    fn apply(&self, _ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        if let Some(n) = changes {
            world.history_pressure = n;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_fades_over_two_years() {
        assert_eq!(window((1928, 1935), Date::new(1935, 12, 8)), 1000);
        assert_eq!(window((1928, 1935), Date::new(1936, 12, 8)), 500);
        assert_eq!(window((1928, 1935), Date::new(1937, 12, 8)), 0);
    }
}
