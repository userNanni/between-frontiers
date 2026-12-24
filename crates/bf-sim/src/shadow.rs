//! The strategic AI's crisis and war, in shadow (`docs/ai.pt-BR.md`, slice 4; switch
//! `shadow_ai`, off). Every month, each country without a player weighs whether it would demand
//! land of another, the target whether it would yield, and the demander whether it would declare;
//! nothing is issued. The world stays as it is (no command, no state in the save, no hash); a
//! record grows outside it, read by the tests and the bench. The thresholds are DESIGN VALUES in
//! `data/diplomacy/shadow.ron`.
//!
//! What the shadow does not cover, by design: demands that are not of land (a sphere of
//! influence, a regime, a colony, a payment); and the chain where one war changes the next, as
//! no war happens. The claims (`claims.ron`) cover 1925-1939; after that a motive comes only
//! from land lost in the game, which the shadow never sees lost, so the numbers from 1950 on say
//! little.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use laplace_schelling::Fixed;
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};

use crate::econ::catalogue::Catalogue;
use crate::game::GameWorld;
use crate::relations::{Relations, RelationsSetup};

/// `data/diplomacy/shadow.ron`. Every value is a DESIGN VALUE.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadowRules {
    /// A stake (people of 1925 held by the other, or the own people in its metropole) worth a
    /// demand, per mille of the own people.
    pub stake_min: u32,
    /// The share of the target's people an open claim is taken to ask, per mille.
    pub claim_share: u32,
    /// The hostility from which a country would demand.
    pub hostility_min: i32,
    /// The demander's reachable power over the target side's (the target and who would join it),
    /// per mille, to demand and to declare.
    pub power_ratio: u32,
    pub war_ratio: u32,
    /// The most threat from third countries (per mille of the own power) with which a country
    /// would still open a crisis.
    pub threat_max: u32,
    /// Years a war is expected to last at an even power ratio; shorter as the ratio grows.
    pub war_years: u32,
    /// The value of the stake, per mille of the own people, against the cost of the forces in a
    /// year over GDP, per mille, times the years: demand while value × `value_weight` / 1000 is
    /// at least the cost.
    pub value_weight: u32,
    /// Months before the same pair can open another crisis.
    pub cooldown_months: u32,
    /// FN10 (`Switches::ai_cause`): a reparation demanded for a breach or a grievance, when no
    /// territorial motive holds; `None` with the switch off.
    #[serde(default)]
    pub cause: Option<CauseRules>,
    /// FN12 (`Switches::crisis_mobilise`, IA13 only): in a crisis, the parties without a player
    /// mobilize while the demander's reachable power is at least this per mille of `war_ratio`;
    /// 0 with the switch off.
    #[serde(default)]
    pub mobilise_at: u32,
    /// `Switches::claim_held` (IA13 only): a claim on states moves a demand only while the
    /// target holds one of them; off, the claim's dates alone (`claims.ron`).
    #[serde(default)]
    pub claim_held: bool,
    /// 3 (`Switches::crisis_after_peace`, IA13 only): a pair bound by a treaty signed at the table
    /// (a war's peace among them) opens no crisis while it holds, nor `cooldown_months` after it
    /// ends. Set at load, never read from the file.
    #[serde(skip)]
    pub after_peace: bool,
    /// IA16, the AI's alliances against a common enemy (`alliance`, switch `ai_alliance`).
    #[serde(default)]
    pub alliance: Option<crate::alliance::AllianceRules>,
    /// N-IA (`Switches::ai_deterrence`): the most chance of a nuclear escalation the AI accepts
    /// to declare or enter a war; `None` with the switch off.
    #[serde(default)]
    pub escalation: Option<EscalationRules>,
}

/// N-IA: the chance of an escalation the AI weighs before a war (`data/diplomacy/shadow.ron`,
/// `escalation`). DESIGN VALUES.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscalationRules {
    /// Weeks of war the risk is counted over.
    pub weeks: u32,
    /// The most chance of a nuclear escalation over those weeks, per mille.
    pub max: u32,
}

/// N-IA: the chance, per mille, that a war of `a` on `b` climbs to nuclear use within `weeks`,
/// as `a` reads the balance (N3's opacity, N9's umbrellas): one minus the chance that no week
/// escalates, at the balance's risk per week. Zero unless both sides are nuclear.
pub fn escalation_chance(
    mil: &crate::war::Military,
    world: &GameWorld,
    a: u16,
    b: u16,
    weeks: u32,
) -> u32 {
    let Some(bal) = crate::war::balance::balance(mil, world, a, b, Some(a)) else {
        return 0;
    };
    let r = i64::from(bal.limits.risk_per_week.min(1000));
    let mut none: i64 = 1_000_000;
    for _ in 0..weeks {
        none = none * (1000 - r) / 1000;
    }
    ((1_000_000 - none) / 1000) as u32
}

/// N-IA: whether the escalation `a` reads against any of `foes` passes the rules' most (always
/// within with the switch off).
pub fn escalation_bars(
    rules: &ShadowRules,
    mil: &crate::war::Military,
    world: &GameWorld,
    a: u16,
    foes: &[u16],
) -> bool {
    rules.escalation.is_some_and(|e| {
        foes.iter()
            .any(|&b| escalation_chance(mil, world, a, b, e.weeks) > e.max)
    })
}

/// FN10: the motives besides the territorial ones (`data/diplomacy/shadow.ron`, `cause`). DESIGN
/// VALUES.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CauseRules {
    /// Years a breach stays a cause for a demand.
    pub years: i32,
    /// The NB1 grievance (0 to 1000) from which it is a motive.
    pub grievance_min: u16,
    /// The reparation a full grievance (1000) asks, per mille of the demander's GDP.
    pub grievance_money: u32,
}

/// FN10: the reparation `a` would demand of `b` this year and why: the breaches `b` committed
/// against `a` in the last `years` (each its share of the harmed), else the NB1 grievance of `a`
/// against `b` from `grievance_min`, priced at `grievance_money`. `None` without either.
pub fn reparation(
    c: &CauseRules,
    world: &GameWorld,
    a: u16,
    b: u16,
    year: i32,
) -> Option<(Motive, Fixed)> {
    reparation_in(&Breachers::of(world), c, world, a, b, year)
}

/// The breaches by who broke them, in the record's order: read once for a month of pairs
/// instead of once per pair.
pub struct Breachers<'a>(BTreeMap<&'a str, Vec<&'a crate::treaty::Breach>>);

impl<'a> Breachers<'a> {
    pub fn of(world: &'a GameWorld) -> Self {
        let mut by: BTreeMap<&str, Vec<_>> = BTreeMap::new();
        for x in &world.treaties.breaches {
            by.entry(x.by.as_str()).or_default().push(x);
        }
        Self(by)
    }
}

/// [`reparation`] with the breaches already sorted by who broke them.
pub fn reparation_in(
    by: &Breachers,
    c: &CauseRules,
    world: &GameWorld,
    a: u16,
    b: u16,
    year: i32,
) -> Option<(Motive, Fixed)> {
    let (ta, tb) = (tag(world, a), tag(world, b));
    let breaches: Fixed =
        by.0.get(tb.as_str())
            .into_iter()
            .flatten()
            .filter(|x| x.date.year > year - c.years && x.harmed.contains(&ta))
            .map(|x| {
                x.value
                    .max(Fixed::ZERO)
                    .mul_ratio(1, x.harmed.len().max(1) as i64)
            })
            .sum();
    if breaches.is_positive() {
        return Some((Motive::Cause, breaches));
    }
    let g = world.grievance.of(a, b);
    if g >= c.grievance_min.max(1) {
        let gdp = world
            .econ
            .markets
            .get(usize::from(a))
            .map_or(Fixed::ZERO, |m| m.gdp_last_year);
        let money = gdp
            .mul_ratio(i64::from(c.grievance_money), 1000)
            .mul_ratio(i64::from(g), 1000);
        if money.is_positive() {
            return Some((Motive::Grievance, money));
        }
    }
    None
}

/// `money` per mille of `c`'s GDP, at most 1000.
pub fn of_gdp(world: &GameWorld, c: u16, money: Fixed) -> u32 {
    let gdp = world
        .econ
        .markets
        .get(usize::from(c))
        .map_or(Fixed::ZERO, |m| m.gdp_last_year);
    if !gdp.is_positive() {
        return 0;
    }
    if money >= gdp {
        return 1000;
    }
    (money / gdp * 1000).to_int_floor().clamp(0, 1000) as u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motive {
    /// An open claim of `claims.ron`.
    Claim,
    /// Its people in the other's metropole.
    Minority,
    /// Its land of 1925 held by the other.
    LostLand,
    /// FN10: a breach the other committed against it; a reparation (stake per mille of its GDP).
    Cause,
    /// FN10: its NB1 grievance against the other; a reparation (stake per mille of its GDP).
    Grievance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    Demand,
    Yield,
    Refuse,
    Declare,
    BackDown,
    /// A pair with a motive that one filter barred (the data's variant only), for the measure of
    /// which filter holds the AI back: the hostility below `hostility_min`, the power below
    /// `power_ratio`, the threat of third countries above `threat_max`, the value below the cost.
    BarredHostility,
    BarredPower,
    BarredThreat,
    BarredCost,
}

/// One line of the record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadowEvent {
    /// The variant of the thresholds (0: the data's; then the sensitivity variants).
    pub variant: u8,
    pub year: i32,
    pub month: u8,
    pub step: Step,
    pub by: String,
    pub target: String,
    pub motive: Motive,
    /// The stake (per mille of the demander's people), the hostility, the power ratio (per
    /// mille), the expected cost (per mille of GDP over the war).
    pub stake: u32,
    pub hostility: i32,
    pub ratio: u32,
    pub cost: u32,
    /// Who the agreements would call in, on each side.
    pub join_by: Vec<String>,
    pub join_target: Vec<String>,
    /// H5: the popular pressure (`history_war_push`) added to the value, per mille: an open
    /// entry's war milestone against the target.
    #[serde(default)]
    pub push: u32,
    /// H6: the term of the demander's agendas against the target (`history_agendas`), per
    /// mille, added to the value (negative: held back).
    #[serde(default)]
    pub agenda: i32,
}

/// The record and the shadow's own state, outside the world.
#[derive(Debug, Default)]
pub struct ShadowLog {
    pub events: Vec<ShadowEvent>,
    /// (variant, demander, target) -> the month (year × 12 + month) the pair can demand again.
    cooldown: BTreeMap<(u8, u16, u16), i32>,
}

/// What the shadow needs, made at load (`GameData::rules_with`).
#[derive(Debug)]
pub struct ShadowSetup {
    pub rules: ShadowRules,
    /// The variants measured in the same run: (label, rules). The first is the data's.
    pub variants: Vec<(String, ShadowRules)>,
    pub relations: RelationsSetup,
    /// The crisis rules and the map's neighbours, for W3's force ratio.
    pub crisis: crate::war::CrisisSetup,
    pub military: Arc<crate::war::Military>,
    pub cat: Arc<Catalogue>,
    pub table: Option<Arc<crate::demography::communities::CommunityTable>>,
    pub log: Arc<Mutex<ShadowLog>>,
    /// H5 (`Switches::history_war_push`): the historical pressure, for the popular pressure of
    /// a war milestone; `None` with the switch off.
    pub push: Option<Arc<crate::history_pressure::PressureSetup>>,
    /// H6 (`Switches::history_agendas`): the agendas of wave 1; `None` with the switch off.
    pub agendas: Option<Arc<crate::agendas::AgendasSetup>>,
    /// GV1 (`Switches::ai_land_demands`): the AI demands for lost land and for its people abroad.
    pub lands: bool,
}

impl ShadowSetup {
    /// The data's thresholds and four variants: `hostility_min` and `power_ratio` 20 % above and
    /// below.
    pub fn variants_of(rules: &ShadowRules) -> Vec<(String, ShadowRules)> {
        let scale = |v: i64, pm: i64| v * pm / 1000;
        let mut out = vec![("data".to_owned(), rules.clone())];
        for (label, h, p) in [
            ("hostility +20%", 1200, 1000),
            ("hostility -20%", 800, 1000),
            ("power +20%", 1000, 1200),
            ("power -20%", 1000, 800),
        ] {
            let mut r = rules.clone();
            r.hostility_min = scale(i64::from(r.hostility_min), h) as i32;
            r.power_ratio = scale(i64::from(r.power_ratio), p) as u32;
            r.war_ratio = scale(i64::from(r.war_ratio), p) as u32;
            out.push((label.to_owned(), r));
        }
        out
    }
}

/// The monthly system: it reads the world and writes only the record.
pub struct ShadowMonth {
    pub setup: Arc<ShadowSetup>,
}

fn tag(world: &GameWorld, c: u16) -> String {
    world
        .countries
        .iter()
        .nth(usize::from(c))
        .map(|(_, x)| x.tag.clone())
        .unwrap_or_default()
}

/// What the variant `v` would do this month.
fn month(
    s: &ShadowSetup,
    v: u8,
    r: &ShadowRules,
    rel: &Relations,
    world: &GameWorld,
    cooldown: &BTreeMap<(u8, u16, u16), i32>,
    (year, month): (i32, u8),
) -> Vec<ShadowEvent> {
    let now = year * 12 + i32::from(month);
    let n = world.countries.len() as u16;
    let breachers = Breachers::of(world);
    // H5: the popular pressure of the war milestones, once a month.
    let pushes = s
        .push
        .as_deref()
        .map(|p| {
            crate::history_pressure::war_push(
                p,
                world,
                laplace_schelling::Date::new(year, month, 1),
            )
        })
        .unwrap_or_default();
    // H6: the agendas that hold, once a month.
    let agendas = s
        .agendas
        .as_deref()
        .map(|g| g.pairs(&g.active(world)))
        .unwrap_or_default();
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .map(|i| i as u16);
    let cinc: Vec<u32> = (0..n)
        .map(|c| {
            rel.countries
                .iter()
                .find(|x| x.country == c)
                .map_or(0, |x| x.cinc)
        })
        .collect();
    let threat = |c: u16| -> u32 {
        rel.countries
            .iter()
            .find(|x| x.country == c)
            .map_or(0, |x| x.threat)
    };
    let threat_power = |c: u16| -> i128 {
        rel.countries
            .iter()
            .find(|x| x.country == c)
            .map_or(0, |x| x.threat_power)
    };
    let great = |c: u16| cinc[usize::from(c)] >= s.relations.rules.great_power;
    let reach = |a: u16, b: u16| -> u32 {
        if rel.near.contains(&(a.min(b), a.max(b))) || (great(a) && great(b)) {
            1000
        } else {
            s.relations.rules.reach_far
        }
    };
    let mut out = Vec::new();
    for a in 0..n {
        if Some(a) == player {
            continue;
        }
        // The best demand of `a` this month, if any: (value over cost, the event).
        let mut best: Option<(i64, ShadowEvent, u16)> = None;
        for b in 0..n {
            if b == a || cooldown.get(&(v, a, b)).is_some_and(|&m| now < m) {
                continue;
            }
            if world.war.conflicts.at_war(a, b) {
                continue;
            }
            let h = rel.hostility(a, b);
            let (taken, abroad) = rel.stakes.get(&(a, b)).copied().unwrap_or((0, 0));
            let claim = s.relations.claims.iter().any(|&(x, y, from, until)| {
                x == a && y == b && from <= year && until.is_none_or(|u| year <= u)
            }) && (!r.claim_held || s.relations.claim_land.held(world, a, b))
                && s.relations.claim_land.weighs(world, a, b);
            let (motive, stake) = if claim {
                (Motive::Claim, r.claim_share.max(taken).max(abroad))
            } else if taken >= abroad && taken >= r.stake_min {
                (Motive::LostLand, taken)
            } else if abroad >= r.stake_min {
                (Motive::Minority, abroad.min(1000))
            } else if let Some(c) = &r.cause
                && let Some((m, money)) = reparation_in(&breachers, c, world, a, b, year)
                && of_gdp(world, a, money) >= r.stake_min
            {
                (m, of_gdp(world, a, money))
            } else {
                continue;
            };
            let (ta, tb) = (tag(world, a), tag(world, b));
            // A pair with a motive that a filter bars is recorded (the data's variant only).
            let mut barred = |step: Step, ratio: u32, cost: u32| {
                if v == 0 {
                    out.push(ShadowEvent {
                        variant: v,
                        year,
                        month,
                        step,
                        by: ta.clone(),
                        target: tb.clone(),
                        motive,
                        stake,
                        hostility: h,
                        ratio,
                        cost,
                        join_by: Vec::new(),
                        join_target: Vec::new(),
                        push: 0,
                        agenda: 0,
                    });
                }
            };
            if h < r.hostility_min {
                barred(Step::BarredHostility, 0, 0);
                continue;
            }
            let joins = crate::war::third::who_would_join(world, &ta, &tb);
            let side = |want: crate::war::third::CallSide| -> Vec<String> {
                joins
                    .iter()
                    .filter(|e| !e.barred && !e.suspended && e.side == Some(want))
                    .map(|e| e.party.clone())
                    .collect()
            };
            let join_by = side(crate::war::third::CallSide::Attacker);
            let join_target = side(crate::war::third::CallSide::Defender);
            // The military power that reaches: the combat power of each side (W3's, as the
            // front reads it) with those who would join, the demander's by the reach the
            // threat uses (whole to a neighbour or between two powers, `reach_far` otherwise).
            let power = |list: &[String], first: u16| -> i128 {
                let one = |c: usize| {
                    i128::from(
                        crate::war::crisis::combat_power(&s.military, &world.war, c)
                            .raw()
                            .max(0),
                    )
                };
                one(usize::from(first))
                    + list
                        .iter()
                        .filter_map(|t| world.countries.iter().position(|(_, c)| c.tag == *t))
                        .map(one)
                        .sum::<i128>()
            };
            let mine = power(&join_by, a) * i128::from(reach(a, b)) / 1000;
            let theirs = power(&join_target, b).max(1);
            let ratio = (mine * 1000 / theirs).min(1_000_000) as u32;
            if ratio < r.power_ratio {
                barred(Step::BarredPower, ratio, 0);
                continue;
            }
            // The threat from the others: the whole threat less what `b` adds.
            let rules = &s.relations.rules;
            let from_b = if rules.threat_by_hostility || rules.threat_fine_power {
                let part = rules.threat_part(h, reach(a, b), threat_power(b));
                u64::from(rules.threat_over(part, threat_power(a)))
            } else {
                u64::from(h.max(0) as u32) * u64::from(reach(a, b)) / 1000
                    * u64::from(cinc[usize::from(b)])
                    / u64::from(cinc[usize::from(a)].max(1))
            };
            if u64::from(threat(a)).saturating_sub(from_b) > u64::from(r.threat_max) {
                barred(Step::BarredThreat, ratio, 0);
                continue;
            }
            // The expected cost: the forces' yearly cost over GDP, over the years a war takes
            // at this ratio.
            let gdp = world.econ.markets[usize::from(a)].gdp_last_year;
            let forces = crate::war::third::forces_cost_year(world, a);
            let per_year = if gdp.is_positive() {
                (forces.mul_ratio(1000, 1) / gdp).to_int_floor().max(0) as u64
            } else {
                0
            };
            let cost = (per_year * u64::from(r.war_years) * 1000 / u64::from(ratio.max(1)))
                .min(1_000_000) as u32;
            // H4 (HR2): a demand without a casus belli costs the reputation too, in the same
            // unit (per mille of GDP); the pairs are gathered once a month.
            let cost = match &s.relations.rules.casus_belli {
                Some(cb) if world.casus_belli.on && world.casus_belli.of(a, b).is_none() => {
                    cost.saturating_add(cb.reputation).min(1_000_000)
                }
                _ => cost,
            };
            // H5: the popular pressure of an open entry's war milestone, named in the record.
            let push = pushes.get(&(a, b)).copied().unwrap_or(0);
            let agenda = agendas.get(&(a, b)).copied().unwrap_or(0);
            let value = crate::agendas::with_term(
                u64::from(stake) * u64::from(r.value_weight) / 1000 + u64::from(push),
                agenda,
            );
            if value < u64::from(cost) {
                barred(Step::BarredCost, ratio, cost);
                continue;
            }
            let score = value as i64 - i64::from(cost);
            if best.as_ref().is_none_or(|(x, _, _)| score > *x) {
                best = Some((
                    score,
                    ShadowEvent {
                        variant: v,
                        year,
                        month,
                        step: Step::Demand,
                        by: ta,
                        target: tb,
                        motive,
                        stake,
                        hostility: h,
                        ratio,
                        cost,
                        join_by,
                        join_target,
                        push,
                        agenda,
                    },
                    b,
                ));
            }
        }
        let Some((_, demand, b)) = best else { continue };
        // The target weighs it as the AI does today (W3): the land forces against the share asked.
        let land_ratio = crate::war::crisis::force_ratio(&s.crisis, &s.military, world, a, b);
        let share = i64::from(match demand.motive {
            Motive::Claim => r.claim_share,
            // FN10: the reparation over the target's GDP, as W3 weighs money.
            Motive::Cause | Motive::Grievance => r
                .cause
                .as_ref()
                .and_then(|c| reparation_in(&breachers, c, world, a, b, year))
                .map_or(0, |(_, money)| of_gdp(world, b, money)),
            _ => demand.stake.min(1000) * u32::try_from(own_over(world, a, b)).unwrap_or(0) / 1000,
        });
        let w = crate::war::crisis::weigh(&s.crisis.rules, land_ratio, share, false);
        let mut next = demand.clone();
        out.push(demand.clone());
        if w.yields {
            next.step = Step::Yield;
            out.push(next);
        } else {
            next.step = Step::Refuse;
            out.push(next.clone());
            let declares = demand.ratio >= r.war_ratio && !world.war.nuclear.blocked(a, b);
            next.step = if declares {
                Step::Declare
            } else {
                Step::BackDown
            };
            out.push(next);
        }
    }
    out
}

/// The demander's people over the target's, per mille: a stake in the demander's people asks
/// that share of the target's.
fn own_over(world: &GameWorld, a: u16, b: u16) -> i64 {
    let people = |c: u16| -> i64 {
        world
            .econ
            .regions
            .iter()
            .filter(|r| r.market == c && !r.colony)
            .map(|r| r.population())
            .sum()
    };
    (people(a) * 1000 / people(b).max(1)).min(1000)
}

impl System<GameWorld> for ShadowMonth {
    type Changes = Vec<ShadowEvent>;

    fn name(&self) -> &'static str {
        "shadow-ai"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 3 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::war::WAR)
            .read(crate::treaty_system::TREATIES)
            .read(crate::polity::POLITY)
            .read(crate::demography::DEMOGRAPHY)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Vec<ShadowEvent> {
        let s = &*self.setup;
        let rel = crate::relations::measure(
            &s.relations,
            &s.cat,
            world,
            s.table.as_deref(),
            ctx.date.year,
        );
        let cooldown = s.log.lock().map(|l| l.cooldown.clone()).unwrap_or_default();
        s.variants
            .iter()
            .enumerate()
            .flat_map(|(v, (_, r))| {
                month(
                    s,
                    v as u8,
                    r,
                    &rel,
                    world,
                    &cooldown,
                    (ctx.date.year, ctx.date.month),
                )
            })
            .collect()
    }

    fn apply(&self, ctx: &TickCtx, changes: Vec<ShadowEvent>, world: &mut GameWorld) {
        let s = &*self.setup;
        let now = ctx.date.year * 12 + i32::from(ctx.date.month);
        let index = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
        if let Ok(mut log) = s.log.lock() {
            for e in &changes {
                if e.step == Step::Demand
                    && let (Some(a), Some(b)) = (index(&e.by), index(&e.target))
                {
                    let months = s.variants[usize::from(e.variant)].1.cooldown_months as i32;
                    log.cooldown
                        .insert((e.variant, a as u16, b as u16), now + months);
                }
            }
            log.events.extend(changes);
        }
    }
}

/// What the AI demands: a claim's states, or (FN10) a reparation.
enum Ask {
    States(Vec<String>),
    Payment(Fixed),
}

/// IA13 (`Switches::ai_crisis`): the AI acts on the shadow's decision, by the data's thresholds
/// (`data/diplomacy/shadow.ron`), only for a territorial claim with its states
/// (`claims.ron`, `states`). Monthly:
/// - a demand the shadow would make opens a real crisis (the claimed states ceded to the
///   claimant); the target answers as the AI does today (W3), the player as it chooses;
/// - each pair may demand once every `cooldown_months`, in its own month of the cycle (no
///   state: the month is fixed by the pair);
/// - a crisis the AI opened and the target refused: the AI declares when the reachable power
///   (with those who would join, as the shadow measures it) is at least `war_ratio`, and no
///   nuclear deterrence bars it; otherwise it backs down.
pub struct AiCrisis {
    pub setup: Arc<ShadowSetup>,
}

/// What a month of IA13 does: the crises to open (demander, target, states) and the refused
/// crises to settle (crisis id, demander, declare).
#[derive(Default)]
pub struct AiCrisisChanges {
    open: Vec<(u16, u16, Ask)>,
    decide: Vec<(u32, u16, bool)>,
    /// FN12: the countries to mobilize (`true`) or demobilize (`false`).
    mobilise: Vec<(u16, bool)>,
}

impl AiCrisis {
    /// The reachable power of `a` against `b`, per mille ([`reachable_ratio`]).
    fn ratio(&self, rel: &Relations, world: &GameWorld, a: u16, b: u16) -> u32 {
        reachable_ratio(&self.setup, rel, world, a, b)
    }
}

/// The reachable power of `a` against `b`, per mille: the shadow's ratio (W3's combat power,
/// those who would join, `a`'s by the reach). IA13 declares at `war_ratio`, FN12 mobilizes at
/// `mobilise_at` of it; public for the screen that explains them.
pub fn reachable_ratio(s: &ShadowSetup, rel: &Relations, world: &GameWorld, a: u16, b: u16) -> u32 {
    let great = |c: u16| {
        rel.countries
            .iter()
            .find(|x| x.country == c)
            .is_some_and(|x| x.cinc >= s.relations.rules.great_power)
    };
    let reach = if rel.near.contains(&(a.min(b), a.max(b))) || (great(a) && great(b)) {
        1000
    } else {
        s.relations.rules.reach_far
    };
    let (ta, tb) = (tag(world, a), tag(world, b));
    let joins = crate::war::third::who_would_join(world, &ta, &tb);
    let side = |want: crate::war::third::CallSide| -> Vec<usize> {
        joins
            .iter()
            .filter(|e| !e.barred && !e.suspended && e.side == Some(want))
            .filter_map(|e| world.countries.iter().position(|(_, c)| c.tag == e.party))
            .collect()
    };
    let power = |first: u16, others: &[usize]| -> i128 {
        std::iter::once(usize::from(first))
            .chain(others.iter().copied())
            .map(|c| {
                i128::from(
                    crate::war::crisis::combat_power(&s.military, &world.war, c)
                        .raw()
                        .max(0),
                )
            })
            .sum()
    };
    let mine = power(a, &side(crate::war::third::CallSide::Attacker)) * i128::from(reach) / 1000;
    let theirs = power(b, &side(crate::war::third::CallSide::Defender)).max(1);
    (mine * 1000 / theirs).min(1_000_000) as u32
}

/// FN12: who mobilizes and who demobilizes this month. Each crisis waiting or refused whose
/// demander stands near the threshold (`near(by, target)`) keeps its two parties without a player
/// mobilized; a country without a player, mobilized, at no war, that no such crisis keeps,
/// demobilizes (only this rule mobilizes a country at peace without a player). Sorted by country.
pub fn mobilise(
    world: &GameWorld,
    player: Option<u16>,
    near: impl Fn(u16, u16) -> bool,
) -> Vec<(u16, bool)> {
    let mut keep = std::collections::BTreeSet::new();
    for k in &world.war.conflicts.crises {
        if matches!(
            k.stage,
            crate::war::Stage::Waiting | crate::war::Stage::Refused
        ) && near(k.by, k.target)
        {
            keep.extend([k.by, k.target].into_iter().filter(|&c| Some(c) != player));
        }
    }
    let mut out = Vec::new();
    for (i, cw) in world.war.countries.iter().enumerate() {
        let c = i as u16;
        if Some(c) == player {
            continue;
        }
        let war = crate::war::budget::at_war(world, i);
        if keep.contains(&c) && !cw.mobilized {
            out.push((c, true));
        } else if !keep.contains(&c) && cw.mobilized && !war {
            out.push((c, false));
        }
    }
    out
}

impl System<GameWorld> for AiCrisis {
    type Changes = AiCrisisChanges;

    fn name(&self) -> &'static str {
        "ai_crisis"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::polity::POLITY)
            .read(crate::demography::DEMOGRAPHY)
            .write(crate::war::state::WAR)
            .write(crate::treaty_system::TREATIES)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        let s = &*self.setup;
        let r = &s.rules;
        let mut out = AiCrisisChanges::default();
        if world.war.countries.is_empty() {
            return out;
        }
        let rel = crate::relations::measure(
            &s.relations,
            &s.cat,
            world,
            s.table.as_deref(),
            ctx.date.year,
        );
        let player = world
            .countries
            .iter()
            .position(|(id, _)| Some(id) == world.player)
            .map(|i| i as u16);
        // FN12: a party without a player mobilizes while a crisis it is in (waiting or refused)
        // has the demander near the threshold of war, and demobilizes, at no war, when none does.
        if r.mobilise_at > 0 {
            out.mobilise = mobilise(world, player, |a, b| {
                u64::from(self.ratio(&rel, world, a, b)) * 1000
                    >= u64::from(r.war_ratio) * u64::from(r.mobilise_at)
            });
        }
        // The refused crises the AI opened: declare or back down.
        for k in &world.war.conflicts.crises {
            if k.stage == crate::war::Stage::Refused && Some(k.by) != player {
                let declare = self.ratio(&rel, world, k.by, k.target) >= r.war_ratio
                    && !world.war.nuclear.blocked(k.by, k.target)
                    && !escalation_bars(r, &s.military, world, k.by, &[k.target]);
                out.decide.push((k.id, k.by, declare));
            }
        }
        // The month's demands, by the data's thresholds, each pair in its month of the cycle.
        let now = ctx.date.year * 12 + i32::from(ctx.date.month);
        let cycle = i32::try_from(r.cooldown_months.max(1)).unwrap_or(1);
        let events = month(
            s,
            0,
            r,
            &rel,
            world,
            &BTreeMap::new(),
            (ctx.date.year, ctx.date.month),
        );
        for e in events.iter().filter(|e| {
            e.step == Step::Demand
                && (e.motive == Motive::Claim
                    || (s.lands && matches!(e.motive, Motive::LostLand | Motive::Minority))
                    || (r.cause.is_some() && matches!(e.motive, Motive::Cause | Motive::Grievance)))
        }) {
            let index = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
            let (Some(a), Some(b)) = (index(&e.by), index(&e.target)) else {
                continue;
            };
            let (a, b) = (a as u16, b as u16);
            if (i32::from(a) * 31 + i32::from(b) * 17).rem_euclid(cycle) != now.rem_euclid(cycle) {
                continue;
            }
            let ask = if e.motive == Motive::Claim {
                s.relations
                    .claim_states
                    .iter()
                    .find(|(x, y, _)| (*x, *y) == (a, b))
                    .map(|(_, _, st)| Ask::States(st.clone()))
            } else if matches!(e.motive, Motive::LostLand | Motive::Minority) {
                // GV1: the states behind the motive; none, no demand.
                let ids = crate::relations::states_at_stake(
                    &s.relations,
                    world,
                    s.table.as_deref(),
                    (a, b),
                    e.motive == Motive::Minority,
                    r.stake_min,
                );
                let keys: Vec<String> = s
                    .crisis
                    .state_ids
                    .iter()
                    .filter(|(_, id)| ids.contains(id))
                    .map(|(k, _)| k.clone())
                    .collect();
                (!keys.is_empty()).then_some(Ask::States(keys))
            } else {
                // FN10: the reparation, in reference units.
                r.cause
                    .as_ref()
                    .and_then(|c| reparation(c, world, a, b, ctx.date.year))
                    .map(|(_, money)| Ask::Payment(money))
            };
            let Some(ask) = ask else {
                continue;
            };
            if world.war.conflicts.at_war(a, b)
                || world
                    .war
                    .conflicts
                    .crises
                    .iter()
                    .any(|k| (k.by, k.target) == (a, b) || (k.by, k.target) == (b, a))
            {
                continue;
            }
            // 3: the peace holds the pair (the month of the cycle alone let the same war come
            // back every `cooldown_months`, on the same day).
            if r.after_peace && peace_holds(world, ctx.date, r.cooldown_months, &e.by, &e.target) {
                continue;
            }
            out.open.push((a, b, ask));
        }
        out
    }

    fn apply(&self, ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        for (c, on) in changes.mobilise {
            if let Some(cw) = world.war.countries.get_mut(usize::from(c)) {
                cw.mobilized = on;
            }
        }
        for (id, by, declare) in changes.decide {
            crate::war::crisis_decide(world, id, Some(usize::from(by)), declare, ctx.date);
        }
        for (a, b, ask) in changes.open {
            let (ta, tb) = (tag(world, a), tag(world, b));
            let states = match ask {
                Ask::States(st) => st,
                Ask::Payment(amount) => {
                    let demand = crate::treaty::Proposal {
                        side_a: vec![ta.clone()],
                        side_b: vec![tb.clone()],
                        clauses: vec![crate::treaty::Clause {
                            kind: crate::treaty::ClauseKind::Payment { amount },
                            giver: crate::treaty::Side::Parties(vec![tb]),
                            receiver: crate::treaty::Side::Parties(vec![ta]),
                            until: None,
                            note: None,
                        }],
                        term_years: None,
                        notice_years: 0,
                    };
                    crate::war::crisis::open_crisis(world, a, b, demand, None);
                    continue;
                }
            };
            // A claim on every state of the target (the Saar, Mongolia, Tibet) is its union with
            // the claimant; a claim on some of them, their cession.
            let ids: Vec<u16> = states
                .iter()
                .filter_map(|k| self.setup.crisis.state_ids.get(k).copied())
                .collect();
            let whole = world
                .econ
                .regions
                .iter()
                .filter(|r| r.market == b)
                .all(|r| ids.contains(&r.state));
            let kind = if whole {
                crate::treaty::ClauseKind::Union
            } else {
                crate::treaty::ClauseKind::CedeStates { states }
            };
            let demand = crate::treaty::Proposal {
                side_a: vec![ta.clone()],
                side_b: vec![tb.clone()],
                clauses: vec![crate::treaty::Clause {
                    kind,
                    giver: crate::treaty::Side::Parties(vec![tb]),
                    receiver: crate::treaty::Side::Parties(vec![ta]),
                    until: None,
                    note: None,
                }],
                term_years: None,
                notice_years: 0,
            };
            crate::war::crisis::open_crisis(world, a, b, demand, None);
        }
    }
}

/// 3 (`Switches::crisis_after_peace`): `a` and `b` are bound by a treaty signed at the table on
/// opposite sides (`agreement-…`, the key of a proposal settled there: a war's peace, or any
/// other treaty between them), in force or ended less than `cooldown_months` before `date`.
pub fn peace_holds(
    world: &GameWorld,
    date: laplace_schelling::Date,
    cooldown_months: u32,
    a: &str,
    b: &str,
) -> bool {
    let between = |x: &crate::treaty::Agreement| {
        x.key.starts_with("agreement-")
            && ((x.side_a.iter().any(|t| t == a) && x.side_b.iter().any(|t| t == b))
                || (x.side_a.iter().any(|t| t == b) && x.side_b.iter().any(|t| t == a)))
    };
    let now = date.year * 12 + i32::from(date.month);
    let cooldown = i32::try_from(cooldown_months).unwrap_or(i32::MAX);
    world.treaties.agreements.iter().any(between)
        || world.treaties.ended.iter().any(|x| {
            between(x)
                && matches!(x.status, crate::treaty::AgreementStatus::Ended { year }
                    if (year + 1) * 12 + cooldown > now)
        })
}
