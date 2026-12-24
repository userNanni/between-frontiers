//! Crises and wars of the player's country (phase 5, slice B), for the journal: the demand with
//! the share of the country it takes, the deadline, the answer the target is expected to give
//! (`bf_sim::war::weigh_crisis`, term by term) and the wars declared. Read with the snapshot when
//! the conflicts change, and the weighing of a demand being drafted when the draft changes.

use bf_sim::game::GameWorld;
use bf_sim::treaty::Proposal;
use bf_sim::war::crisis::TRIBUTE_YEARS;
use bf_sim::war::{Crisis, CrisisSetup, Military, Stage, Weighing};

/// The player's part in a crisis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The player demanded: after a refusal, declares or backs down.
    Demander,
    /// The demand is on the player: accepts or refuses.
    Target,
}

/// One crisis as the journal shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct CrisisLine {
    pub id: u32,
    pub by: String,
    pub target: String,
    pub role: Role,
    pub stage: Stage,
    pub weeks_left: u16,
    pub deadline_weeks: u16,
    /// False: a demand without a ground, kept on the record (W1).
    pub casus_belli: bool,
    pub demand: Proposal,
    /// The states it takes (map keys) and whether it absorbs the target.
    pub states: Vec<String>,
    pub union: bool,
    /// Money it takes over the horizon the weighing uses, real dollars.
    pub money: f64,
    pub weighing: Weighing,
    /// Men under arms on land of each side.
    pub land_by: i64,
    pub land_target: i64,
    /// Who would join if the side that demanded declared, by the agreements in force (W4);
    /// `None` with no agreement in force at all (nothing to read).
    pub joiners: Option<Vec<Joiner>>,
    /// The nuclear balance with the other side, as the player reads it; `None` when neither
    /// holds a warhead.
    pub nuclear: Option<crate::nuclear_view::Panel>,
    /// IA13 and FN12 (switch `ai_crisis`): how the AI reads the crisis; `None` with it off.
    pub reach: Option<Reach>,
    /// The nuclear ceiling blocks the demander's declaration (`NuclearState::blocked`).
    pub blocked: bool,
    /// The demander and the target stand mobilized (IU3: the overview warns when the rival does
    /// and the player does not).
    pub by_mobilized: bool,
    pub target_mobilized: bool,
}

impl CrisisLine {
    /// IU3: the other side stands mobilized and the player does not.
    pub fn rival_mobilized(&self) -> bool {
        match self.role {
            Role::Demander => self.target_mobilized && !self.by_mobilized,
            Role::Target => self.by_mobilized && !self.target_mobilized,
        }
    }

    /// The other side's tag.
    pub fn rival(&self) -> &str {
        match self.role {
            Role::Demander => &self.target,
            Role::Target => &self.by,
        }
    }
}

/// The name (`treaty-<key>`) of the defence an overlord owes its subject, which has no agreement.
pub const BOND_KEY: &str = "overlord_defence";

/// A third party an agreement in force would call, or bar, at the declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct Joiner {
    pub party: String,
    pub kind: bf_sim::treaty::DutyKind,
    /// The agreement's key (`treaty-<key>`) and year of signature.
    pub agreement: String,
    pub signed: i32,
    /// The country of the crisis it is tied to by that clause.
    pub partner: String,
    pub suspended: bool,
    pub barred: bool,
}

/// A call on the player to honour an agreement in a war (W4).
#[derive(Clone, Debug, PartialEq)]
pub struct CallLine {
    pub war: u32,
    pub side: bf_sim::war::third::CallSide,
    /// Who the player would fight beside, and against.
    pub ally: String,
    pub enemy: String,
    pub agreement: String,
    pub signed: i32,
    pub weeks_left: u16,
    pub call_weeks: u16,
    /// What not honouring costs: a year of the forces' cost, real dollars.
    pub price: f64,
}

/// A war the player is in.
#[derive(Clone, Debug, PartialEq)]
pub struct WarLine {
    pub id: u32,
    pub side_a: Vec<String>,
    pub side_b: Vec<String>,
    pub since: (i32, u8, u8),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CrisisView {
    /// The country the crises were read for (the one played now).
    pub me: String,
    pub crises: Vec<CrisisLine>,
    pub wars: Vec<WarLine>,
    /// Calls on the player to join a war by an agreement.
    pub calls: Vec<CallLine>,
    /// The weeks a demand gives by the rules (W2).
    pub deadline_weeks: u16,
    /// What the conflicts looked like when read: a change reads them again.
    pub signature: Vec<(u32, u8, u16)>,
}

/// Whether the country of market index `c` stands mobilized.
fn mobilized(world: &GameWorld, c: u16) -> bool {
    world
        .war
        .countries
        .get(usize::from(c))
        .is_some_and(|w| w.mobilized)
}

/// What the conflicts look like, cheaply: each crisis's id, stage and weeks and who of its two
/// sides stands mobilized, each war, each call.
pub fn signature(world: &GameWorld) -> Vec<(u32, u8, u16)> {
    let c = &world.war.conflicts;
    c.crises
        .iter()
        .map(|k| (k.id, k.stage as u8, k.weeks_left))
        .chain(c.crises.iter().map(|k| {
            let m = u16::from(mobilized(world, k.by)) + 2 * u16::from(mobilized(world, k.target));
            (k.id, 11, m)
        }))
        .chain(c.wars.iter().map(|w| (w.id, 9, 0)))
        .chain(c.calls.iter().map(|k| (k.war, 10, k.weeks_left)))
        .collect()
}

fn line(
    world: &GameWorld,
    me_tag: &str,
    setup: &CrisisSetup,
    mil: &Military,
    k: &Crisis,
    role: Role,
) -> CrisisLine {
    let tag = |i: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(i))
            .map_or_else(String::new, |(_, c)| c.tag.clone())
    };
    let (states, union) = bf_sim::war::crisis::states_asked(&k.demand);
    CrisisLine {
        id: k.id,
        by: tag(k.by),
        target: tag(k.target),
        role,
        stage: k.stage,
        weeks_left: k.weeks_left,
        deadline_weeks: setup.rules.deadline_weeks,
        casus_belli: k.casus_belli,
        states: states.iter().map(|s| (*s).to_owned()).collect(),
        union,
        money: bf_sim::war::crisis::money_asked(&k.demand, TRIBUTE_YEARS).to_f64_lossy(),
        weighing: bf_sim::war::weigh_crisis(setup, mil, world, k),
        land_by: bf_sim::war::crisis::land_men(mil, &world.war, usize::from(k.by)),
        land_target: bf_sim::war::crisis::land_men(mil, &world.war, usize::from(k.target)),
        joiners: joiners(world, &tag(k.by), &tag(k.target)),
        demand: k.demand.clone(),
        blocked: world.war.nuclear.blocked(k.by, k.target),
        by_mobilized: mobilized(world, k.by),
        target_mobilized: mobilized(world, k.target),
        nuclear: {
            let me = world
                .countries
                .iter()
                .position(|(_, c)| c.tag == me_tag)
                .map(|i| i as u16);
            me.and_then(|me| {
                let other = if me == k.by { k.target } else { k.by };
                crate::nuclear_view::read(world, mil, me, other, k.by)
            })
        },
        reach: None,
    }
}

/// How the AI reads a crisis (IA13, FN12): the demander's reachable power over the target, with
/// those who would join each side (`shadow::reachable_ratio`), against the marks at which the AI
/// declares after a refusal and, with `crisis_mobilise`, mobilizes while it waits; and who stands
/// mobilized.
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    /// Per mille.
    pub ratio: u32,
    /// The AI declares after a refusal from this ratio, per mille.
    pub war: u32,
    /// FN12: the parties without a player mobilize from this ratio, per mille; `None` with
    /// `crisis_mobilise` off.
    pub mobilise: Option<u32>,
    /// The demander and the target stand mobilized, and which of them the AI plays.
    pub by_mobilized: bool,
    pub target_mobilized: bool,
    pub by_ai: bool,
    pub target_ai: bool,
}

/// IA13 and FN12: the AI's reading of each crisis of `v`, with the shadow's setup of the switch
/// `ai_crisis`.
pub fn add_reach(
    v: &mut CrisisView,
    world: &GameWorld,
    s: &bf_sim::shadow::ShadowSetup,
    year: i32,
) {
    if v.crises.is_empty() {
        return;
    }
    let rel = bf_sim::relations::measure(&s.relations, &s.cat, world, s.table.as_deref(), year);
    let index = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
    for l in &mut v.crises {
        let (Some(by), Some(target)) = (index(&l.by), index(&l.target)) else {
            continue;
        };
        let mobilized = |c: usize| world.war.countries.get(c).is_some_and(|w| w.mobilized);
        l.reach = Some(Reach {
            ratio: bf_sim::shadow::reachable_ratio(s, &rel, world, by as u16, target as u16),
            war: s.rules.war_ratio,
            mobilise: (s.rules.mobilise_at > 0).then(|| {
                (u64::from(s.rules.war_ratio) * u64::from(s.rules.mobilise_at) / 1000) as u32
            }),
            by_mobilized: mobilized(by),
            target_mobilized: mobilized(target),
            by_ai: l.by != v.me,
            target_ai: l.target != v.me,
        });
    }
}

/// The agreement of id `id`: its key and year of signature (0 for the bond of a subject).
fn agreement(world: &GameWorld, id: u32) -> (String, i32) {
    if id == bf_sim::war::third::BOND {
        return (BOND_KEY.to_owned(), 0);
    }
    world
        .treaties
        .agreements
        .iter()
        .find(|a| a.id == id)
        .map_or_else(|| (String::new(), 0), |a| (a.key.clone(), a.signed))
}

/// Who would join if `by` declared on `target`; `None` with no agreement in force at all.
fn joiners(world: &GameWorld, by: &str, target: &str) -> Option<Vec<Joiner>> {
    use bf_sim::treaty::DutyKind;
    if world.treaties.agreements.is_empty() && world.borders.defence.is_none() {
        return None;
    }
    Some(
        bf_sim::war::third::who_would_join(world, by, target)
            .into_iter()
            .map(|e| {
                let (key, signed) = agreement(world, e.agreement);
                let partner = match e.kind {
                    DutyKind::JoinAttacker => by,
                    _ => target,
                };
                Joiner {
                    partner: partner.to_owned(),
                    party: e.party,
                    kind: e.kind,
                    agreement: key,
                    signed,
                    suspended: e.suspended,
                    barred: e.barred,
                }
            })
            .collect(),
    )
}

/// The player's crises and wars; `None` without a player or with the crisis switch off.
pub fn read(
    world: &GameWorld,
    tag: &str,
    setup: Option<&CrisisSetup>,
    mil: Option<&Military>,
) -> Option<CrisisView> {
    let (setup, mil) = (setup?, mil?);
    let me = world.countries.iter().position(|(_, c)| c.tag == tag)? as u16;
    let c = &world.war.conflicts;
    let crises = c
        .crises
        .iter()
        .filter_map(|k| {
            let role = if k.by == me {
                Role::Demander
            } else if k.target == me {
                Role::Target
            } else {
                return None;
            };
            Some(line(world, tag, setup, mil, k, role))
        })
        .collect();
    let tags = |v: &[u16]| -> Vec<String> {
        v.iter()
            .filter_map(|i| {
                world
                    .countries
                    .iter()
                    .nth(usize::from(*i))
                    .map(|(_, c)| c.tag.clone())
            })
            .collect()
    };
    let wars = c
        .wars
        .iter()
        .filter(|w| w.side_a.contains(&me) || w.side_b.contains(&me))
        .map(|w| WarLine {
            id: w.id,
            side_a: tags(&w.side_a),
            side_b: tags(&w.side_b),
            since: w.since,
        })
        .collect();
    let first = |v: &[u16]| tags(&v[..v.len().min(1)]).pop().unwrap_or_default();
    let calls = c
        .calls
        .iter()
        .filter(|k| k.party == me)
        .filter_map(|k| {
            let w = c.wars.iter().find(|w| w.id == k.war)?;
            let (beside, against) = match k.side {
                bf_sim::war::third::CallSide::Defender => (&w.side_b, &w.side_a),
                bf_sim::war::third::CallSide::Attacker => (&w.side_a, &w.side_b),
            };
            let (key, signed) = agreement(world, k.agreement);
            Some(CallLine {
                war: k.war,
                side: k.side,
                ally: first(beside),
                enemy: first(against),
                agreement: key,
                signed,
                weeks_left: k.weeks_left,
                call_weeks: setup.rules.call_weeks,
                price: bf_sim::war::third::forces_cost_year(world, me).to_f64_lossy(),
            })
        })
        .collect();
    Some(CrisisView {
        me: tag.to_owned(),
        crises,
        wars,
        calls,
        deadline_weeks: setup.rules.deadline_weeks,
        signature: signature(world),
    })
}

/// A demand being drafted, weighed as the target would weigh it.
#[derive(Clone, Debug, PartialEq)]
pub struct DraftWeighing {
    pub target: String,
    pub demand: Proposal,
    pub line: CrisisLine,
    /// Why it cannot be made now: at war with the target, or a crisis already open between them.
    pub blocked: Option<&'static str>,
    /// The target's GDP of the last year, real dollars: the base of a payment asked as a share.
    pub target_gdp: f64,
    /// The player's casus belli against the target now (`war::casus_belli::source`): a cause
    /// of the day or, with H4 (`casus_belli`), a claim or an open entry's war milestone.
    pub source: Option<bf_sim::war::casus_belli::Source>,
    /// H4: what a demand without one costs, the reputation per mille of the player's GDP and
    /// the others' grudge (0 to 1000), and the grudge they hold now; `None` with the switch off.
    pub cost: Option<(u32, u16, u16)>,
    /// Every casus belli behind `source`, by name; filled by the caller ([`causes`]).
    pub causes: Vec<CauseLine>,
}

/// One casus belli by name (`bf_sim::war::casus_belli::Detail`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CauseLine {
    /// The target broke an agreement.
    Breach,
    /// A claim: its last year, and the claimed states the target holds, by id.
    Claim {
        until: Option<i32>,
        states: Vec<u16>,
    },
    /// A war milestone (`history-entry-<key>`, `history-milestone-<key>`) and the month its
    /// entry closes if nothing changes.
    Milestone {
        entry: String,
        milestone: String,
        closes: (i32, u8),
    },
}

/// Every casus belli of `tag` on `date`, with the target's index.
pub fn causes(
    world: &GameWorld,
    setup: Option<&bf_sim::war::casus_belli::CasusBelliSetup>,
    date: laplace_schelling::calendar::Date,
    tag: &str,
) -> Vec<(u16, CauseLine)> {
    use bf_sim::war::casus_belli::Detail;
    let Some(by) = world.countries.iter().position(|(_, c)| c.tag == tag) else {
        return Vec::new();
    };
    bf_sim::war::casus_belli::details(setup, world, date, by as u16)
        .into_iter()
        .filter_map(|(to, d)| {
            let line = match d {
                Detail::Cause => CauseLine::Breach,
                Detail::Claim { until, states } => CauseLine::Claim { until, states },
                Detail::Entry { entry, milestone } => {
                    let (entry, milestone, closes) =
                        crate::history_view::milestone_of(world, entry, milestone)?;
                    CauseLine::Milestone {
                        entry,
                        milestone,
                        closes,
                    }
                }
            };
            Some((to, line))
        })
        .collect()
}

/// Weighs the player's draft `demand` on `target` without touching the world.
pub fn weigh_draft(
    world: &GameWorld,
    tag: &str,
    setup: Option<&CrisisSetup>,
    mil: Option<&Military>,
    casus_belli: Option<&bf_sim::war::casus_belli::CasusBelliSetup>,
    target: &str,
    demand: &Proposal,
) -> Option<DraftWeighing> {
    let (setup, mil) = (setup?, mil?);
    let index = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
    let (by, to) = (index(tag)? as u16, index(target)? as u16);
    let c = &world.war.conflicts;
    let blocked = if c.at_war(by, to) {
        Some("crisis-blocked-war")
    } else if c
        .crises
        .iter()
        .any(|k| (k.by == by && k.target == to) || (k.by == to && k.target == by))
    {
        Some("crisis-blocked-open")
    } else {
        None
    };
    let source = bf_sim::war::casus_belli::source(world, by, to);
    let k = Crisis {
        id: 0,
        by,
        target: to,
        demand: demand.clone(),
        weeks_left: setup.rules.deadline_weeks,
        stage: Stage::Waiting,
        casus_belli: source.is_some(),
    };
    Some(DraftWeighing {
        target: target.to_owned(),
        demand: demand.clone(),
        line: line(world, tag, setup, mil, &k, Role::Demander),
        blocked,
        target_gdp: world
            .econ
            .markets
            .get(usize::from(to))
            .map_or(0.0, |m| m.gdp_last_year.to_f64_lossy()),
        source,
        cost: casus_belli.filter(|_| world.casus_belli.on).map(|c| {
            (
                c.rules.reputation,
                c.rules.grudge,
                world.casus_belli.grudge(by),
            )
        }),
        causes: Vec::new(),
    })
}
