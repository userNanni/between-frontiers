//! Reads the game data from disk: the economy catalogue and the 1925 scenario. Kept out of the
//! engine (which does no I/O); the client, the server and the benchmark all start here.

use std::collections::BTreeMap;

use laplace_schelling::Fixed;
use std::path::Path;
use std::sync::Arc;

use crate::diplomacy::DiplomacyFile;
use crate::econ::{Catalogue, setup};
use crate::economy::{BuildingsFile, GoodsFile, NeedsFile, PurchasesFile};
use crate::game::GameWorld;
use crate::initial::{IndustryFile, PopulationFile};
use crate::politics::{
    InterestGroupsFile, LawsFile, LawsInForce, MovementsFile, Politics, ScenarioLawsFile,
};
use crate::research::{ResearchState, TechTree, TechnologiesFile};
use crate::resources::{DepositsFile, LandFile, OrchardFile};
use crate::scenario::{CountriesFile, MapFile};

pub struct GameData {
    /// The rule switches the game starts with (`data/rules.ron`, then `BF_RULES`).
    pub switches: crate::game::Switches,
    pub catalogue: Arc<Catalogue>,
    pub countries: CountriesFile,
    pub map: MapFile,
    /// Sea zones, straits and ports, when `assets/map/seas.ron` exists.
    pub seas: Option<crate::sea::SeaGraph>,
    /// Distances between countries for the freight of trade (`econ::trade::Geography`), built
    /// the first time trade by pair is switched on (`trade_geography`).
    trade_geography: std::sync::OnceLock<Arc<crate::econ::trade::Geography>>,
    pub deposits: Option<DepositsFile>,
    pub land: Option<LandFile>,
    /// Orchards of temperate climate (`scenario/1925/orchards.ron`), when it exists.
    pub orchards: Option<OrchardFile>,
    pub population: Option<PopulationFile>,
    pub industry: Option<IndustryFile>,
    /// Organizations, treaties, monetary regimes and tariffs (phase 4; not simulated yet).
    pub diplomacy: Option<DiplomacyFile>,
    /// The technology tree, when `data/research/technologies.ron` exists.
    pub tree: Option<Arc<TechTree>>,
    /// Who lives where, when `data/scenario/1925/communities.ron` exists.
    pub communities: Option<crate::communities::Communities>,
    /// Schooling of 1925 by unit (`scenario/1925/education.ron`) and the adult literacy
    /// campaign (`economy/literacy_campaign.ron`), when they exist.
    pub education_1925: Option<crate::demography::education::EducationFile>,
    pub literacy_campaign: Option<crate::demography::education::CampaignRules>,
    /// Children per woman of 1925 (`scenario/1925/fertility.ron`), when it exists.
    pub fertility_1925: Option<Arc<crate::demography::FertilityStart>>,
    /// Life expectancy of 1925 of the countries of `life.ron`, from `countries.ron`.
    pub life_1925: Option<Arc<crate::demography::LifeStart>>,
    /// Children per woman before the fall (`scenario/1925/fertility_before_fall.ron`), when it
    /// exists.
    pub fertility_before_fall: Option<crate::demography::FertilityBeforeFall>,
    /// What the simulation reads of them, built once.
    pub community_table: Option<Arc<crate::demography::communities::CommunityTable>>,
    /// Laws, interest groups and movements, when `data/politics/laws.ron` exists.
    pub politics: Option<Arc<Politics>>,
    /// Laws in force on the start date, when `data/scenario/1925/laws.ron` exists too.
    pub laws_1925: Option<LawsInForce>,
    /// Units, combat rules and the 1925 forces (phase 5; not simulated yet).
    pub war: Option<crate::war::War>,
    /// Countries that may be born after 1925, when `data/borders/candidates.ron` exists (border
    /// changes; not simulated yet).
    pub candidates: Option<crate::borders::CandidatesFile>,
    /// The clause catalogue of treaties, when `data/diplomacy/clauses.ron` exists (phase 4; not
    /// simulated yet).
    pub clauses: Option<crate::treaty::ClauseCatalogue>,
    /// Debts between governments on the start date, when `war_debts.ron` exists.
    pub war_debts: Option<crate::treaty::WarDebtsFile>,
    /// Rules of influence (`data/diplomacy/influence.ron`; phase 4, not simulated yet).
    pub influence: Option<crate::influence::InfluenceRules>,
    /// The relations' measures (`data/diplomacy/relations.ron`), read with
    /// `Switches::relations`.
    pub relations: Option<crate::relations::RelationsRules>,
    /// The thresholds of the AI's shadow (`data/diplomacy/shadow.ron`), read with
    /// `Switches::shadow_ai`.
    pub shadow: Option<crate::shadow::ShadowRules>,
    /// The territorial claims (`data/diplomacy/claims.ron`), read with `Switches::relations`.
    pub claims: Option<crate::relations::ClaimsFile>,
    /// The land for sale and its price (`data/diplomacy/land_sales.ron`), read with
    /// `Switches::land_price`.
    pub land_sales: Option<crate::treaty::LandSalesFile>,
    /// What the border operations read (map, communities, catalogue, the 1925 subjects).
    pub border_rules: Arc<crate::borders::BorderRules>,
    /// Who did not recognise whom on the start date, when `recognition.ron` exists.
    pub recognition: Option<crate::treaty::RecognitionFile>,
    /// Independence by movement (`data/borders/independence.ron`).
    pub independence: Option<crate::borders::independence::IndependenceRules>,
    /// I2: the bond of each colonial unit in 1925 (`data/borders/colonial_bonds.ron`).
    pub colonial_bonds: Option<crate::borders::independence::ColonialBondsFile>,
    /// The 1925 reserves and the share of new gold that goes to them, when
    /// `data/economy/reserves.ron` exists (read with `Switches::payments_settle`).
    pub settle: Option<Arc<crate::econ::payments::SettleRules>>,
    /// The 1925 regimes and the gold standard's rule, when `data/economy/gold.ron` exists (read
    /// with `Switches::gold_standard`).
    pub gold: Option<Arc<crate::econ::gold::GoldRules>>,
    /// Private capital's rule, when `data/economy/capital.ron` exists (read with
    /// `Switches::capital_follows_rate`).
    pub capital: Option<Arc<crate::econ::capital::CapitalRules>>,
    /// What each country's railways carried in 1925 (`data/economy/rail.ron`); the world reads
    /// it only with `Switches::rail_by_line`.
    pub rail: Option<crate::econ::setup::RailLines>,
    /// The share of the rural households' fuel gathered in 1925 (`data/economy/biomass.ron`);
    /// read only with `Switches::household_biomass`.
    pub biomass: Option<Arc<crate::econ::biomass::BiomassRules>>,
    /// The state's offices with computers (`data/economy/administration.ron`); read only with
    /// `Switches::computer_efficiency` and `fiscal_capacity`.
    pub admin: Option<Arc<crate::econ::admin::AdminRules>>,
    /// The reach of the mass media (`data/politics/media.ron`); read only with `Switches::media`.
    pub media: Option<Arc<crate::media::MediaRules>>,
    /// The peace dividend (`data/economy/dividend.ron`); read only with `Switches::peace_dividend`.
    pub dividend: Option<Arc<crate::econ::public::DividendRule>>,
    /// Private debt as a stock (`data/economy/private_debt.ron`); read only with
    /// `Switches::private_debt`.
    pub private_debt: Option<Arc<crate::econ::private_debt::PrivateDebtRule>>,
    /// The confidence (`data/economy/confidence.ron`); read only with `Switches::confidence`.
    pub confidence: Option<Arc<crate::econ::confidence::ConfidenceRule>>,
    /// The share market (`data/economy/shares.ron`); read only with `Switches::share_market`.
    pub shares: Option<Arc<crate::econ::shares::ShareRule>>,
    /// The mood of the share market (`data/economy/mood.ron`); read only with
    /// `Switches::market_mood`.
    pub mood: Option<Arc<crate::econ::mood::MoodRule>>,
    /// The historical entries (`data/history/entries.ron`), resolved at load; read only with
    /// `Switches::history_entries`.
    pub history_entries: Option<Arc<crate::history_entries::EntriesSetup>>,
    /// The monuments to build (`data/history/monuments.ron`), resolved at load; read only with
    /// `Switches::monuments`.
    pub monuments: Option<Arc<Vec<crate::monuments::Monument>>>,
    /// The historical pressure (`data/history/pressure.ron`) over the entries; read only with
    /// `Switches::history_pressure`.
    pub history_pressure: Option<Arc<crate::history_pressure::PressureSetup>>,
    /// The agendas of wave 1 (`data/history/agendas.ron`), resolved at load; read only with
    /// `Switches::history_agendas`.
    pub agendas: Option<Arc<crate::agendas::AgendasSetup>>,
    /// The historical characters (`data/history/characters.ron`), resolved at load; read only
    /// with `Switches::characters`.
    pub characters: Option<Arc<crate::characters::CharactersSetup>>,
    /// The treaty caps by type in force (`data/military/arms.ron`); read only with
    /// `Switches::arms_by_type`.
    pub arms: Option<Arc<crate::war::arms::ArmsRules>>,
    /// The war economy (`data/military/war_economy.ron`); read only with
    /// `Switches::war_economy`.
    pub war_economy: Option<Arc<crate::war::conversion::WarEconomyRules>>,
    /// The task forces' voyage and bombardment (`data/military/fleet.ron`).
    pub fleet: Option<crate::war::sea::FleetRules>,
}

/// Format of `data/economy/capital.ron`; shares, elasticities and points in thousandths.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CapitalFile {
    long_share: i64,
    short_share: i64,
    long_beta: i64,
    short_beta: i64,
    long_weeks: i64,
    short_weeks: i64,
    risk_aversion: i64,
    float_risk: i64,
    devaluation: i64,
    risk_band: i64,
    control_premium: i64,
}

impl CapitalFile {
    fn resolve(&self) -> Result<crate::econ::capital::CapitalRules, String> {
        let milli = Fixed::from_raw;
        if !(0..1000).contains(&self.long_share)
            || !(0..1000).contains(&self.short_share)
            || self.long_weeks < 1
            || self.short_weeks < 1
        {
            return Err("economy/capital.ron: a share or a pace out of range".into());
        }
        Ok(crate::econ::capital::CapitalRules {
            long_share: milli(self.long_share),
            short_share: milli(self.short_share),
            long_beta: milli(self.long_beta),
            short_beta: milli(self.short_beta),
            long_weeks: self.long_weeks,
            short_weeks: self.short_weeks,
            risk_aversion: milli(self.risk_aversion),
            float_risk: milli(self.float_risk),
            devaluation: milli(self.devaluation),
            risk_band: milli(self.risk_band),
            control_premium: milli(self.control_premium),
        })
    }
}

/// Format of `data/economy/gold.ron`; every rate in thousandths, every parity an exchange-rate
/// index (local units per reference unit, 1925 = 100) in thousandths.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct GoldFile {
    floor: i64,
    rate_per_point: i64,
    max_add: i64,
    withdraw_weeks: u16,
    withdraw: i64,
    exit_weeks: u16,
    contagion: i64,
    contagion_loss: i64,
    control_debt: i64,
    exit_premium: i64,
    premium_weeks: u16,
    calm_inflation: i64,
    calm_monetized: i64,
    calm_weeks: u16,
    return_cover: i64,
    devaluation: i64,
    /// FN19a (`ai_currency`): the rise of unemployment over a year, per mille, and the weeks
    /// with the cover below the legal one at which the AI devalues once.
    #[serde(default)]
    ai_currency: Option<(i64, u16)>,
    /// Legal cover of a central bank the list does not name.
    legal_cover: i64,
    /// (tag, legal cover).
    covers: Vec<(String, i64)>,
    /// (tag, parity) of the countries on gold in 1925.
    gold_1925: Vec<(String, i64)>,
    /// (tag, prewar parity).
    prewar: Vec<(String, i64)>,
    /// Tags the rule never takes back to gold.
    outside: Vec<String>,
}

/// `data/scenario/1925/life.ron`: the countries whose `life_expectancy` in `countries.ron` comes
/// from statistics of the time.
#[derive(serde::Deserialize)]
struct LifeFile {
    countries: Vec<String>,
}

impl LifeFile {
    fn resolve(self, file: &CountriesFile) -> Result<crate::demography::LifeStart, String> {
        let unit = |tag: String| {
            let life = file
                .countries
                .iter()
                .find(|c| c.tag == tag)
                .ok_or_else(|| format!("scenario life.ron: unknown tag {tag}"))?
                .life_expectancy
                .ok_or_else(|| format!("scenario life.ron: {tag} has no life expectancy"))?;
            // Tenths of a year in the file.
            let life = Fixed::from_ratio((f64::from(life) * 10.0).round() as i64, 10);
            Ok(crate::demography::LifeUnit { tag, life })
        };
        let units: Result<_, String> = self.countries.into_iter().map(unit).collect();
        Ok(crate::demography::LifeStart { units: units? })
    }
}

impl GoldFile {
    fn resolve(&self, countries: &CountriesFile) -> Result<crate::econ::gold::GoldRules, String> {
        use crate::econ::gold::Regime;
        let n = countries.countries.len();
        let index = |tag: &str| {
            countries
                .countries
                .iter()
                .position(|c| c.tag == tag)
                .ok_or_else(|| format!("economy/gold.ron: unknown tag {tag}"))
        };
        let milli = |v: i64| Fixed::from_raw(v);
        let parity = |v: i64| {
            if v > 0 {
                Ok(milli(v))
            } else {
                Err(format!("economy/gold.ron: parity {v} is not positive"))
            }
        };
        let mut start = vec![(Regime::Float, crate::econ::money::INDEX_BASE); n];
        for (tag, p) in &self.gold_1925 {
            start[index(tag)?] = (Regime::Gold, parity(*p)?);
        }
        let mut prewar = vec![Fixed::ZERO; n];
        for (tag, p) in &self.prewar {
            prewar[index(tag)?] = parity(*p)?;
        }
        let mut legal_cover = vec![milli(self.legal_cover); n];
        for (tag, c) in &self.covers {
            legal_cover[index(tag)?] = milli(*c);
        }
        let mut outside = vec![false; n];
        for tag in &self.outside {
            outside[index(tag)?] = true;
        }
        if !(0..=1000).contains(&self.floor) || self.calm_weeks == 0 || self.exit_weeks == 0 {
            return Err("economy/gold.ron: floor, calm_weeks or exit_weeks out of range".into());
        }
        Ok(crate::econ::gold::GoldRules {
            start,
            prewar,
            legal_cover,
            outside,
            floor: milli(self.floor),
            rate_per_point: milli(self.rate_per_point),
            max_add: milli(self.max_add),
            withdraw_weeks: self.withdraw_weeks,
            withdraw: milli(self.withdraw),
            exit_weeks: self.exit_weeks,
            contagion: milli(self.contagion),
            contagion_loss: milli(self.contagion_loss),
            control_debt: milli(self.control_debt),
            exit_premium: milli(self.exit_premium),
            premium_weeks: self.premium_weeks,
            calm_inflation: milli(self.calm_inflation),
            calm_monetized: milli(self.calm_monetized),
            calm_weeks: self.calm_weeks,
            return_cover: milli(self.return_cover),
            devaluation: milli(self.devaluation),
            ai: self
                .ai_currency
                .map(|(u, weeks)| crate::econ::gold::AiCurrency {
                    rise: milli(u),
                    weeks,
                }),
            base_1925: Vec::new(),
        })
    }
}

/// The buildings' own cost (`BuildingDef::capital_years`), refused where it is not positive.
/// Without the switch `cost_by_building` it leaves the catalogue: every level costs `CAPITAL_YEARS`.
fn own_costs(buildings: &mut BuildingsFile, on: bool) -> Result<(), String> {
    for b in &mut buildings.buildings {
        if b.capital_years.is_some_and(|y| !y.is_finite() || y <= 0.0) {
            return Err(format!(
                "economy/buildings.ron: {}: capital_years must be positive",
                b.key
            ));
        }
        if !on {
            b.capital_years = None;
        }
    }
    Ok(())
}

/// The methods that belong to a rule switch (`MethodDef::switch`): with the switch off they leave
/// the catalogue and the technologies that list them, so the world is the same as without them;
/// with it on they stay, and the technologies that unlock them lose their own effect on research
/// (`computer_efficiency`: the computer's gain comes through the laboratory's and the
/// university's methods, not twice).
fn switched_methods(
    buildings: &mut BuildingsFile,
    technologies: Option<&mut TechnologiesFile>,
    switches: &crate::game::Switches,
) -> Result<(), String> {
    let mut off: Vec<String> = Vec::new();
    let mut on: Vec<String> = Vec::new();
    for b in &mut buildings.buildings {
        let mut kept = Vec::with_capacity(b.methods.len());
        for mut m in b.methods.drain(..) {
            let key = format!("{}.{}", b.key, m.key);
            for under in std::mem::take(&mut m.under_switch) {
                let Some(is_on) = switch_is_on(switches, &under.switch) else {
                    return Err(format!(
                        "economy/buildings.ron: {key}: unknown switch {}",
                        under.switch
                    ));
                };
                if is_on {
                    if !under.inputs.is_empty() {
                        m.inputs = under.inputs;
                    }
                    if !under.outputs.is_empty() {
                        m.outputs = under.outputs;
                    }
                    if !under.jobs.is_empty() {
                        m.jobs = under.jobs;
                    }
                }
            }
            match &m.switch {
                None => kept.push(m),
                Some(name) => {
                    let Some(is_on) = switch_is_on(switches, name) else {
                        return Err(format!(
                            "economy/buildings.ron: {key}: unknown switch {name}"
                        ));
                    };
                    if is_on {
                        on.push(key);
                        kept.push(m);
                    } else {
                        off.push(key);
                    }
                }
            }
        }
        b.methods = kept;
    }
    if let Some(t) = technologies {
        for tech in &mut t.technologies {
            let unlocks_on = tech.methods.iter().any(|k| on.contains(k));
            tech.methods.retain(|k| !off.contains(k));
            if unlocks_on {
                tech.effects.retain(|(e, _)| e != "research");
            }
            for under in std::mem::take(&mut tech.under_switch) {
                let Some(is_on) = switch_is_on(switches, &under.switch) else {
                    return Err(format!(
                        "research/technologies.ron: {}: unknown switch {}",
                        tech.key, under.switch
                    ));
                };
                if is_on {
                    tech.methods.extend(under.methods);
                }
            }
        }
    }
    Ok(())
}

/// Whether switch `name` is on in `switches`; `None` for a switch no method may belong to.
fn switch_is_on(switches: &crate::game::Switches, name: &str) -> Option<bool> {
    match name {
        "computer_efficiency" => Some(switches.computer_efficiency),
        "bank_output_by_census" => Some(switches.bank_output_by_census),
        "shop_staff_by_census" => Some(switches.shop_staff_by_census),
        "tractor_cost_by_source" => Some(switches.tractor_cost_by_source),
        "tractor_harvest_by_source" => Some(switches.tractor_harvest_by_source),
        "tractor_hands_by_source" => Some(switches.tractor_hands_by_source),
        "mechanized_works_by_technology" => Some(switches.mechanized_works_by_technology),
        _ => None,
    }
}

/// Format of `data/economy/administration.ron`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AdminFile {
    /// The good the offices buy.
    good: String,
    /// (technology, a servant's worth in thousandths, units of the good a week for a thousand
    /// servants), oldest first.
    steps: Vec<(String, u32, f64)>,
}

impl AdminFile {
    fn resolve(
        &self,
        cat: &Catalogue,
        tree: &TechTree,
    ) -> Result<crate::econ::admin::AdminRules, String> {
        let good = cat
            .good(&self.good)
            .ok_or_else(|| format!("economy/administration.ron: unknown good {}", self.good))?;
        let steps = self
            .steps
            .iter()
            .map(|(key, worth, per_thousand)| {
                let t = tree
                    .techs
                    .iter()
                    .position(|t| &t.key == key)
                    .ok_or_else(|| {
                        format!("economy/administration.ron: unknown technology {key}")
                    })?;
                Ok((
                    t as u16,
                    Fixed::from_int(i64::from(*worth)) / 1000,
                    Fixed::from_f64_lossy(*per_thousand),
                ))
            })
            .collect::<Result<_, String>>()?;
        Ok(crate::econ::admin::AdminRules { good, steps })
    }
}

/// Format of `data/politics/media.ron`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct MediaFile {
    electronics: String,
    sets_share: f64,
    /// (technology, units of the good a set or user costs, life in years), for radio, television
    /// and internet.
    sets: Vec<(String, f64, i64)>,
    split: Vec<Vec<f64>>,
    copies_per_literate: f64,
    copies_half_income: f64,
    news_pace: f64,
    people_per_unit: Vec<f64>,
    /// (free growth, official damp, propaganda, free speed, internet against censorship), per
    /// mille; slice 2.
    #[serde(default)]
    effects: Option<(i32, i32, i32, i32, i32)>,
    /// Paid propaganda (MD4): the ceiling in millionths of GDP a year, the share of GDP a year
    /// that buys the whole free reach, the weekly pace of the stock, and the goods it buys.
    #[serde(default)]
    propaganda: Option<PropagandaFile>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PropagandaFile {
    ceiling: u16,
    full_cost: f64,
    pace: f64,
    basket: Vec<(String, i64)>,
}

impl MediaFile {
    fn resolve(
        &self,
        cat: &Catalogue,
        tree: &TechTree,
    ) -> Result<crate::media::MediaRules, String> {
        let electronics = cat
            .good(&self.electronics)
            .ok_or_else(|| format!("politics/media.ron: unknown good {}", self.electronics))?;
        let tech = |key: &str| {
            tree.techs
                .iter()
                .position(|t| t.key == key)
                .map(|t| t as u16)
                .ok_or_else(|| format!("politics/media.ron: unknown technology {key}"))
        };
        let f = Fixed::from_f64_lossy;
        if self.sets.len() != 3
            || self.split.len() != 3
            || self.split.iter().any(|r| r.len() != 3)
            || self.people_per_unit.len() != 4
        {
            return Err(
                "politics/media.ron: three sets, a 3 × 3 split and four people per unit".into(),
            );
        }
        let set = |k: usize| -> Result<(u16, Fixed, i64), String> {
            let (key, price, life) = &self.sets[k];
            Ok((tech(key)?, f(*price), *life))
        };
        Ok(crate::media::MediaRules {
            electronics,
            sets_share: f(self.sets_share),
            sets: [set(0)?, set(1)?, set(2)?],
            split: [0, 1, 2].map(|i| [0, 1, 2].map(|k| f(self.split[i][k]))),
            copies_per_literate: f(self.copies_per_literate),
            copies_half_income: f(self.copies_half_income),
            news_pace: f(self.news_pace),
            people_per_unit: [0, 1, 2, 3].map(|k| f(self.people_per_unit[k])),
            effects: self
                .effects
                .map_or_else(Default::default, |e| crate::media::MediaEffects {
                    free_growth: e.0,
                    official_damp: e.1,
                    propaganda: e.2,
                    free_speed: e.3,
                    internet_censorship: e.4,
                }),
            propaganda: match &self.propaganda {
                None => None,
                Some(p) => Some(crate::media::Propaganda {
                    ceiling: p.ceiling,
                    full_cost: f(p.full_cost),
                    pace: f(p.pace),
                    basket: p
                        .basket
                        .iter()
                        .map(|(key, w)| {
                            cat.good(key)
                                .map(|g| (g, *w))
                                .ok_or_else(|| format!("politics/media.ron: unknown good {key}"))
                        })
                        .collect::<Result<_, String>>()?,
                }),
            },
        })
    }
}

/// Format of `data/economy/biomass.ron`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct BiomassFile {
    /// Share of the households' fuel that was firewood, dung or straw, for a country the list
    /// does not name, by its 1925 GDP per head: (at most this GDP per head, share), ascending.
    by_income: Vec<(u32, f64)>,
    /// GDP per head above which the share falls (`econ::biomass::BiomassRules::falls_above`).
    falls_above: f64,
    /// (tag, share of the households' fuel gathered in 1925).
    households_1925: Vec<(String, f64)>,
}

impl BiomassFile {
    /// The rural households' share: the households' over the rural share of the people (the
    /// towns bought their fuel), at most 1.
    fn resolve(
        &self,
        countries: &CountriesFile,
    ) -> Result<crate::econ::biomass::BiomassRules, String> {
        let mut households: Vec<Option<f64>> = vec![None; countries.countries.len()];
        for (tag, share) in &self.households_1925 {
            let i = countries
                .countries
                .iter()
                .position(|c| &c.tag == tag)
                .ok_or_else(|| format!("economy/biomass.ron: unknown tag {tag}"))?;
            if !(0.0..=1.0).contains(share) {
                return Err(format!("economy/biomass.ron: {tag} share out of range"));
            }
            households[i] = Some(*share);
        }
        let rural_1925 = countries
            .countries
            .iter()
            .zip(households)
            .map(|(c, h)| {
                let h = h.unwrap_or_else(|| {
                    self.by_income
                        .iter()
                        .find(|(top, _)| c.gdp_per_capita <= *top)
                        .or(self.by_income.last())
                        .map_or(0.0, |x| x.1)
                });
                let rural = 1.0 - f64::from(c.urbanization.unwrap_or(0.3)).clamp(0.0, 0.95);
                Fixed::from_f64_lossy((h / rural).min(1.0))
            })
            .collect();
        Ok(crate::econ::biomass::BiomassRules {
            rural_1925,
            falls_above: Fixed::from_f64_lossy(self.falls_above),
        })
    }
}

/// Format of `data/economy/rail.ron`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RailFile {
    /// Tonne-kilometres one unit of the good `transportation` moves.
    tkm_per_unit: f64,
    /// Tonne-kilometres a passenger-kilometre counts for.
    passenger_weight: f64,
    /// The country whose traffic per km of line stands in for those with no traffic.
    reference: String,
    /// (tag, millions of tonne-km, millions of passenger-km) of 1925.
    traffic_1925: Vec<(String, f64, f64)>,
}

impl RailFile {
    fn resolve(
        &self,
        countries: &CountriesFile,
        industry: Option<&crate::initial::IndustryFile>,
    ) -> Result<crate::econ::setup::RailLines, String> {
        let n = countries.countries.len();
        let index = |tag: &str| {
            countries
                .countries
                .iter()
                .position(|c| c.tag == tag)
                .ok_or_else(|| format!("economy/rail.ron: unknown tag {tag}"))
        };
        if self.tkm_per_unit <= 0.0 || self.passenger_weight < 0.0 {
            return Err("economy/rail.ron: tkm_per_unit or passenger_weight out of range".into());
        }
        let km = |tag: &str| {
            industry
                .and_then(|f| f.countries.iter().find(|c| c.country == tag))
                .and_then(|c| c.output.iter().find(|(k, _)| k == "railways_km"))
                .map_or(0.0, |(_, v)| f64::from(*v))
        };
        let week = |tkm: f64, pkm: f64| {
            (tkm + pkm * self.passenger_weight) * 1e6 / self.tkm_per_unit / 52.0
        };
        let mut traffic = vec![-1.0f64; n];
        for (tag, tkm, pkm) in &self.traffic_1925 {
            traffic[index(tag)?] = week(*tkm, *pkm);
        }
        let r = index(&self.reference)?;
        let per_km = traffic[r].max(0.0) / km(&self.reference).max(1.0);
        for (i, c) in countries.countries.iter().enumerate() {
            if traffic[i] < 0.0 {
                traffic[i] = km(&c.tag) * per_km;
            }
        }
        Ok(crate::econ::setup::RailLines { traffic })
    }
}

/// Format of `data/economy/reserves.ron`.
#[derive(serde::Deserialize)]
struct ReservesFile {
    /// Dollars of the source's gold valuation per kilogram of gold.
    dollars_per_kg: f64,
    /// Per mille of the mines' output that goes to the central bank.
    monetary_share: i64,
    /// (tag, millions of dollars) of monetary gold at the end of 1925; a tag may repeat (a
    /// colony's bank goes to its metropole's market).
    gold_1925: Vec<(String, f64)>,
    /// (holder, issuer, millions of dollars) of foreign exchange the central banks held at the
    /// end of 1925.
    #[serde(default)]
    fx_1925: Vec<(String, String, f64)>,
    /// (tag, millions of dollars) of the monetary base at the end of 1925: notes in circulation
    /// and the central bank's sight liabilities.
    #[serde(default)]
    base_1925: Vec<(String, f64)>,
}

impl ReservesFile {
    fn resolve(
        &self,
        cat: &Catalogue,
        countries: &CountriesFile,
    ) -> Result<crate::econ::payments::SettleRules, String> {
        let gold = cat
            .good("gold")
            .ok_or("economy/reserves.ron: the catalogue has no good `gold`")?;
        let gold_price = cat.goods[usize::from(gold)].base_price;
        if self.dollars_per_kg <= 0.0 || !(0..=1000).contains(&self.monetary_share) {
            return Err(
                "economy/reserves.ron: dollars_per_kg or monetary_share out of range".into(),
            );
        }
        let n = countries.countries.len();
        let index = |tag: &str| {
            countries
                .countries
                .iter()
                .position(|c| c.tag == tag)
                .ok_or_else(|| format!("economy/reserves.ron: unknown tag {tag}"))
        };
        // Millions of dollars at the source's gold valuation, in reference units.
        let value = |millions: f64| {
            Fixed::from_f64_lossy(millions * 1e6 / self.dollars_per_kg) * gold_price
        };
        let mut start = vec![Fixed::ZERO; n];
        for (tag, millions) in &self.gold_1925 {
            start[index(tag)?] += value(*millions);
        }
        let mut start_fx: Vec<Vec<(u16, Fixed)>> = vec![Vec::new(); n];
        for (holder, issuer, millions) in &self.fx_1925 {
            let (h, i) = (index(holder)?, index(issuer)?);
            if h == i || *millions < 0.0 {
                return Err(format!(
                    "economy/reserves.ron: fx_1925 {holder} in {issuer}: own currency or negative"
                ));
            }
            let i = u16::try_from(i).map_err(|_| "economy/reserves.ron: too many countries")?;
            match start_fx[h].binary_search_by_key(&i, |x| x.0) {
                Ok(k) => start_fx[h][k].1 += value(*millions),
                Err(k) => start_fx[h].insert(k, (i, value(*millions))),
            }
        }
        let mut base_1925 = vec![Fixed::ZERO; n];
        for (tag, millions) in &self.base_1925 {
            base_1925[index(tag)?] += value(*millions);
        }
        Ok(crate::econ::payments::SettleRules {
            gold,
            gold_price,
            monetary_share: Fixed::from_int(self.monetary_share) / 1000,
            start,
            start_fx,
            base_1925,
        })
    }
}

/// Format of `data/profiles/NAME.ron`: the switches a profile turns on.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileFile {
    switches: Vec<String>,
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    ron::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn optional<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    if path.is_file() {
        read(path).map(Some)
    } else {
        Ok(None)
    }
}

impl GameData {
    /// The switches of `data/rules.ron` (`data` is the `data/` folder), with the profile
    /// `BF_PROFILE` names and `BF_RULES` on as well: what [`GameData::load`] starts with.
    pub fn switches_in(data: &Path) -> Result<crate::game::Switches, String> {
        Self::switches_starting(data, None)
    }

    /// [`GameData::switches_in`] with the starting rule `historical_pressure` (H8) as a campaign
    /// chose it; `None` as the files have it. Chosen off, the rule's name is passed over
    /// wherever it stands, and a switch of H2 to H7 named on its own stays on.
    pub fn switches_starting(
        data: &Path,
        historical: Option<bool>,
    ) -> Result<crate::game::Switches, String> {
        let profile = match std::env::var("BF_PROFILE") {
            Ok(name) if !name.trim().is_empty() => Self::profile(data, name.trim())?,
            _ => String::new(),
        };
        let named = |names: String| {
            if historical != Some(false) {
                return names;
            }
            let kept = names
                .split(',')
                .filter(|n| n.trim() != "historical_pressure");
            kept.collect::<Vec<_>>().join(",")
        };
        let mut switches =
            optional::<crate::game::Switches>(&data.join("rules.ron"))?.unwrap_or_default();
        if let Some(on) = historical {
            switches.historical_pressure = on;
        }
        switches
            .with(&named(profile))
            .map_err(|e| format!("BF_PROFILE: {e}"))?
            .with(&named(std::env::var("BF_RULES").unwrap_or_default()))
            .map_err(|e| format!("BF_RULES: {e}"))
            .map(|s| s.bundled())
    }

    /// The switches of the profile `name` (`data/profiles/NAME.ron`), comma-separated as
    /// `BF_RULES` takes them: a step's switches on together over `data/rules.ron`, which keeps
    /// its own (docs/rules-together.pt-BR.md).
    pub fn profile(data: &Path, name: &str) -> Result<String, String> {
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!("profile {name:?}: not a profile name"));
        }
        let file: ProfileFile = read(&data.join("profiles").join(format!("{name}.ron")))?;
        Ok(file.switches.join(","))
    }

    /// `root` holds `assets/` and `data/`.
    pub fn load(root: &Path) -> Result<Self, String> {
        Self::load_with(root, "")
    }

    /// As [`GameData::load`], with the switches named in `rules` (comma-separated) on as well:
    /// for the switches read at load (`radium`).
    pub fn load_with(root: &Path, rules: &str) -> Result<Self, String> {
        let switches = Self::switches_in(&root.join("data"))?;
        Self::load_switched(root, switches.with(rules)?.bundled())
    }

    /// As [`GameData::load`], with the starting rule a campaign chose
    /// ([`GameData::switches_starting`]).
    pub fn load_starting(root: &Path, historical: Option<bool>) -> Result<Self, String> {
        let switches = Self::switches_starting(&root.join("data"), historical)?;
        Self::load_switched(root, switches)
    }

    fn load_switched(root: &Path, switches: crate::game::Switches) -> Result<Self, String> {
        let data = root.join("data");
        let scenario = data.join("scenario/1925");
        let mut goods: GoodsFile = read(&data.join("economy/goods.ron"))?;
        let mut buildings: BuildingsFile = read(&data.join("economy/buildings.ron"))?;
        if !switches.radium {
            // Without radium the catalogue is main's: the good (the last one) and its place in
            // the methods leave.
            goods.goods.retain(|g| g.key != "radium");
            for b in &mut buildings.buildings {
                for m in &mut b.methods {
                    m.inputs.retain(|(g, _)| g != "radium");
                    m.outputs.retain(|(g, _)| g != "radium");
                    m.fading.retain(|(g, _)| g != "radium");
                }
            }
        }
        if !switches.monuments {
            // Without the monuments the catalogue is main's: their building (the last one) leaves.
            buildings
                .buildings
                .retain(|b| b.key != crate::monuments::BUILDING);
        }
        let mut technologies =
            optional::<TechnologiesFile>(&data.join("research/technologies.ron"))?;
        switched_methods(&mut buildings, technologies.as_mut(), &switches)?;
        own_costs(&mut buildings, switches.cost_by_building)?;
        let needs: NeedsFile = read(&data.join("economy/needs.ron"))?;
        let purchases: PurchasesFile = read(&data.join("economy/purchases.ron"))?;
        let mut catalogue =
            Catalogue::build(&goods, &buildings, &needs, &purchases).map_err(|e| e.to_string())?;
        let rules = purchases.upkeep_rules;
        if switches.households_spend_spare {
            catalogue.spare_ceiling = Fixed::from_int(i64::from(rules.spare_ceiling_loose));
        }
        if switches.upkeep_replaces_wear {
            catalogue.replaced_wear = Some(rules.replaced_wear);
        }
        let tree = technologies
            .map(|mut file| {
                // Without radium the tree is main's: the technology its use fades with leaves.
                if !switches.radium {
                    file.technologies.retain(|t| t.key != "cobalt_teletherapy");
                }
                // Without the switch `helicopter` the tree is main's (`war::load` then gives the
                // helicopter units `gas_turbine`).
                if !switches.helicopter {
                    file.technologies.retain(|t| t.key != "helicopter");
                }
                file
            })
            .map(|file| TechTree::build(&file, &catalogue).map(Arc::new))
            .transpose()
            .map_err(|e| format!("research/technologies.ron: {e}"))?;
        let map: MapFile = read(&root.join("assets/map/provinces.ron"))?;
        let land: Option<LandFile> = optional(&scenario.join("land.ron"))?;
        if let Some(land) = land.as_ref().filter(|_| switches.port_needs_coast) {
            // The coast of the opening (`econ::setup`); ids grow with the order of the states.
            let coast: std::collections::BTreeSet<&str> = land
                .states
                .iter()
                .filter(|s| s.coast)
                .map(|s| s.state.as_str())
                .collect();
            catalogue.inland = map
                .states
                .iter()
                .filter(|s| !coast.contains(s.key.as_str()))
                .map(|s| s.id)
                .collect();
            catalogue.inland.sort_unstable();
        }
        let seas = optional::<crate::sea::SeasFile>(&root.join("assets/map/seas.ron"))?
            .map(crate::sea::SeaGraph::new)
            .transpose()
            .map_err(|e| format!("assets/map/seas.ron: {e}"))?;
        let communities = crate::communities::load(&data, &map)?;
        let education_1925 = optional(&scenario.join("education.ron"))?;
        let fertility_1925 = optional(&scenario.join("fertility.ron"))?.map(Arc::new);
        let fertility_before_fall = optional(&scenario.join("fertility_before_fall.ron"))?;
        let literacy_campaign = optional(&data.join("economy/literacy_campaign.ron"))?;
        let countries: CountriesFile = read(&scenario.join("countries.ron"))?;
        let life_1925 = optional::<LifeFile>(&scenario.join("life.ron"))?
            .map(|f| f.resolve(&countries))
            .transpose()?
            .map(Arc::new);
        let politics = if data.join("politics/laws.ron").is_file() {
            // Without their switches, the banking laws and the movement against the war are not
            // in the catalogue: the politics is main's.
            let mut laws = read::<LawsFile>(&data.join("politics/laws.ron"))?;
            let mut movements = read::<MovementsFile>(&data.join("politics/movements.ron"))?;
            crate::politics::switched_catalogue(
                &mut laws,
                &mut movements,
                switches.banking_law,
                switches.unemployment_law_apart,
                switches.anti_war,
            );
            Some(
                Politics::build(
                    &laws,
                    &read::<InterestGroupsFile>(&data.join("politics/interest_groups.ron"))?,
                    &movements,
                )
                .map_err(|e| format!("data/politics: {e}"))?,
            )
        } else {
            None
        };
        let laws_1925 = match (
            &politics,
            optional::<ScenarioLawsFile>(&scenario.join("laws.ron"))?,
        ) {
            (Some(p), Some(file)) => Some(
                p.resolve(&file, &countries.countries)
                    .map_err(|e| format!("scenario/1925/laws.ron: {e}"))?,
            ),
            _ => None,
        };
        let mut war = crate::war::load(&data, &catalogue, tree.as_deref(), &countries)?;
        // The armies forces.ron leaves out (`Switches::forces_1925_minor`): the League's Armaments
        // Year-Book has none of them; Ethiopia's row has sources of its own.
        let minor_path = scenario.join("forces_minor.ron");
        if switches.forces_1925_minor
            && minor_path.is_file()
            && let Some(w) = war.as_mut()
            && let Some(f) = w.forces_1925.as_mut()
        {
            let minor: crate::war::ForcesFile = read(&minor_path)?;
            minor
                .validate(
                    &w.military,
                    tree.as_deref().ok_or("forces_minor.ron needs the tree")?,
                    &countries,
                )
                .map_err(|e| format!("scenario/1925/forces_minor.ron: {}", e.join("; ")))?;
            f.countries.extend(minor.countries);
        }
        let candidates: Option<crate::borders::CandidatesFile> =
            optional(&data.join("borders/candidates.ron"))?;
        let politics = politics.map(Arc::new);
        // The historical entries name laws, movements and countries: resolved here, at load.
        let entries_file =
            optional::<crate::history_entries::EntriesFile>(&data.join("history/entries.ron"))?;
        let tags: Vec<&str> = countries.countries.iter().map(|c| c.tag.as_str()).collect();
        let history_entries = match (&entries_file, politics.as_deref()) {
            (Some(f), Some(p)) => Some(Arc::new(f.resolve(p, &tags)?)),
            _ => None,
        };
        // The monuments name laws, technologies and states: resolved here, at load.
        let monuments = match (
            optional::<crate::monuments::MonumentsFile>(&data.join("history/monuments.ron"))?,
            politics.as_deref(),
            tree.as_deref(),
        ) {
            (Some(f), Some(p), Some(t)) => Some(Arc::new(f.resolve(p, t, &|k| {
                map.states.iter().find(|s| s.key == k).map(|s| s.id)
            })?)),
            _ => None,
        };
        // The characters name movements, entries and countries: resolved here, at load.
        let characters = match (
            optional::<crate::characters::CharactersFile>(&data.join("history/characters.ron"))?,
            politics.as_deref(),
        ) {
            (Some(f), Some(p)) => Some(Arc::new(f.resolve(
                p,
                entries_file.as_ref(),
                &tags,
                laplace_schelling::Date::new(1925, 1, 1),
            )?)),
            _ => None,
        };
        // H6: the agendas name laws, movements, goods and countries: resolved here, at load.
        let agendas = match (
            optional::<crate::agendas::AgendasFile>(&data.join("history/agendas.ron"))?,
            politics.as_deref(),
        ) {
            (Some(f), Some(p)) => {
                let tags: Vec<&str> = countries.countries.iter().map(|c| c.tag.as_str()).collect();
                Some(Arc::new(f.resolve(p, &catalogue, &tags)?))
            }
            _ => None,
        };
        let history_pressure = match (
            optional::<crate::history_pressure::PressureRule>(&data.join("history/pressure.ron"))?,
            &history_entries,
            politics.as_deref(),
        ) {
            (Some(rule), Some(entries), Some(p)) => Some(Arc::new(
                crate::history_pressure::PressureSetup::new(rule, Arc::clone(entries), p),
            )),
            _ => None,
        };
        // The conduct of the war names interest groups and laws: checked here, at load.
        if let Some(c) = war.as_ref().and_then(|w| w.conduct.clone()) {
            crate::war::support::Conduct::resolve(c, politics.clone())?;
        }
        let clauses: Option<crate::treaty::ClauseCatalogue> =
            optional(&data.join("diplomacy/clauses.ron"))?;
        let mut border_rules = crate::borders::BorderRules::new(
            Arc::new(map.clone()),
            communities.clone().map(Arc::new),
            candidates
                .clone()
                .unwrap_or(crate::borders::CandidatesFile {
                    countries: Vec::new(),
                }),
            &countries,
            tree.clone(),
            politics.as_deref(),
            laplace_schelling::Date::new(1925, 1, 1),
        );
        border_rules.recognition = clauses.as_ref().map(|c| c.policy.recognition_default);
        let border_rules = Arc::new(border_rules);
        let mut diplomacy: Option<DiplomacyFile> = optional(&scenario.join("diplomacy.ron"))?;
        // The caps by type (`Switches::arms_by_type`): off, the treaties cap as before.
        if !switches.arms_by_type
            && let Some(d) = diplomacy.as_mut()
        {
            for t in &mut d.treaties {
                for c in &mut t.clauses {
                    if let crate::treaty::ClauseKind::ArmsLimit { caps } = &mut c.kind {
                        caps.retain(|x| !x.category.by_type());
                    }
                }
            }
        }
        let settle = optional::<ReservesFile>(&data.join("economy/reserves.ron"))?
            .map(|f| f.resolve(&catalogue, &countries).map(Arc::new))
            .transpose()?;
        // The cover reads the 1925 monetary base, which reserves.ron gives at its valuation.
        let gold = optional::<GoldFile>(&data.join("economy/gold.ron"))?
            .map(|f| {
                f.resolve(&countries).map(|mut g| {
                    if let Some(s) = &settle {
                        g.base_1925.clone_from(&s.base_1925);
                    }
                    Arc::new(g)
                })
            })
            .transpose()?;
        let capital = optional::<CapitalFile>(&data.join("economy/capital.ron"))?
            .map(|f| f.resolve().map(Arc::new))
            .transpose()?;
        let industry: Option<IndustryFile> = optional(&scenario.join("industry.ron"))?;
        let rail = optional::<RailFile>(&data.join("economy/rail.ron"))?
            .map(|f| f.resolve(&countries, industry.as_ref()))
            .transpose()?;
        let biomass = optional::<BiomassFile>(&data.join("economy/biomass.ron"))?
            .map(|f| f.resolve(&countries).map(Arc::new))
            .transpose()?;
        let admin = match (
            optional::<AdminFile>(&data.join("economy/administration.ron"))?,
            tree.as_deref(),
        ) {
            (Some(f), Some(t)) => Some(Arc::new(f.resolve(&catalogue, t)?)),
            _ => None,
        };
        let media = match (
            optional::<MediaFile>(&data.join("politics/media.ron"))?,
            tree.as_deref(),
        ) {
            (Some(f), Some(t)) => Some(Arc::new(f.resolve(&catalogue, t)?)),
            _ => None,
        };
        let dividend =
            optional::<crate::econ::public::DividendRule>(&data.join("economy/dividend.ron"))?
                .map(Arc::new);
        let private_debt = optional::<crate::econ::private_debt::PrivateDebtRule>(
            &data.join("economy/private_debt.ron"),
        )?
        .map(Arc::new);
        let confidence = optional::<crate::econ::confidence::ConfidenceRule>(
            &data.join("economy/confidence.ron"),
        )?
        .map(Arc::new);
        let mood =
            optional::<crate::econ::mood::MoodRule>(&data.join("economy/mood.ron"))?.map(Arc::new);
        let shares = optional::<crate::econ::shares::ShareRule>(&data.join("economy/shares.ron"))?
            .map(Arc::new);
        let arms =
            optional::<crate::war::arms::ArmsRules>(&data.join("military/arms.ron"))?.map(Arc::new);
        let fleet = optional::<crate::war::sea::FleetRules>(&data.join("military/fleet.ron"))?;
        let war_economy = optional::<crate::war::conversion::WarEconomyFile>(
            &data.join("military/war_economy.ron"),
        )?
        .map(|f| f.resolve(&catalogue))
        .transpose()?
        .map(Arc::new);
        let data = Self {
            war_economy,
            fleet,
            admin,
            media,
            dividend,
            private_debt,
            confidence,
            shares,
            mood,
            history_entries,
            monuments,
            history_pressure,
            agendas,
            characters,
            arms,
            settle,
            gold,
            capital,
            rail,
            biomass,
            trade_geography: std::sync::OnceLock::new(),
            switches,
            border_rules,
            war,
            tree,
            politics,
            laws_1925,
            catalogue: Arc::new(catalogue),
            countries,
            map,
            seas,
            community_table: communities
                .as_ref()
                .map(|c| Arc::new(crate::demography::communities::CommunityTable::new(c))),
            communities,
            education_1925,
            literacy_campaign,
            fertility_1925,
            life_1925,
            fertility_before_fall,
            deposits: optional(&scenario.join("deposits.ron"))?,
            land,
            orchards: optional(&scenario.join("orchards.ron"))?,
            population: optional(&scenario.join("population.ron"))?,
            industry,
            diplomacy,
            candidates,
            influence: optional(&data.join("diplomacy/influence.ron"))?,
            clauses,
            independence: optional(&data.join("borders/independence.ron"))?,
            colonial_bonds: optional(&data.join("borders/colonial_bonds.ron"))?,
            war_debts: optional(&scenario.join("war_debts.ron"))?,
            shadow: if switches.shadow_ai
                || switches.ai_crisis
                || switches.ai_alliance
                || switches.ai_join_war
            {
                optional(&data.join("diplomacy/shadow.ron"))?
            } else {
                None
            },
            // The AI's military budget reads the relations' measures (`Switches::ai_budget`).
            relations: if switches.relations
                || switches.ai_nuclear
                || switches.ai_economic_pressure
                || switches.blockade_grievance
                || switches.ai_budget
                || switches.shadow_ai
                || switches.ai_crisis
                || switches.ai_alliance
                || switches.ai_join_war
                || switches.rival_aid
                || switches.lost_territory
                || switches.war_memory
                || switches.casus_belli
                || switches.claim_fades
                || switches.agenda_tension
                || switches.power_rivalry
            {
                optional(&data.join("diplomacy/relations.ron"))?
            } else {
                None
            },
            claims: if switches.relations
                || switches.ai_nuclear
                || switches.ai_economic_pressure
                || switches.ai_budget
                || switches.shadow_ai
                || switches.ai_crisis
                || switches.ai_alliance
                || switches.ai_join_war
                || switches.rival_aid
                || switches.ai_fronts
                || switches.casus_belli
                || switches.claim_fades
                || switches.land_not_for_sale
            {
                optional(&data.join("diplomacy/claims.ron"))?
            } else {
                None
            },
            land_sales: if switches.land_price {
                optional(&data.join("diplomacy/land_sales.ron"))?
            } else {
                None
            },
            recognition: optional(&scenario.join("recognition.ron"))?,
        };
        Ok(data)
    }

    /// The terrain of each map state for the war on land: climate, mountain and marsh, forest
    /// and town (`war::state_terrain`).
    fn state_terrains(&self) -> BTreeMap<u16, crate::war::TerrainMix> {
        let (Some(w), Some(land)) = (&self.war, &self.land) else {
            return BTreeMap::new();
        };
        let rules = &w.military.rules;
        let ids = &self.border_rules.state_ids;
        let pop: BTreeMap<&str, (u64, f32)> = self
            .population
            .as_ref()
            .map(|p| {
                p.states
                    .iter()
                    .map(|s| (s.state.as_str(), (s.population, s.urban)))
                    .collect()
            })
            .unwrap_or_default();
        let area: BTreeMap<u16, f32> = self.map.states.iter().map(|s| (s.id, s.area_km2)).collect();
        land.states
            .iter()
            .filter_map(|s| {
                let id = *ids.get(&s.state)?;
                let a = area.get(&id).copied().unwrap_or(1.0).max(1.0);
                let urban = pop.get(s.state.as_str()).map_or(Fixed::ZERO, |(p, u)| {
                    crate::war::urban_share(rules, *p, *u, a)
                });
                let forest = (s.forest_km2 / a).clamp(0.0, 1.0);
                let terrain = w.terrain.as_ref().and_then(|t| t.state(id));
                Some((
                    id,
                    crate::war::state_terrain(rules, terrain, &s.climate, forest, urban),
                ))
            })
            .collect()
    }

    /// Big rivers along the borders between states, by (lower, higher) state id.
    fn river_borders(&self) -> BTreeMap<(u16, u16), Fixed> {
        let Some(t) = self.war.as_ref().and_then(|w| w.terrain.as_ref()) else {
            return BTreeMap::new();
        };
        let mut out = BTreeMap::new();
        for (a, near) in self.border_rules.neighbours.iter() {
            for b in near.iter().filter(|b| *b > a) {
                let r = t.river_share(*a, *b);
                if r.is_positive() {
                    out.insert((*a, *b), r);
                }
            }
        }
        out
    }

    /// The state of each country's capital on the start date: of its metropolitan states, the
    /// one whose centre lies nearest the capital (`capital_lon_lat`).
    /// The centre of every map state, km east and north (longitude scaled by the cosine of the
    /// state's own latitude): for the weeks by rail between two fronts (`war::fronts`).
    fn state_centres_km(&self) -> BTreeMap<u16, (i64, i64)> {
        let meta = &self.map.meta;
        let miller = |lat: f64| {
            1.25 * (std::f64::consts::FRAC_PI_4 + 0.4 * lat.to_radians())
                .tan()
                .ln()
        };
        let (top, bottom) = (miller(meta.lat_top), miller(meta.lat_bottom));
        self.map
            .states
            .iter()
            .map(|s| {
                let lon = f64::from(s.center.0) / f64::from(meta.width.max(1)) * 360.0 - 180.0;
                let y =
                    top - f64::from(s.center.1) / f64::from(meta.height.max(1)) * (top - bottom);
                let lat =
                    (((y / 1.25).exp().atan() - std::f64::consts::FRAC_PI_4) / 0.4).to_degrees();
                let km = 111.32;
                (
                    s.id,
                    (
                        (lon * km * lat.to_radians().cos()).round() as i64,
                        (lat * km).round() as i64,
                    ),
                )
            })
            .collect()
    }

    fn capital_states(&self) -> BTreeMap<String, u16> {
        let meta = &self.map.meta;
        let miller = |lat: f64| {
            1.25 * (std::f64::consts::FRAC_PI_4 + 0.4 * lat.to_radians())
                .tan()
                .ln()
        };
        let (top, bottom) = (miller(meta.lat_top), miller(meta.lat_bottom));
        let lon_lat = |c: (f32, f32)| {
            let lon = f64::from(c.0) / f64::from(meta.width.max(1)) * 360.0 - 180.0;
            let y = top - f64::from(c.1) / f64::from(meta.height.max(1)) * (top - bottom);
            let lat = ((y / 1.25).exp().atan() - std::f64::consts::FRAC_PI_4) / 0.4;
            (lon, lat.to_degrees())
        };
        let great_circle = |a: (f64, f64), b: (f64, f64)| {
            let (la1, la2) = (a.1.to_radians(), b.1.to_radians());
            let dl = (b.0 - a.0).to_radians();
            let h = ((la2 - la1) / 2.0).sin().powi(2)
                + la1.cos() * la2.cos() * (dl / 2.0).sin().powi(2);
            2.0 * 6371.0 * h.sqrt().asin()
        };
        self.countries
            .countries
            .iter()
            .filter_map(|c| {
                self.map
                    .states
                    .iter()
                    .filter(|s| s.owner == c.tag && !s.colony)
                    .map(|s| (great_circle(lon_lat(s.center), c.capital_lon_lat), s.id))
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
                    .map(|(_, id)| (c.tag.clone(), id))
            })
            .collect()
    }

    /// Children per woman before the fall by state id less one: the country's own in the
    /// metropole it had in 1925, the world's elsewhere.
    fn before_fall_by_state(&self, f: &crate::demography::FertilityBeforeFall) -> Vec<Fixed> {
        let mut out = vec![crate::demography::TFR_HIGH; self.border_rules.state_ids.len()];
        for s in &self.map.states {
            let own = (f.units.iter()).find(|u| u.tag == s.owner && !s.colony);
            if let (Some(u), Some(x)) = (own, out.get_mut(usize::from(s.id).wrapping_sub(1))) {
                *x = u.tfr;
            }
        }
        out
    }

    /// States whose climate is mostly cold (continental, subarctic and polar): winter slows
    /// the front there from December to February.
    fn cold_states(&self) -> std::collections::BTreeSet<u16> {
        let Some(land) = &self.land else {
            return Default::default();
        };
        let ids = &self.border_rules.state_ids;
        land.states
            .iter()
            .filter(|s| {
                let cold: f32 = s
                    .climate
                    .iter()
                    .filter(|(k, _)| {
                        matches!(
                            k.as_str(),
                            "humid_continental" | "subarctic" | "tundra" | "ice_cap"
                        )
                    })
                    .map(|(_, v)| v)
                    .sum();
                cold >= 0.5
            })
            .filter_map(|s| ids.get(&s.state).copied())
            .collect()
    }

    /// Switches the forces in peace on (`Switches::forces`), whatever `data/rules.ron` says.
    pub fn enable_forces(&mut self) {
        self.switches.forces = true;
    }

    /// Switches crises and declaration on (`switches.crisis`), with the forces they need.
    pub fn enable_crisis(&mut self) {
        self.switches.forces = true;
        self.switches.crisis = true;
    }

    /// The distances of trade by pair, built on the first call: a game with trade by pair
    /// switched off never pays for them.
    pub fn trade_geography(&self) -> Arc<crate::econ::trade::Geography> {
        Arc::clone(self.trade_geography.get_or_init(|| {
            Arc::new(crate::econ::trade::Geography::build(
                &self.map,
                &self.countries.countries,
                self.seas.as_ref(),
                self.diplomacy.as_ref(),
                &self.catalogue.trade,
            ))
        }))
    }

    /// Each country's gap between its 1925 tariff (`diplomacy.ron`, `tariffs`) and the tariff of
    /// its trade law of 1925, in market order (`econ::customs::Duties`); none without
    /// `trade.customs.rates_1925`.
    pub fn duties(&self) -> crate::econ::customs::Duties {
        use laplace_schelling::Fixed;
        let n = self.countries.countries.len();
        if !self.catalogue.trade.customs.rates_1925 {
            return crate::econ::customs::Duties {
                offset: vec![Fixed::ZERO; n],
            };
        }
        let rates: Vec<Option<Fixed>> = self
            .countries
            .countries
            .iter()
            .map(|c| {
                self.diplomacy
                    .as_ref()
                    .and_then(|d| d.tariff(&c.tag))
                    .map(|t| Fixed::from_f64_lossy(f64::from(t.rate)))
            })
            .collect();
        let tariff = crate::politics::effect_index("tariff");
        let law: Vec<Fixed> = (0..n)
            .map(|ci| match (&self.politics, &self.laws_1925, tariff) {
                (Some(p), Some(laws), Some(e)) => laws.laws.get(ci).map_or(Fixed::ZERO, |set| {
                    let v = p.effects(set, crate::politics::Scope::Metropole)[e];
                    Fixed::from_ratio(i64::from(v), 1000)
                }),
                _ => Fixed::ZERO,
            })
            .collect();
        crate::econ::customs::Duties::new(&rates, &law)
    }

    /// The rules the schedule runs with, with the switches of `data/rules.ron` (and `BF_RULES`).
    pub fn rules(&self) -> crate::game::Rules {
        self.rules_with(self.switches)
    }

    /// The rules the schedule runs with, with these switches.
    pub fn rules_with(&self, switches: crate::game::Switches) -> crate::game::Rules {
        let influence = self.influence.clone().map(|rules| {
            Arc::new(crate::influence::InfluenceSetup {
                rules: crate::influence::InfluenceRules {
                    live_ties: switches.influence_ties,
                    ..rules
                },
                table: self.community_table.clone(),
                colonial: self
                    .politics
                    .as_ref()
                    .map(|p| p.groups.iter().map(|g| g.colonial).collect())
                    .unwrap_or_default(),
                catalogue: Some(Arc::clone(&self.catalogue)),
                borders: Some(Arc::clone(&self.border_rules)),
            })
        });
        // The colonial war (G6), with the war switched on and its rules in `war.ron`.
        let colonial_rules = self
            .war
            .as_ref()
            .filter(|_| switches.war)
            .and_then(|w| w.conduct.as_ref())
            .and_then(|c| c.colonial.clone())
            .map(|mut r| {
                // GC8 (`Switches::guerrilla_garrison`): off, the guerrilla recruits as before.
                if !switches.guerrilla_garrison {
                    r.shortfall_recruit = 0;
                }
                // GC6 (`Switches::loyal_local_forces`): off, no local forces count.
                if !switches.loyal_local_forces {
                    r.local_share = 0;
                    r.local_weight = 0;
                }
                // GC7 (`Switches::resettlement`): off, an order does nothing.
                if !switches.resettlement {
                    r.resettle = None;
                }
                r
            });
        let coastal: Arc<std::collections::BTreeSet<u16>> = Arc::new(
            self.seas
                .as_ref()
                .map(|g| {
                    // A sea with no way out (the Caspian) launches nothing at the open world.
                    let open = |z: u16| {
                        g.file
                            .zones
                            .get(usize::from(z).wrapping_sub(1))
                            .is_some_and(|z| !z.isolated)
                    };
                    g.file
                        .ports
                        .iter()
                        .filter(|p| open(p.zone))
                        .map(|p| p.state)
                        .collect()
                })
                .unwrap_or_default(),
        );
        let independence = match (&self.independence, &self.politics) {
            (Some(rules), Some(politics)) => {
                Some(Arc::new(crate::borders::independence::IndependenceSetup {
                    rules: crate::borders::independence::IndependenceRules {
                        enabled: switches.independence,
                        ..rules.clone()
                    },
                    borders: Arc::clone(&self.border_rules),
                    politics: Arc::clone(politics),
                    cat: Arc::clone(&self.catalogue),
                    clauses: self.clauses.clone().map(Arc::new),
                    influence: influence.clone(),
                    trusteeship: politics.law("trusteeship").map(|l| l as u16),
                    self_rule: crate::politics::effect_index("colonial_self_rule")
                        .filter(|_| switches.self_rule_literacy && rules.self_rule_per_literacy > 0)
                        .map(|e| (e as u8, rules.self_rule_per_literacy)),
                    bonds: self
                        .colonial_bonds
                        .as_ref()
                        .filter(|_| switches.self_rule_by_bond)
                        .map(|f| {
                            Arc::new(
                                f.bonds
                                    .iter()
                                    .map(|b| (b.unit.clone(), b.kind.clone()))
                                    .collect(),
                            )
                        }),
                    by_people: switches.account_by_people,
                    full_value: colonial_rules
                        .as_ref()
                        .filter(|_| switches.account_full_value && switches.colonial_value)
                        .map(|k| (k.trade_share, self.community_table.clone())),
                    services: (
                        self.catalogue.building("school"),
                        self.catalogue.building("hospital"),
                    ),
                    partition: colonial_rules
                        .as_ref()
                        .map(|k| (k.garrison, Arc::clone(&coastal), switches.colony_port_held)),
                    community: match (&self.community_table, switches.community_support) {
                        (Some(table), true) => {
                            Some(Arc::new(crate::borders::independence::CommunitySetup::new(
                                &rules.community,
                                Arc::clone(table),
                            )))
                        }
                        _ => None,
                    },
                }))
            }
            _ => None,
        };
        let war = self.war_rules(switches.forces);
        // Crises follow the forces' switch: built from the war rules already made.
        let crisis = self
            .war
            .as_ref()
            .and_then(|w| w.crisis.clone())
            .filter(|_| switches.crisis && war.is_some())
            .map(|mut rules| {
                if !switches.ai_honour {
                    rules.ai_honour = None;
                }
                Arc::new(crate::war::CrisisSetup {
                    rules,
                    clauses: self.clauses.clone(),
                    state_ids: self.border_rules.state_ids.clone(),
                    neighbours: Arc::new(self.border_rules.neighbours.clone()),
                    // IA13 needs the table: the loser's peace is signed there.
                    ai_declares: switches.ai_crisis
                        && switches.war
                        && switches.negotiation
                        && switches.ai_peace,
                    rest_as_debt: switches.demand_rest_as_debt,
                })
            });
        let fight = war.as_ref().filter(|_| switches.war).map(|_| {
            Arc::new(crate::war::fight::FightSetup {
                neighbours: Arc::new(self.border_rules.neighbours.clone()),
                depth_km: self
                    .map
                    .states
                    .iter()
                    .map(|s| {
                        let side = f64::from(s.area_km2.max(1.0)).sqrt();
                        (s.id, laplace_schelling::Fixed::from_f64_lossy(side / 2.0))
                    })
                    .collect(),
                terrain: self.state_terrains(),
                river: self.river_borders(),
                cold: self.cold_states(),
                width_km: self
                    .war
                    .as_ref()
                    .and_then(|w| w.borders.as_ref())
                    .map(|b| {
                        b.borders
                            .iter()
                            .map(|x| ((x.a, x.b), Fixed::from_int(i64::from(x.km))))
                            .collect()
                    })
                    .unwrap_or_default(),
                capitals: self.capital_states(),
                fronts: self
                    .war
                    .as_ref()
                    .and_then(|w| w.conduct.as_ref())
                    .and_then(|c| c.fronts.clone())
                    .filter(|_| switches.fronts)
                    .map(Arc::new),
                centre_km: if switches.fronts || switches.supply_path {
                    self.state_centres_km()
                } else {
                    BTreeMap::new()
                },
                conduct: self
                    .war
                    .as_ref()
                    .and_then(|w| w.conduct.clone())
                    .map(|mut c| {
                        // Scorched earth only with its switch; its groups resolved to kinds.
                        if !switches.scorched_earth {
                            c.occupation.scorched = None;
                        }
                        // FN7 (`Switches::occupation_resistance`): the colonial war's numbers
                        // copied in; off, or without them, the hostility alone.
                        let colonial = c.colonial.clone();
                        c.occupation.movement = c
                            .occupation
                            .movement
                            .take()
                            .filter(|_| switches.occupation_resistance)
                            .zip(colonial)
                            .map(|(mut m, k)| {
                                m.armed_share = k.armed_share;
                                m.recruit_week = k.recruit_week;
                                m.ambush = k.ambush;
                                m.exchange_base = k.exchange_base;
                                m.exchange_per_cover = k.exchange_per_cover;
                                m.hostile = k.hostile;
                                m
                            });
                        if !switches.anti_war {
                            c.anti_war = None;
                        }
                        // IA14 (`Switches::ai_peace`): off, only the war support decides.
                        if !switches.ai_peace {
                            c.support.peace_ratio = 0;
                        }
                        // FN9 (`Switches::coalition_peace`): off, the leaders' peace alone.
                        if !switches.coalition_peace {
                            c.support.end_years = 0;
                        }
                        // 2a (`Switches::peace_ask_wait`): the first proposal of peace waits.
                        c.support.first_ask_wait = switches.peace_ask_wait;
                        if let (Some(a), Some(p)) = (c.anti_war.as_mut(), self.politics.as_ref()) {
                            let ix = |list: &[String]| -> Vec<usize> {
                                list.iter()
                                    .filter_map(|k| {
                                        crate::economy::PROFESSIONS.iter().position(|q| q == k)
                                    })
                                    .collect()
                            };
                            a.kind = p.movements.iter().position(|m| m.key == a.movement);
                            a.striker_ix = ix(&a.strikers);
                            a.soldier_ix = ix(&a.soldiers);
                        }
                        if let Some(s) = c.occupation.scorched.as_mut() {
                            s.ranks = self
                                .catalogue
                                .buildings
                                .iter()
                                .enumerate()
                                .filter_map(|(k, b)| {
                                    let r = s.first.iter().position(|g| *g == b.group)?;
                                    Some((k as u16, r as u16))
                                })
                                .collect();
                        }
                        c
                    })
                    .and_then(|c| {
                        crate::war::support::Conduct::resolve(c, self.politics.clone()).ok()
                    })
                    .map(|c| {
                        c.with_media(
                            self.media
                                .clone()
                                .filter(|_| switches.media && switches.media_effects),
                        )
                    })
                    .map(Arc::new),
                politics: self.politics.clone(),
                vehicles: self
                    .war
                    .as_ref()
                    .and_then(|w| w.peace.as_ref()?.composition.as_ref())
                    .map(|r| crate::war::composition::vehicle_goods(r, &self.catalogue))
                    .unwrap_or_default(),
                doctrine_tech: self.war.as_ref().and_then(|w| {
                    self.tree
                        .as_ref()?
                        .tech(&w.military.rules.command.doctrine_tech)
                        .map(|t| t as u16)
                }),
                sea: self.seas.as_ref().map(|g| {
                    Arc::new(crate::war::sea::SeaSetup {
                        graph: Arc::new(g.clone()),
                        geo: self.trade_geography(),
                        missions: switches.fleet_missions,
                        rules: self.fleet.clone().filter(|_| switches.fleet_missions),
                        fuel: self.fleet_fuel(switches.fleet_fuel),
                        ai_fleet: switches.ai_fleet,
                    })
                }),
                // FN1: the supply by the path.
                supply_path: self
                    .war
                    .as_ref()
                    .and_then(|w| w.military.rules.supply_path.clone())
                    .filter(|_| switches.supply_path)
                    .and_then(|rules| {
                        let g = self.catalogue.good("transportation")?;
                        Some(Arc::new(crate::war::supply_path::SupplyPathSetup {
                            rules,
                            buys: switches.army_transport,
                            transport: crate::econ::local::local_index(&self.catalogue, g as _)?,
                        }))
                    }),
                peace_of_the_war: switches.peace_of_the_war,
                exact_front_fire: switches.exact_front_fire,
                // FN13: the AI's fronts, with the claimed states by country.
                ai_fronts: self
                    .war
                    .as_ref()
                    .and_then(|w| w.conduct.as_ref())
                    .and_then(|c| c.ai_fronts)
                    .filter(|_| switches.ai_fronts)
                    .map(|rules| {
                        let index = |t: &str| {
                            self.countries
                                .countries
                                .iter()
                                .position(|c| c.tag == t)
                                .map(|i| i as u16)
                        };
                        let mut claims: BTreeMap<u16, Vec<crate::war::fronts::ClaimedState>> =
                            BTreeMap::new();
                        for c in self.claims.iter().flat_map(|f| &f.claims) {
                            let (Some(by), Some(holder)) = (index(&c.claimant), index(&c.holder))
                            else {
                                continue;
                            };
                            for s in &c.states {
                                if let Some(&id) = self.border_rules.state_ids.get(s) {
                                    claims
                                        .entry(by)
                                        .or_default()
                                        .push((id, holder, c.from, c.until));
                                }
                            }
                        }
                        Arc::new(crate::war::fronts::AiFronts {
                            rules,
                            claims,
                            claim_land: Arc::new(self.claim_land(index)),
                        })
                    }),
                colonial: colonial_rules.clone().map(|rules| {
                    let b = &self.border_rules;
                    let civil = self.civil_setup(&rules, &switches);
                    Arc::new(crate::war::colonial::ColonialSetup {
                        rules,
                        coastal: (*coastal).clone(),
                        candidates: b
                            .candidates
                            .countries
                            .iter()
                            .filter(|c| c.ended.is_none() && c.rename_of.is_none())
                            .map(|c| {
                                (
                                    c.tag.clone(),
                                    c.states
                                        .iter()
                                        .filter_map(|s| b.state_ids.get(s).copied())
                                        .collect(),
                                )
                            })
                            .collect(),
                        neighbours: Arc::new(b.neighbours.clone()),
                        revolt: self.independence.as_ref().map_or(0, |r| r.revolt),
                        irregular: self.war.as_ref().and_then(|w| w.military.unit("irregular")),
                        exact_losses: switches.exact_front_fire,
                        names: b.state_ids.iter().map(|(k, v)| (*v, k.clone())).collect(),
                        seas: self.seas.clone().map(Arc::new),
                        civil,
                        cost: switches.colonial_cost.then(|| self.catalogue.clone()),
                        value: (switches.colonial_cost && switches.colonial_value)
                            .then(|| self.community_table.clone()),
                        fights_on: switches.colony_fights_on,
                        any_day: switches.colonial_war_any_day,
                    })
                }),
                programme: self
                    .war
                    .as_ref()
                    .and_then(|w| w.peace.as_ref())
                    .and_then(|p| p.nuclear_programme.clone())
                    .zip(self.tree.as_ref())
                    .map(|(rule, tree)| {
                        Arc::new(crate::war::programme::ProgrammeSetup::new(rule, tree))
                    }),
            })
        });
        // The AI's military budget (`Switches::ai_budget`): with the forces and the relations.
        let ai_budget = war
            .as_ref()
            .filter(|_| switches.ai_budget)
            .and_then(|(_, peace)| peace.ai_budget.clone())
            .and_then(|rule| {
                Some(Arc::new(crate::war::budget::BudgetSetup {
                    rule,
                    relations: self.relations_setup()?,
                }))
            });
        // IA15 (`Switches::ai_mobilise`): with the budget it reads.
        let ai_mobilise = ai_budget
            .as_ref()
            .filter(|_| switches.ai_mobilise)
            .zip(war.as_ref())
            .and_then(|(b, (_, peace))| {
                Some(Arc::new(crate::war::mobilise::MobiliseSetup {
                    rule: peace.ai_mobilise.clone()?,
                    // MB1 (`Switches::law_by_years`).
                    law_years: peace.law_by_years.filter(|_| switches.law_by_years),
                    focus_in_time: switches.military_focus_in_time,
                    folders: switches.folder_delegation,
                    budget: b.rule.clone(),
                    // FN21 (`Switches::revisionist_drive`).
                    revisionism: self
                        .politics
                        .as_ref()
                        .filter(|_| switches.revisionist_drive)
                        .and_then(|p| p.movements.iter().position(|m| m.key == "revisionism")),
                    // H6 (`Switches::history_agendas`).
                    agendas: self.agendas_on(&switches),
                }))
            });
        crate::game::Rules {
            overlord_defends: self.overlord_defence(switches.overlord_defends),
            catalogue: Arc::clone(&self.catalogue),
            tree: self.tree.clone(),
            politics: self.politics.clone(),
            communities: self.community_table.clone(),
            // NLD3: the debt at a secession follows the income of every state that leaves.
            // LM1: a country born of a secession starts with a volunteer army.
            borders: Some(if switches.secession_debt || switches.born_volunteers {
                Arc::new(crate::borders::BorderRules {
                    secession_debt: switches.secession_debt,
                    born_volunteers: self
                        .politics
                        .as_ref()
                        .filter(|_| switches.born_volunteers)
                        .and_then(|p| {
                            let law = p.law("volunteer_army")?;
                            Some((usize::from(p.laws[law].group), law as u16))
                        }),
                    ..(*self.border_rules).clone()
                })
            } else {
                Arc::clone(&self.border_rules)
            }),
            influence,
            war,
            ai_budget,
            ai_mobilise,
            crisis,
            fight,
            trade: switches.trade_by_pair.then(|| self.trade_geography()),
            duties: (switches.customs_duties && switches.trade_by_pair)
                .then(|| Arc::new(self.duties())),
            treaties: (switches.clause_tests
                || switches.reputation
                || switches.negotiation
                || switches.treaty_terms
                || switches.signed_treaties_enter
                || switches.annuity_steps)
                .then(|| {
                    Arc::new(crate::treaty_system::TreatySetup {
                        decay: self
                            .clauses
                            .as_ref()
                            .map_or(laplace_schelling::Fixed::ZERO, |c| {
                                c.weights.reputation_decay
                            }),
                        government: self
                            .politics
                            .as_ref()
                            .and_then(|p| {
                                let g = p.group(crate::politics::GOVERNMENT_GROUP)?;
                                Some(p.groups[g].laws.clone())
                            })
                            .unwrap_or_default(),
                        entering: match (&self.diplomacy, &self.clauses) {
                            (Some(d), Some(cat))
                                if switches.signed_treaties_enter && switches.treaties_in_force =>
                            {
                                crate::treaty::Agreement::entering(d, cat, switches.treaty_terms)
                            }
                            _ => Vec::new(),
                        },
                        steps: match &self.war_debts {
                            Some(debts) if switches.annuity_steps => {
                                crate::treaty::annuity_steps(debts)
                            }
                            _ => Vec::new(),
                        },
                        // The clauses that need the war count with it (`ClauseCatalogue::war_live`).
                        clauses: self.clauses.clone().map(|mut c| {
                            c.war_live = switches.war;
                            c.within_cash = switches.payment_within_cash;
                            c.debt_flow =
                                switches.debt_worth_by_flow.then(|| match &self.war_debts {
                                    Some(debts) if switches.annuity_steps => {
                                        crate::treaty::annuity_steps(debts)
                                    }
                                    _ => Vec::new(),
                                });
                            // RV3: the claims the AI does not renounce at the table in peace.
                            c.land_lock =
                                switches.land_not_for_sale.then(|| crate::treaty::LandLock {
                                    claims: self
                                        .claims
                                        .iter()
                                        .flat_map(|f| &f.claims)
                                        .map(|c| (c.claimant.clone(), c.holder.clone(), c.until))
                                        .collect(),
                                    sale: self.land_sales.clone().map(|rule| {
                                        crate::treaty::LandSale {
                                            rule,
                                            ids: Arc::new(self.border_rules.state_ids.clone()),
                                            goods: Arc::clone(&self.catalogue),
                                            claims: self
                                                .claims
                                                .as_ref()
                                                .map(|f| f.claims.clone())
                                                .unwrap_or_default(),
                                        }
                                    }),
                                });
                            Arc::new(c)
                        }),
                    })
                }),
            switches,
            fertility_1925: self
                .fertility_1925
                .clone()
                .filter(|_| switches.fertility_start_1925),
            life_1925: self.life_1925.clone().filter(|_| switches.life_start_1925),
            fertility_before_fall: self
                .fertility_before_fall
                .as_ref()
                .filter(|_| switches.fertility_before_fall)
                .map(|f| Arc::new(self.before_fall_by_state(f))),
            education: match (&self.education_1925, &self.literacy_campaign) {
                (Some(start), Some(campaign)) => {
                    Some(Arc::new(crate::demography::education::EducationRules {
                        start: start.clone(),
                        campaign: campaign.clone(),
                        enabled: switches.schooling,
                        kinds: [
                            self.catalogue.building("school"),
                            self.catalogue.building("secondary_school"),
                            self.catalogue.building("university"),
                        ],
                    }))
                }
                _ => None,
            },
            independence,
            settle: self.settle.clone().filter(|_| switches.payments_settle),
            gold: self
                .gold
                .clone()
                .filter(|_| switches.gold_standard && switches.payments_settle)
                .map(|g| {
                    // FN19, the AI's currency (`Switches::ai_currency`): off, by the rule's exit.
                    if switches.ai_currency || g.ai.is_none() {
                        g
                    } else {
                        let mut r = (*g).clone();
                        r.ai = None;
                        std::sync::Arc::new(r)
                    }
                }),
            capital: self
                .capital
                .clone()
                .filter(|_| switches.capital_follows_rate && switches.payments_settle),
            biomass: self.biomass.clone().filter(|_| switches.household_biomass),
            admin: self
                .admin
                .clone()
                .filter(|_| switches.computer_efficiency && switches.fiscal_capacity),
            // Paid propaganda (MD4) only with what the media do (`media_effects`).
            media: self.media.clone().filter(|_| switches.media).map(|r| {
                if switches.media_effects || r.propaganda.is_none() {
                    r
                } else {
                    Arc::new(crate::media::MediaRules {
                        propaganda: None,
                        ..(*r).clone()
                    })
                }
            }),
            dividend: self.dividend.clone().filter(|_| switches.peace_dividend),
            war_economy: self.war_economy.clone().filter(|_| switches.war_economy),
            arms: self
                .arms
                .clone()
                .filter(|_| switches.arms_by_type)
                .map(|a| {
                    if !switches.arms_secret && a.secret.is_some() {
                        Arc::new(crate::war::arms::ArmsRules {
                            secret: None,
                            ..(*a).clone()
                        })
                    } else if !switches.arms_abroad
                        && a.secret.as_ref().is_some_and(|s| s.abroad.is_some())
                    {
                        // AL10 (`Switches::arms_abroad`): off, a breach abroad grows as at home.
                        let mut x = (*a).clone();
                        if let Some(s) = x.secret.as_mut() {
                            s.abroad = None;
                        }
                        Arc::new(x)
                    } else if switches.commission_territory
                        && a.secret.as_ref().is_some_and(|s| s.abroad.is_some())
                    {
                        // AL11 (`Switches::commission_territory`): the commission does not see
                        // the breach kept abroad.
                        let mut x = (*a).clone();
                        if let Some(b) = x.secret.as_mut().and_then(|s| s.abroad.as_mut()) {
                            b.commission_blind = true;
                        }
                        Arc::new(x)
                    } else {
                        a
                    }
                }),
            shadow: if switches.shadow_ai {
                self.shadow_setup()
            } else {
                None
            },
            // IA13: the AI demands, escalates and declares by the shadow's thresholds.
            // IA13 needs `negotiation` and `ai_peace` (the owner's NEG1, 2026-12-03): without the
            // table a war it declares never ends in a signed peace, and without IA14 the
            // declarer refuses its own victory there.
            ai_crisis: if switches.ai_crisis
                && switches.war
                && switches.negotiation
                && switches.ai_peace
            {
                self.shadow_setup_with(
                    switches.ai_cause,
                    switches.crisis_mobilise,
                    switches.ai_deterrence,
                    switches.claim_held,
                    self.war_push(&switches),
                    self.agendas_on(&switches),
                    switches.ai_land_demands,
                )
            } else {
                None
            },
            // IA17: the AI's nuclear ladder, with the war on land (the programme runs in it).
            ai_nuclear: if switches.ai_nuclear && switches.war {
                self.nuclear_ai_setup(
                    switches.ai_deterrence,
                    crate::war::nuclear_ai::Ladder {
                        needs_fission: switches.nuclear_needs_fission,
                        from_war: switches.nuclear_from_war,
                        from_powers: switches.nuclear_from_powers,
                        doubt: switches.nuclear_doubt,
                        test_when_ready: switches.nuclear_test_when_ready,
                    },
                    switches.folder_delegation,
                )
            } else {
                None
            },
            // EP1: the AI's tariffs and embargoes, by the relations' measures.
            pressure: if switches.ai_economic_pressure {
                self.relations.as_ref().and_then(|r| {
                    Some(Arc::new(crate::pressure::PressureSetup {
                        rules: r.pressure.clone()?,
                        relations: self.relations_setup()?,
                        cat: Arc::clone(&self.catalogue),
                        table: self.community_table.clone(),
                        folders: switches.folder_delegation,
                    }))
                })
            } else {
                None
            },
            folders: switches.folder_delegation.then(|| {
                let gold = self.gold.as_ref().filter(|_| {
                    switches.gold_standard && switches.payments_settle && switches.ai_currency
                });
                gold.and_then(|g| g.ai)
            }),
            // NB1: the grievance of the neutrals harmed by a blockade, with the war at sea.
            grievance: if switches.blockade_grievance && switches.war {
                self.relations
                    .as_ref()
                    .and_then(|r| r.grievance.clone())
                    // MF5b (`Switches::merchant_grievance`): off, no ship is sunk.
                    .map(|mut g| {
                        if !switches.merchant_grievance {
                            g.sunk = None;
                        }
                        g
                    })
            } else {
                None
            },
            // FN8: the memory of war.
            war_memory: if switches.war_memory && switches.war {
                self.relations.as_ref().and_then(|r| r.war_memory.clone())
            } else {
                None
            },
            // IA16: the AI's alliances, by the honour account of IA4.
            // GV1: the hostility already holds the weight of the agendas that make tension.
            ai_alliance: if switches.ai_alliance && switches.war {
                self.alliance_setup(
                    switches.ai_agreements,
                    switches.negotiation,
                    self.agendas_on(&switches).map(|g| {
                        if self.agenda_tension_setup(&switches).is_some() {
                            Arc::new(g.without_tension())
                        } else {
                            g
                        }
                    }),
                )
            } else {
                None
            },
            // FN16: the AI denounces or breaks a defence it would not honour.
            ai_denounce: if switches.ai_denounce && switches.ai_alliance && switches.war {
                self.alliance_setup(switches.ai_agreements, switches.negotiation, None)
            } else {
                None
            },
            // FN11: the AI enters a war under way, by IA13's thresholds.
            ai_join: if switches.ai_join_war && switches.war {
                self.shadow_setup_with(
                    false,
                    false,
                    switches.ai_deterrence,
                    false,
                    self.war_push(&switches),
                    self.agendas_on(&switches),
                    false,
                )
            } else {
                None
            },
            // TG1: the metropole's rival helps the new country of a colonial war.
            rival_aid: if switches.rival_aid && switches.war {
                self.rival_aid_setup()
            } else {
                None
            },
            history_entries: self
                .history_entries
                .clone()
                .filter(|_| switches.history_entries),
            monuments: self.monuments_setup(&switches),
            history_pressure: self
                .history_pressure
                .clone()
                .filter(|_| switches.history_pressure),
            // H4: the casus belli, from the relations' claims and the entries' war milestones.
            casus_belli: if switches.casus_belli {
                self.relations_setup().and_then(|rel| {
                    Some(Arc::new(crate::war::casus_belli::CasusBelliSetup {
                        rules: rel.rules.casus_belli.clone()?,
                        claims: rel.claims,
                        claim_land: rel.claim_land,
                        entries: self
                            .history_entries
                            .clone()
                            .filter(|_| switches.history_entries),
                    }))
                })
            } else {
                None
            },
            // RV2: what the ended claims leave, read by the relations' measures.
            claim_memory: if switches.claim_fades {
                self.relations_setup().and_then(|rel| {
                    Some(Arc::new(crate::claim_memory::ClaimMemorySetup {
                        rules: rel.rules.claim_fades?,
                        claims: rel.claims,
                        claim_land: rel.claim_land,
                    }))
                })
            } else {
                None
            },
            // GV1: the tension of the agendas, read by the relations' measures.
            agenda_tension: self.agenda_tension_setup(&switches).map(Arc::new),
            // GF1: the rivalry of the great powers, read by the relations' measures.
            rivalry: self.rivalry_setup(&switches).map(Arc::new),
            characters: self.characters.clone().filter(|_| switches.characters),
            // DT1: who neighbours whom, for the central banks.
            bank_borders: switches
                .central_bank_by_cause
                .then(|| Arc::new(self.state_borders())),
            // FN18: the lost territory feeds politics.
            lost_territory: if switches.lost_territory {
                self.relations_setup().map(|relations| {
                    Arc::new(crate::relations::LostSetup {
                        relations,
                        table: self.community_table.clone(),
                    })
                })
            } else {
                None
            },
            private_debt: self.private_debt.clone().filter(|_| switches.private_debt),
            confidence: self.confidence.clone().filter(|_| switches.confidence),
            shares: self.shares.clone().filter(|_| switches.share_market),
            mood: self.mood.clone().filter(|_| switches.market_mood),
        }
    }

    /// What the civil war needs (`war::civil::CivilSetup`; FN2, `Switches::civil_war`).
    fn civil_setup(
        &self,
        rules: &crate::war::colonial::ColonialRules,
        switches: &crate::game::Switches,
    ) -> Option<Arc<crate::war::civil::CivilSetup>> {
        if !switches.civil_war {
            return None;
        }
        let p = self.politics.as_ref()?;
        let movement = p.movements.iter().position(|m| m.key == "regime_change")?;
        let crate::politics::GoalRef::Law(regime) = p.movements[movement].goal else {
            return None;
        };
        Some(Arc::new(crate::war::civil::CivilSetup {
            rules: rules.civil.clone()?,
            movement,
            regime,
            group: p.group(crate::politics::GOVERNMENT_GROUP)?,
            capitals: self.capital_states(),
        }))
    }

    /// What the monuments need (`Switches::monuments`, read at load too: the catalogue has their
    /// building only with it).
    fn monuments_setup(
        &self,
        switches: &crate::game::Switches,
    ) -> Option<Arc<crate::monuments::MonumentsSetup>> {
        if !switches.monuments {
            return None;
        }
        Some(Arc::new(crate::monuments::MonumentsSetup {
            kind: self.catalogue.building(crate::monuments::BUILDING)? as u16,
            monuments: self.monuments.clone()?,
            war_memory: switches.war_memory && switches.war,
            rebels: self
                .war
                .as_ref()
                .filter(|_| switches.civil_war && switches.war)
                .and_then(|w| w.conduct.as_ref()?.colonial.as_ref()?.civil.as_ref())
                .map(|c| c.pairs.clone()),
        }))
    }

    /// What the rival's aid needs (`war::rival_aid::RivalAidSetup`).
    fn rival_aid_setup(&self) -> Option<Arc<crate::war::rival_aid::RivalAidSetup>> {
        let war = self.war.as_ref()?;
        Some(Arc::new(crate::war::rival_aid::RivalAidSetup {
            rules: war.conduct.as_ref()?.colonial.as_ref()?.rival_aid.clone()?,
            relations: self.relations_setup()?,
            cat: Arc::clone(&self.catalogue),
            table: self.community_table.clone(),
            mil: Arc::new(war.military.clone()),
            irregular: war.military.unit("irregular")?,
        }))
    }

    /// What the AI's alliances need (`alliance::AllianceSetup`).
    fn alliance_setup(
        &self,
        more: bool,
        ask_player: bool,
        agendas: Option<Arc<crate::agendas::AgendasSetup>>,
    ) -> Option<Arc<crate::alliance::AllianceSetup>> {
        let shadow = self.shadow_setup()?;
        Some(Arc::new(crate::alliance::AllianceSetup {
            more,
            ask_player,
            rules: shadow.rules.alliance.clone()?,
            honour: self.war.as_ref()?.crisis.as_ref()?.ai_honour?,
            clauses: Arc::new(self.clauses.clone()?),
            shadow,
            agendas,
        }))
    }

    /// What the AI's nuclear ladder needs (`war::nuclear_ai::NuclearAiSetup`).
    fn nuclear_ai_setup(
        &self,
        umbrella: bool,
        ladder: crate::war::nuclear_ai::Ladder,
        folders: bool,
    ) -> Option<Arc<crate::war::nuclear_ai::NuclearAiSetup>> {
        let war = self.war.as_ref()?;
        let peace = war.peace.as_ref()?;
        let programme = peace.nuclear_programme.as_ref()?;
        let fission = programme.chain.first().and_then(|key| {
            let tree = self.tree.as_ref()?;
            tree.techs.iter().position(|t| t.key == *key)
        });
        Some(Arc::new(crate::war::nuclear_ai::NuclearAiSetup {
            rules: peace.ai_nuclear.clone()?,
            max_share: programme.max_share.min(1000) as u16,
            relations: self.relations_setup()?,
            cat: Arc::clone(&self.catalogue),
            table: self.community_table.clone(),
            mil: Arc::new(war.military.clone()),
            umbrella,
            ladder,
            fission,
            folders,
        }))
    }

    /// What the AI's shadow needs (`shadow::ShadowSetup`), with a fresh record.
    fn shadow_setup(&self) -> Option<Arc<crate::shadow::ShadowSetup>> {
        self.shadow_setup_with(false, false, false, false, None, None, false)
    }

    /// H6 (`Switches::history_agendas`): the agendas, read by the AI.
    fn agendas_on(
        &self,
        switches: &crate::game::Switches,
    ) -> Option<Arc<crate::agendas::AgendasSetup>> {
        self.agendas.clone().filter(|_| switches.history_agendas)
    }

    /// GF1 (`Switches::power_rivalry`): what the yearly step of the rivalries reads.
    fn rivalry_setup(
        &self,
        switches: &crate::game::Switches,
    ) -> Option<crate::rivalry::RivalrySetup> {
        if !switches.power_rivalry {
            return None;
        }
        let relations = self.relations_setup()?;
        Some(crate::rivalry::RivalrySetup {
            rules: relations.rules.rivalry?,
            relations,
            cat: self.catalogue.clone(),
            table: self.community_table.clone(),
        })
    }

    /// GV1 (`Switches::agenda_tension`): the agendas that make tension, with the agendas on.
    fn agenda_tension_setup(
        &self,
        switches: &crate::game::Switches,
    ) -> Option<crate::agenda_tension::TensionSetup> {
        if !switches.agenda_tension {
            return None;
        }
        Some(crate::agenda_tension::TensionSetup {
            rules: self.relations.as_ref()?.agenda_tension?,
            agendas: self.agendas_on(switches)?,
        })
    }

    /// H5 (`Switches::history_war_push`): the historical pressure for the AI's popular
    /// pressure, with the casus belli and the historical pressure on.
    fn war_push(
        &self,
        switches: &crate::game::Switches,
    ) -> Option<Arc<crate::history_pressure::PressureSetup>> {
        (switches.history_war_push
            && switches.casus_belli
            && switches.history_entries
            && switches.history_pressure)
            .then(|| self.history_pressure.clone())
            .flatten()
    }

    /// The shadow's setup; `cause`: FN10 (`Switches::ai_cause`), else no reparation motive;
    /// `mobilise`: FN12 (`Switches::crisis_mobilise`), else `mobilise_at` 0; `held`:
    /// `Switches::claim_held`.
    #[allow(clippy::too_many_arguments)]
    fn shadow_setup_with(
        &self,
        cause: bool,
        mobilise: bool,
        deterrence: bool,
        held: bool,
        push: Option<Arc<crate::history_pressure::PressureSetup>>,
        agendas: Option<Arc<crate::agendas::AgendasSetup>>,
        lands: bool,
    ) -> Option<Arc<crate::shadow::ShadowSetup>> {
        let mut rules = self.shadow.clone()?;
        rules.claim_held = held;
        // 3 (`Switches::crisis_after_peace`): the peace holds the pair.
        rules.after_peace = self.switches.crisis_after_peace;
        if !deterrence {
            rules.escalation = None;
        }
        if !cause {
            rules.cause = None;
        }
        if !mobilise {
            rules.mobilise_at = 0;
        }
        let war = self.war.as_ref()?;
        Some(Arc::new(crate::shadow::ShadowSetup {
            variants: crate::shadow::ShadowSetup::variants_of(&rules),
            rules,
            relations: self.relations_setup()?,
            crisis: crate::war::CrisisSetup {
                rules: war.crisis.clone()?,
                clauses: None,
                state_ids: self.border_rules.state_ids.clone(),
                neighbours: Arc::new(self.border_rules.neighbours.clone()),
                ai_declares: false,
                rest_as_debt: false,
            },
            military: Arc::new(war.military.clone()),
            cat: Arc::clone(&self.catalogue),
            table: self.community_table.clone(),
            log: Default::default(),
            push,
            agendas,
            lands,
        }))
    }

    /// The grades whose bundle holds a defence given by the overlord, with the bonds of the start
    /// date; `None` with the switch off or without the clause catalogue.
    fn overlord_defence(&self, on: bool) -> Option<Arc<crate::borders::OverlordDefence>> {
        let cat = self.clauses.as_ref().filter(|_| on)?;
        Some(Arc::new(crate::borders::OverlordDefence {
            grades: cat
                .bundles
                .iter()
                .filter(|b| {
                    b.clauses
                        .iter()
                        .any(|l| l.clause == "defence" && l.overlord_gives)
                })
                .flat_map(|b| b.grades.iter().cloned())
                .collect(),
            start: self.border_rules.subjects.clone(),
        }))
    }

    /// The unit catalogue and the rules in peace, when the forces are on (the switch, or
    /// `peace.ron` with `soldiers: Forces`) and the 1925 forces are loaded.
    fn war_rules(
        &self,
        forces: bool,
    ) -> Option<(Arc<crate::war::Military>, Arc<crate::war::PeaceRules>)> {
        let w = self.war.as_ref()?;
        let peace = w.peace.as_ref()?;
        let on = forces || peace.soldiers == crate::war::SoldierRule::Forces;
        (on && w.forces_1925.is_some()).then(|| {
            let mut peace = peace.clone();
            peace.soldiers = crate::war::SoldierRule::Forces;
            if !self.switches.reserve_cohorts {
                peace.reserve_cohorts = None;
            }
            if !self.switches.peace_army_by_class {
                peace.by_class = None;
            }
            // 3b (`Switches::peace_refill_by_class`, with 1a): the refill takes from the class.
            if let Some(bc) = peace.by_class.as_mut() {
                bc.refill = self.switches.peace_refill_by_class;
            }
            // D1: the called-up men go home in installments; off, all in one week.
            if !self.switches.demob_follows_war {
                peace.demob = None;
            }
            // The levels of mobilization; off, a mobilization calls up the whole reserve.
            if !self.switches.mobilization_levels {
                peace.mobilization = None;
            }
            // OB1: the peace army within the budget, the call-up by the kit; off, as before.
            if !self.switches.peace_army_budget {
                peace.budget = None;
            }
            // OB1b: the conscripts' own pay; off, the soldier's wage for all.
            if !self.switches.conscript_payroll {
                peace.conscript_pay = None;
            }
            // QP1: part of the peace army is of career; off, the law may take every man in it.
            if let Some(pay) = peace.conscript_pay.as_mut()
                && !self.switches.career_cadre
            {
                pay.cadre_mille = 0;
            }
            peace.call_up_by_kit = self.switches.call_up_by_kit;
            peace.call_up_from_all = self.switches.call_up_from_all;
            // CV1: part of the men of service age stays at work; off, all of them can be called.
            peace.essential_men = self.switches.essential_men && self.switches.call_up_from_all;
            // D2: the depot stops at the standing formations' equipment; off, it fills on.
            if !self.switches.depot_cap {
                peace.depot_cap = None;
            }
            // MU1: the depot covers the ammunition the market lacks; off, it only holds it.
            peace.depot_ammunition = self.switches.depot_ammunition;
            peace.conversion_keeps_men = self.switches.conversion_keeps_men;
            // AE1 A: a country without forces buys nothing for the depot.
            peace.no_army_no_orders = self.switches.no_army_no_orders;
            peace.no_army_no_purchases = self.switches.no_army_no_purchases;
            // IA5 at its own pace: off, the peace step rounds to zero.
            peace.budget_pace = self.switches.peace_budget_pace;
            // GV4: far from its target it goes faster, and taxes and debt pay for it.
            peace.budget_gap = self.switches.peace_budget_gap;
            // GV2: the budget answers the largest hostile rival too.
            peace.rival_race = self.switches.rival_race;
            // GV3: over the quality of 1925 alone; full armies have nothing to improve.
            if !(self.switches.training_by_class && self.switches.forces_1925_quality) {
                peace.training = None;
            }
            // AE1a: a country born during the campaign raises an army; off, it never does.
            if !self.switches.founding_army {
                peace.founding = None;
            }
            // FN4 and FN5: the forces age, the warhead cap; off, as before.
            if !self.switches.force_aging {
                peace.aging = None;
            }
            peace.warhead_cap = self.switches.warhead_cap;
            // The standard of 1925 (IA10): with the quality's data and switch.
            if self.switches.forces_1925_standard
                && self.switches.forces_1925_quality
                && let (Some(q), Some(forces)) = (&w.quality_1925, &w.forces_1925)
            {
                let start =
                    crate::war::WarState::initial(&w.military, forces, &self.countries.countries);
                let tags: Vec<String> = self
                    .countries
                    .countries
                    .iter()
                    .map(|c| c.tag.clone())
                    .collect();
                let doctrine = self
                    .tree
                    .as_ref()
                    .and_then(|t| t.tech(&w.military.rules.command.doctrine_tech))
                    .map(|t| t as u16);
                peace.standard = Some(Arc::new(crate::war::forces::Standard::new(
                    q, &start, &tags, doctrine,
                )));
            }
            // FN17 (`Switches::threat_orders`): the orders by the IA5 threat ratio.
            if self.switches.threat_orders
                && self.switches.ai_budget
                && let (Some(o), Some(b)) = (peace.ai_orders.as_mut(), peace.ai_budget.as_ref())
            {
                o.by_threat = Some(b.peace_cap);
            }
            // CF1, the fleet's fuel (`Switches::fleet_fuel`).
            peace.fleet_fuel = self.fleet_fuel(self.switches.fleet_fuel);
            let mut military = w.military.clone();
            military.equip_abroad = self.switches.equip_abroad;
            // TC1: the caps by type bind the conversions, and lorries are not armour.
            if self.switches.caps_bind_conversions && self.switches.arms_by_type {
                military.armour_good = military
                    .good_keys
                    .iter()
                    .position(|k| k == "armored_vehicles")
                    .map(|g| g as u16);
            }
            // N8 by the burst (`Switches::fallout_by_burst`): off, every strike as a ground burst.
            if !self.switches.fallout_by_burst {
                military.rules.nuclear.fallout_air = None;
            }
            // NU1, the umbrella by the war's direction (`Switches::umbrella_direction`).
            military.rules.nuclear.umbrella_direction = self.switches.umbrella_direction;
            // N11, the late deaths (`Switches::fallout_deaths`): off, none.
            if !self.switches.fallout_deaths {
                military.rules.nuclear.late = None;
            }
            // FN6, the staff school in the budget (`Switches::officer_school`): off, by the rule.
            if !self.switches.officer_school {
                military.rules.command.school = None;
            }
            // FN3, the launchers' range (`Switches::launcher_range`): off, every launcher reaches.
            if self.switches.launcher_range {
                military.range = Some(Arc::new(self.launcher_range(&military)));
            }
            (Arc::new(military), Arc::new(peace))
        })
    }

    /// FN3: the ranges of the launchers on the map (`war::range`).
    fn launcher_range(&self, military: &crate::war::Military) -> crate::war::range::LauncherRange {
        let meta = &self.map.meta;
        let miller = |lat: f64| {
            1.25 * (std::f64::consts::FRAC_PI_4 + 0.4 * lat.to_radians())
                .tan()
                .ln()
        };
        let (top, bottom) = (miller(meta.lat_top), miller(meta.lat_bottom));
        let lon_lat = self
            .map
            .states
            .iter()
            .map(|s| {
                let lon = f64::from(s.center.0) / f64::from(meta.width.max(1)) * 360.0 - 180.0;
                let y =
                    top - f64::from(s.center.1) / f64::from(meta.height.max(1)) * (top - bottom);
                let lat = ((y / 1.25).exp().atan() - std::f64::consts::FRAC_PI_4) / 0.4;
                (s.id, (lon, lat.to_degrees()))
            })
            .collect();
        let ports = self
            .seas
            .as_ref()
            .map(|g| g.file.ports.iter().map(|p| p.state).collect())
            .unwrap_or_default();
        crate::war::range::LauncherRange::new(
            military,
            &lon_lat,
            &ports,
            self.capital_states(),
            self.border_rules.state_ids.clone(),
        )
    }

    /// CF1: the fleet's fuel resolved, with `Switches::fleet_fuel`, its rule in `peace.ron` and
    /// the sea graph.
    fn fleet_fuel(&self, on: bool) -> Option<Arc<crate::war::fleet_fuel::FleetFuel>> {
        if !on {
            return None;
        }
        let w = self.war.as_ref()?;
        let rules = w.peace.as_ref()?.fleet_fuel_rule.clone()?;
        Some(Arc::new(crate::war::fleet_fuel::FleetFuel {
            coal: self.catalogue.good("coal")?,
            coal_types: rules
                .coal_types
                .iter()
                .filter_map(|k| w.military.unit(k))
                .collect(),
            graph: Arc::new(self.seas.clone()?),
            rules,
        }))
    }

    /// The states behind the claims by id, with `index` a country's index by its tag. The
    /// switches are the data's own, so every reader of a claim takes the same ones.
    fn claim_land(&self, index: impl Fn(&str) -> Option<u16>) -> crate::relations::ClaimLand {
        crate::relations::ClaimLand {
            on: self.switches.claim_land,
            treaty: self.switches.claim_treaty,
            states: self
                .claims
                .iter()
                .flat_map(|f| &f.claims)
                .filter(|c| !c.states.is_empty())
                .filter_map(|c| {
                    let ids = c
                        .states
                        .iter()
                        .filter_map(|s| self.border_rules.state_ids.get(s).copied())
                        .collect();
                    Some(((index(&c.claimant)?, index(&c.holder)?), ids))
                })
                .collect(),
        }
    }

    /// What the relations' measures need (`relations::measure`), with `Switches::relations`.
    pub fn relations_setup(&self) -> Option<crate::relations::RelationsSetup> {
        self.relations.as_ref()?;
        self.relations_setup_with(&self.new_world_with(None))
    }

    /// The pairs of neighbouring states; empty without the war's border file.
    fn state_borders(&self) -> Vec<(u16, u16)> {
        self.war
            .as_ref()
            .and_then(|w| w.borders.as_ref())
            .map(|b| b.borders.iter().map(|x| (x.a, x.b)).collect())
            .unwrap_or_default()
    }

    /// [`Self::relations_setup`] from the start's world `start` (its owners and countries; the
    /// seed's split of the state's budget does not move them).
    fn relations_setup_with(&self, start: &GameWorld) -> Option<crate::relations::RelationsSetup> {
        let rules = self.relations.clone()?;
        let cat = &self.catalogue;
        Some(crate::relations::RelationsSetup {
            rules,
            owner_1925: start.econ.regions.iter().map(|r| r.market).collect(),
            state_borders: self.state_borders(),
            goods: [
                cat.good("coal"),
                cat.good("crude_oil"),
                cat.good("natural_gas"),
                cat.good("steel"),
            ],
            claims: {
                let index = |t: &str| {
                    start
                        .countries
                        .iter()
                        .position(|(_, c)| c.tag == t)
                        .map(|i| i as u16)
                };
                self.claims
                    .iter()
                    .flat_map(|f| &f.claims)
                    .filter_map(|c| Some((index(&c.claimant)?, index(&c.holder)?, c.from, c.until)))
                    .collect()
            },
            claim_states: {
                let index = |t: &str| {
                    start
                        .countries
                        .iter()
                        .position(|(_, c)| c.tag == t)
                        .map(|i| i as u16)
                };
                self.claims
                    .iter()
                    .flat_map(|f| &f.claims)
                    .filter(|c| !c.states.is_empty())
                    .filter_map(|c| {
                        Some((index(&c.claimant)?, index(&c.holder)?, c.states.clone()))
                    })
                    .collect()
            },
            claim_land: Arc::new(self.claim_land(|t| {
                start
                    .countries
                    .iter()
                    .position(|(_, c)| c.tag == t)
                    .map(|i| i as u16)
            })),
            warhead: self.war.as_ref().and_then(|w| {
                w.military
                    .types
                    .iter()
                    .position(|t| t.key == "nuclear_warhead")
                    .map(|i| i as u16)
            }),
        })
    }

    /// The world on the start date, economy included.
    pub fn new_world(&self) -> GameWorld {
        let world = self.new_world_with(None);
        // The split of the state's goods budget (`Switches::seed_state_split`): a first world
        // gives the forces of 1925 and the AI's military share, and the seed is laid again with
        // the state buying what week 1 buys.
        if self.switches.seed_state_split
            && let Some(split) = self.week_one_split(&world)
        {
            return self.new_world_with(Some(&split));
        }
        world
    }

    /// The state's goods budget in week 1, by country, as each good's share by value
    /// (`Switches::seed_state_split`): the military share the AI fixes on its first month
    /// (`war::budget`, with `Switches::ai_budget`) or the basket's; out of it the forces' upkeep
    /// first and the rest in the basket's military goods (`war::system`); the civilian goods the
    /// rest of the budget by their weights (`econ::public::fixed_basket`). `None` without the
    /// forces.
    fn week_one_split(&self, world: &GameWorld) -> Option<Vec<Option<setup::StateShares>>> {
        let (mil, peace) = self.war_rules(self.switches.forces)?;
        let cat = &self.catalogue;
        let plans = match (
            peace.ai_budget.clone().filter(|_| self.switches.ai_budget),
            self.relations_setup_with(world),
        ) {
            (Some(rule), Some(relations)) => crate::war::budget::AiBudget {
                setup: Arc::new(crate::war::budget::BudgetSetup { rule, relations }),
                mil: Arc::clone(&mil),
                peace: Arc::clone(&peace),
                cat: Arc::clone(cat),
                communities: self.community_table.clone(),
                combat: false,
                folders: false,
            }
            .plans(world, 1925),
            _ => Vec::new(),
        };
        let military = |g: u16| cat.military.get(g as usize).copied().unwrap_or(false);
        let (civil_w, armed_w) = cat
            .state_basket
            .iter()
            .fold((0i64, 0i64), |(c, a), &(g, w)| {
                if military(g) { (c, a + w) } else { (c + w, a) }
            });
        Some(
            (0..world.econ.markets.len())
                .map(|ci| {
                    let m = &world.econ.markets[ci];
                    let cw = world.war.countries.get(ci)?;
                    let levers = plans
                        .iter()
                        .find(|p| usize::from(p.country) == ci)
                        .map_or(m.levers, |p| p.levers);
                    let share = levers
                        .military
                        .map_or_else(|| crate::econ::public::military_weight(cat), i64::from)
                        as f64
                        / 1000.0;
                    let budget = crate::econ::public::goods_budget_with(m, &levers).to_f64_lossy();
                    if budget <= 0.0 {
                        return None;
                    }
                    let mut out: Vec<(u16, f64)> = Vec::new();
                    let mut add = |g: u16, part: f64| match out.iter_mut().find(|(x, _)| *x == g) {
                        Some((_, p)) => *p += part,
                        None => out.push((g, part)),
                    };
                    let (orders, repair) =
                        crate::war::system::needs_of(&mil, &peace, cw, false, Some((world, ci)));
                    let upkeep: Vec<(u16, f64)> = orders
                        .iter()
                        .chain(&repair)
                        .map(|(g, q)| (*g, (*q * m.price[*g as usize]).to_f64_lossy() / budget))
                        .filter(|(_, v)| *v > 0.0)
                        .collect();
                    let cost: f64 = upkeep.iter().map(|(_, v)| v).sum();
                    let scale = if cost > share { share / cost } else { 1.0 };
                    for (g, v) in upkeep {
                        add(g, v * scale);
                    }
                    let left = (share - cost * scale).max(0.0);
                    for &(g, w) in &cat.state_basket {
                        let part = if military(g) {
                            if armed_w > 0 {
                                left * w as f64 / armed_w as f64
                            } else {
                                0.0
                            }
                        } else if civil_w > 0 {
                            (1.0 - share) * w as f64 / civil_w as f64
                        } else {
                            0.0
                        };
                        add(g, part);
                    }
                    Some(out)
                })
                .collect(),
        )
    }

    /// The opening at rest (`Switches::opening_at_rest`): the week's service of the private debt
    /// of 1925 by country, the term's part and the interest on the opening's bond rate
    /// (`econ::private_debt::week`), and the central bank's new money.
    fn opening(&self) -> crate::econ::opening::Opening {
        use crate::econ::money::{Money, creation_at_rest, pct};
        let defs = &self.countries.countries;
        let rule = self
            .private_debt
            .as_ref()
            .filter(|_| self.switches.private_debt);
        let service = match rule.and_then(|r| r.start.as_ref().map(|s| (r, s))) {
            Some((rule, start)) => {
                let tags: Vec<&str> = defs.iter().map(|c| c.tag.as_str()).collect();
                let gdppc: Vec<u32> = defs.iter().map(|c| c.gdp_per_capita).collect();
                let ones = vec![Fixed::ONE; defs.len()];
                let rate = (Money::default().bond_rate + pct(rule.premium)).to_f64_lossy() / 100.0;
                let weekly = 1.0 / rule.term_weeks.max(1) as f64 + rate / 52.0;
                start
                    .stocks(&tags, &gdppc, &ones)
                    .iter()
                    .map(|s| s.to_f64_lossy() * weekly)
                    .collect()
            }
            None => vec![0.0; defs.len()],
        };
        crate::econ::opening::Opening {
            service,
            credit: creation_at_rest().to_f64_lossy() / 100.0,
        }
    }

    fn new_world_with(&self, state_split: Option<&[Option<setup::StateShares>]>) -> GameWorld {
        let mut world = GameWorld::from_scenario("1925", &self.countries.countries);
        let opening = self.switches.opening_at_rest.then(|| self.opening());
        world.econ = setup::build(
            &self.catalogue,
            &setup::Inputs {
                countries: &self.countries.countries,
                map: &self.map,
                deposits: self.deposits.as_ref(),
                land: self.land.as_ref(),
                orchards: self
                    .orchards
                    .as_ref()
                    .filter(|_| self.switches.temperate_orchards),
                population: self.population.as_ref(),
                industry: self.industry.as_ref(),
                rail: self.rail.as_ref().filter(|_| self.switches.rail_by_line),
                biomass: self
                    .biomass
                    .as_deref()
                    .filter(|_| self.switches.household_biomass),
                state_deficit: self.switches.seed_state_budget,
                farm_seed: self.switches.farm_productivity_seed || self.switches.farm_by_land,
                farm_by_land: self.switches.farm_by_land,
                first_levels_by_remainder: self.switches.first_levels_by_remainder,
                us_tractors: self.switches.tractor_pace_by_gain,
                trades_by_census: self.switches.trades_by_census,
                full_jobs: self.switches.jobs_beyond_town_room,
                state_split,
                opening: opening.as_ref(),
            },
        );
        world.farms.read(&world.econ.regions);
        world.farm_land.read(&world.econ.regions);
        world.sectors.read(&world.econ.regions);
        world.demography = crate::demography::DemographyState {
            territories: crate::demography::territories(
                &world.econ,
                &self.map,
                self.communities.as_ref(),
            ),
            ..Default::default()
        };
        if let Some(c) = &self.communities {
            let start = crate::demography::migration::initial_diaspora(&world.econ, &self.map, c);
            world.demography.diaspora = start.diaspora;
            world.demography.homes = start.homes;
        }
        if let Some(tree) = &self.tree {
            world.research = ResearchState::initial(
                tree,
                self.countries.countries.iter().map(|c| c.tag.as_str()),
            );
        }
        if let (Some(p), Some(laws)) = (&self.politics, &self.laws_1925) {
            world.politics = crate::polity::PoliticsState::initial(p, laws);
        }
        // Debts between governments on the start date, when the switch of the clause catalogue
        // is on (owner's decision 6 of docs/treaties.pt-BR.md).
        if let (Some(cat), Some(debts)) = (&self.clauses, &self.war_debts)
            && !world.econ.markets.is_empty()
        {
            world.econ.ledger = crate::treaty::ledger_1925(debts, &cat.policy, &self.countries);
        }
        // The private debt of 1925 (the owner's DV1, with `Switches::private_debt`): a design
        // value by income per capita (`data/economy/private_debt.ron`).
        if self.switches.private_debt
            && let Some(start) = self.private_debt.as_ref().and_then(|r| r.start.as_ref())
        {
            let defs = &self.countries.countries;
            let tags: Vec<&str> = defs.iter().map(|c| c.tag.as_str()).collect();
            let gdppc: Vec<u32> = defs.iter().map(|c| c.gdp_per_capita).collect();
            let gdp: Vec<Fixed> = world.econ.markets.iter().map(|m| m.gdp_last_year).collect();
            world.private_debt.stock = start.stocks(&tags, &gdppc, &gdp);
        }
        // The record of each line (`Switches::ledger_record`, off): kept by the ledger itself,
        // so that a line written in play records too.
        world.econ.ledger.record = self.switches.ledger_record;
        // The reputation of breaches is kept (`Switches::reputation`, off).
        world.treaties.reputation_on = self.switches.reputation;
        // H4: the casus belli is kept (`Switches::casus_belli`, off), with its rules.
        world.casus_belli.on = self.switches.casus_belli
            && self
                .relations
                .as_ref()
                .is_some_and(|r| r.casus_belli.is_some());
        // The overlords that defend their subjects (`Switches::overlord_defends`, off).
        world.borders.defence = self.overlord_defence(self.switches.overlord_defends);
        // The treaties of 1925 in force as agreements (`Switches::treaties_in_force`, shipped on).
        if self.switches.treaties_in_force
            && let (Some(d), Some(cat)) = (&self.diplomacy, &self.clauses)
        {
            world.treaties.seed_1925(d, cat, self.switches.treaty_terms);
        }
        // Recognition withheld on the start date (owner's decision 4).
        if let (Some(cat), Some(rec)) = (&self.clauses, &self.recognition) {
            world.treaties.recognition = rec.start(&self.countries, &cat.policy);
        }
        if let (Some(w), Some(_)) = (&self.war, self.war_rules(self.switches.forces)) {
            let forces = w.forces_1925.as_ref().expect("checked by war_rules");
            world.war =
                crate::war::WarState::initial(&w.military, forces, &self.countries.countries);
            if self.switches.forces_1925_quality
                && let Some(q) = &w.quality_1925
            {
                crate::war::forces::apply_quality(&w.military, q, &mut world);
            }
            crate::war::station_soldiers(&w.military, &mut world);
        }
        // GV1: the governments of 1925 already have their agendas (`Switches::agenda_tension`).
        if let Some(setup) = self.agenda_tension_setup(&self.switches) {
            world.agenda_tension = crate::agenda_tension::start(&setup, &world);
        }
        world
    }
}
