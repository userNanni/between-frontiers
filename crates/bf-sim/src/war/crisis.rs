//! Crisis and declaration (phase 5, slice B, draft): a war starts from a demand refused, never
//! from a bare declaration. The demand is a treaty proposal; accepted, it is carried out as a
//! treaty (`treaty_exec`); refused or left to lapse, the side that demanded declares war or backs
//! down. The AI only answers: as the target it weighs the force against the share of the country
//! asked for (owner's decision W3), and as the side that demanded it backs down. Design in
//! `docs/war.pt-BR.md`, "Crise e declaração".

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use std::collections::BTreeMap;

use super::catalogue::{Domain, Military};
use super::state::{WarState, men};
use crate::game::GameWorld;
use crate::treaty::{ClauseCatalogue, ClauseKind, Proposal, Side};

/// `weeks_left` of a demand that named no deadline: the forces system sets the rules' one.
pub const RULES_DEADLINE: u16 = u16::MAX;

/// Years of tribute a demand is weighed over.
pub const TRIBUTE_YEARS: i64 = 10;

/// What the forces system needs to run crises.
#[derive(Clone, Debug)]
pub struct CrisisSetup {
    pub rules: CrisisRules,
    /// Carries out a demand accepted; without it an accepted demand only closes the crisis.
    pub clauses: Option<ClauseCatalogue>,
    /// Map state key → id (`Region::state`).
    pub state_ids: BTreeMap<String, u16>,
    /// The neighbouring states of each state (`border_rules.neighbours`): whether a crisis is
    /// across a land border or across the sea.
    pub neighbours: std::sync::Arc<BTreeMap<u16, Vec<u16>>>,
    /// IA13 (`Switches::ai_crisis`): the AI that demanded and heard a refusal keeps the crisis
    /// for `shadow::AiCrisis` to declare or back down; off, it backs down at once.
    pub ai_declares: bool,
    /// PG1b (`Switches::demand_rest_as_debt`): a demand accepted is paid at sight as far as the
    /// target's treasury goes, and the rest is owed to the demander
    /// ([`crate::treaty_table::rest_as_debt`]); off, all of it leaves the treasury at once.
    pub rest_as_debt: bool,
}

/// How crises run (`data/military/crisis.ron`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrisisRules {
    /// Weeks the target has to answer when the demand names none (W2: 4).
    pub deadline_weeks: u16,
    /// Force over the target's, per mille, at which a peripheral demand is yielded (W3: 3,000).
    pub yield_ratio: u32,
    /// Share of the country, per mille, from which a demand is existential and never yielded.
    pub existential_share: u32,
    /// Weeks a third party called to war by an agreement has to answer (W4).
    #[serde(default = "default_call_weeks")]
    pub call_weeks: u16,
    /// A call left to lapse is honoured (owner's decision P2) or betrayed.
    #[serde(default = "default_true")]
    pub lapsed_call_honours: bool,
    /// N4 with N10 (the owner, 2026-11-19: (a), symmetric): on a peripheral demand, the
    /// one-sided nuclear advantage of the demander (what its second strike delivers over the
    /// target's unacceptable damage) adds to the ratio of force, and the target's own subtracts
    /// from it. The existential never yields.
    #[serde(default)]
    pub nuclear_term: bool,
    /// Across the sea (no land border between the two), the demander's force counts by its share
    /// of the two navies' tonnage times this per mille, at most whole: with even navies (and
    /// above) it brings its whole force, without a navy none. DESIGN VALUE.
    #[serde(default = "default_sea_full")]
    pub sea_full: u32,
    /// The AI's answer to a call to war by the account (owner's decision IA4; switch
    /// `ai_honour`): `None` with the switch off, and the AI honours every call as before.
    #[serde(default)]
    pub ai_honour: Option<HonourRules>,
}

/// The account of a call to war (IA4): the AI honours it when the price of betraying, the value
/// of the clause it would break times `trust`, covers the cost of entering, a war of `war_years`
/// of its forces' upkeep, by the enemy's power over its own side's, over its readiness (Italy,
/// 1939). The rate of about 75 % of alliances honoured (Leeds, Long and Mitchell, 2000) checks
/// it, and does not set it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HonourRules {
    /// Weight of the price of betraying, per mille. DESIGN VALUE.
    pub trust: u32,
    /// Years of war the cost of entering counts, per mille. DESIGN VALUE.
    pub war_years: u32,
}

fn default_sea_full() -> u32 {
    2000
}

fn default_call_weeks() -> u16 {
    2
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    /// The deadline runs.
    Waiting,
    /// Refused, or the deadline lapsed: the side that demanded declares or backs down.
    Refused,
    /// Accepted: carried out as a treaty in the next week, then closed.
    Accepted,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Crisis {
    pub id: u32,
    /// Market index of the side that demands, and of the target.
    pub by: u16,
    pub target: u16,
    /// The demand: `side_a` the one who demands, `side_b` the target.
    pub demand: Proposal,
    pub weeks_left: u16,
    pub stage: Stage,
    /// Whether the side that demands holds a cause against the target. A demand without one is
    /// allowed and recorded (W1). No causes exist before the treaties' breaches enter the tick.
    pub casus_belli: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct War {
    pub id: u32,
    /// Market indices: the side that declared (its leader first) and the side declared on.
    pub side_a: Vec<u16>,
    pub side_b: Vec<u16>,
    /// The crisis it came from, and its demand, still at stake.
    pub crisis: u32,
    pub demand: Proposal,
    /// (year, month, day) of the declaration.
    pub since: (i32, u8, u8),
}

/// Crises open and wars under way (in `WarState`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conflicts {
    pub crises: Vec<Crisis>,
    pub wars: Vec<War>,
    /// Id of the next crisis or war.
    pub next_id: u32,
    /// Calls to war the player has to answer (W4, `third`).
    pub calls: Vec<super::third::Call>,
}

impl Conflicts {
    pub fn is_empty(&self) -> bool {
        self.crises.is_empty() && self.wars.is_empty() && self.next_id == 0 && self.calls.is_empty()
    }

    pub fn at_war(&self, a: u16, b: u16) -> bool {
        self.wars.iter().any(|w| {
            (w.side_a.contains(&a) && w.side_b.contains(&b))
                || (w.side_a.contains(&b) && w.side_b.contains(&a))
        })
    }
}

/// What the target weighs (W3), term by term, for the crisis screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weighing {
    /// Land force of the side that demands over the target's, per mille.
    pub ratio: i64,
    /// Share of the target asked for, per mille: its people in the states it would give, or the
    /// money over its GDP of last year, whichever is larger.
    pub share: i64,
    /// The ratio it takes to yield at this share; `None` when the demand is existential.
    pub needed: Option<i64>,
    pub yields: bool,
    /// N4 and N10: the demander can coerce (a secure second strike the target lacks).
    pub coerced: bool,
    /// N10: the nuclear term added to the ratio, per mille: the demander's one-sided advantage
    /// less the target's.
    pub nuclear: i64,
}

/// The target yields when the demand is not existential and the force against it reaches the
/// ratio, which rises with the share asked for: `yield_ratio / (1 − share / existential)`.
pub fn weigh(rules: &CrisisRules, ratio: i64, share: i64, union: bool) -> Weighing {
    let existential = i64::from(rules.existential_share.max(1));
    if union || share >= existential {
        return Weighing {
            ratio,
            share,
            needed: None,
            yields: false,
            coerced: false,
            nuclear: 0,
        };
    }
    let needed = i64::from(rules.yield_ratio) * existential / (existential - share);
    Weighing {
        ratio,
        share,
        needed: Some(needed),
        yields: ratio >= needed,
        coerced: false,
        nuclear: 0,
    }
}

/// Whether the clause has the target (the junior side, side B) give it: `Junior`, `All`, or named
/// parties among side B (the AI's demands name the target, `shadow::AiCrisis`).
pub fn target_gives(demand: &Proposal, side: &Side) -> bool {
    match side {
        Side::Junior | Side::All => true,
        Side::Senior => false,
        Side::Parties(t) => t.iter().any(|x| demand.side_b.contains(x)),
    }
}

/// The states (map keys) a demand takes from the target, and whether it absorbs the target.
pub fn states_asked(demand: &Proposal) -> (Vec<&str>, bool) {
    let mut states = Vec::new();
    let mut union = false;
    for c in &demand.clauses {
        if !target_gives(demand, &c.giver) {
            continue;
        }
        match &c.kind {
            ClauseKind::CedeStates { states: s }
            | ClauseKind::ReleaseCountry { states: s, .. }
            | ClauseKind::Occupation { states: s } => {
                states.extend(s.iter().map(String::as_str));
            }
            ClauseKind::Union => union = true,
            _ => {}
        }
    }
    (states, union)
}

/// Money a demand takes from the target over the horizon: payments, and tribute for `years`.
pub fn money_asked(demand: &Proposal, years: i64) -> Fixed {
    demand
        .clauses
        .iter()
        .filter(|c| target_gives(demand, &c.giver))
        .map(|c| match &c.kind {
            ClauseKind::Payment { amount } => *amount,
            ClauseKind::Tribute { yearly } => *yearly * years,
            _ => Fixed::ZERO,
        })
        .sum()
}

/// A country's land combat power, as the front reads it: the fire of the equipment its land
/// formations hold (men, equipment and its generation) times their mean training. Men alone made
/// a large, ill-armed army force the yield of a smaller modern one (China against Japan).
pub fn combat_power(mil: &Military, war: &WarState, country: usize) -> Fixed {
    let Some(c) = war.countries.get(country) else {
        return Fixed::ZERO;
    };
    let land: Vec<_> = c
        .formations
        .iter()
        .filter(|f| mil.types[f.unit as usize].domain == Domain::Land && f.elements.is_positive())
        .collect();
    let equipment: Vec<(u16, Fixed)> = land.iter().flat_map(|f| f.equipment.clone()).collect();
    let elements: Fixed = land.iter().map(|f| f.elements).sum();
    let training = if elements.is_positive() {
        land.iter().map(|f| f.training * f.elements).sum::<Fixed>() / elements
    } else {
        Fixed::ZERO
    };
    mil.land_fire(&equipment) * training
}

/// A country's navy in tonnes.
pub fn sea_tonnage(mil: &Military, war: &WarState, country: usize) -> i64 {
    war.countries.get(country).map_or(0, |c| {
        c.formations
            .iter()
            .filter(|f| mil.types[f.unit as usize].domain == Domain::Sea)
            .map(|f| {
                (f.elements * i64::from(mil.spec(f.unit, usize::from(f.generation)).tonnage))
                    .to_int_floor()
                    .max(0)
            })
            .sum()
    })
}

/// Whether two countries share a land border, by their regions' states.
pub fn land_border(setup: &CrisisSetup, world: &GameWorld, a: u16, b: u16) -> bool {
    let theirs: std::collections::BTreeSet<u16> = world
        .econ
        .regions
        .iter()
        .filter(|r| r.market == b)
        .map(|r| r.state)
        .collect();
    world
        .econ
        .regions
        .iter()
        .filter(|r| r.market == a)
        .any(|r| {
            setup
                .neighbours
                .get(&r.state)
                .is_some_and(|n| n.iter().any(|s| theirs.contains(s)))
        })
}

/// The ratio of force a target weighs (W3), per mille: the demander's combat power over its own;
/// across the sea, the demander's by its share of the two navies (`sea_full`).
pub fn force_ratio(
    setup: &CrisisSetup,
    mil: &Military,
    world: &GameWorld,
    by: u16,
    target: u16,
) -> i64 {
    let (b, t) = (usize::from(by), usize::from(target));
    let mut mine = combat_power(mil, &world.war, b);
    if !land_border(setup, world, by, target) {
        let (sb, st) = (
            sea_tonnage(mil, &world.war, b),
            sea_tonnage(mil, &world.war, t),
        );
        let share = if sb + st > 0 {
            (i64::from(setup.rules.sea_full) * sb / (sb + st)).min(1000)
        } else {
            0
        };
        mine = mine.mul_ratio(share, 1000);
    }
    let theirs = combat_power(mil, &world.war, t);
    if theirs.is_positive() {
        (mine.mul_ratio(1000, 1) / theirs)
            .to_int_floor()
            .clamp(0, 1_000_000_000)
    } else if mine.is_positive() {
        1_000_000_000
    } else {
        0
    }
}

/// Men under arms on land of a country.
pub fn land_men(mil: &Military, war: &WarState, country: usize) -> i64 {
    war.countries.get(country).map_or(0, |c| {
        c.formations
            .iter()
            .filter(|f| mil.types[f.unit as usize].domain == Domain::Land)
            .map(|f| men(mil, f))
            .sum()
    })
}

/// How the target of `k` weighs it: the land force against it and the share it is asked for.
pub fn weigh_crisis(
    setup: &CrisisSetup,
    mil: &Military,
    world: &GameWorld,
    k: &Crisis,
) -> Weighing {
    let ratio = force_ratio(setup, mil, world, k.by, k.target);
    let (states, union) = states_asked(&k.demand);
    let ids: Vec<u16> = states
        .iter()
        .filter_map(|s| setup.state_ids.get(*s).copied())
        .collect();
    let (mut asked, mut all) = (0i64, 0i64);
    for r in world.econ.regions.iter().filter(|r| r.market == k.target) {
        all += r.population();
        if ids.contains(&r.state) {
            asked += r.population();
        }
    }
    let people = if all > 0 { asked * 1000 / all } else { 0 };
    let gdp = world
        .econ
        .markets
        .get(k.target as usize)
        .map_or(Fixed::ZERO, |m| m.gdp_last_year);
    let money = money_asked(&k.demand, TRIBUTE_YEARS);
    let money = if gdp.is_positive() {
        (money.mul_ratio(1000, 1) / gdp).to_int_floor()
    } else {
        0
    };
    let mut w = weigh(&setup.rules, ratio, people.max(money), union);
    // N4 with N10: the target reads both arsenals (the demander's opaque if never tested). On
    // the periphery, a one-sided advantage weighs as force: what the side's second strike
    // delivers over the other's unacceptable damage, the demander's added, the target's taken
    // away.
    if setup.rules.nuclear_term
        && let Some(needed) = w.needed
        && let Some(b) = super::balance::balance(mil, world, k.by, k.target, Some(k.target))
    {
        let term = |i: usize| -> i64 {
            if b.deterrence.secure[i] && !b.deterrence.secure[1 - i] {
                let u = b.sides[1 - i].unacceptable.max(Fixed::ONE);
                (b.deterrence.second_strike[i].delivered.mul_ratio(1000, 1) / u).to_int_floor()
            } else {
                0
            }
        };
        let (by, target) = (term(0), term(1));
        w.nuclear = by - target;
        w.coerced = by > 0;
        w.yields = w.ratio + w.nuclear >= needed;
    }
    w
}

/// What a week of crises does to the world, worked out from it in the forces system's compute.
#[derive(Debug, Default)]
pub struct CrisisWeek {
    pub conflicts: Conflicts,
    /// Demands accepted, to carry out as treaties.
    pub settled: Vec<crate::treaty_exec::Settlement>,
    /// Calls whose deadline ran out, honoured (`true`) or betrayed by the rule `lapsed_call_honours`.
    pub lapsed: Vec<(super::third::Call, bool)>,
}

/// A week of crises: deadlines run, the AI answers as the target (W3) and backs down when it
/// demanded and heard a refusal; accepted demands are settled and close.
pub fn crisis_week(setup: &CrisisSetup, mil: &Military, world: &GameWorld) -> CrisisWeek {
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .map(|i| i as u16);
    let mut out = CrisisWeek {
        conflicts: world.war.conflicts.clone(),
        settled: Vec::new(),
        lapsed: Vec::new(),
    };
    // Calls to war: the deadline runs; lapsed, they are honoured or betrayed by the rules.
    let mut calls = Vec::new();
    for mut c in std::mem::take(&mut out.conflicts.calls) {
        if c.weeks_left == RULES_DEADLINE {
            c.weeks_left = setup.rules.call_weeks;
        }
        // The AI answers at once, by the account (IA4).
        if let Some(r) = setup.rules.ai_honour
            && Some(c.party) != player
        {
            let honour = super::third::honour_account(&r, mil, world, &c).honour;
            out.lapsed.push((c, honour));
            continue;
        }
        if c.weeks_left == 0 {
            out.lapsed.push((c, setup.rules.lapsed_call_honours));
        } else {
            c.weeks_left -= 1;
            calls.push(c);
        }
    }
    out.conflicts.calls = calls;
    let mut keep = Vec::new();
    for mut k in std::mem::take(&mut out.conflicts.crises) {
        if k.weeks_left == RULES_DEADLINE {
            k.weeks_left = setup.rules.deadline_weeks;
        }
        if k.stage == Stage::Waiting {
            if Some(k.target) != player {
                k.stage = if weigh_crisis(setup, mil, world, &k).yields {
                    Stage::Accepted
                } else {
                    Stage::Refused
                };
            } else if k.weeks_left == 0 {
                // Left to lapse: a refusal.
                k.stage = Stage::Refused;
            } else {
                k.weeks_left -= 1;
            }
        }
        match k.stage {
            Stage::Accepted => {
                if let Some(cat) = &setup.clauses {
                    let demand = if setup.rest_as_debt {
                        let mut spent = BTreeMap::new();
                        for (from, _, x) in out.settled.iter().flat_map(|s| &s.payments) {
                            *spent.entry(from.clone()).or_default() += *x;
                        }
                        crate::treaty_table::rest_as_debt(world, &k.demand, spent)
                    } else {
                        k.demand.clone()
                    };
                    if let Ok(s) =
                        crate::treaty_exec::settle(cat, &demand, &format!("crisis-{}", k.id))
                    {
                        out.settled.push(s);
                    }
                }
            }
            // The AI that demanded and heard a refusal backs down.
            Stage::Refused if Some(k.by) != player && !setup.ai_declares => {}
            _ => keep.push(k),
        }
    }
    out.conflicts.crises = keep;
    out
}

/// The side that demanded crisis `id` and heard a refusal declares war or backs down. Declared,
/// both sides call up their reserve; the demand stays at stake in the war; the agreements in
/// force call in third parties (W4, `third::on_declaration`).
pub fn crisis_decide(
    world: &mut GameWorld,
    id: u32,
    by: Option<usize>,
    declare: bool,
    date: laplace_schelling::Date,
) {
    let c = &mut world.war.conflicts;
    let Some(i) = c
        .crises
        .iter()
        .position(|k| k.id == id && Some(k.by as usize) == by && k.stage == Stage::Refused)
    else {
        return;
    };
    // The nuclear ceiling (war::balance): a declaration it blocks does not go; the crisis stays,
    // with its reason on the screen, until the demander backs down.
    if declare
        && world
            .war
            .nuclear
            .blocked(c.crises[i].by, c.crises[i].target)
    {
        return;
    }
    let k = c.crises.remove(i);
    if !declare {
        return;
    }
    open_war(
        world,
        vec![k.by],
        vec![k.target],
        k.id,
        k.demand,
        date,
        true,
    );
}

/// Opens a war: `side_a` declared on `side_b` over `demand` (from crisis `crisis`, `u32::MAX`
/// without one). Both sides call up their reserve; with `calls`, the agreements in force call in
/// third parties (W4). Returns the war's id.
pub fn open_war(
    world: &mut GameWorld,
    side_a: Vec<u16>,
    side_b: Vec<u16>,
    crisis: u32,
    demand: Proposal,
    date: laplace_schelling::Date,
    calls: bool,
) -> u32 {
    let c = &mut world.war.conflicts;
    let wid = c.next_id;
    c.next_id += 1;
    for s in side_a.iter().chain(&side_b) {
        if let Some(cw) = world.war.countries.get_mut(*s as usize) {
            cw.mobilized = true;
        }
    }
    world.war.conflicts.wars.push(War {
        id: wid,
        side_a,
        side_b,
        crisis,
        demand,
        since: (date.year, date.month, date.day),
    });
    if calls {
        super::third::on_declaration(world, wid, RULES_DEADLINE, date);
    }
    wid
}

impl HashState for Proposal {
    fn hash_state(&self, h: &mut StateHasher) {
        // Proposals are small and rare: hashed through their serialized form.
        let bytes = laplace_schelling::save::encode_snapshot(self).unwrap_or_default();
        h.write_len(bytes.len());
        for b in bytes {
            h.write_u8(b);
        }
    }
}

impl HashState for Conflicts {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.crises.len());
        for c in &self.crises {
            h.write_u32(c.id);
            h.write_u16(c.by);
            h.write_u16(c.target);
            c.demand.hash_state(h);
            h.write_u16(c.weeks_left);
            h.write_u8(c.stage as u8);
            c.casus_belli.hash_state(h);
        }
        h.write_len(self.wars.len());
        for w in &self.wars {
            h.write_u32(w.id);
            h.write_len(w.side_a.len());
            for s in &w.side_a {
                h.write_u16(*s);
            }
            h.write_len(w.side_b.len());
            for s in &w.side_b {
                h.write_u16(*s);
            }
            h.write_u32(w.crisis);
            w.demand.hash_state(h);
            h.write_i64(i64::from(w.since.0));
            h.write_u8(w.since.1);
            h.write_u8(w.since.2);
        }
        h.write_u32(self.next_id);
        // Only when there are any: a crisis run without third parties hashes as before them.
        if !self.calls.is_empty() {
            h.write_len(self.calls.len());
            for c in &self.calls {
                c.hash_state(h);
            }
        }
    }
}

/// Opens a crisis: `by` demands `demand` of `to`, with `weeks` to answer (`None`: the rules'
/// deadline). Nothing when the two are the same, at war, or already in a crisis together, or
/// the forces are off. `GameCommand::Demand` and the AI's demands (IA13) open crises here.
pub fn open_crisis(
    world: &mut crate::game::GameWorld,
    by: u16,
    to: u16,
    demand: crate::treaty::Proposal,
    weeks: Option<u16>,
) {
    // A cause of the day, or (H4, `casus_belli`) a claim or an entry's war milestone.
    let casus_belli = super::casus_belli::source(world, by, to).is_some();
    let c = &mut world.war.conflicts;
    if by == to
        || world.war.countries.is_empty()
        || c.at_war(by, to)
        || c.crises
            .iter()
            .any(|k| (k.by, k.target) == (by, to) || (k.by, k.target) == (to, by))
    {
        return;
    }
    let id = c.next_id;
    c.next_id += 1;
    c.crises.push(super::Crisis {
        id,
        by,
        target: to,
        demand,
        // `None` takes the rules' deadline in the forces system's next week.
        weeks_left: weeks.unwrap_or(RULES_DEADLINE),
        stage: super::Stage::Waiting,
        // A cause from a breach the target committed against the one who demands.
        casus_belli,
    });
    // H4 (HR2): a demand without one costs, charged on the first of next month.
    if world.casus_belli.on && !casus_belli {
        world.casus_belli.pending.push((by, to));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> CrisisRules {
        CrisisRules {
            deadline_weeks: 4,
            yield_ratio: 3000,
            existential_share: 500,
            call_weeks: 2,
            lapsed_call_honours: true,
            nuclear_term: true,
            sea_full: 2000,
            ai_honour: None,
        }
    }

    /// Crimea, 2014: a small, peripheral share before a much larger force is yielded.
    #[test]
    fn a_peripheral_demand_by_a_threefold_force_is_yielded() {
        let w = weigh(&rules(), 3500, 50, false);
        assert!(w.yields, "{w:?}");
        assert!(!weigh(&rules(), 2500, 50, false).yields);
    }

    /// Israel, 1948: an existential share is refused whatever the odds.
    #[test]
    fn an_annexation_is_refused_whatever_the_odds() {
        assert!(!weigh(&rules(), 100_000, 0, true).yields);
        assert!(!weigh(&rules(), 100_000, 600, false).yields);
        assert_eq!(weigh(&rules(), 100_000, 600, false).needed, None);
    }

    #[test]
    fn the_ratio_it_takes_rises_with_the_share() {
        let a = weigh(&rules(), 0, 100, false).needed.unwrap();
        let b = weigh(&rules(), 0, 300, false).needed.unwrap();
        assert_eq!(weigh(&rules(), 0, 0, false).needed, Some(3000));
        assert!(a > 3000 && b > a, "{a} {b}");
    }
}
