//! The wars and crises of a run, from start to end, for `--events-out`
//! (`docs/history.pt-BR.md`, "Guerras e crises"). Read only: watched a tick at a time, the
//! simulation never sees it.

use std::collections::BTreeMap;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::treaty::ClauseKind;
use laplace_schelling::Date;
use serde::Serialize;

use crate::events::{iso, tag};

/// A country that entered a war after its first day.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Joined {
    pub tag: String,
    /// `a` (the side that declared) or `b`.
    pub side: &'static str,
    pub date: String,
}

/// A government that fell in a war.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Fallen {
    pub tag: String,
    pub date: String,
}

/// A state that passed from one country to another, by whatever means.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StateChange {
    pub state: String,
    pub from: String,
    pub to: String,
    pub date: String,
}

/// What the side that demands asked for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Demand {
    pub from: String,
    pub to: String,
    pub casus_belli: bool,
    pub clauses: Vec<ClauseKind>,
}

/// A crisis: closed without a war of its own, the target yielded or the demander backed down
/// (`states_changed` tells them apart when land was asked).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CrisisRow {
    pub id: u32,
    pub demand: Demand,
    pub start: String,
    /// `None`: still open at the end of the run.
    pub end: Option<String>,
    /// The war it became.
    pub war: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WarRow {
    pub id: u32,
    /// The crisis it came from; `None` without one.
    pub crisis: Option<u32>,
    /// Between an owner and its colony, or a civil war.
    pub colonial: bool,
    /// Everyone who fought on each side, the first day's first.
    pub side_a: Vec<String>,
    pub side_b: Vec<String>,
    pub joined: Vec<Joined>,
    pub demand: Demand,
    pub start: String,
    /// `None`: still under way at the end of the run.
    pub end: Option<String>,
    pub fallen: Vec<Fallen>,
    /// The states that passed between its two sides from its start to the month after its end
    /// (a treaty's cession runs days after the peace).
    pub states_changed: Vec<StateChange>,
}

/// Months of a date, to compare months.
fn months(iso: &str) -> i32 {
    let part = |r: std::ops::Range<usize>| iso.get(r).and_then(|x| x.parse::<i32>().ok());
    part(0..4).unwrap_or(0) * 12 + part(5..7).unwrap_or(0)
}

#[derive(Default)]
pub struct Log {
    crises: BTreeMap<u32, CrisisRow>,
    wars: BTreeMap<u32, WarRow>,
    changes: Vec<StateChange>,
    /// The state key and today's owner of each region, in the world's order.
    keys: Vec<String>,
    owners: Vec<u16>,
}

impl Log {
    pub fn new(data: &GameData, w: &GameWorld) -> Self {
        let keys: BTreeMap<u16, &str> = data
            .map
            .states
            .iter()
            .map(|s| (s.id, s.key.as_str()))
            .collect();
        Self {
            keys: w
                .econ
                .regions
                .iter()
                .map(|r| keys.get(&r.state).copied().unwrap_or_default().to_owned())
                .collect(),
            owners: w.econ.regions.iter().map(|r| r.market).collect(),
            ..Self::default()
        }
    }

    /// `fallen`: the countries whose government fell since the last look.
    pub fn tick(&mut self, w: &GameWorld, date: Date, fallen: &[u16]) {
        let today = iso(date);
        let c = &w.war.conflicts;
        for k in &c.crises {
            self.crises.entry(k.id).or_insert_with(|| CrisisRow {
                id: k.id,
                demand: Demand {
                    from: tag(w, k.by),
                    to: tag(w, k.target),
                    casus_belli: k.casus_belli,
                    clauses: k.demand.clauses.iter().map(|c| c.kind.clone()).collect(),
                },
                start: today.clone(),
                end: None,
                war: None,
            });
        }
        for war in &c.wars {
            let side = |s: &[u16]| s.iter().map(|&m| tag(w, m)).collect::<Vec<_>>();
            let (a, b) = (side(&war.side_a), side(&war.side_b));
            let crises = &mut self.crises;
            let row = self.wars.entry(war.id).or_insert_with(|| {
                let (y, m, d) = war.since;
                let crisis = crises.get_mut(&war.crisis);
                let casus_belli = crisis.as_ref().is_some_and(|k| k.demand.casus_belli);
                let known = crisis.is_some();
                if let Some(k) = crisis {
                    k.war = Some(war.id);
                }
                WarRow {
                    id: war.id,
                    crisis: known.then_some(war.crisis),
                    colonial: false,
                    side_a: a.clone(),
                    side_b: b.clone(),
                    joined: Vec::new(),
                    demand: Demand {
                        from: a.first().cloned().unwrap_or_default(),
                        to: b.first().cloned().unwrap_or_default(),
                        casus_belli,
                        clauses: war.demand.clauses.iter().map(|c| c.kind.clone()).collect(),
                    },
                    start: iso(Date::new(y, m, d)),
                    end: None,
                    fallen: Vec::new(),
                    states_changed: Vec::new(),
                }
            });
            row.colonial |= w.war.colonial.iter().any(|k| k.war == war.id);
            for (name, now, seen) in [("a", a, &mut row.side_a), ("b", b, &mut row.side_b)] {
                for t in now {
                    if !seen.contains(&t) {
                        seen.push(t.clone());
                        row.joined.push(Joined {
                            tag: t,
                            side: name,
                            date: today.clone(),
                        });
                    }
                }
            }
        }
        // A war of one peace's day still counts the government that fell with it: before closing.
        for &m in fallen {
            let t = tag(w, m);
            for row in self.wars.values_mut().filter(|r| r.end.is_none()) {
                if row.side_a.contains(&t) || row.side_b.contains(&t) {
                    row.fallen.push(Fallen {
                        tag: t.clone(),
                        date: today.clone(),
                    });
                }
            }
        }
        for (id, row) in self.wars.iter_mut().filter(|(_, r)| r.end.is_none()) {
            if !c.wars.iter().any(|x| x.id == *id) {
                row.end = Some(today.clone());
            }
        }
        for (id, row) in self.crises.iter_mut().filter(|(_, r)| r.end.is_none()) {
            if !c.crises.iter().any(|x| x.id == *id) {
                row.end = Some(today.clone());
            }
        }
        for (i, r) in w.econ.regions.iter().enumerate() {
            if let Some(o) = self.owners.get_mut(i)
                && *o != r.market
            {
                self.changes.push(StateChange {
                    state: self.keys[i].clone(),
                    from: tag(w, *o),
                    to: tag(w, r.market),
                    date: today.clone(),
                });
                *o = r.market;
            }
        }
    }

    pub fn finish(self) -> (Vec<CrisisRow>, Vec<WarRow>, Vec<StateChange>) {
        let mut wars: Vec<WarRow> = self.wars.into_values().collect();
        for row in &mut wars {
            row.states_changed = between(row, &self.changes);
        }
        (self.crises.into_values().collect(), wars, self.changes)
    }
}

/// The changes between the two sides of `war`, from its start to the month after its end.
fn between(war: &WarRow, changes: &[StateChange]) -> Vec<StateChange> {
    let opposed = |x: &str, y: &str| {
        let on = |side: &[String], t: &str| side.iter().any(|s| s == t);
        (on(&war.side_a, x) && on(&war.side_b, y)) || (on(&war.side_b, x) && on(&war.side_a, y))
    };
    changes
        .iter()
        .filter(|c| {
            c.date >= war.start
                && war
                    .end
                    .as_ref()
                    .is_none_or(|e| months(&c.date) <= months(e) + 1)
                && opposed(&c.from, &c.to)
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_sim::treaty::Proposal;

    fn market(w: &GameWorld, t: &str) -> u16 {
        w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16
    }

    /// A war followed from the declaration to the peace: who came later, whose government fell,
    /// the state that changed hands days after the peace, and nothing of a third country's.
    #[test]
    fn a_war_is_followed_from_start_to_end() {
        let data = GameData::load(&crate::data_root::root()).unwrap();
        let s = crate::game::new_session(&data, 1, 1);
        let mut w = s.world().clone();
        let [chn, mgl, sov, jap] = ["CHN", "MGL", "SOV", "JAP"].map(|t| market(&w, t));
        let mut log = Log::new(&data, &w);
        let d = |m, d| Date::new(1933, m, d);
        w.war.conflicts.wars.clear();
        let id = bf_sim::war::crisis::open_war(
            &mut w,
            vec![chn],
            vec![mgl],
            u32::MAX,
            Proposal {
                side_a: vec!["CHN".into()],
                side_b: vec!["MGL".into()],
                clauses: Vec::new(),
                term_years: None,
                notice_years: 0,
            },
            d(10, 30),
            false,
        );
        log.tick(&w, d(10, 30), &[]);
        w.war.conflicts.wars[0].side_b.push(sov);
        log.tick(&w, d(11, 8), &[]);
        log.tick(&w, d(11, 20), &[mgl]);
        w.war.conflicts.wars.clear();
        log.tick(&w, d(11, 21), &[]);
        let state = |w: &GameWorld, c: u16| w.econ.regions.iter().position(|r| r.market == c);
        let (taken, other) = (state(&w, mgl).unwrap(), state(&w, jap).unwrap());
        w.econ.regions[taken].market = chn;
        w.econ.regions[other].market = sov;
        log.tick(&w, d(12, 1), &[]);
        let (crises, wars, changes) = log.finish();
        assert!(crises.is_empty());
        assert_eq!(changes.len(), 2);
        let [war] = wars.as_slice() else {
            panic!("{wars:?}")
        };
        assert_eq!((war.id, war.crisis, war.colonial), (id, None, false));
        assert_eq!(
            (war.side_a.join(","), war.side_b.join(",")),
            ("CHN".into(), "MGL,SOV".into())
        );
        assert_eq!(war.start, "1933-10-30");
        assert_eq!(war.end.as_deref(), Some("1933-11-21"));
        assert_eq!(war.joined[0].tag, "SOV");
        assert_eq!(
            (war.joined[0].side, war.joined[0].date.as_str()),
            ("b", "1933-11-08")
        );
        assert_eq!((war.fallen[0].tag.as_str(), war.fallen.len()), ("MGL", 1));
        assert_eq!(war.states_changed.len(), 1);
        assert_eq!(
            (
                war.states_changed[0].from.as_str(),
                war.states_changed[0].to.as_str()
            ),
            ("MGL", "CHN")
        );
        assert_eq!(war.states_changed[0].date, "1933-12-01");
    }
}
