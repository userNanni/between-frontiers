//! Relations between countries, measured (`docs/ai.pt-BR.md`, slice 1 of the strategic AI),
//! behind the switch `relations` (off). Read only: nothing in the tick reads these measures yet,
//! and nothing is saved; the interface computes them when it shows them.
//!
//! - **Power:** the Composite Index of National Capability of the Correlates of War (Singer,
//!   Bremer and Stuckey, 1972): the mean of a country's shares of the world's military
//!   spending, military personnel, steel production, primary energy consumption, population and
//!   urban population (NMC Documentation v7.0, "CINC Score", p. 8). Primary energy in coal-ton
//!   equivalents by the NMC's factors (pp. 63-65).
//! - **Lost territory**, per country: its people (its main culture) living in the regions of a
//!   neighbour, and the people of the regions it held in 1925 and no longer holds, over its own.
//! - **Hostility** per pair, 0 to 1000, term by term: territory, minority, regime, causes, arms
//!   race and war push it up; trade, agreements, a common enemy and mutual deterrence pull it
//!   down. The weights are DESIGN VALUES (`data/diplomacy/relations.ron`): no source gives them,
//!   and the calibration moves them later.
//! - **Threat**, per country: the sum over the others of hostility × the power of theirs that
//!   reaches it, over its own power.
//! - **Role**, per country: its rank by power, whether it is a great power, and whether it is
//!   rising or declining by its share of the world's GDP over `trend_years` (the yearly history
//!   the economy keeps; no new state).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use laplace_schelling::Fixed;
use serde::{Deserialize, Serialize};

use crate::econ::catalogue::Catalogue;
use crate::game::GameWorld;

/// The weights of the hostility's terms, per mille of a whole term (DESIGN VALUES).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Weights {
    pub territory: i32,
    /// An open territorial claim between the two (`claims.ron`).
    #[serde(default)]
    pub claim: i32,
    pub minority: i32,
    pub regime: i32,
    pub causes: i32,
    pub arms_race: i32,
    pub war: i32,
    pub trade: i32,
    pub agreement: i32,
    pub common_enemy: i32,
    pub deterrence: i32,
    /// AL9: the causes term, per mille, for a suspicion of secret rearmament (`war::arms`); 0
    /// without the switch's data.
    #[serde(default)]
    pub suspicion: i32,
    /// NB1: the grievance of a neutral harmed by a blockade (`war::grievance`), a whole term at
    /// 1000; nothing while no grievance is kept.
    #[serde(default)]
    pub grievance: i32,
    /// FN8: the memory of war of either against the other (`war::memory`), a whole term at 1000;
    /// nothing while no memory is kept.
    #[serde(default)]
    pub memory: i32,
    /// H4 (HR2): the others' grudge against a country that demanded without a casus belli
    /// (`war::casus_belli`), a whole term at 1000; nothing while no grudge is kept.
    #[serde(default)]
    pub pretext: i32,
    /// GV1: the tension of the agendas that rearm (`agenda_tension`), whose term is the agenda's
    /// own weight; nothing while no tension is kept.
    #[serde(default)]
    pub agenda: i32,
    /// GF1: the rivalry of two great powers (`rivalry`), a whole term at 1000; nothing while no
    /// rivalry is kept.
    #[serde(default)]
    pub rivalry: i32,
}

/// `data/diplomacy/relations.ron`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelationsRules {
    /// Coal-ton equivalents per unit, per mille: coal (1 t), crude oil (1 t: 1.429), natural gas
    /// (1,000 m³: 1.33) (NMC Documentation v7.0, pp. 63-65).
    pub coal_tce: u32,
    pub crude_tce: u32,
    pub gas_tce: u32,
    pub weights: Weights,
    /// Lost territory or minority abroad, per mille of the own people, that gives a whole term.
    pub people_full: u32,
    /// How much a country speaks for its people in a neighbour (the minority term's weight).
    #[serde(default)]
    pub minority_by: MinorityBy,
    /// Which pairs, besides neighbours, the regime term reaches whole.
    #[serde(default)]
    pub regime_reach: RegimeReach,
    /// Military spending per mille of GDP from which, and at which whole, the arms race term
    /// counts.
    pub effort_from: u32,
    pub effort_full: u32,
    /// Trade dependence (the pair's trade over the smaller GDP, per mille) that gives a whole
    /// cooling term.
    pub trade_full: u32,
    /// Hostility from which a country counts as an enemy (for the common enemy).
    pub enemy_from: i32,
    /// Of the power of a country that is not a neighbour, the part that reaches, per mille.
    pub reach_far: u32,
    /// The hostility from which a rival's power counts whole in the threat; below it, in proportion
    /// (`threat_by_hostility`).
    pub threat_whole: u32,
    /// `Switches::threat_by_hostility`: a rival's part of the threat is weighed once more by its
    /// hostility over `threat_whole`, at most whole. Off: every hostility counts in full.
    #[serde(skip)]
    pub threat_by_hostility: bool,
    /// `Switches::threat_fine_power`: the threat reads the power per million of the world's, with
    /// no least of one. Off: per mille, and a country below one counts as one.
    #[serde(skip)]
    pub threat_fine_power: bool,
    /// A great power holds at least this share of the world's power, per mille.
    pub great_power: u32,
    /// Years over which the trend is read, and the change of the share of the world's GDP, per
    /// mille of the share, that makes a country rising (or, negative, declining).
    pub trend_years: i32,
    pub rising: i32,
    /// EP1, the AI's tariffs and embargoes as a weapon (`pressure`, switch
    /// `ai_economic_pressure`).
    #[serde(default)]
    pub pressure: Option<crate::pressure::PressureRules>,
    /// NB1, the grievance of the neutrals harmed by a blockade (`war::grievance`, switch
    /// `blockade_grievance`).
    #[serde(default)]
    pub grievance: Option<crate::war::grievance::GrievanceRules>,
    /// FN8, the memory of war (`war::memory`, switch `war_memory`).
    #[serde(default)]
    pub war_memory: Option<crate::war::memory::MemoryRules>,
    /// H4, the casus belli and the cost of a demand without one (`war::casus_belli`, switch
    /// `casus_belli`).
    #[serde(default)]
    pub casus_belli: Option<crate::war::casus_belli::CasusBelliRules>,
    /// RV2, how fast an ended claim leaves the hostility (`claim_memory`, switch `claim_fades`).
    #[serde(default)]
    pub claim_fades: Option<crate::claim_memory::FadeRules>,
    /// GV1, how fast the tension of the agendas rises and falls (`agenda_tension`, switch
    /// `agenda_tension`).
    #[serde(default)]
    pub agenda_tension: Option<crate::agenda_tension::TensionRules>,
    /// GF1, when two great powers become rivals (`rivalry`, switch `power_rivalry`).
    #[serde(default)]
    pub rivalry: Option<crate::rivalry::RivalryRules>,
    /// GV2: the hostility at which a rival's size weighs whole in the military budget
    /// (`CountryMeasures::race`); at 0 it never weighs.
    #[serde(default)]
    pub race_full: i32,
}

/// How much a country speaks for its people in a neighbour: the minority term is weighed by it.
/// Both are DESIGN choices, measured side by side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MinorityBy {
    /// The share of the culture's people that live in the claimant's metropole: who holds 0.1 %
    /// of the Catalans does not speak for them; who holds most of the Albanians or of the
    /// Hungarians does.
    #[default]
    HomeShare,
    /// The claimant's people over the holder's, at most whole.
    PopulationRatio,
}

/// Which pairs, besides neighbours, the regime term reaches whole; the others at `reach_far`.
/// DESIGN choice; both measured.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegimeReach {
    /// Two powers (each at `great_power` or more): interests the world over, as the United
    /// States and the Soviet Union from 1917, without a border or a bomb.
    #[default]
    Powers,
    /// A pair where either holds nuclear warheads.
    Warheads,
}

/// What the measures need from the data, made once.
#[derive(Clone, Debug)]
pub struct RelationsSetup {
    pub rules: RelationsRules,
    /// The owner of each region in 1925.
    pub owner_1925: Vec<u16>,
    /// Pairs of neighbouring states (`war::terrain::BordersFile`).
    pub state_borders: Vec<(u16, u16)>,
    /// Goods: coal, crude oil, natural gas, steel.
    pub goods: [Option<u16>; 4],
    /// The unit type of a nuclear warhead, if any.
    pub warhead: Option<u16>,
    /// The territorial claims (`data/diplomacy/claims.ron`): (claimant, holder, from, until).
    pub claims: Vec<(u16, u16, i32, Option<i32>)>,
    /// The states of each claim (claimant, holder, states), for the AI's real demands (IA13).
    pub claim_states: Vec<(u16, u16, Vec<String>)>,
    /// What ends a claim: the same states by id (`Switches::claim_land`) and the treaty that
    /// recognises the border (`Switches::claim_treaty`).
    pub claim_land: Arc<ClaimLand>,
}

/// The land behind the claims of `claims.ron`: whether the target still holds any of it. Read by
/// everything a claim weighs in: the hostility, the casus belli, the AI's fronts, a third
/// country's entry in a war (`Switches::claim_land`) and the AI's demands
/// (`Switches::claim_held`). Read from the map each time, so a claim whose land the target takes
/// back weighs again. With `Switches::claim_treaty`, also whether the claimant recognised the
/// target's border, read from the agreements in force in the same places.
#[derive(Clone, Debug, Default)]
pub struct ClaimLand {
    /// `Switches::claim_land`.
    pub on: bool,
    /// `Switches::claim_treaty`.
    pub treaty: bool,
    /// The states of each claim that names them, by (claimant, holder).
    pub states: BTreeMap<(u16, u16), Vec<u16>>,
}

impl ClaimLand {
    /// Whether `b` holds one of the states `a` claims from it; a claim without states always
    /// counts.
    pub fn held(&self, world: &GameWorld, a: u16, b: u16) -> bool {
        self.states.get(&(a, b)).is_none_or(|ids| {
            world
                .econ
                .regions
                .iter()
                .any(|r| r.market == b && ids.contains(&r.state))
        })
    }

    /// Whether the claim of `a` on `b`, open by its dates, weighs: always with the switches off.
    pub fn weighs(&self, world: &GameWorld, a: u16, b: u16) -> bool {
        (!self.on || self.held(world, a, b)) && !(self.treaty && renounced(world, a, b))
    }
}

/// Whether `a` recognises the border of `b` by an agreement in force that neither broke against
/// the other: what renounces a claim (Hungary and Romania, 1996).
pub fn renounced(world: &GameWorld, a: u16, b: u16) -> bool {
    let tag = |c: u16| {
        world
            .countries
            .as_slice()
            .get(usize::from(c))
            .map(|x| x.tag.as_str())
    };
    match (tag(a), tag(b)) {
        (Some(a), Some(b)) => world.treaties.recognises_border(a, b),
        _ => false,
    }
}

/// A territorial claim between governments, coded by hand with its source
/// (`data/diplomacy/claims.ron`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub claimant: String,
    pub holder: String,
    pub territory: String,
    pub from: i32,
    pub until: Option<i32>,
    /// The map's states the claimant demands in the game (IA13, `Switches::ai_crisis`): only
    /// where the territory is a whole state; empty, the claim is demanded only in the shadow.
    #[serde(default)]
    pub states: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimsFile {
    pub claims: Vec<Claim>,
}

/// The six components of the CINC, in order.
pub const COMPONENTS: [&str; 6] = [
    "military_spending",
    "military_personnel",
    "steel",
    "energy",
    "population",
    "urban_population",
];

/// A country's measures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CountryMeasures {
    pub country: u16,
    /// Its share of the world in each component, per mille, and their mean (the CINC).
    pub shares: [u32; 6],
    pub cinc: u32,
    /// 1 for the strongest.
    pub rank: u16,
    pub great_power: bool,
    /// Change of its share of the world's GDP over `trend_years`, per mille of the share.
    pub trend: i32,
    pub role: Role,
    /// Lost territory, per mille of its own people.
    pub lost_territory: u32,
    /// Threat, per mille of its own power.
    pub threat: u32,
    /// The power the threat reads: `cinc`, or per million (`threat_fine_power`).
    pub threat_power: i128,
    /// GV2: how much its largest hostile rival makes it arm, 0 to 1000: the hostility over
    /// `race_full`, the rival's power over its own at most whole, and the reach. The largest,
    /// not the sum: many small enemies do not make one rival. Read by the military budget with
    /// `Switches::rival_race`.
    pub race: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The strongest.
    Leading,
    /// A great power, neither rising nor declining.
    Great,
    Rising,
    Declining,
    Small,
}

/// The terms of a pair's hostility, each 0 to 1000 before its weight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Terms {
    pub territory: i32,
    pub claim: i32,
    pub minority: i32,
    pub regime: i32,
    pub causes: i32,
    pub arms_race: i32,
    pub war: i32,
    pub trade: i32,
    pub agreement: i32,
    pub common_enemy: i32,
    pub deterrence: i32,
    /// NB1: the larger grievance of either against the other's blockade.
    pub grievance: i32,
    /// FN8: the larger memory of war of either against the other.
    pub memory: i32,
    /// H4: the larger grudge of the others against either, for a demand without a casus belli.
    pub pretext: i32,
    /// GV1: the larger tension of either's agendas against the other.
    pub agenda: i32,
    /// GF1: the rivalry of two great powers.
    pub rivalry: i32,
}

impl Terms {
    /// The weighted sum, 0 to 1000: the terms that push up less those that pull down.
    pub fn hostility(&self, w: &Weights) -> i32 {
        let up = self.territory * w.territory
            + self.claim * w.claim
            + self.minority * w.minority
            + self.regime * w.regime
            + self.causes * w.causes
            + self.arms_race * w.arms_race
            + self.war * w.war
            + self.grievance * w.grievance
            + self.memory * w.memory
            + self.pretext * w.pretext
            + self.agenda * w.agenda
            + self.rivalry * w.rivalry;
        let down = self.trade * w.trade
            + self.agreement * w.agreement
            + self.common_enemy * w.common_enemy
            + self.deterrence * w.deterrence;
        ((up - down) / 1000).clamp(0, 1000)
    }
}

/// A pair's hostility (`a` < `b`), with its terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pair {
    pub a: u16,
    pub b: u16,
    pub terms: Terms,
    pub hostility: i32,
}

/// Every measure, for the world as it is.
#[derive(Clone, Debug, Default)]
pub struct Relations {
    pub countries: Vec<CountryMeasures>,
    /// Every pair with a term, sorted by (a, b).
    pub pairs: Vec<Pair>,
    /// What one country has at stake in another, by direction (a, b): (its people of 1925 now
    /// held by b, its people in b's metropole), per mille of its own people. Only pairs with
    /// either.
    pub stakes: BTreeMap<(u16, u16), (u32, u32)>,
    /// Neighbouring pairs (a < b), by their regions' states.
    pub near: BTreeSet<(u16, u16)>,
    /// Where each pair (a < b) is in `pairs`, `a × n + b`, `u32::MAX` for none: [`Relations::pair`]
    /// is asked for every pair of countries many times a month. Empty: the search instead.
    index: Vec<u32>,
    n: usize,
}

impl Relations {
    pub fn pair(&self, a: u16, b: u16) -> Option<&Pair> {
        let k = (a.min(b), a.max(b));
        let (x, y) = (usize::from(k.0), usize::from(k.1));
        if self.index.len() == self.n * self.n && y < self.n {
            let i = self.index[x * self.n + y];
            return self
                .pairs
                .get(i as usize)
                .filter(|p| (p.a, p.b) == k)
                .or_else(|| self.search(k));
        }
        self.search(k)
    }

    fn search(&self, k: (u16, u16)) -> Option<&Pair> {
        self.pairs
            .binary_search_by_key(&k, |p| (p.a, p.b))
            .ok()
            .map(|i| &self.pairs[i])
    }

    /// The index of [`Relations::pairs`] for `n` countries.
    fn indexed(mut self, n: usize) -> Self {
        let mut index = vec![u32::MAX; n * n];
        for (i, p) in self.pairs.iter().enumerate() {
            let (a, b) = (usize::from(p.a), usize::from(p.b));
            if a < n && b < n {
                index[a * n + b] = i as u32;
            }
        }
        self.index = index;
        self.n = n;
        self
    }

    pub fn hostility(&self, a: u16, b: u16) -> i32 {
        self.pair(a, b).map_or(0, |p| p.hostility)
    }
}

/// Yes or no for each pair of `n` countries, either way round.
struct Grid {
    n: usize,
    cells: Vec<bool>,
}

impl Grid {
    fn new(n: usize) -> Self {
        Self {
            n,
            cells: vec![false; n * n],
        }
    }

    /// Marks `a` and `b`, both ways; a country beyond the first `n` is never asked about.
    fn mark(&mut self, a: u16, b: u16) {
        let (a, b) = (usize::from(a), usize::from(b));
        if a < self.n && b < self.n {
            self.cells[a * self.n + b] = true;
            self.cells[b * self.n + a] = true;
        }
    }

    fn has(&self, a: u16, b: u16) -> bool {
        self.cells[usize::from(a) * self.n + usize::from(b)]
    }
}

fn per_mille(num: i128, den: i128) -> u32 {
    if den <= 0 {
        0
    } else {
        (num * 1000 / den).clamp(0, 1_000_000) as u32
    }
}

impl RelationsRules {
    /// The power the threat reads, by country, from the components and the world's totals: the
    /// CINC per mille, or per million (`threat_fine_power`).
    fn threat_power(&self, comp: &[[i128; 6]], totals: &[i128; 6], cinc: &[u32]) -> Vec<i128> {
        if !self.threat_fine_power {
            return cinc.iter().map(|&x| i128::from(x)).collect();
        }
        comp.iter()
            .map(|x| {
                (0..6)
                    .filter(|&k| totals[k] > 0)
                    .map(|k| x[k].max(0) * 1_000_000 / totals[k])
                    .sum::<i128>()
                    / 6
            })
            .collect()
    }

    /// A rival's part of the threat, in the unit of `power`: its power by its hostility and its
    /// reach (both 0 to 1000), and with `threat_by_hostility` by the hostility once more.
    pub fn threat_part(&self, hostility: i32, reach: u32, power: i128) -> i128 {
        let part = i128::from(hostility) * i128::from(reach) * power;
        if !self.threat_by_hostility {
            return part / 1_000_000;
        }
        let whole = i128::from(self.threat_whole.max(1));
        part * i128::from(hostility).clamp(0, whole) / (1_000_000 * whole)
    }

    /// The threat, per mille of the country's own power, from the sum of its rivals' parts. With
    /// `threat_fine_power` a country without any power that a rival reaches is under the whole
    /// threat.
    pub fn threat_over(&self, parts: i128, own: i128) -> u32 {
        if self.threat_fine_power && own <= 0 {
            return if parts > 0 { 1_000_000 } else { 0 };
        }
        (parts * 1000 / own.max(1)).clamp(0, 1_000_000) as u32
    }
}

fn scaled(v: u32, full: u32) -> i32 {
    (i64::from(v) * 1000 / i64::from(full.max(1))).clamp(0, 1000) as i32
}

/// The six components of each country, in their own units (spending in money, the rest in
/// The six components of each country, in their own units (spending in money, the rest in
/// people, tonnes and coal-ton equivalents), measured as the NMC measures them: the state, not
/// the empire (NMC Documentation v7.0, p. 12: colonial troops "were usually not included in this
/// total if they were a separately administered force"). Population, urban population and
/// soldiers are the metropole's regions'; steel is what the metropole's plants make; energy is
/// what the metropole's plants burn, plus the households' part of the rest of the country's
/// consumption by the metropole's share of the people (DESIGN: the game keeps no household
/// consumption by region). Military spending is the state's, as the NMC counts it.
fn components(s: &RelationsSetup, cat: &Catalogue, world: &GameWorld) -> Vec<[i128; 6]> {
    let n = world.countries.len();
    let mut out = vec![[0i128; 6]; n];
    let one = i128::from(Fixed::ONE.raw());
    let [coal, crude, gas, steel] = s.goods;
    let r = &s.rules;
    let tce = |g: u16, q: Fixed| -> i128 {
        let f = if Some(g) == coal {
            r.coal_tce
        } else if Some(g) == crude {
            r.crude_tce
        } else if Some(g) == gas {
            r.gas_tce
        } else {
            return 0;
        };
        i128::from(q.raw().max(0)) * i128::from(f) / 1000
    };
    // Energy the plants burn, the country's and the metropole's; people, all and metropole.
    let mut burn_all = vec![0i128; n];
    let mut burn_home = vec![0i128; n];
    let mut people = vec![0i128; n];
    for reg in &world.econ.regions {
        let c = usize::from(reg.market);
        if c >= n {
            continue;
        }
        let m = &world.econ.markets[c];
        for p in &reg.plants {
            if p.levels <= 0 {
                continue;
            }
            // Only the fuel burnt and the steel made at home count: a plant that does neither
            // adds nothing, and its run is not needed.
            let kind = &cat.buildings[p.kind as usize].methods[p.method as usize];
            let fuel = |g: u16| [coal, crude, gas].contains(&Some(g));
            if !kind.inputs.iter().any(|&(g, _)| fuel(g))
                && (reg.colony || !kind.outputs.iter().any(|&(g, _)| Some(g) == steel))
            {
                continue;
            }
            let (_, method, scale) = crate::econ::week::plant_run(cat, reg, m, p);
            let burnt: i128 = method.inputs.iter().map(|&(g, q)| tce(g, q * scale)).sum();
            burn_all[c] += burnt;
            if !reg.colony {
                burn_home[c] += burnt;
                out[c][2] += method
                    .outputs
                    .iter()
                    .filter(|(g, _)| Some(*g) == steel)
                    .map(|&(_, q)| i128::from((q * scale).raw().max(0)))
                    .sum::<i128>();
            }
        }
        for (pi, pop) in reg.pops.iter().enumerate() {
            let size = i128::from(pop.size.max(0)) * one;
            people[c] += size;
            if reg.colony {
                continue;
            }
            if pi == crate::econ::prof::SOLDIER {
                out[c][1] += size;
            }
            out[c][4] += size;
            if crate::econ::migration::is_urban(pi) {
                out[c][5] += size;
            }
        }
    }
    for (c, m) in world.econ.markets.iter().enumerate().take(n) {
        out[c][0] = i128::from(crate::econ::public::military_room(m, cat).raw().max(0));
        let used: i128 = [coal, crude, gas]
            .into_iter()
            .flatten()
            .map(|g| {
                tce(
                    g,
                    m.demand.get(usize::from(g)).copied().unwrap_or(Fixed::ZERO),
                )
            })
            .sum();
        let households = (used - burn_all[c]).max(0);
        out[c][3] = burn_home[c]
            + if people[c] > 0 {
                households * out[c][4] / people[c]
            } else {
                0
            };
    }
    out
}

/// Neighbouring countries, by their regions' states.
fn neighbours(s: &RelationsSetup, world: &GameWorld) -> BTreeSet<(u16, u16)> {
    let mut owner: BTreeMap<u16, BTreeSet<u16>> = BTreeMap::new();
    for r in &world.econ.regions {
        owner.entry(r.state).or_default().insert(r.market);
    }
    let mut out = BTreeSet::new();
    for &(x, y) in &s.state_borders {
        let (Some(a), Some(b)) = (owner.get(&x), owner.get(&y)) else {
            continue;
        };
        for &p in a {
            for &q in b {
                if p != q {
                    out.insert((p.min(q), p.max(q)));
                }
            }
        }
    }
    out
}

/// Who lives where, against the map of 1925: what the lost territory and the minority term
/// read (`measure`, and politics' `lost_territory` with `Switches::lost_territory`).
struct Lands {
    near: BTreeSet<(u16, u16)>,
    /// Each country's main culture.
    cultures: Option<Vec<Option<u16>>>,
    /// Each country's people.
    people: Vec<i128>,
    /// (country, region's owner) -> people of the country's culture there.
    abroad: BTreeMap<(u16, u16), i128>,
    /// Each culture's people in the world.
    culture_all: BTreeMap<u16, i128>,
    /// Each country's main culture at home (its metropole).
    home: Vec<i128>,
    /// (country, holder) -> people of the regions the country held in 1925 that the holder
    /// owns or controls now.
    taken: BTreeMap<(u16, u16), i128>,
}

impl Lands {
    fn of(
        s: &RelationsSetup,
        world: &GameWorld,
        table: Option<&crate::demography::communities::CommunityTable>,
    ) -> Self {
        let n = world.countries.len();
        let near = neighbours(s, world);
        // Asked once per community of every region below: a table, not the set.
        let mut near_grid = Grid::new(n);
        for &(a, b) in &near {
            near_grid.mark(a, b);
        }
        let is_near =
            |a: u16, b: u16| usize::from(a) < n && usize::from(b) < n && near_grid.has(a, b);
        // Each country's main culture, and its people.
        // Each region's people by community, once: the main cultures and the minorities below
        // read the same rows.
        let rows: Vec<Vec<(crate::communities::CommunityId, i64)>> = if table.is_some() {
            world
                .demography
                .communities
                .iter()
                .take(world.econ.regions.len())
                .map(|c| c.by_community())
                .collect()
        } else {
            Vec::new()
        };
        let cultures = table.map(|t| {
            crate::influence::main_cultures_of(world, t, |ri| rows.get(ri).map(Vec::as_slice))
        });
        let mut people = vec![0i128; n];
        for reg in &world.econ.regions {
            if usize::from(reg.market) < n {
                people[usize::from(reg.market)] += i128::from(reg.population().max(0));
            }
        }
        // (country, region's owner) -> people of the country's culture there.
        let mut abroad: BTreeMap<(u16, u16), i128> = BTreeMap::new();
        // Each culture's people in the world, and each country's main culture at home (its
        // metropole): who speaks for a people abroad.
        let mut culture_all: BTreeMap<u16, i128> = BTreeMap::new();
        let mut home = vec![0i128; n];
        if let (Some(t), Some(cult)) = (table, cultures.as_ref()) {
            // The countries whose main culture each culture is, in id order: a region's people of
            // a culture are a minority only of those.
            let mut speaks: BTreeMap<u16, Vec<u16>> = BTreeMap::new();
            for (c, main) in cult.iter().enumerate() {
                if let Some(culture) = main {
                    speaks.entry(*culture).or_default().push(c as u16);
                }
            }
            for (reg, rows) in world.econ.regions.iter().zip(&rows) {
                let m = usize::from(reg.market);
                let theirs = cult.get(m).copied().flatten();
                for &(id, k) in rows {
                    let culture = t.culture(id);
                    let k = i128::from(k.max(0));
                    *culture_all.entry(culture).or_default() += k;
                    if !reg.colony && m < n && cult[m] == Some(culture) {
                        home[m] += k;
                    }
                    // A minority: the country's culture in a neighbour's metropole where it is
                    // not the neighbour's own (the Germans of Germany are no Swiss minority, the
                    // Arabs of a French colony no minority of a neighbour in France).
                    if reg.colony || theirs == Some(culture) {
                        continue;
                    }
                    for &c in speaks.get(&culture).into_iter().flatten() {
                        if c != reg.market && is_near(c, reg.market) {
                            *abroad.entry((c, reg.market)).or_default() += k;
                        }
                    }
                }
            }
        }
        // (country, holder) -> people of the regions the country held in 1925 that the holder
        // owns or controls now.
        let mut taken: BTreeMap<(u16, u16), i128> = BTreeMap::new();
        for (ri, reg) in world.econ.regions.iter().enumerate() {
            let Some(&was) = s.owner_1925.get(ri) else {
                continue;
            };
            let holder = world.war.fighting.controller(ri as u32, reg.market);
            if holder != was {
                *taken.entry((was, holder)).or_default() += i128::from(reg.population().max(0));
            }
        }
        Self {
            near,
            cultures,
            people,
            abroad,
            culture_all,
            home,
            taken,
        }
    }

    /// What `a` lost to `b`, per mille of `a`'s people: (its 1925 land `b` holds, its people
    /// in `b`'s metropole).
    fn lost(&self, a: u16, b: u16) -> (u32, u32) {
        let own = self.people[usize::from(a)];
        (
            per_mille(self.taken.get(&(a, b)).copied().unwrap_or(0), own),
            per_mille(self.abroad.get(&(a, b)).copied().unwrap_or(0), own),
        )
    }

    /// [`Lands::lost`] of every pair of the first `n` countries, `a × n + b`: the pairs the maps
    /// do not hold lost nothing.
    fn lost_grid(&self, n: usize) -> Vec<(u32, u32)> {
        let mut out = vec![(0, 0); n * n];
        for (&(a, b), &v) in &self.taken {
            let (a, b) = (usize::from(a), usize::from(b));
            if a < n && b < n {
                out[a * n + b].0 = per_mille(v, self.people[a]);
            }
        }
        for (&(a, b), &v) in &self.abroad {
            let (a, b) = (usize::from(a), usize::from(b));
            if a < n && b < n {
                out[a * n + b].1 = per_mille(v, self.people[a]);
            }
        }
        out
    }

    /// What `c` lost to everyone, per mille of its own people.
    fn lost_all(&self, c: u16, n: usize) -> u32 {
        (0..n as u16)
            .filter(|&o| o != c)
            .map(|o| {
                let (t, m) = self.lost(c, o);
                t + m
            })
            .sum()
    }
}

/// What politics needs to measure the lost territory (`Switches::lost_territory`).
#[derive(Clone, Debug)]
pub struct LostSetup {
    pub relations: RelationsSetup,
    pub table: Option<std::sync::Arc<crate::demography::communities::CommunityTable>>,
}

/// Each country's lost territory, per mille of its own people, in country order: the 1925
/// land another holds now, and its people in a neighbour's metropole (`CountryMeasures::
/// lost_territory`, without the rest of the measures).
pub fn lost_territory(
    s: &RelationsSetup,
    world: &GameWorld,
    table: Option<&crate::demography::communities::CommunityTable>,
) -> Vec<u32> {
    let lands = Lands::of(s, world, table);
    let n = world.countries.len();
    (0..n as u16).map(|c| lands.lost_all(c, n)).collect()
}

/// The states `a` has a motive to demand of `b` without a claim (GV1,
/// `Switches::ai_land_demands`): with `minority`, those of `b`'s metropole on `a`'s land border
/// where most people are of `a`'s main culture; without, those with a region `a` held in 1925
/// that `b` owns now. None if `b` did not exist in 1925 (a former colony is not demanded back),
/// if `a` recognises `b`'s border (`Switches::claim_treaty`), or if the states hold less than
/// `least` per mille of `a`'s own people.
pub fn states_at_stake(
    s: &RelationsSetup,
    world: &GameWorld,
    table: Option<&crate::demography::communities::CommunityTable>,
    (a, b): (u16, u16),
    minority: bool,
    least: u32,
) -> BTreeSet<u16> {
    let none = BTreeSet::new();
    if !s.owner_1925.contains(&b) || (s.claim_land.treaty && renounced(world, a, b)) {
        return none;
    }
    let regions = &world.econ.regions;
    // Each state's people at stake.
    let mut at_stake: BTreeMap<u16, i128> = BTreeMap::new();
    if minority {
        let Some(t) = table else {
            return none;
        };
        let rows: Vec<Vec<(crate::communities::CommunityId, i64)>> = world
            .demography
            .communities
            .iter()
            .take(regions.len())
            .map(|c| c.by_community())
            .collect();
        let cultures =
            crate::influence::main_cultures_of(world, t, |ri| rows.get(ri).map(Vec::as_slice));
        let Some(ours) = cultures.get(usize::from(a)).copied().flatten() else {
            return none;
        };
        let home: BTreeSet<u16> = regions
            .iter()
            .filter(|r| r.market == a && !r.colony)
            .map(|r| r.state)
            .collect();
        let borders: BTreeSet<u16> = s
            .state_borders
            .iter()
            .flat_map(|&(x, y)| [(x, y), (y, x)])
            .filter(|(x, _)| home.contains(x))
            .map(|(_, y)| y)
            .collect();
        // (people of `a`'s culture, everyone) of each state.
        let mut by: BTreeMap<u16, (i128, i128)> = BTreeMap::new();
        for (r, rows) in regions.iter().zip(&rows) {
            if r.market != b || r.colony || !borders.contains(&r.state) {
                continue;
            }
            let x = by.entry(r.state).or_default();
            for &(id, k) in rows {
                let k = i128::from(k.max(0));
                x.1 += k;
                if t.culture(id) == ours {
                    x.0 += k;
                }
            }
        }
        at_stake.extend(
            by.into_iter()
                .filter(|(_, (own, all))| own * 2 > *all)
                .map(|(st, (own, _))| (st, own)),
        );
    } else {
        for (r, &was) in regions.iter().zip(&s.owner_1925) {
            if was == a && r.market == b {
                *at_stake.entry(r.state).or_default() += i128::from(r.population().max(0));
            }
        }
    }
    let people: i128 = regions
        .iter()
        .filter(|r| r.market == a)
        .map(|r| i128::from(r.population().max(0)))
        .sum();
    if per_mille(at_stake.values().sum(), people) < least.max(1) {
        return none;
    }
    at_stake.into_keys().collect()
}

/// Measures the world.
pub fn measure(
    s: &RelationsSetup,
    cat: &Catalogue,
    world: &GameWorld,
    table: Option<&crate::demography::communities::CommunityTable>,
    year: i32,
) -> Relations {
    let r = &s.rules;
    let n = world.countries.len();
    // Power.
    let comp = components(s, cat, world);
    let totals: [i128; 6] = std::array::from_fn(|k| comp.iter().map(|x| x[k]).sum());
    let shares: Vec<[u32; 6]> = comp
        .iter()
        .map(|x| std::array::from_fn(|k| per_mille(x[k], totals[k])))
        .collect();
    let cinc: Vec<u32> = shares.iter().map(|x| x.iter().sum::<u32>() / 6).collect();
    let threat_power = r.threat_power(&comp, &totals, &cinc);
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&x, &y| cinc[y].cmp(&cinc[x]).then(x.cmp(&y)));
    let mut rank = vec![0u16; n];
    for (i, &c) in order.iter().enumerate() {
        rank[c] = i as u16 + 1;
    }
    // Trend: the share of the world's GDP now against `trend_years` ago.
    let gdp_share = |y: i32| -> BTreeMap<u16, i128> {
        let rows: Vec<_> = world.econ.history.iter().filter(|h| h.year == y).collect();
        let all: i128 = rows.iter().map(|h| i128::from(h.gdp.raw().max(0))).sum();
        rows.iter()
            .map(|h| {
                (
                    h.market,
                    if all > 0 {
                        i128::from(h.gdp.raw().max(0)) * 1_000_000 / all
                    } else {
                        0
                    },
                )
            })
            .collect()
    };
    let last = world.econ.history.iter().map(|h| h.year).max();
    let (now, then) = match last {
        Some(y) => (gdp_share(y), gdp_share(y - r.trend_years)),
        None => (BTreeMap::new(), BTreeMap::new()),
    };
    let trend = |c: u16| -> i32 {
        match (now.get(&c), then.get(&c)) {
            (Some(&x), Some(&y)) if y > 0 => ((x - y) * 1000 / y).clamp(-100_000, 100_000) as i32,
            _ => 0,
        }
    };
    let lands = Lands::of(s, world, table);
    let near = &lands.near;
    // What the pairs below ask of a pair of countries, as tables by index read once (`Grid`):
    // the same yes or no, and the same numbers, as asking the sets and maps pair by pair.
    let mut near_grid = Grid::new(n);
    for &(a, b) in near {
        near_grid.mark(a, b);
    }
    let is_near = |a: u16, b: u16| near_grid.has(a, b);
    let (cultures, people, culture_all, home) = (
        &lands.cultures,
        &lands.people,
        &lands.culture_all,
        &lands.home,
    );
    let lost_grid = lands.lost_grid(n);
    let lost = |a: u16, b: u16| lost_grid[usize::from(a) * n + usize::from(b)];
    // How much `a` speaks for its people in `b`, per mille (`MinorityBy`): by its share of its
    // culture, which is `a`'s alone, or by the two peoples.
    let home_share: Vec<u32> = (0..n)
        .map(|ai| {
            let all = cultures
                .as_ref()
                .and_then(|c| c[ai])
                .and_then(|k| culture_all.get(&k))
                .copied()
                .unwrap_or(0);
            per_mille(home[ai], all).min(1000)
        })
        .collect();
    let voice = |a: u16, b: u16| -> u32 {
        let (ai, bi) = (usize::from(a), usize::from(b));
        match r.minority_by {
            MinorityBy::HomeShare => home_share[ai],
            MinorityBy::PopulationRatio => per_mille(people[ai], people[bi]).min(1000),
        }
    };
    // Military effort, per mille of GDP.
    let effort: Vec<u32> = world
        .econ
        .markets
        .iter()
        .take(n)
        .map(|m| {
            per_mille(
                i128::from(crate::econ::public::military_room(m, cat).raw().max(0)) * 52,
                i128::from(m.gdp_last_year.raw().max(0)),
            )
        })
        .collect();
    let warheads: Vec<bool> = (0..n)
        .map(|c| {
            s.warhead.is_some_and(|w| {
                world.war.countries.get(c).is_some_and(|cw| {
                    cw.formations
                        .iter()
                        .any(|f| f.unit == w && f.elements.is_positive())
                })
            })
        })
        .collect();
    let tags: Vec<&str> = world
        .countries
        .iter()
        .map(|(_, x)| x.tag.as_str())
        .collect();
    // The lists below only grow over a century; they are read once here instead of once per
    // pair, as tables of who against whom, either way (the same yes or no as scanning them for
    // each pair). A tag names every country that bears it.
    let mut by_tag: BTreeMap<&str, Vec<u16>> = BTreeMap::new();
    for (c, &t) in tags.iter().enumerate() {
        by_tag.entry(t).or_default().push(c as u16);
    }
    let tag_grid = |list: &mut dyn Iterator<Item = (&str, &str)>| {
        let mut g = Grid::new(n);
        for (x, y) in list {
            for &a in by_tag.get(x).into_iter().flatten() {
                for &b in by_tag.get(y).into_iter().flatten() {
                    g.mark(a, b);
                }
            }
        }
        g
    };
    let causes = tag_grid(
        &mut world
            .treaties
            .causes
            .iter()
            .map(|x| (x.holder.as_str(), x.against.as_str())),
    );
    let side = |tags: &[String]| -> Vec<u16> {
        tags.iter()
            .flat_map(|t| by_tag.get(t.as_str()).into_iter().flatten().copied())
            .collect()
    };
    let mut agreements = Grid::new(n);
    for x in &world.treaties.agreements {
        let (sa, sb) = (side(&x.side_a), side(&x.side_b));
        for &a in &sa {
            for &b in &sb {
                agreements.mark(a, b);
            }
        }
    }
    let mut suspected = Grid::new(n);
    for &(a, b) in &world.arms.suspected {
        suspected.mark(a, b);
    }
    let mut claims = Grid::new(n);
    for &(x, y, from, until) in &s.claims {
        if from <= year && until.is_none_or(|u| year <= u) && s.claim_land.weighs(world, x, y) {
            claims.mark(x, y);
        }
    }
    let mut at_war = Grid::new(n);
    for w in &world.war.conflicts.wars {
        for &a in &w.side_a {
            for &b in &w.side_b {
                at_war.mark(a, b);
            }
        }
    }
    let laws = &world.politics.laws;
    let ties = crate::influence::Ties::of(world, Some(cat), year);
    let flows = |a: usize, b: usize| -> i128 {
        let t = &world.econ.trade;
        let k = usize::from(t.n);
        let f = if ties.running { &t.year } else { &t.last_year };
        let at = |x: usize, y: usize| f.get(x * k + y).map_or(0, |v| i128::from(v.raw().max(0)));
        if a < k && b < k {
            at(a, b) + at(b, a)
        } else {
            0
        }
    };
    let mut stakes: BTreeMap<(u16, u16), (u32, u32)> = BTreeMap::new();
    // The pairs: first without the common enemy, then with it.
    let mut pairs: Vec<Pair> = Vec::new();
    for a in 0..n as u16 {
        for b in a + 1..n as u16 {
            let (ta, ma) = lost(a, b);
            let (tb, mb) = lost(b, a);
            if ta + ma > 0 {
                stakes.insert((a, b), (ta, ma));
            }
            if tb + mb > 0 {
                stakes.insert((b, a), (tb, mb));
            }
            let mut t = Terms {
                territory: scaled(ta.max(tb), r.people_full),
                // At most as many abroad as at home before the weight: 700 Catalans in Spain for
                // each Andorran is still one people that Andorra speaks little for.
                minority: scaled(
                    (u64::from(ma.min(1000)) * u64::from(voice(a, b)) / 1000)
                        .max(u64::from(mb.min(1000)) * u64::from(voice(b, a)) / 1000)
                        as u32,
                    r.people_full,
                ),
                ..Default::default()
            };
            // Regimes clash by how far one reaches the other (`RegimeReach`): whole between
            // neighbours, and between two powers or with a nuclear one; `reach_far` otherwise.
            let (ai, bi) = (usize::from(a), usize::from(b));
            let far = match r.regime_reach {
                RegimeReach::Powers => cinc[ai] >= r.great_power && cinc[bi] >= r.great_power,
                RegimeReach::Warheads => warheads[ai] || warheads[bi],
            };
            let reach = if is_near(a, b) || far {
                1000
            } else {
                i64::from(r.reach_far)
            };
            if let (Some(la), Some(lb)) = (laws.get(usize::from(a)), laws.get(usize::from(b))) {
                let (mut same, mut all) = (0i64, 0i64);
                for (x, y) in la.iter().zip(lb) {
                    if let (Some(x), Some(y)) = (x, y) {
                        all += 1;
                        if x == y {
                            same += 1;
                        }
                    }
                }
                if all > 0 {
                    t.regime = ((1000 - same * 1000 / all) * reach / 1000) as i32;
                }
            }
            t.causes = if causes.has(a, b) {
                1000
            } else if suspected.has(a, b) {
                // AL9: a suspicion of secret rearmament, part of a cause.
                r.weights.suspicion.clamp(0, 1000)
            } else {
                0
            };
            // An open claim between the two, either way.
            // RV2: a claim that ended leaves a part that fades (`claim_memory`).
            t.claim = if claims.has(a, b) {
                1000
            } else {
                world.claim_memory.of(a, b).max(world.claim_memory.of(b, a))
            };
            t.war = if at_war.has(a, b) { 1000 } else { 0 };
            // The arms race weighs between those already in conflict (land, a claim, people, a
            // cause, a war): the higher military effort of the two. Where only the memory of an
            // ended claim is left, by that memory.
            let conflict = if t.territory + t.minority + t.causes + t.war > 0 {
                1000
            } else {
                t.claim
            };
            if conflict > 0 {
                let e = effort[usize::from(a)].max(effort[usize::from(b)]);
                let race = scaled(
                    e.saturating_sub(r.effort_from),
                    r.effort_full - r.effort_from,
                );
                t.arms_race = race * conflict / 1000;
            }
            let smaller = world.econ.markets[usize::from(a)]
                .gdp_last_year
                .min(world.econ.markets[usize::from(b)].gdp_last_year);
            t.grievance = i32::from(world.grievance.of(a, b).max(world.grievance.of(b, a)));
            t.memory = world.war_memory.term(a, b);
            t.pretext = i32::from(world.casus_belli.grudge(a).max(world.casus_belli.grudge(b)));
            // GV1: a government that rearms for a goal at the other's cost.
            t.agenda = world
                .agenda_tension
                .of(a, b)
                .max(world.agenda_tension.of(b, a));
            // GF1: two powers of opposed regimes after a shock.
            t.rivalry = world.rivalry.of(a, b);
            t.trade = scaled(
                per_mille(
                    flows(usize::from(a), usize::from(b)),
                    i128::from(smaller.raw().max(0)),
                ),
                r.trade_full,
            );
            t.agreement = if agreements.has(a, b) { 1000 } else { 0 };
            t.deterrence = if warheads[usize::from(a)] && warheads[usize::from(b)] {
                1000
            } else {
                0
            };
            if t != Terms::default() {
                pairs.push(Pair {
                    a,
                    b,
                    terms: t,
                    hostility: t.hostility(&r.weights),
                });
            }
        }
    }
    // Who each country counts as an enemy before the common enemy, one bit per country: a pair
    // has a common enemy when the two rows share a bit other than their own.
    let words = n.div_ceil(64);
    let mut enemies = vec![0u64; n * words];
    let mut mark = |x: usize, y: usize| enemies[x * words + y / 64] |= 1 << (y % 64);
    if r.enemy_from <= 0 {
        // Even a pair with no terms is an enemy at such a threshold.
        for x in 0..n {
            for y in 0..n {
                mark(x, y);
            }
        }
    }
    for p in &pairs {
        let (x, y) = (usize::from(p.a), usize::from(p.b));
        let on = p.hostility >= r.enemy_from;
        for (u, v) in [(x, y), (y, x)] {
            let bit = 1u64 << (v % 64);
            if on {
                enemies[u * words + v / 64] |= bit;
            } else {
                enemies[u * words + v / 64] &= !bit;
            }
        }
    }
    let row = |x: u16| &enemies[usize::from(x) * words..usize::from(x) * words + words];
    for p in &mut pairs {
        let (ra, rb) = (row(p.a), row(p.b));
        let shared = |k: usize| {
            let mut w = ra[k] & rb[k];
            for c in [p.a, p.b] {
                if usize::from(c) / 64 == k {
                    w &= !(1u64 << (c % 64));
                }
            }
            w
        };
        if (0..words).any(|k| shared(k) != 0) {
            p.terms.common_enemy = 1000;
            p.hostility = p.terms.hostility(&r.weights);
        }
    }
    let rel = Relations {
        pairs,
        ..Default::default()
    }
    .indexed(n);
    let countries = (0..n as u16)
        .map(|c| {
            let ci = usize::from(c);
            let own = i128::from(cinc[ci].max(1));
            let threat: i128 = (0..n as u16)
                .filter(|&o| o != c)
                .map(|o| {
                    let reach = if is_near(c, o) || warheads[usize::from(o)] {
                        1000
                    } else {
                        r.reach_far
                    };
                    r.threat_part(rel.hostility(c, o), reach, threat_power[usize::from(o)])
                })
                .sum();
            let race = (0..n as u16)
                .filter(|&o| o != c && r.race_full > 0)
                .map(|o| {
                    let oi = usize::from(o);
                    let both = cinc[ci] >= r.great_power && cinc[oi] >= r.great_power;
                    let reach = if is_near(c, o) || both || warheads[oi] {
                        1000
                    } else {
                        u64::from(r.reach_far)
                    };
                    let hostile = u64::from(scaled(
                        rel.hostility(c, o).max(0) as u32,
                        r.race_full as u32,
                    ) as u32);
                    let size = (u64::from(cinc[oi]) * 1000 / own as u64).min(1000);
                    (hostile * size * reach / 1_000_000) as u32
                })
                .max()
                .unwrap_or(0);
            let lost_all = (0..n)
                .filter(|&o| o != ci)
                .map(|o| {
                    let (t, m) = lost_grid[ci * n + o];
                    t + m
                })
                .sum();
            let great = cinc[ci] >= r.great_power;
            let tr = trend(c);
            let role = if rank[ci] == 1 {
                Role::Leading
            } else if tr >= r.rising {
                Role::Rising
            } else if tr <= -r.rising {
                Role::Declining
            } else if great {
                Role::Great
            } else {
                Role::Small
            };
            CountryMeasures {
                country: c,
                shares: shares[ci],
                cinc: cinc[ci],
                rank: rank[ci],
                great_power: great,
                trend: tr,
                role,
                lost_territory: lost_all,
                threat: r.threat_over(threat, threat_power[ci]),
                threat_power: threat_power[ci],
                race,
            }
        })
        .collect();
    Relations {
        countries,
        stakes,
        near: near.clone(),
        ..rel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w() -> Weights {
        Weights {
            territory: 300,
            claim: 300,
            minority: 200,
            regime: 150,
            causes: 200,
            arms_race: 150,
            war: 1000,
            trade: 200,
            agreement: 200,
            common_enemy: 150,
            deterrence: 200,
            suspicion: 0,
            grievance: 0,
            memory: 0,
            pretext: 0,
            agenda: 0,
            rivalry: 0,
        }
    }

    #[test]
    fn the_terms_add_up_and_the_sum_stays_in_range() {
        let t = Terms {
            territory: 1000,
            minority: 500,
            regime: 1000,
            ..Default::default()
        };
        assert_eq!(t.hostility(&w()), 300 + 100 + 150);
        let calm = Terms {
            trade: 1000,
            agreement: 1000,
            ..t
        };
        assert_eq!(calm.hostility(&w()), 150);
        let war = Terms {
            war: 1000,
            territory: 1000,
            ..Default::default()
        };
        assert_eq!(war.hostility(&w()), 1000);
        assert_eq!(Terms::default().hostility(&w()), 0);
    }
}
