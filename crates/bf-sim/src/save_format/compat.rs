//! The world as each older format wrote it, frozen, and the step from each to the next.
//!
//! Postcard is not self-describing: a field added to the world, or to anything in it, does not
//! read as its default. So every change to what [`GameWorld`] serialises raises
//! [`super::WORLD_VERSION`], and the layout it replaces stays here as a struct that never
//! changes again, with a function that turns it into the next version.
//!
//! A frozen struct holds the current type of each part that has not changed since. When a part
//! changes (the economy gained its ledger, the demography its communities), its old layout is
//! frozen too, beside the part (`econ::state::EconomyBeforeLedger`,
//! `demography::DemographyBeforeCommunities`), and the structs here that held the part switch
//! to it.

use laplace_schelling::{Id, Table};
use serde::Deserialize;

use crate::game::{CensusRecord, Country, CountryState, GameWorld};

/// Version 0, before the communities in the population (2026-11-17); no border state and no
/// ledger either.
#[derive(Deserialize)]
pub struct V0 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::state::EconomyBeforeLedger,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyBeforeCommunities,
}

/// Version 1, the communities in the population; still no border state and no ledger.
#[derive(Deserialize)]
pub struct V1 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::state::EconomyBeforeLedger,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
}

/// Version 2, the border state (`borders`); no ledger of debts between states yet.
#[derive(Deserialize)]
pub struct V2 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::state::EconomyBeforeLedger,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
}

/// 0 → 1: the communities are filled on the next month.
pub fn v0_to_v1(w: V0) -> V1 {
    V1 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography.into(),
    }
}

/// 1 → 2: no border operation had run.
pub fn v1_to_v2(w: V1) -> V2 {
    V2 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: Default::default(),
    }
}

/// Versions 3 and 4 (4 only added enum variants at the end): the ledger; public works in four
/// categories and law effects without a research priority, as before research that costs.
#[derive(Deserialize)]
pub struct V4 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::compat::EconomyBeforeResearch,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
}

/// Version 5: research that costs; no foreign capital yet.
#[derive(Deserialize)]
pub struct V5 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::compat::EconomyBeforeTrade,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
}

/// 4 → 5: research that costs; at the default research weight and no priority the world
/// hashes as it did.
pub fn v4_to_v5(w: V4) -> V5 {
    V5 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ.into(),
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
    }
}

/// 2 → 5: an empty ledger, which stays out of the hash; the economy of version 2 converts
/// straight to the one of version 5 (`EconomyBeforeLedger`).
pub fn v2_to_v5(w: V2) -> V5 {
    V5 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ.into(),
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
    }
}

/// 5 → 6: no foreign capital had moved; an empty `foreign` stays out of the hash.
pub fn v5_to_v6(w: V5) -> V6 {
    V6 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: Default::default(),
    }
}

/// The foreign state of versions 6 to 11 (#109): stakes and expropriations, before the works
/// paid from abroad and the reinvested earnings.
#[derive(Default, Deserialize)]
pub struct ForeignV7 {
    stakes: Vec<crate::foreign_stakes::Stake>,
    expropriations: Vec<crate::foreign_stakes::Expropriation>,
}

/// Version 6, foreign capital (`GameWorld::foreign`), before the influence state.
#[derive(Deserialize)]
pub struct V6 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::compat::EconomyBeforeTrade,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: ForeignV7,
}

/// Version 7, the influence state (`GameWorld::influence`), before trade by pair.
#[derive(Deserialize)]
pub struct V7 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::compat::EconomyBeforeTrade,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: ForeignV7,
    influence: crate::influence::InfluenceState,
}

/// 6 → 7: the influence state (`GameWorld::influence`), empty, which hashes as nothing.
pub fn v6_to_v7(w: V6) -> V7 {
    V7 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: Default::default(),
    }
}

/// 7 → 8: the treaty state (recognition between states); empty, it stays out of the hash.
pub fn v7_to_v8(w: V7) -> V8 {
    V8 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: Default::default(),
    }
}

/// Version 8: the treaty state (#145), before the forces.
#[derive(Deserialize)]
pub struct V8 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::compat::EconomyBeforeTrade,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: ForeignV7,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_agreements")]
    treaties: crate::treaty::TreatyState,
}

/// 8 → 9: the armed forces (`GameWorld::war`), empty: a world without forces hashes as before.
pub fn v8_to_v9(w: V8) -> V9 {
    V9 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: Default::default(),
    }
}

/// Version 9, the armed forces (`GameWorld::war`, #115), before trade by pair.
#[derive(Deserialize)]
pub struct V9 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::compat::EconomyBeforeTrade,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: ForeignV7,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_agreements")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeOrders,
}

/// 9 → 10: trade by pair (`econ::trade::TradeState`) starts empty and stays out of the hash;
/// with the switch on it fills in the first week (the preferences start at the cost of
/// arrival).
pub fn v9_to_v10(w: V9) -> V10 {
    V10 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ.into(),
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war,
    }
}

/// Version 10: trade by pair (`Economy::trade`, #113), before schooling by cohort.
#[derive(Deserialize)]
pub struct V10 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    #[serde(deserialize_with = "econ_before_obligations")]
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: ForeignV7,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_agreements")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeOrders,
}

/// 10 → 11: schooling by cohort and level (`GameWorld::education`), empty. With the rule
/// `schooling` off it stays empty; on, the demography builds it from 1925's data and the
/// state's literacy at its next month. An empty schooling hashes as nothing.
pub fn v10_to_v11(w: V10) -> V11 {
    V11 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war,
        education: Default::default(),
    }
}

/// Version 11: schooling by cohort (#152), before capital crossed borders. Versions 12 and 13
/// are taken by the orders and independence PRs.
#[derive(Deserialize)]
pub struct V11 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    #[serde(deserialize_with = "econ_before_obligations")]
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: ForeignV7,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_agreements")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeOrders,
    education: crate::demography::education::EducationState,
}

/// 11 → 14: capital crosses borders (#117); no work was paid from abroad and no earnings were
/// kept, so the two new lists are empty and the hash stays.
pub fn v11_to_v14(w: V11) -> V14 {
    V14 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: {
            let mut f = crate::foreign_stakes::ForeignState {
                expropriations: w.foreign.expropriations,
                ..Default::default()
            };
            for s in w.foreign.stakes {
                f.add(s);
            }
            f
        },
        influence: w.influence,
        treaties: w.treaties,
        war: w.war,
        education: w.education,
    }
}

/// Version 14: capital crosses borders (#117), before the orders of forces (slice A2).
#[derive(Deserialize)]
pub struct V14 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    #[serde(deserialize_with = "econ_before_obligations")]
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_agreements")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeOrders,
    education: crate::demography::education::EducationState,
}

/// 14 → 15: the orders of forces (`CountryWar::queue`, `Formation::raised`), empty: a world
/// where nobody ordered anything hashes as before.
pub fn v14_to_v15(w: V14) -> V15 {
    V15 {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
    }
}

/// Formats 10 to 15 wrote the ledger without the record of each line: read the economy in that
/// layout and convert (every line open, nothing recorded as paid or written off).
fn econ_before_obligations<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<crate::econ::Economy, D::Error> {
    crate::econ::compat::EconomyBeforeObligations::deserialize(d).map(Into::into)
}

/// Formats 8 to 15 wrote the treaty state with recognition only.
fn treaties_before_agreements<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<crate::treaty::TreatyState, D::Error> {
    crate::treaty::TreatyStateBeforeAgreements::deserialize(d).map(Into::into)
}

/// Version 15: the orders of forces (#151); the ledger without the record of each line and the
/// treaty state with recognition only.
#[derive(Deserialize)]
pub struct V15 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    #[serde(deserialize_with = "econ_before_obligations")]
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_agreements")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeCrises,
    education: crate::demography::education::EducationState,
}

/// 15 → 16: each line of the ledger keeps what was paid and written off and its standing (open
/// for every line read), closed lines apart; the agreements signed in play (none). Without the
/// record (`Switches::ledger_record`, off) the world hashes as it did.
pub fn v15_to_v16(w: V15) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: Default::default(),
        levers: Default::default(),
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 16: the record of each line of the ledger and the agreements (#158), before the
/// independence state.
#[derive(Deserialize)]
pub struct V16 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_breaches")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeCrises,
    education: crate::demography::education::EducationState,
}

/// 16 → 17: the independence state (`GameWorld::independence`), empty, which hashes as nothing.
pub fn v16_to_v17(w: V16) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: Default::default(),
        levers: Default::default(),
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 17: independence by movement (#136), before the budget's levers.
#[derive(Deserialize)]
pub struct V17 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_breaches")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeCrises,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
}

/// 17 → 18: the budget's levers (`GameWorld::levers`), empty: every country on the rule, and
/// the world hashes as before.
pub fn v17_to_v18(w: V17) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: Default::default(),
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 18: the budget's levers (#165), before the crises (slice B). 19 was held and is
/// never written.
#[derive(Deserialize)]
pub struct V18 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_breaches")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeCrises,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: LeversV18,
}

/// 18 → 20: crises and wars (`WarState::conflicts`), empty: a world in peace hashes as before.
pub fn v18_to_v20(w: V18) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers.into(),
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// The budget's levers as versions 18 and 20 saved them, before the order of the public works.
#[derive(Deserialize)]
pub struct LeversV18 {
    countries: Vec<crate::econ::levers::Levers>,
}

impl From<LeversV18> for crate::econ::levers::LeversState {
    fn from(l: LeversV18) -> Self {
        Self {
            countries: l.countries,
            ..Default::default()
        }
    }
}

/// Version 20: crises and wars (#157), before the order of the public works.
#[derive(Deserialize)]
pub struct V20 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_breaches")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeCalls,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: LeversV18,
}

/// 20 → 21: no order fixed for the public works and none asked for; the levers stay.
pub fn v20_to_v21(w: V20) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers.into(),
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Formats 16 to 21 wrote the treaty state without breaches nor causes.
fn treaties_before_breaches<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<crate::treaty::TreatyState, D::Error> {
    crate::treaty::TreatyStateBeforeBreaches::deserialize(d).map(Into::into)
}

/// Version 21: the order of the public works (#176), before the breaches of clauses.
#[derive(Deserialize)]
pub struct V21 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_breaches")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeCalls,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
}

/// 21 → 22: the breaches of clauses and the causes they give (`TreatyState::breaches`,
/// `causes`), none: a world without breaches hashes as before.
pub fn v21_to_v22(w: V21) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 22: the breaches of clauses in force (#181), before the calls of third parties (W4).
#[derive(Deserialize)]
pub struct V22 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_reputation")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeCalls,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
}

/// 22 → 23: the calls of third parties to war (`Conflicts::calls`), empty: a world without a
/// call hashes as before.
pub fn v22_to_v23(w: V22) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Format 22 wrote the treaty state without the reputation.
fn treaties_before_reputation<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<crate::treaty::TreatyState, D::Error> {
    crate::treaty::TreatyStateBeforeReputation::deserialize(d).map(Into::into)
}

/// Version 23: the calls of third parties to war (#184), before the reputation.
#[derive(Deserialize)]
pub struct V23 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_reputation")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeFighting,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
}

/// 23 → 24: the reputation of breaches (`TreatyState::reputation`), empty and not kept: a world
/// without it hashes as before.
pub fn v23_to_v24(w: V23) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Format 24 wrote the treaty state without the negotiation table.
fn treaties_before_table<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<crate::treaty::TreatyState, D::Error> {
    crate::treaty::TreatyStateBeforeTable::deserialize(d).map(Into::into)
}

/// Version 24: the reputation of breaches, before the negotiation table.
#[derive(Deserialize)]
pub struct V24 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    #[serde(deserialize_with = "treaties_before_table")]
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeFighting,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
}

/// 24 → 25: the negotiation table (`TreatyState::table`), empty: a world without a proposal
/// hashes as before.
pub fn v24_to_v25(w: V24) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 25: the negotiation table (#196), before the war on land (slice C).
#[derive(Deserialize)]
pub struct V25 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeFighting,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
}

/// 25 → 26: the war on land (`WarState::fighting`), empty: a world in peace hashes as before.
pub fn v25_to_v26(w: V25) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 26: the war on land (#206), before the entrenchment of the fronts.
#[derive(Deserialize)]
pub struct V26 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeStill,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
}

/// 26 → 27: the entrenchment of the fronts (`Fighting::still`), empty.
pub fn v26_to_v27(w: V26) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 27: the pace of the front (#224), before the war support and the occupation.
#[derive(Deserialize)]
pub struct V27 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeSupport,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
}

/// 27 → 28: the war support, the occupation and the wrecks (`Fighting`), empty.
pub fn v27_to_v28(w: V27) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 28: the war support and the occupation (#217), before the composition of the forces.
#[derive(Deserialize)]
pub struct V28 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeComposition,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
}

/// 28 → 29: the composition of the forces (`WarState::composition`), empty.
pub fn v28_to_v29(w: V28) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 29: the composition of the forces (#235), before the tariff tables.
#[derive(Deserialize)]
pub struct V29 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeDoctrine,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
}

/// 29 → 30: the tariff tables (`GameWorld::tariffs`), every country on the historical rule.
pub fn v29_to_v30(w: V29) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: Default::default(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 30: the tariff tables (#242), before the embargoes.
#[derive(Deserialize)]
pub struct V30 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeDoctrine,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffStateBeforeEmbargoes,
}

/// 30 → 31: the embargoes (`TariffState::embargoes`), none.
pub fn v30_to_v31(w: V30) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs.into(),
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 31: the embargoes (#244), before the balance of payments.
#[derive(Deserialize)]
pub struct V31 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeDoctrine,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
}

/// 31 → 32: the balance of payments (`GameWorld::payments`), empty until the next week.
pub fn v31_to_v32(w: V31) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: Default::default(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 32: the balance of payments (#247), before the generation of the armies.
#[derive(Deserialize)]
pub struct V32 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeDoctrine,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsBeforeCapital,
}

/// 32 → 33: the generation of the armies (`Fighting::doctrine`), empty.
pub fn v32_to_v33(w: V32) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments.into(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 35: the war at sea (#245), before the reserves of settlement.
#[derive(Deserialize)]
pub struct V35 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeNuclear,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsBeforeCapital,
}

/// 35 → 36: the reserves of settlement (`GameWorld::reserves`), empty until settlement runs.
pub fn v35_to_v36(w: V35) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments.into(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 33: the generation of the armies (#230), before the colonial war.
#[derive(Deserialize)]
pub struct V33 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeColonial,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsBeforeCapital,
}

/// 33 → 34: the colonial wars (`WarState::colonial`), none.
pub fn v33_to_v34(w: V33) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments.into(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 40: the fallout (#272), before the gold standard's regimes.
#[derive(Deserialize)]
pub struct V40 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeReserve,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsBeforeCapital,
    reserves: crate::econ::payments::ReservesState,
}

/// 40 → 41: the gold standard's regimes (`GameWorld::gold`), empty until the rule runs.
pub fn v40_to_v41(w: V40) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments.into(),
        reserves: w.reserves,
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 34: the colonial war (#241), before the war at sea.
#[derive(Deserialize)]
pub struct V34 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeSea,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsBeforeCapital,
}

/// 34 → 35: the war at sea (`WarState::sea`), empty.
pub fn v34_to_v35(w: V34) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments.into(),
        reserves: Default::default(),
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 41: the gold standard's regimes (#258), before private capital: the balance of
/// payments without its lines (`payments::PaymentsBeforeCapital`) and the world without
/// `capital`.
#[derive(Deserialize)]
pub struct V41 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeReserve,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsBeforeCapital,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldStateBeforeBase,
}

/// 41 → 42: private capital (`GameWorld::capital`, empty until the rule runs) and its lines in
/// the balance of payments (zero).
pub fn v41_to_v42(w: V41) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments.into(),
        reserves: w.reserves,
        gold: w.gold.into(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 42: private capital (#270), before the stocks by market: the world without
/// `stocks`.
#[derive(Deserialize)]
pub struct V42 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeReserve,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldStateBeforeBase,
    capital: crate::econ::capital::CapitalState,
}

/// 42 → 43: the stocks by market (`GameWorld::stocks`), empty until the rule runs.
pub fn v42_to_v43(w: V42) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold.into(),
        capital: w.capital,
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 43: the stocks by market (#299), before the monetary base: each gold standing without
/// `base_other` (`gold::GoldStateBeforeBase`).
#[derive(Deserialize)]
pub struct V43 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeReserve,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldStateBeforeBase,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
}

/// 43 → 44: the gold standard's monetary base (`gold::Standing::base_other`), zero: an old save
/// keeps the cover it had.
pub fn v43_to_v44(w: V43) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold.into(),
        capital: w.capital,
        stocks: w.stocks,
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}
/// Version 44: the gold standard's monetary base (#303), before the yearly series: the world
/// without `series`.
#[derive(Deserialize)]
pub struct V44 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeReserve,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
}

/// Version 45: the yearly series (#324), before the reserves by cohort.
#[derive(Deserialize)]
pub struct V45 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeReserve,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
}

/// 45 → 46: the reserves by cohort (`WarState::reserve`), empty: with the switch on they are
/// made from the reserve of each country on the next week.
pub fn v45_to_v46(w: V45) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}
/// Version 46: the reserves by cohort (#364), before the media: the world without `media`.
#[derive(Deserialize)]
pub struct V46 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeScorch,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
}

/// 46 → 47: the reach of the mass media (`GameWorld::media`), empty until the switch runs.
pub fn v46_to_v47(w: V46) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// 44 → 45: the yearly series (`GameWorld::series`), empty: the charts start at the load.
pub fn v44_to_v45(w: V44) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 36: the reserves of settlement (#254), before the nuclear programmes.
#[derive(Deserialize)]
pub struct V36 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeNuclear,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsBeforeCapital,
    reserves: crate::econ::payments::ReservesState,
}

/// 36 → 37: the nuclear programmes (`WarState::nuclear`), none.
pub fn v36_to_v37(w: V36) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments.into(),
        reserves: w.reserves,
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 37: the nuclear programmes (#257), before the nuclear tests and the crisis rung.
#[derive(Deserialize)]
pub struct V37 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeTests,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsBeforeCapital,
    reserves: crate::econ::payments::ReservesState,
}

/// 37 → 38: the nuclear tests and the crisis rung (`NuclearState::tested`, `blocked`), none.
pub fn v37_to_v38(w: V37) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments.into(),
        reserves: w.reserves,
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 38: the nuclear tests and the crisis rung, before the use.
#[derive(Deserialize)]
pub struct V38 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeUse,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsBeforeCapital,
    reserves: crate::econ::payments::ReservesState,
}

/// 38 → 39: the nuclear use (`NuclearState::taboo`, `last_use`, `dead`, `uses`), none.
pub fn v38_to_v39(w: V38) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments.into(),
        reserves: w.reserves,
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 39: the nuclear use, before the fallout.
#[derive(Deserialize)]
pub struct V39 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeFallout,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsBeforeCapital,
    reserves: crate::econ::payments::ReservesState,
}

/// 39 → 40: the fallout (`NuclearState::fallout`), none.
pub fn v39_to_v40(w: V39) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments.into(),
        reserves: w.reserves,
        gold: Default::default(),
        capital: Default::default(),
        stocks: Default::default(),
        series: Default::default(),
        media: Default::default(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 47: the media (#376), before scorched earth: the war without it.
#[derive(Deserialize)]
pub struct V47 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeScorch,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaStateBeforePropaganda,
}

/// 47 → 48: scorched earth (`WarState::scorch`), empty: no orders.
pub fn v47_to_v48(w: V47) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media.into(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 48: scorched earth (#360), before the movement against the war.
#[derive(Deserialize)]
pub struct V48 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeAntiWar,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaStateBeforePropaganda,
}

/// 48 → 49: the movement against the war (`WarState::antiwar`), empty.
pub fn v48_to_v49(w: V48) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media.into(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 49: the movement against the war (#362), before industry: the world without
/// `industry`.
#[derive(Deserialize)]
pub struct V49 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeFronts,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaStateBeforePropaganda,
}

/// 49 → 50: the methods fixed, the state's levels and the open orders of state factories
/// (`GameWorld::industry`), empty: the market chose every method and the state owned no level
/// of a common plant.
pub fn v49_to_v50(w: V49) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media.into(),
        industry: Default::default(),
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 50: industry (#391), before the fronts drawn by the player.
#[derive(Deserialize)]
pub struct V50 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeFronts,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaStateBeforePropaganda,
    industry: crate::econ::industry::IndustryState,
}

/// 50 → 51: the player's fronts and divisions (`WarState::fronts`), empty.
pub fn v50_to_v51(w: V50) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media.into(),
        industry: w.industry,
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 51: the fronts drawn by the player (#394), before the record the war screen reads.
#[derive(Deserialize)]
pub struct V51 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeRecord,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaStateBeforePropaganda,
    industry: crate::econ::industry::IndustryState,
}

/// 51 → 52: the record the war screen reads (`WarState::record`), empty.
pub fn v51_to_v52(w: V51) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media.into(),
        industry: w.industry,
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 52: the record the war screen reads (#408), before the resettlements (GC7).
#[derive(Deserialize)]
pub struct V52 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeResettle,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaStateBeforePropaganda,
    industry: crate::econ::industry::IndustryState,
}

/// 52 → 53: the resettlements of the colonial wars (`WarState::resettled`), none.
pub fn v52_to_v53(w: V52) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media.into(),
        industry: w.industry,
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 53: the resettlements (#412), before paid propaganda (MD4): the media without it.
#[derive(Deserialize)]
pub struct V53 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeFleet,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaStateBeforePropaganda,
    industry: crate::econ::industry::IndustryState,
}

/// 53 → 54: paid propaganda (`MediaState::propaganda`, `paid`), none.
pub fn v53_to_v54(w: V53) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media.into(),
        industry: w.industry,
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 54: paid propaganda (MD4), before the peace dividend's reference (DP1).
#[derive(Deserialize)]
pub struct V54 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeFleet,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
}

/// 52 → 53: the resettlements of the colonial wars (`WarState::resettled`), none.
/// 54 → 55: the peace dividend's reference (`GameWorld::dividend`), empty.
pub fn v54_to_v55(w: V54) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: Vec::new(),
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 55: the peace dividend's reference (DP1), before the treaty caps by type in force
/// (AL3, AL6).
#[derive(Deserialize)]
pub struct V55 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeFleet,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
}

/// 55 → 56: the caps by type the players confirmed passing (`GameWorld::arms`), none; the
/// categories by type at the end of `ArmsCategory` leave the other bytes as they were.
pub fn v55_to_v56(w: V55) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: Default::default(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 56: the caps by type in force (AL3, AL6), before the fleet missions.
#[derive(Deserialize)]
pub struct V56 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeFleet,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsState,
}

/// 56 → 57: the fleet missions (`WarState::fleet_missions`), none: every navy on the natural rule.
pub fn v56_to_v57(w: V56) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms,
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 57: the fleet missions (MF1-MF6), before secret rearmament (AL5).
#[derive(Deserialize)]
pub struct V57 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeLate,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsStateBeforeSecret,
}

/// 57 → 58: secret rearmament (`ArmsState::secret`, `evidence`, `suspected`), none.
pub fn v57_to_v58(w: V57) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms.into(),
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 58: secret rearmament (AL5), before the support for the movement by community
/// (`GameWorld::community_support`).
#[derive(Deserialize)]
pub struct V58 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeLate,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsState,
}

/// 58 → 59: the support for the movement by community (`GameWorld::community_support`), none.
pub fn v58_to_v59(w: V58) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms,
        community_support: Default::default(),
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 59: the support for the movement by community (#439), before the war economy
/// (`GameWorld::war_economy`).
#[derive(Deserialize)]
pub struct V59 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeLate,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsState,
    community_support: crate::borders::independence::CommunityState,
}

/// 59 → 60: the war economy (`GameWorld::war_economy`), nothing converted.
pub fn v59_to_v60(w: V59) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms,
        community_support: w.community_support,
        war_economy: Default::default(),
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 60: the war economy (#461), before the grievances of the neutrals
/// (`GameWorld::grievance`).
#[derive(Deserialize)]
pub struct V60 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeLate,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsState,
    community_support: crate::borders::independence::CommunityState,
    war_economy: crate::war::conversion::WarEconomyState,
}

/// 60 → 61: the grievances of the neutrals (`GameWorld::grievance`), none.
pub fn v60_to_v61(w: V60) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms,
        community_support: w.community_support,
        war_economy: w.war_economy,
        grievance: Default::default(),
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 61: the grievances of the neutrals (NB1), before the late deaths of the fallout
/// (`WarState::late`, N11).
#[derive(Deserialize)]
pub struct V61 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::state::WarStateBeforeLate,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsState,
    community_support: crate::borders::independence::CommunityState,
    war_economy: crate::war::conversion::WarEconomyState,
    grievance: crate::war::grievance::GrievanceState,
}

/// 61 → 62: the late deaths of the fallout (`WarState::late`), none.
pub fn v61_to_v62(w: V61) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war.into(),
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms,
        community_support: w.community_support,
        war_economy: w.war_economy,
        grievance: w.grievance,
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 62: the late deaths of the fallout (N11), before the secret breaches abroad
/// (`GameWorld::arms_abroad`, AL10).
#[derive(Deserialize)]
pub struct V62 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::WarState,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsState,
    community_support: crate::borders::independence::CommunityState,
    war_economy: crate::war::conversion::WarEconomyState,
    grievance: crate::war::grievance::GrievanceState,
}

/// 62 → 63: the secret breaches abroad (`GameWorld::arms_abroad`), none.
pub fn v62_to_v63(w: V62) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war,
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms,
        community_support: w.community_support,
        war_economy: w.war_economy,
        grievance: w.grievance,
        arms_abroad: Default::default(),
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 63: the secret breaches abroad (AL10), before the army's transport orders
/// (`GameWorld::army_transport`, FN1b).
#[derive(Deserialize)]
pub struct V63 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::WarState,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsState,
    community_support: crate::borders::independence::CommunityState,
    war_economy: crate::war::conversion::WarEconomyState,
    grievance: crate::war::grievance::GrievanceState,
    arms_abroad: crate::war::arms::ArmsAbroad,
}

/// 63 → 64: the army's transport orders (`GameWorld::army_transport`), none.
pub fn v63_to_v64(w: V63) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war,
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms,
        community_support: w.community_support,
        war_economy: w.war_economy,
        grievance: w.grievance,
        arms_abroad: w.arms_abroad,
        army_transport: Default::default(),
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 64: the army's transport orders (FN1b), before the AI's currency memory
/// (`GameWorld::ai_currency`, FN19a).
#[derive(Deserialize)]
pub struct V64 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::WarState,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsState,
    community_support: crate::borders::independence::CommunityState,
    war_economy: crate::war::conversion::WarEconomyState,
    grievance: crate::war::grievance::GrievanceState,
    arms_abroad: crate::war::arms::ArmsAbroad,
    army_transport: crate::war::supply_path::ArmyTransport,
}

/// 64 → 65: the AI's currency memory (`GameWorld::ai_currency`), none.
pub fn v64_to_v65(w: V64) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war,
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms,
        community_support: w.community_support,
        war_economy: w.war_economy,
        grievance: w.grievance,
        arms_abroad: w.arms_abroad,
        army_transport: w.army_transport,
        ai_currency: Default::default(),
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 65: the AI's currency memory (FN19a), before the memory of war
/// (`GameWorld::war_memory`, FN8).
#[derive(Deserialize)]
pub struct V65 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::WarState,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsState,
    community_support: crate::borders::independence::CommunityState,
    war_economy: crate::war::conversion::WarEconomyState,
    grievance: crate::war::grievance::GrievanceState,
    arms_abroad: crate::war::arms::ArmsAbroad,
    army_transport: crate::war::supply_path::ArmyTransport,
    ai_currency: crate::econ::gold::AiMemory,
}

/// 65 → 66: the memory of war (`GameWorld::war_memory`), none.
pub fn v65_to_v66(w: V65) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war,
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms,
        community_support: w.community_support,
        war_economy: w.war_economy,
        grievance: w.grievance,
        arms_abroad: w.arms_abroad,
        army_transport: w.army_transport,
        ai_currency: w.ai_currency,
        war_memory: Default::default(),
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 66: the memory of war (FN8), before the resistance as a movement
/// (`GameWorld::occupation_resistance`, FN7).
#[derive(Deserialize)]
pub struct V66 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::WarState,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsState,
    community_support: crate::borders::independence::CommunityState,
    war_economy: crate::war::conversion::WarEconomyState,
    grievance: crate::war::grievance::GrievanceState,
    arms_abroad: crate::war::arms::ArmsAbroad,
    army_transport: crate::war::supply_path::ArmyTransport,
    ai_currency: crate::econ::gold::AiMemory,
    war_memory: crate::war::memory::WarMemory,
}

/// 66 → 67: the resistance as a movement (`GameWorld::occupation_resistance`), none.
pub fn v66_to_v67(w: V66) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war,
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms,
        community_support: w.community_support,
        war_economy: w.war_economy,
        grievance: w.grievance,
        arms_abroad: w.arms_abroad,
        army_transport: w.army_transport,
        ai_currency: w.ai_currency,
        war_memory: w.war_memory,
        occupation_resistance: Default::default(),
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}

/// Version 67: the resistance as a movement (FN7), before the forces' ages and the warhead
/// cap (`GameWorld::force_ages`, `GameWorld::warhead_caps`; FN4, FN5).
#[derive(Deserialize)]
pub struct V67 {
    scenario: String,
    player: Option<Id<Country>>,
    countries: Table<Country, CountryState>,
    census: Vec<CensusRecord>,
    econ: crate::econ::Economy,
    research: crate::research::ResearchState,
    politics: crate::polity::PoliticsState,
    demography: crate::demography::DemographyState,
    borders: crate::borders::BordersState,
    foreign: crate::foreign_stakes::ForeignState,
    influence: crate::influence::InfluenceState,
    treaties: crate::treaty::TreatyState,
    war: crate::war::WarState,
    education: crate::demography::education::EducationState,
    independence: crate::borders::independence::IndependenceState,
    levers: crate::econ::levers::LeversState,
    tariffs: crate::econ::customs::TariffState,
    payments: crate::econ::payments::PaymentsState,
    reserves: crate::econ::payments::ReservesState,
    gold: crate::econ::gold::GoldState,
    capital: crate::econ::capital::CapitalState,
    stocks: crate::econ::stock::StockState,
    series: crate::econ::series::SeriesState,
    media: crate::media::MediaState,
    industry: crate::econ::industry::IndustryState,
    dividend: Vec<laplace_schelling::Fixed>,
    arms: crate::war::arms::ArmsState,
    community_support: crate::borders::independence::CommunityState,
    war_economy: crate::war::conversion::WarEconomyState,
    grievance: crate::war::grievance::GrievanceState,
    arms_abroad: crate::war::arms::ArmsAbroad,
    army_transport: crate::war::supply_path::ArmyTransport,
    ai_currency: crate::econ::gold::AiMemory,
    war_memory: crate::war::memory::WarMemory,
    occupation_resistance: crate::war::resistance::ResistanceState,
}

/// 67 → 68: the forces' ages and the warhead caps (FN4, FN5), none.
pub fn v67_to_v68(w: V67) -> GameWorld {
    GameWorld {
        scenario: w.scenario,
        player: w.player,
        countries: w.countries,
        census: w.census,
        econ: w.econ,
        research: w.research,
        politics: w.politics,
        demography: w.demography,
        borders: w.borders,
        foreign: w.foreign,
        influence: w.influence,
        treaties: w.treaties,
        war: w.war,
        education: w.education,
        independence: w.independence,
        levers: w.levers,
        tariffs: w.tariffs,
        payments: w.payments,
        reserves: w.reserves,
        gold: w.gold,
        capital: w.capital,
        stocks: w.stocks,
        series: w.series,
        media: w.media,
        industry: w.industry,
        dividend: w.dividend,
        arms: w.arms,
        community_support: w.community_support,
        war_economy: w.war_economy,
        grievance: w.grievance,
        arms_abroad: w.arms_abroad,
        army_transport: w.army_transport,
        ai_currency: w.ai_currency,
        war_memory: w.war_memory,
        occupation_resistance: w.occupation_resistance,
        force_ages: Default::default(),
        warhead_caps: Default::default(),
    }
}
