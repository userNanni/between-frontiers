//! The game on the Laplace-Schelling engine: world state, commands, systems, sessions.
//!
//! Phase 0 has no economy yet. The world holds the scenario's countries as the simulation will
//! see them, the player's choice, and a yearly census of world totals. That is enough to run the
//! real tick, hash, save and replay path from the first campaign on.
//!
//! **Adding a field to `GameWorld` or to anything in it changes the save's format.** Raise
//! `save_format::WORLD_VERSION`, freeze the old layout in `save_format::compat`, write the
//! step from it, add it to the test of every version and bless the new schema: the steps are
//! in [`crate::save_format`] and in `docs/saves.pt-BR.md`.

use laplace_schelling::command::{CommandLog, Issuer, Stamped};
use laplace_schelling::hash::{HashState, StateHash, StateHasher, hash_of};
use laplace_schelling::save::{SaveError, SaveFile, SaveHeader};
use laplace_schelling::schedule::{Access, Cadence, Clock, ResourceId, Schedule, System, TickCtx};
use laplace_schelling::{Command, Date, Fixed, Id, Simulation, Table};
use serde::{Deserialize, Serialize};

use std::sync::Arc;

use crate::econ::Catalogue;
use crate::scenario::CountryDef;

/// Identifier written in every save; a save of another game is refused.
pub const GAME_ID: &str = "between-frontiers";
/// Issuer of commands from the local player.
pub const PLAYER: Issuer = 0;

/// Marker for country ids.
pub struct Country;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountryState {
    pub tag: String,
    /// Metropole population.
    pub population: i64,
    /// Metropole GDP per capita, 2011 international dollars.
    pub gdp_per_capita: i64,
    pub colonial_population: i64,
    pub colonial_gdp_per_capita: i64,
}

impl CountryState {
    pub fn from_def(def: &CountryDef) -> Self {
        let (cp, cg) = def.colonies.as_ref().map_or((0, 0), |c| {
            (c.population as i64, i64::from(c.gdp_per_capita))
        });
        Self {
            tag: def.tag.clone(),
            population: def.population as i64,
            gdp_per_capita: i64::from(def.gdp_per_capita),
            colonial_population: cp,
            colonial_gdp_per_capita: cg,
        }
    }

    /// GDP of metropole and colonies, in dollars.
    pub fn total_gdp(&self) -> i64 {
        self.population * self.gdp_per_capita
            + self.colonial_population * self.colonial_gdp_per_capita
    }
}

impl HashState for CountryState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_str(&self.tag);
        h.write_i64(self.population);
        h.write_i64(self.gdp_per_capita);
        h.write_i64(self.colonial_population);
        h.write_i64(self.colonial_gdp_per_capita);
    }
}

/// World totals taken on January 1st.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CensusRecord {
    pub date: Date,
    pub population: i64,
    pub gdp: i64,
}

impl HashState for CensusRecord {
    fn hash_state(&self, h: &mut StateHasher) {
        self.date.hash_state(h);
        h.write_i64(self.population);
        h.write_i64(self.gdp);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameWorld {
    pub scenario: String,
    pub player: Option<Id<Country>>,
    pub countries: Table<Country, CountryState>,
    pub census: Vec<CensusRecord>,
    /// Markets, regions, pops and plants; empty when the game runs without an economy.
    #[serde(default)]
    pub econ: crate::econ::Economy,
    /// Stage of every technology in every country; empty without the research data.
    #[serde(default)]
    pub research: crate::research::ResearchState,
    /// Laws in force, interest groups and movements of every country; empty without the
    /// politics data.
    #[serde(default)]
    pub politics: crate::polity::PoliticsState,
    /// Age pyramids, vital rates and migration links; empty without an economy.
    #[serde(default)]
    pub demography: crate::demography::DemographyState,
    /// Border operations queued and run, and the subjects' overlords once one ran.
    #[serde(default)]
    pub borders: crate::borders::BordersState,
    /// Plants built by foreign funds, by cohort, and the expropriations; empty until foreign
    /// capital moves (`docs/foreign-capital.pt-BR.md`).
    #[serde(default)]
    pub foreign: crate::foreign_stakes::ForeignState,
    /// Goodwill between countries and the influence map of the month; empty without the rules of
    /// influence.
    #[serde(default)]
    pub influence: crate::influence::InfluenceState,
    /// Recognition between states (and, as they enter the tick, agreements and breaches);
    /// empty without the treaty data.
    #[serde(default)]
    pub treaties: crate::treaty::TreatyState,
    /// Armed forces of every country; empty without the military data (`docs/war.pt-BR.md`,
    /// "Forças em paz").
    #[serde(default)]
    pub war: crate::war::WarState,
    /// Schooling by cohort and level and the adult literacy campaigns (`demography::education`).
    #[serde(default)]
    pub education: crate::demography::education::EducationState,
    /// Colonial units and their independence movements (`docs/borders.pt-BR.md`, section 11);
    /// empty when independence by movement is off.
    #[serde(default)]
    pub independence: crate::borders::independence::IndependenceState,
    /// What each government fixed over the budget's rule (`econ::levers`); empty while every
    /// country follows the rule. Each market carries a copy (`Market::levers`).
    #[serde(default)]
    pub levers: crate::econ::levers::LeversState,
    /// The governments' tariff tables by good and partner, and last week's customs revenue
    /// (`econ::customs::TariffState`, owner's decisions CT1 to CT3); empty while every country
    /// follows the historical rule.
    #[serde(default)]
    pub tariffs: crate::econ::customs::TariffState,
    /// The balance of payments by country: goods, services, income, transfers and the financial
    /// account, by week and year (`econ::payments`). A record: no rule reads it, and the hash
    /// leaves it out.
    #[serde(default)]
    pub payments: crate::econ::payments::PaymentsState,
    /// Each country's reserves, gold and foreign exchange, and what settlement moved
    /// (`econ::payments::settle`, `Switches::payments_settle`); empty while it is off.
    #[serde(default)]
    pub reserves: crate::econ::payments::ReservesState,
    /// Each country's exchange regime under the gold standard and the record of its changes
    /// (`econ::gold`, `Switches::gold_standard`); empty while it is off.
    #[serde(default)]
    pub gold: crate::econ::gold::GoldState,
    /// The private claims across borders and each country's capital controls (`econ::capital`,
    /// `Switches::capital_follows_rate`); empty while it is off.
    #[serde(default)]
    pub capital: crate::econ::capital::CapitalState,
    /// Each market's stock of the storable goods (`econ::stock`, `Switches::market_stock`);
    /// empty while it is off.
    #[serde(default)]
    pub stocks: crate::econ::stock::StockState,
    /// Yearly series for the charts (`econ::series`): a record, out of the hash.
    #[serde(default)]
    pub series: crate::econ::series::SeriesState,
    /// The reach of the mass media (`media`, `Switches::media`); empty while it is off.
    #[serde(default)]
    pub media: crate::media::MediaState,
    /// The methods the governments fixed and the levels the state owns (`econ::industry`);
    /// empty while nobody fixed or built anything.
    #[serde(default)]
    pub industry: crate::econ::industry::IndustryState,
    /// The peace dividend's reference by market (`econ::public::follow_military`, switch
    /// `peace_dividend`): the military room's average of about a year. Empty while it is off.
    #[serde(default)]
    pub dividend: Vec<Fixed>,
    /// The treaty caps by type the players confirmed passing and the denunciations still to
    /// price (`war::arms`, switch `arms_by_type`); empty while nobody did either.
    #[serde(default)]
    pub arms: crate::war::arms::ArmsState,
    /// The support for the independence movement by community in every colonial unit
    /// (`borders::independence`, switch `community_support`); empty while it is off.
    #[serde(default)]
    pub community_support: crate::borders::independence::CommunityState,
    /// The war economy (`war::conversion`, switch `war_economy`): the levels in conversion and
    /// converted, and the shares the governments fixed; empty while nothing converted.
    #[serde(default)]
    pub war_economy: crate::war::conversion::WarEconomyState,
    /// The grievances of the neutrals harmed by a blockade (`war::grievance`, switch
    /// `blockade_grievance`, NB1); empty while it is off.
    #[serde(default)]
    pub grievance: crate::war::grievance::GrievanceState,
    /// AL10: where each country keeps its secret breach abroad (`war::arms::ArmsAbroad`, switch
    /// `arms_abroad`); empty while nobody moved one.
    #[serde(default)]
    pub arms_abroad: crate::war::arms::ArmsAbroad,
    /// FN1b: the transport the army ordered in each region last week
    /// (`war::supply_path::ArmyTransport`, switch `army_transport`); empty out of war.
    #[serde(default)]
    pub army_transport: crate::war::supply_path::ArmyTransport,
    /// FN19a: what the AI remembers of each country's unemployment and devaluation on gold
    /// (`econ::gold::AiMemory`, switch `ai_currency`); empty while the switch is off.
    #[serde(default)]
    pub ai_currency: crate::econ::gold::AiMemory,
    /// FN8: what each country remembers of its wars (`war::memory::WarMemory`, switch
    /// `war_memory`); empty while the switch is off.
    #[serde(default)]
    pub war_memory: crate::war::memory::WarMemory,
    /// FN7: the resistance in each occupied region (`war::resistance::ResistanceState`,
    /// switch `occupation_resistance`); empty while the switch is off.
    #[serde(default)]
    pub occupation_resistance: crate::war::resistance::ResistanceState,
    /// IU1 and IU2: the player's war levers in place of the rules (`war::levers::WarLevers`);
    /// empty while no government set one.
    #[serde(default)]
    pub war_levers: crate::war::levers::WarLevers,
    /// FN4: the ships' and aircraft's cohorts (`war::aging::ForceAges`, switch `force_aging`);
    /// empty while the switch is off.
    #[serde(default)]
    pub force_ages: crate::war::aging::ForceAges,
    /// FN5: the warhead caps the players set (`GameCommand::WarheadCap`), (country, cap),
    /// sorted; read with the switch `warhead_cap`.
    #[serde(default)]
    pub warhead_caps: Vec<(u16, u32)>,
    /// C1: the series the confidence system will read (`econ::confidence_series`), by month and
    /// by year. A record only: nothing reads it and the hash leaves it out.
    #[serde(default)]
    pub confidence_series: crate::econ::confidence_series::ConfidenceSeries,
    /// C2: what each market's investment fund owes the savers (`econ::private_debt`, switch
    /// `private_debt`); empty while it is off.
    #[serde(default)]
    pub private_debt: crate::econ::private_debt::PrivateDebtState,
    /// C3: the confidence of each market (`econ::confidence`, switch `confidence`); empty while
    /// it is off.
    #[serde(default)]
    pub confidence: crate::econ::confidence::ConfidenceState,
    /// I2 (`Switches::self_rule_by_bond`): the self-rule each owner granted, by the bond of its
    /// units (`data/borders/colonial_bonds.ron`), in the order granted; empty while it is off.
    #[serde(default)]
    pub self_rule_grants: Vec<(u16, crate::scenario::SubjectKind)>,
    /// H2: the historical entries of `data/history/entries.ron` in the run
    /// (`history_entries`, switch `history_entries`); empty while it is off.
    #[serde(default)]
    pub history_entries: crate::history_entries::EntriesState,
    /// NLD1 (`econ::split`, `Switches::split_nontradeables`): by region, the split goods
    /// (`Catalogue::split` order) as its part of the market, metropole or colonies, saw them
    /// last week; a price of zero where the good does not settle apart. Empty off, and for a
    /// region of a market without colonies.
    #[serde(default)]
    pub split_goods: Vec<Vec<crate::econ::state::LocalGood>>,
    /// H3: the historical pressure's factor of each country's movements (`history_pressure`,
    /// switch `history_pressure`); empty while it is off.
    #[serde(default)]
    pub history_pressure: crate::history_pressure::PressureState,
    /// H4: the casus belli gathered each month and the grudge against a demand without one
    /// (`war::casus_belli`, switch `casus_belli`); empty while it is off.
    #[serde(default)]
    pub casus_belli: crate::war::casus_belli::CasusBelliState,
    /// H7: the historical characters of `data/history/characters.ron` and the head of government
    /// of each country (`characters`, switch `characters`); empty while it is off.
    #[serde(default)]
    pub characters: crate::characters::CharactersState,
    /// D1: the installment of each country bringing its reservists home (`war::demob`, switch
    /// `demob_follows_war`); empty while it is off and in peace.
    #[serde(default)]
    pub war_demob: crate::war::demob::DemobState,
    /// The people in uniform by the trade they left, by region (`econ::called`, switch
    /// `call_up_from_all`); empty while it is off. Written with the economy (`ECON`).
    #[serde(default)]
    pub called: crate::econ::called::CalledState,
    /// Farms' productivity relative to the rest of their state's economy (`econ::farms`, switch
    /// `farm_productivity_seed`); empty while it is off. Written with the economy (`ECON`).
    #[serde(default)]
    pub farms: crate::econ::farms::FarmsState,
    /// How many Januaries in a row each country's drive to rearm has been high or low
    /// (`war::mobilise`, switch `law_by_years`); empty while it is off. Written with the politics
    /// (`POLITY`).
    #[serde(default)]
    pub drive_years: crate::war::mobilise::DriveYears,
    /// The levels waiting for the equipment of a new method (`econ::switching`, switch
    /// `switch_by_level`); empty while it is off. Written with the economy (`ECON`).
    #[serde(default)]
    pub switching: crate::econ::switching::SwitchingState,
    /// Who lost a job or an income from the land, by region (`econ::livelihood`, switch
    /// `lost_living` or `laid_off_wait`); empty while both are off. Written with the economy (`ECON`).
    #[serde(default)]
    pub livelihood: crate::econ::livelihood::LivelihoodState,
    /// The share market of each country (`econ::shares`, switch `share_market`); empty while it
    /// is off. Written with the confidence.
    #[serde(default)]
    pub shares: crate::econ::shares::SharesState,
    /// The mood of the share market and its chart (`econ::mood`, switch `market_mood`); empty
    /// while it is off. Written with the confidence; the hash leaves the chart out.
    #[serde(default)]
    pub mood: crate::econ::mood::MoodState,
    /// The fractions of a birth and of a death each region's last month left
    /// (`crate::remainders`, switch `carry_vital_rest`); empty while it is off. Written with the
    /// demography.
    #[serde(default)]
    pub remainders: crate::remainders::Remainders,
    /// What the claims that ended leave in the hostility, month by month (`crate::claim_memory`,
    /// switch `claim_fades`); empty while it is off. Written with the war.
    #[serde(default)]
    pub claim_memory: crate::claim_memory::ClaimMemory,
    /// The tension the agendas make between two countries, month by month (`crate::agenda_tension`,
    /// switch `agenda_tension`); empty while it is off. Written with the war.
    #[serde(default)]
    pub agenda_tension: crate::agenda_tension::AgendaTension,
    /// What pays for the AI's rearmament in peace beyond the other purchases (`crate::war::rearm`,
    /// switch `peace_budget_gap`); empty while it is off. Written with the economy.
    #[serde(default)]
    pub rearmament: crate::war::rearm::Rearmament,
    /// What the land pays in each country, followed over a year (`econ::farm_pay`, switch
    /// `farm_wage_picks_method`); empty while it is off. Written with the economy (`ECON`).
    #[serde(default)]
    pub farm_pay: crate::econ::farm_pay::FarmPay,
    /// The training each army reaches and holds (`crate::war::training`, switch `training_by_class`);
    /// empty while it is off. Written with the war.
    #[serde(default)]
    pub training: crate::war::training::Standards,
    /// The rivalry between two great powers, year by year (`crate::rivalry`, switch `power_rivalry`);
    /// empty while it is off. Written with the war.
    #[serde(default)]
    pub rivalry: crate::rivalry::Rivalry,
    /// The custom of small families in each region, in `demography::CUSTOM_WHOLE`ths (switch
    /// `fertility_custom`); empty while it is off.
    #[serde(default)]
    pub family_custom: Vec<i32>,
    /// The land of a farm level in each state (`econ::farm_land`, switch `farm_by_land`); empty
    /// while it is off. Written with the economy (`ECON`).
    #[serde(default)]
    pub farm_land: crate::econ::farm_land::FarmLand,
    /// The monuments begun in the game (`crate::monuments`, switch `monuments`); empty while it is
    /// off. Written with the economy (`ECON`).
    #[serde(default)]
    pub monuments: crate::monuments::MonumentsState,
    /// How many farms of each country may still take up the tractor (`econ::tractor`, switch
    /// `tractor_pace_by_gain`); empty while it is off. Written with the economy (`ECON`).
    #[serde(default)]
    pub tractors: crate::econ::tractor::Tractors,
    /// What the folders of the player's government remember (`crate::delegation`, switch
    /// `folder_delegation`); empty while it is off or nobody plays. Written with the economy
    /// (`ECON`).
    #[serde(default)]
    pub delegation: crate::delegation::Delegation,
    /// What the life of 1925 still adds to (takes from, if negative) the health of each region, in
    /// `demography::LIFE_WHOLE`ths (switch `life_start_1925`); empty while it is off.
    #[serde(default)]
    pub life_start: Vec<i32>,
    /// The productivity of industry and of services in each state (`econ::sectors`, switch
    /// `trades_by_census`); empty while it is off. Written with the economy (`ECON`).
    #[serde(default)]
    pub sectors: crate::econ::sectors::Sectors,
    /// The level of mobilization of each country at war or mobilized (`war::levels`, switch
    /// `mobilization_levels`); empty while it is off.
    #[serde(default)]
    pub mobilization: crate::war::levels::LevelState,
    /// What is kept only to be shown (`crate::records`): no rule reads it and the hash leaves it
    /// out.
    #[serde(default)]
    pub records: crate::records::Records,
}

impl HashState for GameWorld {
    fn hash_state(&self, h: &mut StateHasher) {
        h.section("scenario");
        h.write_str(&self.scenario);
        h.section("player");
        self.player.hash_state(h);
        h.section("countries");
        self.countries.hash_state(h);
        h.section("census");
        self.census.hash_state(h);
        h.section("economy");
        self.econ.hash_state(h);
        h.section("research");
        self.research.hash_state(h);
        // Old worlds without politics keep their hash.
        if !self.politics.is_empty() {
            h.section("politics");
            self.politics.hash_state(h);
        }
        // Worlds without an economy keep their hash.
        if !self.demography.is_empty() {
            h.section("demography");
            self.demography.hash_state(h);
        }
        // Worlds where no border operation ever ran keep their hash.
        if !self.borders.is_empty() {
            h.section("borders");
            self.borders.hash_state(h);
        }
        // Worlds where no foreign capital ever moved keep their hash.
        if !self.foreign.is_empty() {
            h.section("foreign");
            self.foreign.hash_state(h);
        }
        // Worlds where nobody holds influence keep their hash.
        if !self.influence.is_empty() {
            h.section("influence");
            self.influence.hash_state(h);
        }
        // Worlds without treaty data keep their hash.
        if !self.treaties.is_empty() {
            h.section("treaties");
            self.treaties.hash_state(h);
        }
        // Worlds without forces keep their hash.
        if !self.war.is_empty() {
            h.section("war");
            self.war.hash_state(h);
        }
        // Worlds without schooling keep their hash.
        if !self.education.is_empty() {
            h.section("education");
            self.education.hash_state(h);
        }
        // Worlds without colonial units keep their hash.
        if !self.independence.is_empty() {
            h.section("independence");
            self.independence.hash_state(h);
        }
        // Worlds where every country follows the budget's rule keep their hash.
        if !self.levers.is_empty() {
            h.section("levers");
            self.levers.hash_state(h);
        }
        // Worlds where every country keeps the historical tariff keep their hash.
        if !self.tariffs.is_empty() {
            h.section("tariffs");
            self.tariffs.hash_state(h);
        }
        // `payments` is a record of what moved, out of the hash while no rule reads it. With
        // settlement on, the reserves are state, and so is the week of the balance the next
        // settlement reads.
        if !self.reserves.is_empty() {
            h.section("reserves");
            self.reserves.hash_state(h);
            h.write_u64(self.payments.markets.len() as u64);
            for p in &self.payments.markets {
                p.week.hash_state(h);
            }
        }
        // Worlds where the gold standard never ran keep their hash.
        if !self.gold.is_empty() {
            h.section("gold");
            self.gold.hash_state(h);
        }
        // Worlds where private capital never moved keep their hash.
        if !self.capital.is_empty() {
            h.section("capital");
            self.capital.hash_state(h);
        }
        // Worlds without the media keep their hash.
        if !self.media.is_empty() {
            h.section("media");
            self.media.hash_state(h);
        }
        // Worlds that never kept a stock keep their hash.
        if !self.stocks.is_empty() {
            h.section("stocks");
            self.stocks.hash_state(h);
        }
        // Worlds where the market chooses every method keep their hash.
        if !self.industry.is_empty() {
            h.section("industry");
            self.industry.hash_state(h);
        }
        // Worlds without the peace dividend keep their hash.
        if !self.dividend.is_empty() {
            h.section("dividend");
            for r in &self.dividend {
                r.hash_state(h);
            }
        }
        // Worlds without private debt keep their hash.
        if !self.private_debt.is_empty() {
            h.section("private_debt");
            self.private_debt.hash_state(h);
        }
        // Worlds without the confidence keep their hash.
        if !self.confidence.is_empty() {
            h.section("confidence");
            self.confidence.hash_state(h);
        }
        // Worlds without self-rule granted by bond keep their hash.
        if !self.self_rule_grants.is_empty() {
            h.section("self_rule_grants");
            h.write_len(self.self_rule_grants.len());
            for (o, k) in &self.self_rule_grants {
                h.write_u16(*o);
                h.write_u8(k.clone() as u8);
            }
        }
        // Worlds without historical entries keep their hash.
        if !self.history_entries.is_empty() {
            h.section("history_entries");
            self.history_entries.hash_state(h);
        }
        // Worlds that do not split the goods that do not travel keep their hash.
        if !self.split_goods.is_empty() {
            h.section("split_goods");
            self.split_goods.hash_state(h);
        }
        // Worlds without the historical pressure keep their hash.
        if !self.history_pressure.is_empty() {
            h.section("history_pressure");
            self.history_pressure.hash_state(h);
        }
        // Worlds without the casus belli keep their hash.
        if !self.casus_belli.is_empty() {
            h.section("casus_belli");
            self.casus_belli.hash_state(h);
        }
        // Worlds without characters keep their hash.
        if !self.characters.is_empty() {
            h.section("characters");
            self.characters.hash_state(h);
        }
        // Worlds where no country demobilizes in installments keep their hash.
        if !self.war_demob.is_empty() {
            h.section("war_demob");
            self.war_demob.hash_state(h);
        }
        // Worlds that do not record the soldiers' trades keep their hash.
        if !self.called.is_empty() {
            h.section("called");
            self.called.hash_state(h);
        }
        // Worlds without the farms' own productivity keep their hash.
        if !self.farms.is_empty() {
            h.section("farms");
            self.farms.hash_state(h);
        }
        // Worlds whose laws do not wait for the years keep their hash.
        if !self.drive_years.is_empty() {
            h.section("drive_years");
            self.drive_years.hash_state(h);
        }
        // Worlds with no switch under way keep their hash.
        if !self.switching.is_empty() {
            h.section("switching");
            self.switching.hash_state(h);
        }
        // Worlds that do not count who lost a living keep their hash.
        if !self.livelihood.is_empty() {
            h.section("livelihood");
            self.livelihood.hash_state(h);
        }
        // Worlds without the share market keep their hash.
        if !self.shares.is_empty() {
            h.section("shares");
            self.shares.hash_state(h);
        }
        // Worlds without the mood keep their hash.
        if !self.mood.is_empty() {
            h.section("mood");
            self.mood.hash_state(h);
        }
        // Worlds that drop what the roundings leave out keep their hash.
        if !self.remainders.is_empty() {
            h.section("remainders");
            self.remainders.hash_state(h);
        }
        // Worlds that keep none keep their hash.
        if !self.claim_memory.is_empty() {
            h.section("claim_memory");
            self.claim_memory.hash_state(h);
        }
        // Worlds that keep none keep their hash.
        if !self.agenda_tension.is_empty() {
            h.section("agenda_tension");
            self.agenda_tension.hash_state(h);
        }
        // Worlds that keep none keep their hash.
        if !self.rearmament.is_empty() {
            h.section("rearmament");
            self.rearmament.hash_state(h);
        }
        // Worlds whose farms read the country's average pay keep their hash.
        if !self.farm_pay.is_empty() {
            h.section("farm_pay");
            self.farm_pay.hash_state(h);
        }
        // Worlds that keep none keep their hash.
        if !self.training.is_empty() {
            h.section("training");
            self.training.hash_state(h);
        }
        // Worlds that keep none keep their hash.
        if !self.rivalry.is_empty() {
            h.section("rivalry");
            self.rivalry.hash_state(h);
        }
        // Worlds without the custom of small families keep their hash.
        if !self.family_custom.is_empty() {
            h.section("family_custom");
            self.family_custom.hash_state(h);
        }
        // Worlds whose farm levels hold the catalogue's land keep their hash.
        if !self.farm_land.is_empty() {
            h.section("farm_land");
            self.farm_land.hash_state(h);
        }
        // Worlds where no monument was begun keep their hash.
        if !self.monuments.is_empty() {
            h.section("monuments");
            self.monuments.hash_state(h);
        }
        // Worlds without a pace for the tractor keep their hash.
        if !self.tractors.is_empty() {
            h.section("tractors");
            self.tractors.hash_state(h);
        }
        // Worlds without a folder delegated keep their hash.
        if !self.delegation.is_empty() {
            h.section("delegation");
            self.delegation.hash_state(h);
        }
        // Worlds that start at the life of the rule keep their hash.
        if !self.life_start.is_empty() {
            h.section("life_start");
            self.life_start.hash_state(h);
        }
        // Worlds whose industry and services share one productivity keep their hash.
        if !self.sectors.is_empty() {
            h.section("sectors");
            self.sectors.hash_state(h);
        }
        // Worlds without the levels of mobilization keep their hash.
        if !self.mobilization.is_empty() {
            h.section("mobilization");
            self.mobilization.hash_state(h);
        }
        // Worlds where nobody touched the caps by type keep their hash.
        if !self.arms.is_empty() {
            h.section("arms");
            self.arms.hash_state(h);
        }
        // Worlds without the support by community keep their hash.
        if !self.community_support.is_empty() {
            h.section("community_support");
            self.community_support.hash_state(h);
        }
        // Worlds where nothing converted keep their hash.
        if !self.war_economy.is_empty() {
            h.section("war_economy");
            self.war_economy.hash_state(h);
        }
        // Worlds without a grievance keep their hash.
        if !self.grievance.is_empty() {
            h.section("grievance");
            self.grievance.hash_state(h);
        }
        // Worlds without a breach abroad keep their hash.
        if !self.arms_abroad.is_empty() {
            h.section("arms_abroad");
            self.arms_abroad.hash_state(h);
        }
        // Worlds where the army orders no transport keep their hash.
        if !self.army_transport.is_empty() {
            h.section("army_transport");
            self.army_transport.hash_state(h);
        }
        // Worlds without the AI's currency rule keep their hash.
        if !self.ai_currency.is_empty() {
            h.section("ai_currency");
            self.ai_currency.hash_state(h);
        }
        // Worlds without a memory of war keep their hash.
        if !self.war_memory.is_empty() {
            h.section("war_memory");
            self.war_memory.hash_state(h);
        }
        // Worlds without the resistance as a movement keep their hash.
        if !self.occupation_resistance.is_empty() {
            h.section("occupation_resistance");
            self.occupation_resistance.hash_state(h);
        }
        // Worlds where no government set a war lever keep their hash.
        if !self.war_levers.is_empty() {
            h.section("war_levers");
            self.war_levers.hash_state(h);
        }
        // Worlds without the forces' ages or a warhead cap keep their hash.
        if !self.force_ages.is_empty() {
            h.section("force_ages");
            self.force_ages.hash_state(h);
        }
        if !self.warhead_caps.is_empty() {
            h.section("warhead_caps");
            h.write_len(self.warhead_caps.len());
            for (c, n) in &self.warhead_caps {
                h.write_u16(*c);
                h.write_u32(*n);
            }
        }
    }
}

impl GameWorld {
    pub fn from_scenario<'a>(
        scenario: &str,
        countries: impl IntoIterator<Item = &'a CountryDef>,
    ) -> Self {
        Self {
            scenario: scenario.to_owned(),
            player: None,
            countries: Table::from_vec(countries.into_iter().map(CountryState::from_def).collect()),
            census: Vec::new(),
            econ: crate::econ::Economy::default(),
            research: crate::research::ResearchState::default(),
            politics: crate::polity::PoliticsState::default(),
            borders: crate::borders::BordersState::default(),
            foreign: Default::default(),
            influence: Default::default(),
            education: Default::default(),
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
            war_levers: Default::default(),
            force_ages: Default::default(),
            warhead_caps: Default::default(),
            confidence_series: Default::default(),
            private_debt: Default::default(),
            confidence: Default::default(),
            self_rule_grants: Default::default(),
            history_entries: Default::default(),
            split_goods: Default::default(),
            history_pressure: Default::default(),
            casus_belli: Default::default(),
            characters: Default::default(),
            war_demob: Default::default(),
            called: Default::default(),
            farms: Default::default(),
            drive_years: Default::default(),
            switching: Default::default(),
            livelihood: Default::default(),
            shares: Default::default(),
            mood: Default::default(),
            remainders: Default::default(),
            claim_memory: Default::default(),
            agenda_tension: Default::default(),
            rearmament: Default::default(),
            farm_pay: Default::default(),
            training: Default::default(),
            rivalry: Default::default(),
            family_custom: Default::default(),
            farm_land: Default::default(),
            monuments: Default::default(),
            tractors: Default::default(),
            delegation: Default::default(),
            life_start: Default::default(),
            sectors: Default::default(),
            mobilization: Default::default(),
            records: Default::default(),
            demography: crate::demography::DemographyState::default(),
            treaties: Default::default(),
            war: crate::war::WarState::default(),
        }
    }

    pub fn country_by_tag(&self, tag: &str) -> Option<Id<Country>> {
        self.countries
            .iter()
            .find(|(_, c)| c.tag == tag)
            .map(|(id, _)| id)
    }

    pub fn player_tag(&self) -> Option<&str> {
        self.player
            .and_then(|id| self.countries.get(id))
            .map(|c| c.tag.as_str())
    }
}

/// What players (and later the AI) can do. Phase 0: choose the country.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameCommand {
    /// Takes control of a country; an unknown tag is a no-op.
    ChoosePlayer { tag: String },
    /// Calls up the country's reserve (`on`) or sends it home; the forces system carries it out
    /// over the weeks of `reserve.call_up_weeks`.
    Mobilize { tag: String, on: bool },
    /// Orders `elements` of unit type `unit` (key in `units.ron`; thousands of men on land, ships
    /// at sea, aircraft in the air), in the colonies or at home. The forces system pays it from
    /// the military budget right after the needs (`war::ForceOrder`). Unknown tags, zero
    /// elements and countries without forces are no-ops.
    OrderForces {
        tag: String,
        unit: String,
        elements: u32,
        colonial: bool,
    },
    /// Cancels the country's order at `index` of its queue: what it built goes to the depot,
    /// the men it raised stay.
    CancelOrder { tag: String, index: u32 },
    /// Sets the posture of the country's front against `enemy`: attack (`true`) or hold. The
    /// AI's postures are worked out each week (G5); the player's default is to hold.
    SetPosture {
        tag: String,
        enemy: String,
        attack: bool,
    },
    /// Disbands `elements` whole elements of the country's formation at `formation` (its index in
    /// `CountryWar::formations`, as the forces tab lists them): ships and aircraft leave service,
    /// land elements go home. Their equipment goes to the depot; the men of a raised land
    /// formation (an order's) join the reserve. The peace army's land formations come back to
    /// the size in peace the next January. Called-up reservists are sent home by `Mobilize`.
    DisbandForces {
        tag: String,
        formation: u32,
        elements: u32,
    },
    /// Demands of `target` the clauses of `demand` (`side_a` must be `tag`, `side_b` the target),
    /// to be answered within `weeks` (the rules' deadline when `None`). A demand without a
    /// cause is allowed and recorded (W1). No-op without forces, between countries at war, or
    /// when a crisis between them is open.
    Demand {
        tag: String,
        target: String,
        demand: crate::treaty::Proposal,
        weeks: Option<u16>,
    },
    /// The target of crisis `crisis` accepts (carried out as a treaty) or refuses.
    AnswerCrisis {
        tag: String,
        crisis: u32,
        accept: bool,
    },
    /// The side that demanded, refused, declares war (`true`) or backs down (`false`).
    Declare { tag: String, crisis: u32, war: bool },
    /// The player, called to war `war` by an agreement in force (W4), honours the call and goes
    /// to war (`true`) or does not, a breach of the clause unless it stands suspended.
    AnswerCall { tag: String, war: u32, honour: bool },
    /// Points the country's research at a technology (index in the tree), or back to choosing
    /// by itself with `None`. Unknown tags and indices are no-ops.
    SetResearch { tag: String, tech: Option<u16> },
    /// Sets the income tax of each class (lower, middle, upper) in thousandths, capped at
    /// `econ::public::MAX_TAX`; `None` hands the rates back to the historical rule.
    SetTaxRates {
        tag: String,
        rates: Option<[u16; crate::econ::state::TAX_CLASSES]>,
    },
    /// Weights of public investment (infrastructure, education, health, urban housing), each
    /// capped at `econ::public::MAX_PRIORITY`. All zero stops new public works.
    SetPublicPriority {
        tag: String,
        weights: [u8; crate::econ::state::PUBLIC_CATEGORIES],
    },
    /// Opens or restricts moving house inside the country (internal passports).
    SetMigrationLaw {
        tag: String,
        law: crate::econ::migration::MigrationLaw,
    },
    /// Fixes the central bank's rate, in thousandths a year (50 is 5 %), capped at
    /// `econ::money::MAX_RATE`; `None` hands it back to the Taylor rule.
    SetPolicyRate { tag: String, rate: Option<u16> },
    /// Who the central bank answers to: the historical rule, its own rule, or the treasury.
    SetCentralBank {
        tag: String,
        bank: crate::econ::money::CentralBank,
    },
    /// Asks for a law (index in `politics::Politics::laws`) in place of the one in force in its
    /// group. The politics system enacts it on the same day; unknown tags and laws, and colonial
    /// laws for a country without colonies, are no-ops.
    SetLaw { tag: String, law: u16 },
    /// The issuer plays `tag` from now on (any time, any country of the world: the one born of
    /// its own revolt, a subject it set free, an heir). Session state: the world does not change
    /// and the hash neither; the command is in the log so that a save and a replay know who
    /// played what and when. An unknown tag is refused by the session.
    SwitchCountry { tag: String },
    /// A border operation (`borders::op`): run at the end of the day by the `borders` system,
    /// refused there with a reason when it does not apply. Issued by tests, tools and, later,
    /// treaties and peace; a player only frees its own land ([`GameCommand::Liberate`]).
    Borders { op: crate::borders::Operation },
    /// Country `by` frees some of its states as a new country (the catalogue's tag when the
    /// states are its core, `tag` when given, a generic one otherwise), independent or its subject.
    /// Who may issue it for `by` is the session's business: the simulation checks only that the
    /// states are `by`'s and that `by` keeps at least one.
    Liberate {
        by: String,
        states: Vec<String>,
        tag: Option<String>,
        subject: bool,
    },
    /// Starts (`on`) or stops the adult literacy campaign of a country, a budget programme of
    /// `data/economy/literacy_campaign.ron`'s years and cost (`demography::education`). The
    /// screen asks the player to confirm. Unknown tags are no-ops. Last in the list: saved
    /// command logs keep their variants' places.
    LiteracyCampaign { tag: String, on: bool },
    /// The answer of a player metropole to the demand of colonial unit `unit` (the candidate's
    /// tag): self-rule, a dominion, independence by agreement, or a refusal. Acted on the same
    /// day by the `independence` system; an answer to no pending demand is a no-op.
    AnswerDemand {
        unit: String,
        answer: crate::borders::independence::Answer,
    },
    /// Fixes the servants and the clergy per thousand people (`econ::levers`, D1), cut to their
    /// floor and ceiling; `None` hands the payroll back to the rule. Unknown tags are no-ops.
    SetPayroll {
        tag: String,
        per_mille: Option<[u16; 2]>,
    },
    /// Fixes public pay over the private wage, in thousandths (the rule is 700; D2).
    SetPublicPay { tag: String, per_mille: Option<u16> },
    /// Fixes the tariff of `goods` at `per_mille` thousandths, or with `None` hands them back
    /// to the historical rule (owner's decision CT1; the screen sends a whole category at once).
    /// Unknown tags are no-ops.
    SetGoodsTariff {
        tag: String,
        goods: Vec<u16>,
        per_mille: Option<u16>,
    },
    /// Imposes (`on`) or lifts an embargo of `tag` on `target`: trade between the two is closed
    /// both ways while it stands (owner's decision CT6). Unknown tags are no-ops.
    Embargo {
        tag: String,
        target: String,
        on: bool,
    },
    /// Adds `per_mille` thousandths of points to the tariff of every good for `partner`
    /// (negative: a preference), or with `None` drops them (CT2). The agreements in force still
    /// cap the result (`trade::tariff_by`) unless `breach`: then every tariff clause `tag` gives
    /// `partner` in an agreement in force (customs union, preference, cap) is broken
    /// (`TreatyState::record_breach`, a test failed), worth the points on last year's imports
    /// from the partner; the general reputation weighs it and the clause no longer holds the
    /// tariff between them. Unknown tags are no-ops.
    SetPartnerTariff {
        tag: String,
        partner: String,
        per_mille: Option<i16>,
        breach: bool,
    },
    /// Fixes the weeks of revenue the treasury keeps and what its surplus is for (D4).
    SetTreasury {
        tag: String,
        reserve_weeks: Option<u16>,
        surplus: Option<crate::econ::levers::SurplusUse>,
    },
    /// Fixes the year's deficit for purchases, in thousandths of GDP (D5).
    SetDeficitCap {
        tag: String,
        per_mille_gdp: Option<u16>,
    },
    /// Fixes the state's purchases (D3): `goods`, the goods budget over the rule's, per mille;
    /// `military`, the military share of it, per mille. Each `None` hands its part back to the
    /// rule. The forces read the ceiling (`econ::public::military_room`).
    SetStatePurchases {
        tag: String,
        goods: Option<u16>,
        military: Option<u16>,
    },
    /// Fixes where the treasury issues its new bonds (D9): the shares, per mille, sold at home,
    /// abroad in the country's own currency and abroad in dollars (scaled to add up to 1000).
    /// The market still decides who buys: each place buys what it can, a place that does not buy
    /// leaves its share unsold, and lenders abroad take local bonds only up to the share they
    /// accept. `None` hands the issue back to the rule.
    SetIssuance {
        tag: String,
        shares: Option<[u16; 3]>,
    },
    /// Fixes the order of the country's public works (D8): the points of each week go to them in
    /// this order; works not listed follow, in arrival order. `None` hands the order back to
    /// arrival. Private works keep their places (owner's decision O2).
    SetWorksOrder {
        tag: String,
        order: Option<Vec<crate::econ::levers::WorkKey>>,
    },
    /// Asks for a public work of building `kind` in state `region` (D8). The investment system
    /// queues it at the start of the next month if the state may build it there
    /// (`econ::public::buildable_in`), at the rule's cost; otherwise it is dropped.
    AddWork { tag: String, region: u32, kind: u16 },
    /// Takes a public work out of the queue (D8); the points already paid are lost.
    CancelWork {
        tag: String,
        work: crate::econ::levers::WorkKey,
    },
    /// Puts a proposal on the negotiation table (`treaty_table`): `tag` is side A, `to` side B.
    /// Refused silently when an identical one was refused in the last six months.
    ProposeTreaty {
        tag: String,
        to: String,
        proposal: crate::treaty::Proposal,
    },
    /// `tag` answers proposal `id` addressed to it.
    AnswerProposal {
        tag: String,
        id: u32,
        answer: crate::treaty_table::ProposalAnswer,
    },
    /// `tag` denounces agreement `agreement`: by its notice, or now as a breach.
    Denounce { tag: String, agreement: u32 },
    /// `tag` fixes the composition of its army: land men on wheels and on tracks, per mille
    /// (each at most 1,000, together at most 1,000); `None` returns to the historical rule. The
    /// infantry converts toward it a class of equipment a year (`docs/war.pt-BR.md`,
    /// "Composição das forças").
    SetComposition {
        tag: String,
        composition: Option<[u16; 2]>,
    },
    /// `tag`, the metropole of colonial war `war`, orders `men` to the colony, landed by its ports
    /// a week's capacity at a time and never past the cap; `None` returns to the AI's rule (the
    /// cover of O3). `docs/war.pt-BR.md`, "Guerra colonial".
    SetExpedition {
        tag: String,
        war: u32,
        men: Option<u64>,
    },
    /// `tag` sets its nuclear programme at `share` per mille of its GDP a year (N1), or ends it
    /// with `None` (or 0). The forces cap it at the programme rule's `max_share`
    /// (`docs/war.pt-BR.md`, "Arma nuclear na escada de crise").
    NuclearProgramme { tag: String, share: Option<u16> },
    /// `tag` tests a nuclear weapon (N3): its arsenal is known to all from then on. Checked the
    /// next week against the warheads it holds; without one, nothing happens.
    NuclearTest { tag: String },
    /// `tag` launches `warheads` on `target`, a country it is at war with (step 4; N5–N7):
    /// counterforce or countervalue. Carried out the next week by the forces, with what its
    /// launchers can carry.
    NuclearUse {
        tag: String,
        target: String,
        mode: crate::war::nuclear_use::Mode,
        warheads: u32,
    },
    /// The gold standard (PO6, `econ::gold`): adhere at the prewar parity or the day's exchange
    /// rate, float, or hold the day's rate behind exchange control; `None` hands the regime back
    /// to the rule (the AI's return). Carried out at the next economy week; a no-op while the
    /// rule is off, or for `Prewar` without a prewar parity in the data. Sim side only: the
    /// screen comes with slice 5.
    SetGoldStandard {
        tag: String,
        choice: Option<crate::econ::gold::GoldChoice>,
    },
    /// On gold, how the country meets a cover below the floor (PO6): by the rule (leaves),
    /// defending (holds with the rate until the reserves run out) or devaluing (moves the
    /// parity). A no-op while the rule is off.
    SetGoldPosture {
        tag: String,
        posture: crate::econ::gold::Posture,
    },
    /// Capital controls (PO5, `econ::capital`): with them on, the country neither lends abroad
    /// nor borrows from abroad, its claims both ways are frozen, income is still paid, and its
    /// premium rises. The choice holds over the rule (controls while holding a parity behind
    /// exchange control). A no-op while the rule is off. Sim side only: the screen comes with
    /// slice 5.
    SetCapitalControls { tag: String, on: bool },
    /// Lengthens or shortens the country's military service (`war::reserve`, switch
    /// `reserve_cohorts`): months, within the rule's bounds. The army in peace follows from the
    /// next January, and the class that leaves for the reserve with it. A no-op while the rule
    /// is off.
    SetServiceMonths { tag: String, months: u16 },
    /// Gives (`on`) or withdraws the order of scorched earth of `tag` against `enemy`
    /// (`war::scorch`, switch `scorched_earth`): what falls to the enemy's side burns. From the
    /// Agendas, in two steps, with a restore point. Unknown tags are no-ops.
    SetScorchedEarth {
        tag: String,
        enemy: String,
        on: bool,
    },
    /// A public work the session checked as the player asked for it (`AddWork` with the rules at
    /// hand, `econ::monthly::accept_one`): it joins the country's queue as it is issued. The
    /// screens issue `AddWork`; the session logs this in its place.
    QueueWork {
        tag: String,
        work: crate::econ::state::Project,
    },

    /// Fixes the method every plant of building `kind` in the country runs (`econ::industry`,
    /// owner's decisions M1 and M2), or with `None` hands it back to the market. Refused under
    /// the `laissez_faire` ownership law; handing back is always allowed.
    SetMethod {
        tag: String,
        kind: u16,
        method: Option<u8>,
    },
    /// Draws a front of the player's (switch `fronts`, FR1): `front` replaces that front's
    /// states, `None` makes a new one against `enemy`. A state leaves the front it was in; a state
    /// taken out of every front stands empty (FR8).
    DrawFront {
        tag: String,
        front: Option<u32>,
        enemy: String,
        states: Vec<u16>,
    },
    /// Deletes a front: its stretch of the line stands empty and its divisions are sent nowhere.
    DeleteFront { tag: String, front: u32 },
    /// Sends divisions to a front, to the reserve or nowhere (FR2); they spend weeks in transit
    /// by the distance by rail (FR10).
    SendDivisions {
        tag: String,
        divisions: Vec<u32>,
        to: crate::war::fronts::Place,
    },
    /// Sets the enemy state a front aims at (FR3), or none.
    SetFrontObjective {
        tag: String,
        front: u32,
        state: Option<u16>,
    },
    /// Sets the posture of a front: attack (`true`) or hold.
    SetFrontPosture {
        tag: String,
        front: u32,
        attack: bool,
    },
    /// Closes `levels` of the state's levels of building `kind` in state `region`
    /// (`econ::industry`, owner's decision E2): the plant loses them and the treasury their
    /// profit or loss. The private levels stay.
    CloseStateLevels {
        tag: String,
        region: u32,
        kind: u16,
        levels: u16,
    },
    /// `QueueWork` for a factory of the state's own (`econ::industry`, `state_industry` on): the
    /// work joins the queue and its order is opened, so that the level is the state's when it
    /// is done. The screens issue `AddWork`.
    QueueStateWork {
        tag: String,
        work: crate::econ::state::Project,
    },
    /// `SendDivisions` as the session logs it with the rules at hand: each division with the
    /// weeks of its transit worked out at the click (FR10), so the order holds whole at once and
    /// the screens read the weeks from the world. The screens issue `SendDivisions`.
    SendDivisionsTimed {
        tag: String,
        /// (division, weeks of transit, counted as the weekly step counts them).
        divisions: Vec<(u32, u16)>,
        to: crate::war::fronts::Place,
    },
    /// GC7: the country `tag` resettles the rural people of `region`, a state of a colonial
    /// war's unit it owns and holds, into guarded villages (`war::resettle`). A rare decision of
    /// the Agendas; carried out by the colonial war's weekly step, with `Switches::resettlement`.
    Resettle { tag: String, region: u32 },
    /// MD4: the country `tag` fixes its paid propaganda, in millionths of GDP a year, or puts it
    /// back on the historical rule (`None`: nothing beyond the laws). Spent out of the state's
    /// civilian goods (`media::buy_propaganda`); kept and without effect unless
    /// `Switches::media` and `Switches::media_effects` are on.
    SetPropaganda {
        tag: String,
        per_million_gdp: Option<u16>,
    },
    /// AL3: the country `tag` goes past the treaty caps of `category` (a category by type): the
    /// second step of the confirmation an order above the cap asks for, as a rare decision with
    /// a restore point. Without it the player's orders stay within the cap (`war::arms`).
    AllowArmsBreach {
        tag: String,
        category: crate::treaty::ArmsCategory,
    },
    /// AL6: the country `tag` denounces the caps by type it gives in agreement `agreement`: they
    /// fall at once, a breach of each clause (`war::arms::denounce`). A rare decision of the
    /// Agendas, in two steps with a restore point.
    DenounceArms { tag: String, agreement: u32 },
    /// Task force `force` of `tag`'s navy (MF1; switch `fleet_missions`): its share of each type
    /// of ship, per mille (unit type key), and its mission (`war::sea::FleetOrder`). An empty
    /// share takes it off; the ships no task force takes follow the natural rule.
    SetFleetMission {
        tag: String,
        force: u16,
        share: Vec<(String, u16)>,
        mission: crate::war::sea::FleetOrder,
    },
    /// AL5: the country `tag` goes past the treaty caps of `category` in secret (`war::arms`,
    /// `Switches::arms_secret`): the third choice of the confirmation an order above the cap asks
    /// for. The breach leaves evidence; found, it costs the months it was hidden.
    ConcealArmsBreach {
        tag: String,
        category: crate::treaty::ArmsCategory,
    },
    /// The metropole grants the citizen's status to community `community` (by id) of colonial
    /// unit `unit` (CM3, `docs/borders.pt-BR.md` section 12): the community loses its cause and
    /// gains a loyal organization (CM4). Acted on the next January 2nd by the `independence`
    /// system, with `community_support` on; otherwise it waits.
    GrantStatus { unit: String, community: u16 },
    /// EG1: the country `tag` fixes the share of the civilian sources' levels its war economy
    /// converts, per mille, at war or not, or puts it back on the historical rule (`None`). The
    /// way back follows the rule (`war::conversion`); kept and without effect unless
    /// `Switches::war_economy` is on.
    SetWarEconomy { tag: String, share: Option<u16> },
    /// AL10: the country `tag` keeps its secret breaches on the territory of `host`, which gives
    /// it a military cooperation clause (`Switches::arms_abroad`), or (`None`) brings them home.
    /// A host without the clause in force is refused; kept and without effect with the switch
    /// off.
    ArmsAbroad { tag: String, host: Option<String> },
    /// IU1: `tag` fixes the share of each state's transport its army may take for the routes to
    /// its fronts, per mille (at most 1,000); `None` returns to the rule's `requisition`
    /// (`docs/war.pt-BR.md`, "Suprimento: o que chega à frente").
    SetRequisition { tag: String, share: Option<u16> },
    /// FN5: `tag` stops its warhead order at `cap` warheads held (`None`: no cap). Read with the
    /// switch `warhead_cap`; the programme's money for the stock is then not spent.
    WarheadCap { tag: String, cap: Option<u32> },
    /// IU2: `tag`'s government orders ships and aircraft each January by the threat ratio, as a
    /// country without a player does (FN17, `war::ai_orders::AiOrderRule::share_of`), or stops
    /// (`docs/war.pt-BR.md`, "Encomendar pela ameaça"). Kept and without effect with the switch
    /// `threat_orders` off.
    SetThreatOrders { tag: String, on: bool },
    /// FN6: `tag`'s government fixes the share of its military budget that goes to the staff
    /// school, per mille, or returns it to the rule (`None`; `docs/war.pt-BR.md`, "Escola de
    /// estado-maior"). Kept and without effect with the switch `officer_school` off.
    SetOfficerSchool { tag: String, share: Option<u16> },
    /// The country `tag` builds the monument `monument` (key of `data/history/monuments.ron`) in
    /// its state (`crate::monuments`): a rare decision of the Agendas. The session checks it and
    /// logs `QueueMonument`; nothing without `Switches::monuments`.
    BuildMonument { tag: String, monument: String },
    /// `BuildMonument` as the session logs it, checked at the click and with the work that joins
    /// the queue. The screens issue `BuildMonument`.
    QueueMonument {
        tag: String,
        monument: String,
        work: crate::econ::state::Project,
    },
    /// The country `tag` hands a lever it took back to its folder (`delegation::Lever`): the value
    /// it had chosen is dropped and the folder's rule decides again from the next week.
    ReturnLever {
        tag: String,
        lever: crate::delegation::Lever,
    },
    /// The country `tag` takes a lever from its folder at the value it has; for the levers whose
    /// values do not tell whose they are (`delegation::Delegation::taken`).
    TakeLever {
        tag: String,
        lever: crate::delegation::Lever,
    },
    /// The country `tag` refuses a rare act its folder proposed (`delegation::Offer`). It signs
    /// one with the command of the act itself.
    RefuseOffer {
        tag: String,
        act: crate::delegation::RareAct,
    },
    /// The folders look at the player's country before its first order (`delegation::open`). The
    /// session logs it ahead of that order, with `Switches::folder_delegation` on; no screen does.
    OpenFolders,
    /// The folders look at a country nobody played until now, with every lever delegated
    /// (`delegation::open_delegated`). The session logs it right after the `ChoosePlayer` or
    /// `SwitchCountry` that gave the campaign its first player, with `Switches::folder_delegation`
    /// on, and refuses it otherwise; no screen does.
    OpenFoldersDelegated,
    /// The country `tag` mobilizes at `level` (`war::levels`): 0, the army in service, to 3, the
    /// whole reserve. The forces system calls the men up or sends them home over the weeks that
    /// follow. With `Switches::mobilization_levels` off, any level above 0 is `Mobilize`.
    SetMobilization { tag: String, level: u8 },
}

/// Changes the levers of the country `tag` (`econ::levers`); unknown tags are no-ops.
/// `by` breaks every tariff clause it gives `partner` in the agreements in force (CT2): worth the
/// points on last year's imports from the partner, a test failed.
fn break_tariff_clauses(
    world: &mut GameWorld,
    date: Date,
    (by, bi): (&str, usize),
    (partner, pi): (&str, usize),
    per_mille: Option<i16>,
) {
    use crate::treaty::ClauseKind;
    let t = &world.econ.trade;
    let n = usize::from(t.n);
    let bought = t
        .last_year
        .get(pi * n + bi)
        .copied()
        .unwrap_or(laplace_schelling::Fixed::ZERO);
    let value =
        bought * laplace_schelling::Fixed::from_ratio(i64::from(per_mille.unwrap_or(0)), 1000);
    let clauses: Vec<(u32, usize)> = world
        .treaties
        .agreements
        .iter()
        .flat_map(|a| {
            a.kept.iter().enumerate().filter_map(move |(i, c)| {
                let tariff = matches!(
                    c.kind,
                    ClauseKind::CustomsUnion
                        | ClauseKind::TariffPreference { .. }
                        | ClauseKind::TariffCap { rate: Some(_) }
                );
                (tariff && a.side(&c.giver).contains(&by) && a.side(&c.receiver).contains(&partner))
                    .then_some((a.id, i))
            })
        })
        .collect();
    for (agreement, clause) in clauses {
        world.treaties.record_breach(
            agreement,
            clause,
            by,
            value,
            date,
            crate::treaty::BreachCause::TestFailed,
        );
    }
}

fn set_levers(world: &mut GameWorld, tag: &str, f: impl FnOnce(&mut crate::econ::levers::Levers)) {
    let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == tag) else {
        return;
    };
    world.levers.set(&mut world.econ.markets, ci, f);
}

/// The player is about to set `lever` of the country `tag`, now at what `of` reads, to `to`: a new
/// value makes it the player's, and none hands it back to its folder. The same value changes
/// nothing: the command may carry it along with another lever's.
fn hand(
    world: &mut GameWorld,
    tag: &str,
    lever: crate::delegation::Lever,
    to: Option<u16>,
    of: impl Fn(&crate::econ::levers::Levers) -> Option<u16>,
) {
    let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == tag) else {
        return;
    };
    if of(&world.levers.of(ci)) == to {
        return;
    }
    if to.is_some() {
        crate::delegation::set_by_hand(world, ci, lever);
    } else {
        crate::delegation::unset_by_hand(world, ci, lever);
    }
}

impl Command<GameWorld> for GameCommand {
    fn apply(&self, ctx: &TickCtx, world: &mut GameWorld) {
        match self {
            GameCommand::ChoosePlayer { tag } => {
                if let Some(id) = world.country_by_tag(tag) {
                    world.player = Some(id);
                    if let Some(ci) = crate::delegation::player(world) {
                        crate::delegation::moved_to(world, ci);
                    }
                }
            }
            GameCommand::SetResearch { tag, tech } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                let r = &world.research;
                let known = r.stage.get(ci).map_or(0, Vec::len);
                if ci < r.focus.len() && tech.is_none_or(|t| usize::from(t) < known) {
                    // A technology chosen is the player's (`delegation`); none, the folder's.
                    let lever = crate::delegation::Lever::ResearchFocus;
                    if tech.is_some() {
                        crate::delegation::set_by_hand(world, ci, lever);
                    } else {
                        crate::delegation::unset_by_hand(world, ci, lever);
                    }
                    world.research.focus[ci] = *tech;
                }
            }
            GameCommand::SetTaxRates { tag, rates } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                let Some(m) = world.econ.markets.get_mut(ci) else {
                    return;
                };
                let b = &mut m.budget;
                match rates {
                    Some(rates) => {
                        b.tax_auto = false;
                        for (r, v) in b.tax_rates.iter_mut().zip(rates) {
                            *r = Fixed::from_raw(i64::from(*v)).min(crate::econ::public::MAX_TAX);
                        }
                        crate::econ::public::cap_taxes(m);
                    }
                    None => {
                        b.tax_auto = true;
                        let base = crate::econ::public::historical_rates(ctx.date.year);
                        for (r, v) in b.tax_rates.iter_mut().zip(base) {
                            *r = (v * b.adjust).min(crate::econ::public::MAX_TAX);
                        }
                        crate::econ::public::cap_taxes(m);
                    }
                }
            }
            GameCommand::SetMigrationLaw { tag, law } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if let Some(m) = world.econ.markets.get_mut(ci) {
                    m.laws.migration = *law;
                }
            }
            GameCommand::SetPolicyRate { tag, rate } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if let Some(m) = world.econ.markets.get_mut(ci) {
                    m.money.rate_command = rate.map(|r| {
                        crate::econ::money::pct(i64::from(r)).min(crate::econ::money::MAX_RATE)
                    });
                }
            }
            GameCommand::SetCentralBank { tag, bank } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if !bank.fixed() {
                    crate::econ::bank::leave_to_rule(world, ci);
                } else if let Some(m) = world.econ.markets.get_mut(ci) {
                    m.money.bank = *bank;
                }
            }
            GameCommand::SetGoldStandard { tag, choice } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if let Some(st) = world.gold.countries.get_mut(ci) {
                    // A devaluation chooses no regime.
                    if *choice != Some(crate::econ::gold::GoldChoice::Devalue) {
                        st.chosen = choice.is_some();
                    }
                    st.pending = *choice;
                }
                crate::delegation::regime_chosen(world, ci);
            }
            GameCommand::SetCapitalControls { tag, on } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if let Some(c) = world.capital.chosen.get_mut(ci) {
                    *c = Some(*on);
                }
            }
            GameCommand::SetGoldPosture { tag, posture } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if let Some(st) = world.gold.countries.get_mut(ci) {
                    st.posture = *posture;
                }
            }
            GameCommand::ReturnLever { tag, lever } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                crate::delegation::give_back(world, ci, *lever);
            }
            GameCommand::TakeLever { tag, lever } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                crate::delegation::take(world, ci, *lever);
            }
            GameCommand::RefuseOffer { tag, act } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                crate::delegation::refuse(world, ci, *act);
            }
            GameCommand::OpenFolders => crate::delegation::open(world),
            GameCommand::OpenFoldersDelegated => crate::delegation::open_delegated(world),
            GameCommand::SetScorchedEarth { tag, enemy, on } => {
                let find = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
                if let (Some(c), Some(e)) = (find(tag), find(enemy))
                    && c != e
                {
                    world.war.scorch.set(c as u16, e as u16, *on);
                }
            }
            GameCommand::SetServiceMonths { tag, months } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                let ci = ci as u16;
                if let Ok(i) = world
                    .war
                    .reserve
                    .countries
                    .binary_search_by_key(&ci, |c| c.country)
                {
                    // The forces system keeps it within the rule's bounds; 0 is not a length.
                    world.war.reserve.countries[i].service_months = (*months).max(1);
                    crate::delegation::set_by_hand(
                        world,
                        usize::from(ci),
                        crate::delegation::Lever::ServiceMonths,
                    );
                }
            }
            GameCommand::Mobilize { tag, on } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if let Some(c) = world.war.countries.get_mut(ci) {
                    c.mobilized = *on;
                }
                // With the levels, the whole reserve or none of it.
                if world.mobilization.of(ci as u16).is_some() {
                    let level = if *on { crate::war::levels::TOP } else { 0 };
                    world.mobilization.set(ci as u16, level);
                }
            }
            GameCommand::SetMobilization { tag, level } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if let Some(c) = world.war.countries.get_mut(ci) {
                    let level = (*level).min(crate::war::levels::TOP);
                    c.mobilized = level > 0;
                    world.mobilization.set(ci as u16, level);
                }
            }
            GameCommand::OrderForces {
                tag,
                unit,
                elements,
                colonial,
            } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if *elements == 0 {
                    return;
                }
                if let Some(c) = world.war.countries.get_mut(ci) {
                    c.queue.push(crate::war::ForceOrder {
                        unit: unit.clone(),
                        generation: None,
                        colonial: *colonial,
                        ordered: Fixed::from_int(i64::from(*elements)),
                        delivered: Fixed::ZERO,
                        built: Vec::new(),
                        buying: Vec::new(),
                        stalled: 0,
                    });
                }
            }
            GameCommand::SetExpedition { tag, war, men } => {
                if let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag)
                    && let Some(c) = world
                        .war
                        .colonial
                        .iter_mut()
                        .find(|c| c.war == *war && c.owner as usize == ci && !c.peace)
                {
                    c.wanted = *men;
                }
            }
            GameCommand::WarheadCap { tag, cap } => {
                if let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) {
                    let caps = &mut world.warhead_caps;
                    let ci = ci as u16;
                    match (caps.binary_search_by_key(&ci, |(c, _)| *c), cap) {
                        (Ok(i), Some(n)) => caps[i].1 = *n,
                        (Ok(i), None) => {
                            caps.remove(i);
                        }
                        (Err(i), Some(n)) => caps.insert(i, (ci, *n)),
                        (Err(_), None) => {}
                    }
                }
            }
            GameCommand::NuclearTest { tag } => {
                if world.war.is_empty() {
                    return;
                }
                if let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) {
                    let r = &mut world.war.nuclear.test_requests;
                    if !r.contains(&(ci as u16)) {
                        r.push(ci as u16);
                    }
                }
            }
            GameCommand::NuclearUse {
                tag,
                target,
                mode,
                warheads,
            } => {
                if world.war.is_empty() || *warheads == 0 {
                    return;
                }
                let at = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
                if let (Some(by), Some(on)) = (at(tag), at(target)) {
                    world.war.nuclear.uses.push(crate::war::nuclear_use::Use {
                        by: by as u16,
                        target: on as u16,
                        mode: *mode,
                        warheads: *warheads,
                        answer: false,
                    });
                }
            }
            GameCommand::NuclearProgramme { tag, share } => {
                if world.war.is_empty() {
                    return;
                }
                let ci = world.countries.iter().position(|(_, c)| c.tag == *tag);
                if let Some(ci) = ci {
                    let d = ctx.date;
                    world.war.nuclear.set(
                        ci as u16,
                        share.map(|s| s.min(1000)),
                        (d.year, d.month, d.day),
                    );
                    crate::delegation::programme_set(world, ci);
                }
            }
            GameCommand::SetComposition { tag, composition } => {
                if let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) {
                    world.war.composition.set(ci as u16, *composition);
                }
            }
            GameCommand::SetRequisition { tag, share } => {
                if let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) {
                    world.war_levers.set_requisition(ci as u16, *share);
                }
            }
            GameCommand::SetThreatOrders { tag, on } => {
                let ci = world.countries.iter().position(|(_, c)| c.tag == *tag);
                if let Some(ci) = ci {
                    world.war_levers.set_threat_orders(ci as u16, *on);
                    // With the folders on, the lever is the defence folder's or the player's.
                    let lever = crate::delegation::Lever::ArmsOrders;
                    if *on {
                        crate::delegation::unset_by_hand(world, ci, lever);
                    } else {
                        crate::delegation::set_by_hand(world, ci, lever);
                    }
                }
            }
            GameCommand::SetOfficerSchool { tag, share } => {
                if let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) {
                    world.war_levers.set_officer_school(ci as u16, *share);
                }
            }
            GameCommand::CancelOrder { tag, index } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if let Some(c) = world.war.countries.get_mut(ci)
                    && (*index as usize) < c.queue.len()
                {
                    let o = c.queue.remove(*index as usize);
                    for (g, q) in o.built {
                        crate::war::add_goods(&mut c.depot, g, q);
                    }
                }
            }
            GameCommand::SetPosture { tag, enemy, attack } => {
                let index = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
                if let (Some(me), Some(e)) = (index(tag), index(enemy))
                    && world.war.conflicts.at_war(me as u16, e as u16)
                {
                    world.war.fighting.set_posture(me as u16, e as u16, *attack);
                    // With the fronts drawn (`Switches::fronts`) the order of the war tab holds on
                    // every front against that enemy; `SetFrontPosture` sets one of them after.
                    if let Some(cf) = world.war.fronts.of_mut(me as u16) {
                        for f in cf.fronts.iter_mut().filter(|f| f.enemy == e as u16) {
                            f.attack = *attack;
                        }
                    }
                }
            }
            GameCommand::DrawFront {
                tag,
                front,
                enemy,
                states,
            } => {
                let index = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
                if let (Some(me), Some(e)) = (index(tag), index(enemy)) {
                    // A new front takes the war tab's order against its enemy.
                    let attack = world
                        .war
                        .fighting
                        .posture(me as u16, e as u16)
                        .unwrap_or(false);
                    if let Some(cf) = world.war.fronts.of_mut(me as u16) {
                        let new = front.is_none_or(|id| cf.front(id).is_none());
                        let id = cf.draw(*front, e as u16, states);
                        if new && let Some(f) = cf.fronts.iter_mut().find(|f| f.id == id) {
                            f.attack = attack;
                        }
                    }
                }
            }
            GameCommand::DeleteFront { tag, front } => {
                if let Some(me) = world.countries.iter().position(|(_, c)| c.tag == *tag)
                    && let Some(cf) = world.war.fronts.of_mut(me as u16)
                {
                    cf.delete(*front);
                }
            }
            GameCommand::SendDivisions { tag, divisions, to } => {
                if let Some(me) = world.countries.iter().position(|(_, c)| c.tag == *tag)
                    && let Some(cf) = world.war.fronts.of_mut(me as u16)
                {
                    cf.order(divisions, *to);
                }
            }
            GameCommand::Resettle { tag, region } => {
                crate::war::resettle::order(world, tag, *region);
            }
            GameCommand::SetFleetMission {
                tag,
                force,
                share,
                mission,
            } => {
                crate::war::sea::set_mission(world, tag, *force, share, mission, None);
            }
            GameCommand::AllowArmsBreach { tag, category } => {
                if let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag)
                    && category.by_type()
                {
                    world.arms.allow(ci as u16, *category);
                }
            }
            GameCommand::DenounceArms { tag, agreement } => {
                crate::war::arms::denounce(world, tag, *agreement);
            }
            GameCommand::ArmsAbroad { tag, host } => {
                let index = |t: &str| {
                    world
                        .countries
                        .iter()
                        .position(|(_, c)| c.tag == t)
                        .map(|i| i as u16)
                };
                if let Some(ci) = index(tag) {
                    match host.as_deref().map(index) {
                        None => world.arms_abroad.set(ci, None),
                        Some(Some(h)) if crate::war::arms::cooperates(world, h, ci) => {
                            world.arms_abroad.set(ci, Some(h));
                        }
                        Some(_) => {}
                    }
                }
            }
            GameCommand::ConcealArmsBreach { tag, category } => {
                if let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag)
                    && category.by_type()
                {
                    world.arms.allow(ci as u16, *category);
                    let key = (ci as u16, *category);
                    if let Err(i) = world.arms.secret.binary_search(&key) {
                        world.arms.secret.insert(i, key);
                    }
                }
            }
            GameCommand::SetPropaganda {
                tag,
                per_million_gdp,
            } => {
                if let Some(mi) = world.countries.iter().position(|(_, c)| c.tag == *tag) {
                    world.media.set_propaganda(mi, *per_million_gdp);
                }
            }
            GameCommand::SendDivisionsTimed { tag, divisions, to } => {
                if let Some(me) = world.countries.iter().position(|(_, c)| c.tag == *tag)
                    && let Some(cf) = world.war.fronts.of_mut(me as u16)
                {
                    let ids: Vec<u32> = divisions.iter().map(|d| d.0).collect();
                    cf.order(&ids, *to);
                    for d in &mut cf.divisions {
                        if d.transit == u16::MAX
                            && let Some(&(_, w)) = divisions.iter().find(|x| x.0 == d.id)
                        {
                            d.transit = w;
                            d.from = None;
                        }
                    }
                }
            }
            GameCommand::SetFrontObjective { tag, front, state } => {
                if let Some(me) = world.countries.iter().position(|(_, c)| c.tag == *tag)
                    && let Some(cf) = world.war.fronts.of_mut(me as u16)
                    && let Some(f) = cf.fronts.iter_mut().find(|f| f.id == *front)
                {
                    f.objective = *state;
                }
            }
            GameCommand::SetFrontPosture { tag, front, attack } => {
                if let Some(me) = world.countries.iter().position(|(_, c)| c.tag == *tag)
                    && let Some(cf) = world.war.fronts.of_mut(me as u16)
                    && let Some(f) = cf.fronts.iter_mut().find(|f| f.id == *front)
                {
                    f.attack = *attack;
                }
            }
            GameCommand::DisbandForces {
                tag,
                formation,
                elements,
            } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if let Some(c) = world.war.countries.get_mut(ci) {
                    crate::war::disband(c, *formation as usize, *elements);
                }
            }
            GameCommand::Demand {
                tag,
                target,
                demand,
                weeks,
            } => {
                let index = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
                let (Some(by), Some(to)) = (index(tag), index(target)) else {
                    return;
                };
                if demand.side_a != [tag.clone()] || demand.side_b != [target.clone()] {
                    return;
                }
                crate::war::crisis::open_crisis(
                    world,
                    by as u16,
                    to as u16,
                    demand.clone(),
                    *weeks,
                );
            }
            GameCommand::AnswerCrisis {
                tag,
                crisis,
                accept,
            } => {
                let me = world.countries.iter().position(|(_, c)| c.tag == *tag);
                if let Some(k) = world
                    .war
                    .conflicts
                    .crises
                    .iter_mut()
                    .find(|k| k.id == *crisis && Some(k.target as usize) == me)
                    && k.stage == crate::war::Stage::Waiting
                {
                    k.stage = if *accept {
                        crate::war::Stage::Accepted
                    } else {
                        crate::war::Stage::Refused
                    };
                }
            }
            GameCommand::Declare { tag, crisis, war } => {
                let me = world.countries.iter().position(|(_, c)| c.tag == *tag);
                crate::war::crisis_decide(world, *crisis, me, *war, ctx.date);
            }
            GameCommand::AnswerCall { tag, war, honour } => {
                let me = world.countries.iter().position(|(_, c)| c.tag == *tag);
                if let Some(me) = me {
                    crate::war::third::answer(world, *war, me as u16, *honour, ctx.date);
                }
            }
            GameCommand::SetLaw { tag, law } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if ci < world.politics.laws.len() {
                    world.politics.request(ci as u16, *law);
                    crate::delegation::law_asked(world, ci, *law);
                }
            }
            // The switch moves the control: the new country is the player's (crises, the
            // treaties' table, the front's posture and third parties answer to it), and the
            // country left goes back to the AI's rules from the next week: its postures and its
            // expedition orders are dropped.
            GameCommand::SwitchCountry { tag } => {
                let Some(id) = world.country_by_tag(tag) else {
                    return;
                };
                let index = |id| {
                    world
                        .countries
                        .iter()
                        .position(|(x, _)| x == id)
                        .map(|i| i as u16)
                };
                let left = world.player.filter(|old| *old != id).and_then(index);
                world.player = Some(id);
                if let Some(ci) = crate::delegation::player(world) {
                    crate::delegation::moved_to(world, ci);
                }
                if let Some(old) = left {
                    world.war.fighting.postures.retain(|(c, _, _)| *c != old);
                    for c in world.war.colonial.iter_mut().filter(|c| c.owner == old) {
                        c.wanted = None;
                    }
                }
            }
            GameCommand::SetPayroll { tag, per_mille } => {
                let v = *per_mille;
                set_levers(world, tag, |l| l.payroll = v);
            }
            GameCommand::SetPublicPay { tag, per_mille } => {
                let v = *per_mille;
                set_levers(world, tag, |l| l.public_pay = v);
            }
            GameCommand::SetGoodsTariff {
                tag,
                goods,
                per_mille,
            } => {
                if let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) {
                    let t = world.tariffs.table_mut(ci);
                    for &g in goods {
                        t.set_good(g, *per_mille);
                    }
                }
            }
            GameCommand::Embargo { tag, target, on } => {
                let pos = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
                if let (Some(a), Some(b)) = (pos(tag), pos(target))
                    && a != b
                    && let (Ok(a), Ok(b)) = (u16::try_from(a), u16::try_from(b))
                {
                    world.tariffs.set_embargo(a, b, *on);
                    crate::delegation::embargo_set(world, usize::from(a), b, *on);
                }
            }
            GameCommand::SetPartnerTariff {
                tag,
                partner,
                per_mille,
                breach,
            } => {
                let pos = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
                if let (Some(ci), Some(pi)) = (pos(tag), pos(partner))
                    && ci != pi
                    && let Ok(p) = u16::try_from(pi)
                {
                    crate::delegation::set_by_hand(
                        world,
                        ci,
                        crate::delegation::Lever::PartnerTariffs,
                    );
                    world.tariffs.table_mut(ci).set_partner(p, *per_mille);
                    if *breach && per_mille.is_some_and(|v| v > 0) {
                        break_tariff_clauses(world, ctx.date, (tag, ci), (partner, pi), *per_mille);
                    }
                }
            }
            GameCommand::SetTreasury {
                tag,
                reserve_weeks,
                surplus,
            } => {
                let (w, s) = (*reserve_weeks, *surplus);
                set_levers(world, tag, |l| {
                    l.reserve_weeks = w;
                    l.surplus = s;
                });
            }
            GameCommand::SetDeficitCap { tag, per_mille_gdp } => {
                let v = *per_mille_gdp;
                hand(world, tag, crate::delegation::Lever::DeficitCap, v, |l| {
                    l.deficit_cap
                });
                set_levers(world, tag, |l| l.deficit_cap = v);
            }
            GameCommand::SetStatePurchases {
                tag,
                goods,
                military,
            } => {
                let (g, mil) = (*goods, *military);
                // Of the two, the one the player changed is theirs (`delegation`); the other
                // stays where it is, with whoever has it.
                hand(
                    world,
                    tag,
                    crate::delegation::Lever::MilitaryShare,
                    mil,
                    |l| l.military,
                );
                hand(world, tag, crate::delegation::Lever::Purchases, g, |l| {
                    l.purchases
                });
                set_levers(world, tag, |l| {
                    l.purchases = g;
                    l.military = mil;
                });
            }
            GameCommand::SetIssuance { tag, shares } => {
                let v = *shares;
                set_levers(world, tag, |l| l.issuance = v);
            }
            GameCommand::SetWorksOrder { tag, order } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                if ci < world.econ.markets.len() {
                    world.levers.set_order(ci, order.clone());
                }
            }
            GameCommand::AddWork { tag, region, kind } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                let theirs = world
                    .econ
                    .regions
                    .get(*region as usize)
                    .is_some_and(|r| usize::from(r.market) == ci);
                // A railway or a road on land it holds (OC1): the daily `WorkRequests` queue it
                // with the occupier's works on, and drop it with them off.
                let held = !theirs && crate::econ::occupier::occupies(world, ci, *region);
                if theirs || held {
                    world
                        .levers
                        .requests
                        .push(crate::econ::levers::WorkRequest {
                            market: ci as u16,
                            region: *region,
                            kind: *kind,
                        });
                }
            }
            GameCommand::CancelWork { tag, work } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                let Some(m) = world.econ.markets.get_mut(ci) else {
                    return;
                };
                if let Some(i) = m
                    .queue
                    .iter()
                    .position(|p| p.public && crate::econ::levers::WorkKey::of(p) == *work)
                {
                    m.queue.remove(i);
                    world.monuments.cancel(work.region, work.kind);
                    // A state factory cancelled: its order goes with it (`econ::industry`).
                    world.industry.take_order(work.region, work.kind);
                }
            }
            GameCommand::SetMethod { tag, kind, method } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                let Some(m) = world.econ.markets.get(ci) else {
                    return;
                };
                if method.is_some() && !crate::econ::industry::may_fix(&m.laws.effects[0]) {
                    return;
                }
                world.industry.set_method(ci, *kind, *method);
            }
            GameCommand::CloseStateLevels {
                tag,
                region,
                kind,
                levels,
            } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                let ri = *region as usize;
                let Some(r) = world.econ.regions.get_mut(ri) else {
                    return;
                };
                if usize::from(r.market) != ci {
                    return;
                }
                let n = i64::from(*levels).min(world.industry.state_level(ri, *kind));
                if n <= 0 {
                    return;
                }
                let mut close = n;
                for p in r.plants.iter_mut().filter(|p| p.kind == *kind) {
                    let shut = close.min(p.levels);
                    p.levels -= shut;
                    close -= shut;
                }
                world.industry.add_state_level(ri, *kind, -n);
            }
            GameCommand::LiteracyCampaign { tag, on } => {
                // Without schooling (the rule off) there is nothing to teach with.
                if world.education.regions.is_empty() {
                    return;
                }
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                let c = &mut world.education.campaigns;
                if c.len() <= ci {
                    c.resize(ci + 1, 0);
                }
                // The demography turns the start mark into the campaign's years.
                c[ci] = if *on {
                    crate::demography::education::CAMPAIGN_STARTS
                } else {
                    0
                };
            }
            GameCommand::ProposeTreaty { tag, to, proposal } => {
                let known = |t: &str| world.countries.iter().any(|(_, c)| c.tag == t);
                if tag != to && known(tag) && known(to) && proposal.side_a == [tag.clone()] {
                    let date = ctx.date;
                    world
                        .treaties
                        .table
                        .propose(tag, to, proposal.clone(), date);
                }
            }
            GameCommand::AnswerProposal { tag, id, answer } => {
                world
                    .treaties
                    .table
                    .answers
                    .push((*id, tag.clone(), answer.clone()))
            }
            GameCommand::Denounce { tag, agreement } => world
                .treaties
                .table
                .denounce
                .push((*agreement, tag.clone())),
            GameCommand::SetWarEconomy { tag, share } => {
                if let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) {
                    world.war_economy.set(ci, *share);
                }
            }
            GameCommand::GrantStatus { unit, community } => world
                .community_support
                .grants
                .push((unit.clone(), *community)),
            GameCommand::AnswerDemand { unit, answer } => {
                world.independence.answers.push((unit.clone(), *answer))
            }
            GameCommand::Borders { op } => world.borders.pending.push(op.clone()),
            GameCommand::Liberate {
                by,
                states,
                tag,
                subject,
            } => world
                .borders
                .pending
                .push(crate::borders::Operation::Secede {
                    from: by.clone(),
                    states: states.clone(),
                    tag: tag.clone().unwrap_or_default(),
                    overlord: subject.then(|| by.clone()),
                    // Freeing one's own land: the old owner signs the creation.
                    signatories: vec![by.clone()],
                    terms: Default::default(),
                }),
            GameCommand::QueueWork { tag, work } | GameCommand::QueueStateWork { tag, work } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                let theirs = world
                    .econ
                    .regions
                    .get(work.region as usize)
                    .is_some_and(|r| usize::from(r.market) == ci);
                if theirs && let Some(m) = world.econ.markets.get_mut(ci) {
                    m.queue.push(crate::econ::state::Project {
                        public: true,
                        ..work.clone()
                    });
                    if matches!(self, GameCommand::QueueStateWork { .. }) {
                        world.industry.add_order(work.region, work.kind);
                    }
                }
            }
            // The session logs it as `QueueMonument`; without its rules there is no work to queue.
            GameCommand::BuildMonument { .. } => {}
            GameCommand::QueueMonument {
                tag,
                monument,
                work,
            } => {
                let theirs = world
                    .econ
                    .regions
                    .get(work.region as usize)
                    .and_then(|r| world.countries.iter().nth(usize::from(r.market)))
                    .is_some_and(|(_, c)| c.tag == *tag);
                if theirs {
                    crate::monuments::queue(world, monument, work.clone(), ctx.date);
                }
            }
            GameCommand::SetPublicPriority { tag, weights } => {
                let Some(ci) = world.countries.iter().position(|(_, c)| c.tag == *tag) else {
                    return;
                };
                crate::delegation::set_by_hand(world, ci, crate::delegation::Lever::WorksWeights);
                if let Some(m) = world.econ.markets.get_mut(ci) {
                    for (p, w) in m.budget.priority.iter_mut().zip(weights) {
                        *p = (*w).min(crate::econ::public::MAX_PRIORITY);
                    }
                }
            }
        }
    }
}

const COUNTRIES: ResourceId = ResourceId(0);
const CENSUS: ResourceId = ResourceId(1);

/// Records world population and GDP every January 1st.
pub struct Census;

impl System<GameWorld> for Census {
    type Changes = CensusRecord;

    fn name(&self) -> &'static str {
        "census"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Yearly { month: 1, day: 1 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(COUNTRIES)
            .read(crate::econ::week::ECON)
            .write(CENSUS)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> CensusRecord {
        let (population, gdp) = if world.econ.regions.is_empty() {
            world.countries.iter().fold((0i64, 0i64), |(p, g), (_, c)| {
                (p + c.population + c.colonial_population, g + c.total_gdp())
            })
        } else {
            (
                world.econ.regions.iter().map(|r| r.population()).sum(),
                world
                    .econ
                    .markets
                    .iter()
                    .map(|m| m.gdp_last_year.to_int_round())
                    .sum(),
            )
        };
        CensusRecord {
            date: ctx.date,
            population,
            gdp,
        }
    }

    fn apply(&self, _ctx: &TickCtx, record: CensusRecord, world: &mut GameWorld) {
        world.census.push(record);
    }
}

/// The systems of the game. Without a catalogue only the census runs (tools and old tests).
/// What the rules need besides the world: the economy catalogue and the technology tree.
#[derive(Clone)]
pub struct Rules {
    pub catalogue: Arc<Catalogue>,
    pub tree: Option<Arc<crate::research::TechTree>>,
    /// Laws, interest groups and movements; without them politics stands still.
    pub politics: Option<Arc<crate::politics::Politics>>,
    /// The community catalogue; without it the population carries no communities.
    pub communities: Option<Arc<crate::demography::communities::CommunityTable>>,
    /// Map, catalogue of countries and scenario the border operations read; without them border
    /// commands wait in the queue.
    pub borders: Option<Arc<crate::borders::BorderRules>>,
    /// Which subjects their overlord defends (`Switches::overlord_defends`); `None` off.
    pub overlord_defends: Option<Arc<crate::borders::OverlordDefence>>,
    /// Rules of influence (`data/diplomacy/influence.ron`); without them nobody holds any.
    pub influence: Option<Arc<crate::influence::InfluenceSetup>>,
    /// The unit catalogue and how the forces sit in peace; without them no forces run.
    pub war: Option<(Arc<crate::war::Military>, Arc<crate::war::PeaceRules>)>,
    /// The AI's military budget by the threat (`Switches::ai_budget`, with forces and
    /// `relations`): its rule and what the relations' measures need.
    pub ai_budget: Option<Arc<crate::war::budget::BudgetSetup>>,
    /// IA15: conscription, service and research by the military budget (`Switches::ai_mobilise`,
    /// with `ai_budget`).
    pub ai_mobilise: Option<Arc<crate::war::mobilise::MobiliseSetup>>,
    /// Crises and declaration (slice B): their rules and the clause catalogue that carries out
    /// a demand accepted. Only with forces.
    pub crisis: Option<Arc<crate::war::CrisisSetup>>,
    /// The war on land (slice C): the map's neighbours and the states' depth. Only with forces
    /// and `Switches::war`.
    pub fight: Option<Arc<crate::war::fight::FightSetup>>,
    /// Distances for the freight of trade; without them trade pays no freight.
    pub trade: Option<Arc<crate::econ::trade::Geography>>,
    /// Customs duties (`Switches::customs_duties`): each country's 1925 gap; without them the
    /// tariff collects nothing.
    pub duties: Option<Arc<crate::econ::customs::Duties>>,
    /// Rules that change everyone's results, each off by default until a PR of its own
    /// switches it on.
    pub switches: Switches,
    /// Schooling of 1925 and the literacy campaign; without them literacy follows the yearly rule
    /// of the economy.
    pub education: Option<Arc<crate::demography::education::EducationRules>>,
    /// Children per woman of 1925 (`Switches::fertility_start_1925`).
    pub fertility_1925: Option<Arc<crate::demography::FertilityStart>>,
    /// Life expectancy of 1925 (`Switches::life_start_1925`).
    pub life_1925: Option<Arc<crate::demography::LifeStart>>,
    /// Children per woman before the fall, by state id less one
    /// (`Switches::fertility_before_fall`).
    pub fertility_before_fall: Option<Arc<Vec<Fixed>>>,
    /// Independence by movement (`data/borders/independence.ron`); without it colonies only
    /// grow their movement.
    pub independence: Option<Arc<crate::borders::independence::IndependenceSetup>>,
    /// What the monthly step of the agreements reads (`treaty_system`): the yearly loss of the
    /// reputation and the laws that are forms of government. With `clause_tests` or
    /// `reputation`.
    pub treaties: Option<Arc<crate::treaty_system::TreatySetup>>,
    /// Settlement in money and reserves (`Switches::payments_settle`): the 1925 reserves and
    /// the share of new gold that goes to them; without it trade settles nothing.
    pub settle: Option<Arc<crate::econ::payments::SettleRules>>,
    /// The gold standard (`Switches::gold_standard`, with `payments_settle`): the 1925 regimes
    /// and the cover rule; without it every currency floats.
    pub gold: Option<Arc<crate::econ::gold::GoldRules>>,
    /// Private capital that follows the returns (`Switches::capital_follows_rate`, with
    /// `payments_settle`); without it only government bonds cross borders.
    pub capital: Option<Arc<crate::econ::capital::CapitalRules>>,
    /// The household fuel the countryside gathers (`Switches::household_biomass`).
    pub biomass: Option<Arc<crate::econ::biomass::BiomassRules>>,
    /// The state's offices with computers (`Switches::computer_efficiency` with
    /// `fiscal_capacity`).
    pub admin: Option<Arc<crate::econ::admin::AdminRules>>,
    /// The reach of the mass media (`Switches::media`).
    pub media: Option<Arc<crate::media::MediaRules>>,
    /// The peace dividend (`Switches::peace_dividend`, DP1).
    pub dividend: Option<Arc<crate::econ::public::DividendRule>>,
    /// The treaty caps by type in force (`Switches::arms_by_type`, `war::arms`).
    pub arms: Option<Arc<crate::war::arms::ArmsRules>>,
    /// The war economy (`Switches::war_economy`, `war::conversion`).
    pub war_economy: Option<Arc<crate::war::conversion::WarEconomyRules>>,
    /// The strategic AI's crisis and war in shadow (`Switches::shadow_ai`): it only records.
    pub shadow: Option<Arc<crate::shadow::ShadowSetup>>,
    /// IA13: the AI's crises and wars by the shadow's thresholds (`Switches::ai_crisis`).
    pub ai_crisis: Option<Arc<crate::shadow::ShadowSetup>>,
    /// IA17: the AI's nuclear ladder (`Switches::ai_nuclear`).
    pub ai_nuclear: Option<Arc<crate::war::nuclear_ai::NuclearAiSetup>>,
    /// EP1: the AI's tariffs and embargoes as a weapon (`Switches::ai_economic_pressure`).
    pub pressure: Option<Arc<crate::pressure::PressureSetup>>,
    /// The folders of the player's government (`Switches::folder_delegation`): how they offer a
    /// devaluation, as the AI does (`ai_currency`).
    pub folders: Option<Option<crate::econ::gold::AiCurrency>>,
    /// NB1: the grievance of the neutrals harmed by a blockade (`Switches::blockade_grievance`).
    pub grievance: Option<crate::war::grievance::GrievanceRules>,
    /// FN8: the memory of war (`Switches::war_memory`).
    pub war_memory: Option<crate::war::memory::MemoryRules>,
    /// IA16: the AI's alliances against a common enemy (`Switches::ai_alliance`).
    pub ai_alliance: Option<Arc<crate::alliance::AllianceSetup>>,
    /// FN16: the AI leaves a defence it would not honour (`Switches::ai_denounce`).
    pub ai_denounce: Option<Arc<crate::alliance::AllianceSetup>>,
    /// FN11: the AI enters a war under way without a duty (`Switches::ai_join_war`).
    pub ai_join: Option<Arc<crate::shadow::ShadowSetup>>,
    /// TG1: the metropole's rival helps the new country of a colonial war
    /// (`Switches::rival_aid`).
    pub rival_aid: Option<Arc<crate::war::rival_aid::RivalAidSetup>>,
    /// DT1: the pairs of neighbouring states the central banks' rule reads
    /// (`Switches::central_bank_by_cause`).
    pub bank_borders: Option<Arc<Vec<(u16, u16)>>>,
    /// FN18: the lost territory feeds politics (`Switches::lost_territory`).
    pub lost_territory: Option<Arc<crate::relations::LostSetup>>,
    /// C2: private debt as a stock (`Switches::private_debt`).
    pub private_debt: Option<Arc<crate::econ::private_debt::PrivateDebtRule>>,
    /// C3: the confidence (`Switches::confidence`).
    pub confidence: Option<Arc<crate::econ::confidence::ConfidenceRule>>,
    /// The share market (`Switches::share_market`).
    pub shares: Option<Arc<crate::econ::shares::ShareRule>>,
    /// The mood of the share market (`Switches::market_mood`).
    pub mood: Option<Arc<crate::econ::mood::MoodRule>>,
    /// H2: the historical entries that measure (`Switches::history_entries`).
    pub history_entries: Option<Arc<crate::history_entries::EntriesSetup>>,
    /// The monuments built by decision (`Switches::monuments`).
    pub monuments: Option<Arc<crate::monuments::MonumentsSetup>>,
    /// H3: the historical pressure (`Switches::history_pressure`).
    pub history_pressure: Option<Arc<crate::history_pressure::PressureSetup>>,
    /// H4: the casus belli and the cost of a demand without one (`Switches::casus_belli`).
    pub casus_belli: Option<Arc<crate::war::casus_belli::CasusBelliSetup>>,
    /// RV2: what an ended claim leaves in the hostility (`Switches::claim_fades`).
    pub claim_memory: Option<Arc<crate::claim_memory::ClaimMemorySetup>>,
    /// GV1: the tension of the agendas that rearm (`Switches::agenda_tension`).
    pub agenda_tension: Option<Arc<crate::agenda_tension::TensionSetup>>,
    /// GF1: the rivalry of the great powers (`Switches::power_rivalry`).
    pub rivalry: Option<Arc<crate::rivalry::RivalrySetup>>,
    /// The agendas whose dates the records keep (`crate::records`, with
    /// `Switches::history_agendas`).
    pub recorded_agendas: Option<Arc<crate::agendas::AgendasSetup>>,
    /// H7: the historical characters, without effect (`Switches::characters`).
    pub characters: Option<Arc<crate::characters::CharactersSetup>>,
}

/// Rules that can be switched on, all off by default: a rule enters the main switched off, with
/// the world's hash unchanged, and a later PR switches it on and is judged on its own. The
/// values the game starts with are in `data/rules.ron` (`GameData::switches`); a field missing
/// there is off. `BF_RULES` switches some on over the file when the data load, and
/// `bf-bench --rule NAME` for a run.
/// The fields are in alphabetical order (as `NAMES`, `switch_on` and `data/rules.ron`): a new
/// rule goes in its place, not at the end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Switches {
    /// Item 3 of the independence study (`docs/borders.pt-BR.md`, "Por que a metrópole nunca
    /// recusa"): the international cost of holding a unit is the anticolonial countries'
    /// goodwill times the unit's share of the world's colonial people, not the whole of it for
    /// every unit. Read only with `independence`. Off: every unit costs the whole goodwill.
    pub account_by_people: bool,
    /// Item 3 of the independence study: the value in the metropole's account of a unit is the
    /// FN20b value (`independence::colony_terms`: tribute, captive market, capital and settlers)
    /// with `colonial_value` and `war` (the captive market's share is the colonial war's). Read
    /// only with `independence`. Off: the tribute alone.
    pub account_full_value: bool,
    /// IA16, the AI's alliances (`alliance`, the owner's IA16): with `war`, each January two
    /// countries without a player whose main enemy is the same sign a mutual defence when both
    /// would honour it by the account of IA4 (the enemy's power over the two together).
    pub ai_alliance: bool,
    /// FN15 (`alliance::deals`, docs/ai.pt-BR.md, "Garantia, não agressão e o jogador"): with
    /// `ai_alliance`, the stronger of a pair with the same main enemy guarantees the weaker's
    /// borders when only it would honour a mutual defence; two hostile countries with their main
    /// enemies elsewhere sign a non-aggression pact; and the pairs with the player are proposed
    /// to the player at the table. Off: mutual defences between AIs only.
    pub ai_agreements: bool,
    /// The AI's military budget by the threat (`war::budget`, the owner's IA5): a country
    /// without a player fixes its military spending as a share of GDP, the upkeep of its forces
    /// plus a part that grows with the threat in peace and with the war's support at war, through
    /// the levers of D3 and D5. Needs `relations`. Off: the military share of the state basket.
    pub ai_budget: bool,
    /// FN10 (`shadow`, docs/ai.pt-BR.md, "Exigir por causa e agravo"): with no territorial
    /// motive, the AI demands a reparation for the breaches the other committed against it, or
    /// for its NB1 grievance, under IA13's thresholds. Needs `ai_crisis`. Off: only claims.
    pub ai_cause: bool,
    /// IA13, the AI's crises and wars (`shadow::AiCrisis`; the owner's IA13, 2026-12-02): with
    /// `war` and `crisis`, an AI country makes the demand the shadow would make, only for a
    /// territorial claim whose states `claims.ron` names, opens a real crisis, and on a refusal
    /// declares when its reachable power is at least `war_ratio`, or backs down. Needs
    /// `negotiation` and `ai_peace` (the loser's peace is signed at the table, and the declarer
    /// accepts its own victory; the owner's NEG1). Off: the AI only answers crises.
    pub ai_crisis: bool,
    /// FN19a, the AI's currency (`econ::gold::AiCurrency`; the owner's FN19a, 2026-12-03): with
    /// `gold_standard`, a country on gold without a player devalues once in its passage through
    /// gold when its unemployment rose over the year and its cover has been below the legal one
    /// for weeks; else, and after it, it leaves by the rule's weeks below the floor.
    pub ai_currency: bool,
    /// FN16, the AI denounces or breaks a pact (`denounce`, the owner's FN16): each January a
    /// country without a player leaves a security pact whose defence it would not honour by IA4's
    /// account against the partner's main enemy, weighted by that enemy's hostility; with notice
    /// it denounces, without it breaks. Needs `ai_alliance`.
    pub ai_denounce: bool,
    /// N-IA, the AI reads the ally's umbrella and the risk of escalation (the owner's N-IA,
    /// 2026-12-03): with `ai_nuclear`, a country under an ally's tested bomb starts no programme
    /// and does not test; with `ai_crisis` or `ai_join_war`, the AI does not declare or enter a war
    /// whose chance of a nuclear escalation, over the weeks the rules count, passes their most.
    pub ai_deterrence: bool,
    /// IA14, the AI's peace (the owner's IA14, 2026-12-02): an AI country also asks for peace (the
    /// declarer withdraws) when its side's combat power falls below `peace_ratio` of the enemy's,
    /// and the AI that declared accepts the peace that gives it its war's demand or part of it,
    /// whatever the clause's account (the AI no longer refuses its own victory). Off: only the
    /// war support decides, and the account answers every proposal.
    pub ai_peace: bool,
    /// EP1, the AI's economic pressure (`pressure`): each quarter a country without a player
    /// raises its tariff on a partner it is hostile to and depends little on, in steps, and
    /// lowers it the same way; embargoes only at war or in a crisis; never against a supplier
    /// without a substitute. Needs the relations' data (loaded with it).
    pub ai_economic_pressure: bool,
    /// FN14 (`war::sea::ai_parts`, docs/war.pt-BR.md, "A frota da IA"): a navy without a player
    /// and without task forces escorts at its own gateway when its own trade was cut, and, weaker
    /// on the surface than its strongest enemy, sends its submarines to raid that enemy's trade
    /// at its gateway. Needs `war`. Off: the natural rule.
    pub ai_fleet: bool,
    /// FN13 (`war::fronts::ai_weights`, docs/war.pt-BR.md, "As frentes da IA"): an army without a
    /// player weighs a segment into a state it claims as an objective, and puts a reserve on the
    /// segments of its most threatening enemy. Needs `war`. Off: its men evenly on the line.
    pub ai_fronts: bool,
    /// The AI answers a call to war by the account (`war::third::honour_account`, the owner's
    /// IA4): the price of betraying against the cost of entering. Off: the AI honours every call.
    pub ai_honour: bool,
    /// FN11 (`war::join`, docs/ai.pt-BR.md, "Entrar na guerra em curso"): each month a country
    /// without a player and at no war enters a war under way on the winning side when the losing
    /// side holds its stake, by IA4's account with the stake's gain and IA13's thresholds. Needs
    /// `war`. Off: only the calls of the agreements bring a third party in.
    pub ai_join_war: bool,
    /// IA15 (`war::mobilise`, the owner's IA15): each January a country without a player reads
    /// its military budget over its forces' floor (the drive) and, by it, asks for a stronger or
    /// weaker conscription law when the interest groups do not block it, moves its months of
    /// service (with `reserve_cohorts`) and turns its new science to military technology. Needs
    /// `ai_budget`, whose budget moves slowly: the drive lags the threat by years.
    pub ai_mobilise: bool,
    /// MB1 (`war::mobilise`): the conscription law of `ai_mobilise` waits for a drive that stays
    /// high, or low, for some Januaries in a row (`data/military/peace.ron`, `law_by_years`), and
    /// the way down has a threshold and a backing of its own. Needs `ai_mobilise`. Off: one
    /// January over the threshold is enough, and in a century no law ever goes back.
    pub law_by_years: bool,
    /// The military focus waits for its time (`war::mobilise`), with `ai_mobilise`: a country with
    /// a high drive points its new science at a military technology only once the technology is no
    /// longer charged for being ahead of history; with none in time it lets the focus go, and
    /// studies the cheapest science of any field. Off: it takes the cheapest military technology
    /// open, even decades early, and may study nothing else meanwhile.
    pub military_focus_in_time: bool,
    /// IA17, the AI's nuclear ladder (`war::nuclear_ai`, the owner's IA17): with `war`, each
    /// January a country without a player above a share of the world's GDP opens a nuclear
    /// programme, tests and builds its arsenal as its threat climbs three rungs (a hostile
    /// country's tested bomb counts as the test's rung), and stops a programme without a warhead
    /// when the threat falls. The first use stays N7's.
    pub ai_nuclear: bool,
    /// EN4, a great power doubts its protector (`war::nuclear_ai::Ladder`), with `ai_nuclear` and
    /// `ai_deterrence`: an ally's tested bomb does not keep it from its own programme and test. Off:
    /// the umbrella holds back every country it covers.
    pub nuclear_doubt: bool,
    /// EN1, the bomb of another power (`war::nuclear_ai::Ladder`), with `ai_nuclear`: between two
    /// great powers without a promise of defence, a tested bomb counts as a rival's from a lower
    /// hostility, or with a rivalry open between them. Off: only from the rival's hostility.
    pub nuclear_from_powers: bool,
    /// EN1, the bomb of a war (`war::nuclear_ai::Ladder`), with `ai_nuclear`: a great power at war
    /// with another opens a programme, whatever its threat; in peace the usual rule keeps or stops
    /// it. Off: a war opens none.
    pub nuclear_from_war: bool,
    /// EN2, no programme before fission (`war::nuclear_ai::Ladder`), with `ai_nuclear`: a country
    /// without a player opens one only once it understands `nuclear_fission` itself. Off: it may
    /// open one before the science exists, and the programme pays for it.
    pub nuclear_needs_fission: bool,
    /// EN3, who holds a warhead tests it (`war::nuclear_ai::Ladder`), with `ai_nuclear`: the test no
    /// longer waits for its own rung of threat. Off: it does, and an arsenal may stay secret for
    /// years.
    pub nuclear_test_when_ready: bool,
    /// The annual inflation as a rate a year (`econ::money::weekly_compound`): prices grow by the
    /// weekly rate that compounds to it. Off, a fifty-second of the annual rate a week, which
    /// compounds to more (at the ceiling of 20,000 %, about 10^35 a year: Andorra and
    /// Liechtenstein, 1928–1933). Only the price level and the parity; interest, erosion and the
    /// debts between states keep the fifty-second.
    pub annual_rate_compound: bool,
    /// The movement against the war (`war::antiwar`, docs/war.pt-BR.md): it grows every week
    /// of war in which its recruits are weary, takes legitimacy, stops the war industry and the
    /// land army's fire, brings the fall nearer, and is remembered at the next war. Read with
    /// the rules (`GameData::rules_with`) and at load (the movement leaves the catalogue). Off:
    /// main's politics and war.
    pub anti_war: bool,
    /// C3a, the banking laws (`data/politics/laws.ron`, group `banking`): a country may insure
    /// its banks' deposits; insured, its households do not run on the banks
    /// (`econ::confidence`). Every country of 1925 holds the first law (no insurance); the player
    /// enacts the other with `SetLaw`, the AI when the movement for it grows. Read at load (the
    /// group, its laws and the movement leave the catalogue) and with the rules. Off: main's
    /// politics.
    pub banking_law: bool,
    /// PV1, the unemployment law apart (`data/politics/laws.ron`, group
    /// `unemployment_insurance`): what the jobless are paid leaves social insurance, which keeps
    /// the pension, for a group of laws and a movement of its own. Each country starts with its
    /// law of 1925. Nobody is paid yet, as without it: only the movements read the benefit. Read
    /// at load (the group, its laws and the movement leave the catalogue). A save of before takes
    /// the law its social insurance gave (`PoliticsState::fit`). Off: main's politics.
    pub unemployment_law_apart: bool,
    /// AL10, the breach abroad (`war::arms::AbroadRules`, the owner's AL10): with `arms_secret`,
    /// a country keeps its secret breach on the territory of a partner that gives it a military
    /// cooperation clause (`ArmsAbroad`), out of the sight of the agreement's parties: the
    /// evidence grows a third. Saves where (version 63). Off: the order is kept and does nothing.
    pub arms_abroad: bool,
    /// Treaty caps by type of arms (docs/war.pt-BR.md, "Limites de armas por tipo nos
    /// tratados"): tanks, military aircraft and submarines as categories of `arms_limit`, and
    /// Versailles's bans on them (arts. 171, 198, 191). Read at load (the scenario's treaties).
    /// Off: the treaties cap men and the tonnage of capital ships and carriers only.
    pub arms_by_type: bool,
    /// TC1, the caps by type bind the conversions (`war::arms::CapRoom`, docs/war.pt-BR.md, "O
    /// teto na conversão"): the yearly conversions and the modernization of any country stop at
    /// a cap its government did not confirm passing, and a land type counts as armour only in
    /// the generations with armoured vehicles (TC1a). Needs `arms_by_type`. Off: only the orders
    /// are cut, and the infantry on lorries counts as tanks.
    pub caps_bind_conversions: bool,
    /// Secret rearmament (the owner's AL5, AL8 and AL9 alternative; `war::arms::SecretRules`):
    /// with `arms_by_type`, a cap passed in secret leaves evidence instead of a breach; an
    /// inspection or the others' intelligence finds it (a breach worth the months hidden), and
    /// above a threshold the other parties suspect. Off: every cap passed is a breach at once.
    pub arms_secret: bool,
    /// FN1b, the army buys its transport (`war::supply_path`, docs/war.pt-BR.md, "O caminho até a
    /// frente"): with `war` and `supply_path`, the army orders in each state its routes cross the
    /// transport they ask (at most `requisition` of the other buyers' demand); the order joins
    /// the state's demand, the state's other buyers get less, the treasury pays for what arrives,
    /// and the front gets what arrived. Saves the orders (version 64). Off: the army reads a
    /// share of what the state used, and nobody lacks it.
    pub army_transport: bool,
    /// NB1, the neutral harmed by a blockade (`war::grievance`): with `war`, a country at peace
    /// whose trade with a blockaded one is cut accumulates a grievance against the blockader by
    /// the share of its trade cut, which falls slowly without a cut; it is a term of the relations'
    /// hostility. Going to war over it is the AI's crisis (IA13). Saves the grievances (version 61).
    pub blockade_grievance: bool,
    /// The brake on capital across borders (step 5 of docs/foreign-capital.pt-BR.md, PR #174):
    /// a fund sends abroad at most `ABROAD_CAP_BRAKED` of what it has left at home in a month, a
    /// host takes at most `MAX_INFLOW_BRAKED` of its GDP in a year, and a host whose room of the
    /// month does not take one level of a kind is no destination for it. Needs `foreign_flow`;
    /// off, the caps of step 3.
    pub capital_brake: bool,
    /// The owners' payout of a foreign plant stays in the host (docs/foreign-capital.pt-BR.md,
    /// section 11): of a foreign plant's profit, the share a domestic plant pays its owners
    /// (`econ::PAYOUT`) goes to the host's capitalists, and the foreign owner takes the rest
    /// (`foreign_capital::LOCAL_PAYOUT_OWNER_SHARE`), remitted or kept as today; a fund weighs a
    /// site by that share, against its return at home scaled the same way. Needs `foreign_flow`; off, the owner takes the whole profit.
    pub capital_local_payout: bool,
    /// The host's risk grows with its foreign share (docs/foreign-capital.pt-BR.md, section
    /// 14): a fund asks of a site `foreign_capital::host_share_premium` more yearly return, the
    /// host's foreign levels over all its levels times `HOST_SHARE_PREMIUM`, in the same term as
    /// the premium for past expropriations. Needs `foreign_flow`; off, no premium.
    pub host_share_risk: bool,
    /// What leaves a fund follows the gap in return (docs/foreign-capital.pt-BR.md, section 14):
    /// in place of `ABROAD_CAP_BRAKED` of the month's leftover, a fund sends abroad its free money
    /// (before the works at home) times `foreign_capital::by_gap_share`, at most the cash the
    /// works at home did not spend, works waiting or not. Needs `foreign_flow`; off, the
    /// leftover rule of step 3 (or 5, with the brake).
    pub capital_by_gap: bool,
    /// Capital that follows interest, and capital controls (`econ::capital`,
    /// docs/state.pt-BR.md, gold standard slice 4, PO5): each country's savers hold private
    /// claims abroad, long and short, spread by the expected return of each country (its rate,
    /// its expected depreciation, the risk of its parity) against their own, moved gradually;
    /// the flows go through settlement and the reserves; capital controls close a country's
    /// financial account. Needs `payments_settle`; off, only government bonds cross borders.
    pub capital_follows_rate: bool,
    /// FN2 (`war::civil`, docs/war.pt-BR.md, "Guerra civil"): when the movement for a change of
    /// regime passes its mark in a country with a rebel candidate and low legitimacy, the rebels
    /// proclaim themselves in the states where the government has the fewest soldiers per person,
    /// and fight it as a colonial war inside the country (irregulars, the share of the army that
    /// goes over, two endings). Needs `war`. Off: the movement only pushes its law.
    pub civil_war: bool,
    /// War item 5 (`docs/war.pt-BR.md`, the China–Japan loop): IA13's claim on states moves a
    /// demand only while the target holds one of them. Read with `ai_crisis`. Off: the claim's
    /// dates alone, and a claim already won is demanded again every `cooldown_months`.
    pub claim_held: bool,
    /// War item 5 (`docs/relations.pt-BR.md`, "Reivindicações"): a claim that names states weighs
    /// (hostility, casus belli, the AI's fronts and demands, a third country's entry in a war)
    /// only while the target holds one of them, and again if it takes one back. Off: the claim's
    /// dates alone, and land already handed over goes on feeding the hostility.
    pub claim_land: bool,
    /// RV1 (`docs/relations.pt-BR.md`, "Reivindicações"): while the claimant recognises the
    /// target's border by an agreement in force (`Recognition` with `border`), its claim does not
    /// weigh, in the same places as `claim_land`; it returns if the agreement ends or is broken.
    /// Off: the clause does not touch the claim.
    pub claim_treaty: bool,
    /// RV2 (`claim_memory`, docs/relations.pt-BR.md, "Reivindicações"): a claim that stops
    /// weighing leaves its part of the hostility, which falls month by month: half in two years
    /// with the land handed over, in 17 with the claim closed by a treaty or its date. Off: the
    /// part vanishes that month.
    pub claim_fades: bool,
    /// RV3, step 1 (`treaty_table::locked`, docs/treaties.pt-BR.md, "A terra na mesa"), with
    /// `negotiation`: in peace the AI signs no treaty that gives away its land or renounces its
    /// claim, whatever it is paid. Off: the account values both at nothing, and any payment buys
    /// them.
    pub land_not_for_sale: bool,
    /// PG1, a payment at sight within the cash (`treaty_table::unpaid`, docs/treaties.pt-BR.md, "À
    /// vista até onde o caixa vai"), with `negotiation`: a treaty signed at the table moves at most the
    /// payer's cash plus a year of the deficit the budget rule allows it (5 % of GDP, falling to
    /// nothing at a debt of 150 % of GDP); between countries at war with each other there is no limit
    /// (PG1a). Off: the whole amount leaves the treasury, whatever is in it.
    pub payment_within_cash: bool,
    /// PG1b (docs/treaties.pt-BR.md, "Exigência de crise"), with `crisis`: a payment demanded in a
    /// crisis and accepted goes at sight up to the target's cash plus the year's deficit of PG1, and
    /// the rest becomes a debt to the demander of twenty years at 5 %. Off: the whole amount leaves
    /// the treasury, whatever is in it.
    pub demand_rest_as_debt: bool,
    /// RV3, step 2 (`treaty_table::land_worth`, `data/diplomacy/land_sales.ron`), with
    /// `land_not_for_sale`: in peace the AI sells and buys colonies at 20 years of what they
    /// produce, and asks for what is missing. Off: no land is for sale.
    pub land_price: bool,
    /// GV1 (`agenda_tension`, docs/relations.pt-BR.md, "A tensão das agendas"), with
    /// `history_agendas`: an agenda that rearms against a country raises the hostility between
    /// the two, over years while its condition holds, and the tension fades after. Off: the
    /// agendas weigh only in the AI's own choices.
    pub agenda_tension: bool,
    /// GF1 (`rivalry`, docs/relations.pt-BR.md, "A rivalidade entre potências"): two great powers
    /// of opposed regimes and near in size become rivals over ten years after a war between great
    /// powers ends or one falls, and the hostility between them rises. Off: no rivalry is kept.
    pub power_rivalry: bool,
    /// GV1 (`shadow::AiCrisis`, docs/ai.pt-BR.md, "Terra perdida e minoria"), with `ai_crisis`:
    /// the AI demands too the states it held in 1925 and lost to the other, and those over the
    /// border where most people are of its culture, by IA13's thresholds. Off: only the claims.
    pub ai_land_demands: bool,
    /// Crises and declaration (`docs/war.pt-BR.md`, "Crise e declaração"): demands with a
    /// deadline, answered by the AI by the force against the share asked for, and war declared
    /// on a refusal. Needs `forces`. Off: no crisis opens.
    /// The monthly step of the agreements in force (`treaty_system`, docs/treaties.pt-BR.md):
    /// tribute paid and tested, and the agreements whose fixed term ran out end in January.
    /// Off: agreements never end by their term and nothing is paid.
    pub clause_tests: bool,
    /// FN9 (`war::support::coalition`, `treaty_table::week_full`, docs/treaties.pt-BR.md, "A paz
    /// entre coalizões"): the losing leader proposes the peace for its whole side, each clause
    /// naming the leader it touches; every member of the other side without a player answers
    /// its own part, and the AI's account of a proposal with an enemy adds the forces' cost the
    /// end of the war saves (`end_years`). Needs `war` and `negotiation`. Off: only the leaders
    /// sign, by the clauses' account.
    pub coalition_peace: bool,
    /// 3, the peace holds the pair (`shadow::peace_holds`, IA13): a pair bound by a treaty signed
    /// at the table opens no crisis while it holds, nor `cooldown_months` after it ends. Off: the
    /// month of the pair's cycle alone, and the same war came back every five years on the same
    /// day (China and Japan from 1947 to 2022, docs/calibration-war.pt-BR.md).
    pub crisis_after_peace: bool,
    /// D1, the demobilization in installments (`war::demob`, docs/war.pt-BR.md, "A
    /// desmobilização em parcelas"): the reservists a war called up go home in equal installments
    /// a month over `demob.months` of data/military/peace.ron; the soldiers of the economy are
    /// placed again in every week a country has men called up, and the soldier pop follows them
    /// within the month. Off: the called-up men went back in one week, the soldiers were placed
    /// only in the first week of the month, the pop followed a tenth of the gap a month, and after
    /// China's war of 2000 the pop chased a month-old call-up to 28.9 million.
    pub demob_follows_war: bool,
    /// OB1 A, the peace army within the budget (`war::system::budget_target`, docs/war.pt-BR.md,
    /// "O teto de orçamento e de equipamento (OB1)"): the January size of the land army is at
    /// most the men whose pay and upkeep fit in `budget.land_mille` of last year's GDP, and
    /// those who serve complete their term: a cut only makes the next class smaller. Off: only the law and the men of service age set it, and the
    /// AI's budget floor followed the army (China under arms: 6.9 million in 2025 on rd1).
    pub peace_army_budget: bool,
    /// OB1b, the conscripts' pay (`war::conscript`, docs/war.pt-BR.md, "O soldo do conscrito
    /// (OB1b)"): the treasury pays a conscript the part of the soldier's wage that
    /// `conscript_pay.curve` gives for the country's GDP per head and keeps him in kind, and a
    /// reservist called up the same with an allowance to his family; the budget's cap reads the
    /// same number. Off: every soldier earns the soldier's wage, and the cap counts a conscript
    /// at `budget.conscript_pay_mille`.
    pub conscript_payroll: bool,
    /// QP1, the career cadre (`war::conscript`, docs/war.pt-BR.md, "O quadro de carreira (QP1)"):
    /// at least `conscript_pay.cadre_mille` of the land army in peace is of career and earns the
    /// soldier's wage, in the payroll and in the budget's cap. Needs `conscript_payroll`. Off:
    /// where the law takes more men than the army holds, everyone in it is a conscript.
    pub career_cadre: bool,
    /// OB1 B, the call-up by the kit (`war::system::kit_men`): the reserve reports only as far as
    /// the depot equips the infantry, and the equipment goes with the men; the rest waits for
    /// the depot to fill. Off: a share of the reserve each week whatever the depot holds
    /// (France called up 20.5 million against Algeria in 1985 on rd1).
    pub call_up_by_kit: bool,
    /// The call-up from every trade (`econ::called`, docs/war.pt-BR.md, "A convocação de todos os
    /// ofícios"): the class that joins the reserve each January is at most the men of the class
    /// the law takes; a mobilization stops at the men of service age and the workers there are;
    /// the soldiers leave every trade of their state by its size and go back to the one they
    /// left. Off: the whole army counts as a class that leaves, and the soldiers come from one
    /// trade and go back to the land (France on rd1 called up 16.5 million in 1975 with 11.7
    /// million men of service age, and some 7 million fought without leaving their work).
    pub call_up_from_all: bool,
    /// CV1, the men the economy keeps (`war::system::Forces::men_to_call`, docs/war.pt-BR.md,
    /// "O teto da convocação (CV1)"): a mobilization stops when those in uniform are all the men
    /// of service age but `reserved_share` (data/military/rules.ron); nobody goes home for it,
    /// and those not called stay in the reserve. Needs `call_up_from_all`. Off: it stops only at
    /// the last man of service age.
    pub essential_men: bool,
    /// The peasant on a plot of his own is at work (`polity::measure::tillers`,
    /// docs/politics.pt-BR.md, "A roça própria é trabalho"): the `unemployment` the movements
    /// read leaves out the peasants the free open land feeds, and takes in the town's labourers
    /// no plant employs, who live off street work. Only politics: the confidence, the AI's
    /// currency, the history and the agendas read `econ::gold::unemployment` as before. Off:
    /// every peasant is unemployed and nobody on the street is.
    pub own_plot_is_work: bool,
    /// DEP1 (`econ::livelihood`, docs/depression.pt-BR.md, "A regra"): the `unemployment` the
    /// movements read counts who lost a living: in the towns, the workers laid off and not hired
    /// again; on the land, the fall of the real income below its own trend. Takes the place of
    /// `own_plot_is_work` in that reading. Off: as that switch says.
    pub lost_living: bool,
    /// RC1 (`econ::week::own_food_value`, docs/peasant-income.pt-BR.md, "A comida própria conta
    /// (RC1)"): the food a family grows and eats is income, at base prices: on the state's screen
    /// and in the fall of the farm income `lost_living` reads. It changes no purchase, tax or
    /// GDP. Off: only money counts, and a family that loses its farm but eats from its plot
    /// looks almost without income.
    pub own_food_is_income: bool,
    /// GT1 (`econ::farm_pay`, docs/land-people.pt-BR.md, "O salário do campo (GT1)"): a farm
    /// weighs its methods, to switch and for a new level, with what the land pays in the country
    /// over the last year, not with the average pay that counts the towns. Pays nobody more or
    /// less. Off: the country's average, for every plant.
    pub farm_wage_picks_method: bool,
    /// GT2 (`econ::setup`, `econ::farm_land`, docs/land-people.pt-BR.md, "A fazenda de 1925 pela
    /// terra (GT2)"): in 1925 whoever works the land has a farm, and each state's cropland is
    /// shared among them, so a level holds little land where hands are many. The harvest of each
    /// country then follows from its hands, its land and its output. Off: most of the poor
    /// countries' peasants are set aside by income, and every level holds the same land.
    pub farm_by_land: bool,
    /// `econ::setup` (docs/land-people.pt-BR.md, "O pomar de clima temperado"): the oceanic and
    /// continental climates grow fruit and vegetables too
    /// (`data/scenario/1925/orchards.ron`). Read when the world is built. Off: only the climates
    /// of bananas and citrus do, and the north of Europe buys all it eats.
    pub temperate_orchards: bool,
    /// GT5 (`econ::monthly::put_back`, docs/land-people.pt-BR.md, "A fazenda gasta que volta
    /// (GT5)"): where the farms share the state's land (`farm_by_land`), a farm short of levels on
    /// its open land puts up a twelfth of them a month, within the fund's money and the peasants
    /// without a farm. Off: one level a month, whatever wore out.
    pub farm_levels_put_back: bool,
    /// GT5 (`econ::yearly::kept_by_family`, same section): a farm level worked by hand does not
    /// wear out, for the family keeps it up; one with machines does. It still closes when it
    /// loses money. Off: every private level loses 1.5 % a year.
    pub hand_farms_last: bool,
    /// FR1 (`econ::setup::first_levels`, docs/rounding.pt-BR.md, "Os níveis que o arredondamento
    /// perdia (FR1)"): in 1925, where rounding country by country leaves less than half of the
    /// factories the world asks for of a traded good, their sum is rounded and shared by largest
    /// remainder. Changes the map of 1925. Off: each country rounds on its own, and a good that
    /// every country asks a fraction of a factory for starts with none.
    pub first_levels_by_remainder: bool,
    /// TR1 (`econ::tractor`, docs/trades-1925.pt-BR.md, "O ritmo da troca para o trator"): how
    /// many levels of a country's grain, maize, rice and beet farms take up the tractor in a
    /// month, by a switch or as a new level, follows the year and the price of the machine
    /// against the land's pay, as in the US states from 1920 to 1959. The US start with 7.4 % of
    /// theirs. Off: every farm that would earn a tenth more takes one as soon as the fund pays.
    pub tractor_pace_by_gain: bool,
    /// IS1 (`econ::setup`, `econ::sectors`, docs/land-people.pt-BR.md, "A fábrica e o serviço de
    /// 1925 pelo censo (IS1)"): in 1925 industry and services have each a productivity of their
    /// own, the one that employs the share of the workers the census gives them. The same goods
    /// come from more or fewer hands. New games only. Off: one productivity for both.
    pub trades_by_census: bool,
    /// The sea port only in a state with a sea coast (`econ::public::level_ceiling`,
    /// docs/infrastructure.pt-BR.md, "Quem constrói"): the investor, the foreign firm and the
    /// state build none inland. A port already there stays. Off: the coast counts only in 1925.
    pub port_needs_coast: bool,
    /// D2, the depot's ceiling (`war::system::depot_room`, docs/war.pt-BR.md, "O teto do
    /// depósito (D2)"): the purchases above the needs stop, good by good, at
    /// `depot_cap.stock_mille` of the standing formations' equipment (the ammunition at
    /// `ammo_weeks` of their combat and of that of the men a mobilization would call), and the
    /// money stays in the treasury. Off: the depot takes all the room left, about ten times a
    /// year's purchases.
    pub depot_cap: bool,
    /// MU1, the depot's ammunition (`war::system::draw_ammunition`, docs/war.pt-BR.md, "A munição
    /// do depósito (MU1)"): in a war on land the depot gives the front what the market did not
    /// deliver of the week's ammunition, less and less under a week of combat in stock. Off: the
    /// front has only what the market delivered, however full the depot.
    pub depot_ammunition: bool,
    /// Correction (`war::composition::convert`), with the forces: each formation's share of a
    /// conversion is rounded on its own, so what leaves the old type is up to a few thousandths of
    /// an element off what was asked. On, the new type receives what left, and its training is
    /// averaged over that. Off, it receives what was asked, and men appear or vanish.
    pub conversion_keeps_men: bool,
    /// AE1 A, no army, no orders (`war::CountryWar::without_forces`, docs/war.pt-BR.md, "Sem
    /// exército, sem encomenda (AE1 A)"): in peace a country with no formation and none ordered
    /// buys nothing for the depot, and the AI's military target goes to zero. Off: its whole
    /// military ceiling fills a depot nobody uses.
    pub no_army_no_orders: bool,
    /// AE1 C, no army, no purchases (docs/war.pt-BR.md, "Só a compra cortada (AE1 C)"): the first
    /// half of `no_army_no_orders`. The depot buys nothing, the AI's military target stays, and the
    /// unspent money stays in the treasury. With both on, `no_army_no_orders` prevails.
    pub no_army_no_purchases: bool,
    /// The AI's peace budget at the pace of its rule (`war::budget::peace_budget`, docs/ai.pt-BR.md,
    /// "O passo da paz"). Needs `ai_budget`. Off: a month's step rounds to zero, so in peace the
    /// military budget hardly ever rises, and it stops falling before it reaches its target.
    pub peace_budget_pace: bool,
    /// GV4 (`war::rearm`, docs/ai.pt-BR.md, "A distância até a meta"): in peace the AI's military
    /// budget closes a third of the gap to its target a year, at least half a point of GDP; taxes
    /// pay the excess, and debt the rest. Needs `peace_budget_pace`. Off: half a point at most.
    pub peace_budget_gap: bool,
    /// GV2 (`war::budget`, docs/ai.pt-BR.md, "O rival hostil"), with `ai_budget`: the peace
    /// budget answers the size of the largest hostile rival, not only the threat. It only shows
    /// with `peace_budget_pace`. Off: the threat alone.
    pub rival_race: bool,
    /// AE1a, the new country's army (`war::founding`, docs/war.pt-BR.md, "O exército do país novo
    /// (AE1a)"): a colony that leaves by agreement takes its share of the metropole's colonial
    /// troops, and a country born during the campaign raises its army a class each January toward
    /// the median of the countries with its military law, as far as the budget pays. Off: only the
    /// one born of a revolt has troops, and nobody raises an army from nothing.
    pub founding_army: bool,
    /// EW1 (A) (`econ::scarcity`, docs/labour-scarcity.pt-BR.md): a state whose plants have
    /// manual places left empty pays more, +10 % of the wage share for each 1 % empty (up to 95 %
    /// of value added); a new plant may hire away from the old ones while fewer than 5 % of the
    /// places are empty, and the methods and the new plants read the state's dearer hands. Off:
    /// the wage is a fixed share of value added and a new plant hires only idle hands.
    pub wage_by_scarcity: bool,
    /// EW1 (B) (`econ::scarcity`, docs/labour-scarcity.pt-BR.md): the empty manual places of a
    /// state pull migrants, from the country's other states (which cities they head for and how
    /// many) and from abroad (the jobs term of the pull between countries): at 10 % of the places
    /// empty, twice the pull. Off: migrants follow the pay and the share of labourers in jobs.
    pub migration_to_vacancy: bool,
    /// The mothers' schooling follows literacy at any gap (`demography::schooling_step`,
    /// docs/rounding.pt-BR.md). Off: a gap under 0.12 is rounded to no step, and it stays there.
    pub mothers_schooling_step: bool,
    /// CG1 (a) (docs/capital-goods.pt-BR.md): the state's purchases, the construction goods and
    /// the upkeep are sought abroad with the plants' and households' orders. Off: they join the
    /// demand after trade, and a shortage of tools for the works is never imported.
    pub market_orders_trade: bool,
    /// CG1 (b) (docs/capital-goods.pt-BR.md): a method with an input bought below half stays
    /// usable for a new plant or a switch while its short inputs would cost it at most a
    /// twentieth of its output, each by its share in the value of the output, as the week cuts a
    /// running plant. Off: refused at any input bought below half.
    pub method_by_input_loss: bool,
    /// PS1 (`econ::monthly::Labour`, docs/state.pt-BR.md, "A poupança vai com a pessoa"): who
    /// changes profession, state or uniform takes their savings by head from the group they
    /// leave to the one they join, and the country's sum stays the same. Off: each group's
    /// savings are scaled by its new size, which creates money where people arrive and destroys
    /// it where they leave (France's call-up of 1975 created the savings of 112 % of its GDP on
    /// rd1).
    pub savings_follow_people: bool,
    /// EF1 (`econ::last_plant`, docs/economy.pt-BR.md, "A última fábrica de um tipo"): each
    /// January the country's fund pays, in goods and building work, for the year's wear of its last
    /// level of a kind while it earns; the part not paid wears out. Off: a single level is gone
    /// 67 Januaries after it was built, however well it pays.
    pub last_plant_upkeep: bool,
    /// EF1 (`econ::last_plant`): a country with no building trade left raises its first builder
    /// from materials and hands, which the fund pays month by month. Off: the builder waits for
    /// construction points nobody makes, and nothing is ever built there again.
    pub builder_from_goods: bool,
    /// OF1 (`econ::setup`, docs/trades-1925.pt-BR.md): each country's farms start with the
    /// productivity that employs its farm workers of 1925 (`tools/initial/workforce.csv`), and the
    /// rest of its economy makes up the GDP. Off: farms are as productive as everything else.
    pub farm_productivity_seed: bool,
    /// OF1 (`econ::setup`): the country's jobs of 1925 leave 5 % without work; the roof on a
    /// state's jobs only spreads them. Off: the roof also limits the country's jobs.
    pub jobs_beyond_town_room: bool,
    /// OF1 (`econ::yearly`): the farms' own productivity of 1925 (`farm_productivity_seed`)
    /// closes on the rest of the economy's by the share of the state's farms that work with
    /// machines or fertilizer. Off: the gap of 1925 stays for good.
    pub farm_gap_closes: bool,
    /// OF1 (`data/economy/buildings.ron`, `under_switch`): a level of banks and offices makes six
    /// times the finance with the same staff, so banks employ the share of the people the 1925
    /// censuses find in them. Off: the staff the catalogue always had.
    pub bank_output_by_census: bool,
    /// OF1 (`data/economy/buildings.ron`, `under_switch`): half the clerks of the shops of 1925
    /// are shop hands (labourers), with the same staff in all. Off: nearly all are clerks.
    pub shop_staff_by_census: bool,
    /// TM1 (`econ::switching`, docs/trades-1925.pt-BR.md): a plant changes method level by level,
    /// each when its equipment is delivered, and a new level runs the method it was built for.
    /// Off: the whole plant changes on the day it orders the machines.
    pub switch_by_level: bool,
    /// `econ::yearly::worth_switching` (docs/trades-1925.pt-BR.md): a farm or factory that loses
    /// money changes method when the other one loses clearly less. Off: only when the other one
    /// earns.
    pub switch_by_real_loss: bool,
    /// `econ::yearly::unsold` (docs/trades-1925.pt-BR.md, "Só moderniza quem vende"): a grain, maize
    /// or rice farm changes method only where the country runs and sells at least nine tenths of
    /// what those farms can grow, the bar a new farm already clears. A method the government
    /// ordered is not held. Off: a farm modernizes with its harvest unsold.
    pub staple_farms_switch_if_sold: bool,
    /// TR1 (`econ::yearly`, docs/trades-1925.pt-BR.md): a farm that weighs a machine counts as
    /// saved only the hands it pays: its peasants eat whether they work or not. Off: every hand
    /// a machine replaces counts as a wage saved.
    pub family_hours_unpaid: bool,
    /// TR1 (`data/economy/buildings.ron`, `under_switch`): the farm methods with a tractor use up
    /// the machinery and the fuel the US farm surveys of the 1950s find, by the land a level
    /// works. Off: about a seventieth of the machines and a tenth of the fuel.
    pub tractor_cost_by_source: bool,
    /// TR1 (`data/economy/buildings.ron`, `under_switch`): the tractor alone brings no harvest,
    /// only fertilizer and seed do. Off: it adds 30 % to the hand farm's.
    pub tractor_harvest_by_source: bool,
    /// TR1 (`data/economy/buildings.ron`, `under_switch`): the tractor frees 24 % of the hands of a
    /// farm worked with animals, as the farm surveys find. Off: 54 %.
    pub tractor_hands_by_source: bool,
    /// `econ::monthly::family_at_hand` (docs/trades-1925.pt-BR.md): a new farm level picks its
    /// method by the account of `family_hours_unpaid`, with the idle peasants of the state as its
    /// family. Needs `family_hours_unpaid`. Off: every hand of a new level costs a wage.
    pub new_level_family_hours: bool,
    /// AL11 (`war::arms`, docs/war.pt-BR.md, AL11): the control commission works only on the
    /// country's own territory, so a secret breach kept abroad (AL10) is found at the
    /// intelligence's rate, without the commission's factor. Needs `arms_abroad`. Off: the
    /// commission multiplies the chance wherever the breach is.
    pub commission_territory: bool,
    /// Support for the independence movement by community (`borders::independence`,
    /// docs/borders.pt-BR.md section 12, CM1 to CM5): in every colonial unit the cause is measured
    /// in each community (a citizen community has none), the movement's organization reaches the
    /// communities near its core, and a rival organization holds support back; the unit's support
    /// is the sum weighted by people. Needs `independence`. Off: one support by unit.
    pub community_support: bool,
    /// FN20, the colonial war's cost (`war::colonial::too_costly`; the owner's FN20,
    /// 2026-12-03): with `war`, a metropole without a player gives up a colonial war when the
    /// war costs it more a year (its men tied in the unit times its military spending) than the
    /// colony sends it. Off: it gives up only by its war support.
    pub colonial_cost: bool,
    /// FN20b, the colony's value (`borders::independence::colony_terms`; the owner's FN20b,
    /// 2026-12-03): with `colonial_cost`, the value the metropole weighs reads, besides the
    /// tribute, the captive market, the income of the colony's owners and that of its settlers.
    /// Off: the tribute alone.
    pub colonial_value: bool,
    /// NLD4, migration between the metropole and its colonies (docs/borders.pt-BR.md, "A Holanda
    /// de 1995", item 4): the internal move from a state of the metropole to a city of a colony
    /// of the same market, or back, weighs the distance between their centres of population as
    /// the migration between countries does (`demography::migration::distance_weight`). Off: the
    /// colony is next door.
    pub colony_migration_distance: bool,
    /// MC1, one road between the metropole and its colonies (docs/borders.pt-BR.md, "Uma estrada
    /// só"): the internal migration no longer crosses between them, to a city or to a frontier,
    /// and the metropole and the colonies rank their best-paying cities apart. Who crosses does
    /// it by the migration between territories (`demography::migration::plan`), with a passage,
    /// a cap and a diaspora. Off: both roads carry people.
    pub colony_one_road: bool,
    /// The computer as a gain in efficiency (`MethodDef::switch`, docs/research.pt-BR.md): the
    /// laboratory and the university get methods that use computers and make more research and
    /// teaching per worker (with the electronic computer, the personal computer and deep
    /// learning), and those technologies lose their own effect on research, so the gain comes
    /// through the methods. A country without computers keeps researching with the old methods.
    /// Acts when the data load. Off: the methods are not in the catalogue.
    pub computer_efficiency: bool,
    pub crisis: bool,
    /// FN12 (`shadow::AiCrisis`, docs/ai.pt-BR.md, "Mobilizar na crise"): in a crisis, a party
    /// without a player mobilizes while the demander's reachable power over the target side's is
    /// at least `mobilise_at` per mille of `war_ratio`, and demobilizes when no crisis keeps it
    /// and it is at no war. Needs `ai_crisis`. Off: the AI mobilizes only when the war opens.
    pub crisis_mobilise: bool,
    /// Customs duties (`econ::customs`, docs/trade.pt-BR.md, section 13): the tariff is
    /// collected by the treasury and makes imports dearer, and the 1925 rate of each country
    /// comes from `diplomacy.ron`, each by its datum in `purchases.ron` (`trade.customs`).
    /// Needs `trade_by_pair`. Off: the tariff only weighs on the choice between sellers.
    pub customs_duties: bool,
    /// Equipment bought abroad (`war::can_equip`): a country may equip a unit whose technology
    /// some country it trades with makes (industrial there), as the good is bought; under an
    /// embargo of every maker, or at war with them, it cannot. Off: only a technology diffused
    /// somewhere opens the purchase abroad.
    pub equip_abroad: bool,
    /// The servants' capacity to collect (`econ::levers::collection`, owner's decision O1): a
    /// region with fewer servants than the rule asks for collects that much less tax.
    pub fiscal_capacity: bool,
    /// The method the government fixes for a building kind (`econ::industry`, owner's decisions
    /// M1 and M2): every plant of the kind in the country moves to it at the yearly switch and
    /// new plants are built with it; never under `laissez_faire`. Off: the market chooses.
    pub fixed_methods: bool,
    /// The loop of the committed fund (`docs/economy.pt-BR.md`, "A causa medida"): the money a
    /// fund already promised counts the construction goods at base price, not at today's, and a
    /// maker of a construction good the market is short of is not held back by it, so a good
    /// that runs short no longer stops every new work, the maker's own included. Off: as before.
    pub construction_loop_fix: bool,
    /// The lock of the own input (`docs/confidence.pt-BR.md`, "O gargalo de ferramentas"): a
    /// method is refused when the market buys less than half of what it asks of an input; with
    /// this, an input the method also makes does not count, so the tool works that use tools
    /// can still be built and switched to when tools run short. Off: as before.
    pub own_input_fix: bool,
    /// The state's goods in the seed (`docs/confidence.pt-BR.md`, "A capacidade semeada e a
    /// falta de serviços"): the seed sized the plants for a goods budget without the deficit the
    /// debt rule allows, and the first week spends it, so paper, medicines and services ran
    /// short from January 1925. With this, the seed's budget is the first week's rule. Off: as
    /// before.
    pub seed_state_budget: bool,
    /// The opening at rest (`econ::opening`, docs/confidence.pt-BR.md, "A abertura em repouso"):
    /// the investment fund and the works under way of 1 January 1925 at the level the rules
    /// hold, and the plants sized for the works, the private debt's service, the central bank's
    /// new money and what households spend of their savings. Off: as before, a fund that spends
    /// all it receives on upkeep and no work under way, whose boom of works and its end lower
    /// the profits of 1925.
    pub opening_at_rest: bool,
    /// A poor state's schools (`econ::public::market_works`, docs/population.pt-BR.md, "A escola
    /// que nunca começa"): a school the month's education share cannot pay whole starts if it
    /// costs up to `econ::public::SCHOOL_MONTHS` of those shares, one at a time, and the state
    /// pays it as it goes up, out of the education share alone. Off: a level starts only when one
    /// month's share pays all of it.
    pub schools_on_account: bool,
    /// The method switches spread over the year (`docs/confidence.pt-BR.md`, "O gargalo de
    /// ferramentas"): each month a twelfth of the regions looks at its methods and pays the
    /// switches from what the fund has free that month, instead of every plant on 1 January
    /// with the whole free fund at once. Off: as before.
    pub gradual_switches: bool,
    /// The split of the state's goods budget in the seed (`docs/confidence.pt-BR.md`, "A divisão
    /// do orçamento do Estado"): the seed buys what week 1 buys, the forces' upkeep first out of
    /// the military share the AI fixes (or the basket's), the rest of it in the military basket,
    /// and the civilian goods the civilian share by the basket's weights. Off: the basket's fixed
    /// weights, as before.
    pub seed_state_split: bool,
    /// The peace dividend (the owner's DP1, `econ::public::DividendRule`): what the military
    /// share the government fixed is below the rule's weight is not spent on the civilian goods;
    /// part lowers the taxes, the rest stays in the treasury for the public works. Off: the
    /// civilian goods take the cut.
    pub peace_dividend: bool,
    /// 1a, the army in peace by the class (`war::ByClassRule`, docs/war.pt-BR.md, "Forças em
    /// paz"): a law of conscription adds its conscripts (the class it takes times the months of
    /// service) one class a year, in place of scaling the 1925 army by the law's effect over
    /// 1925's (which made a volunteer army 15 to 40 times larger at once). Off: as before.
    pub peace_army_by_class: bool,
    /// 2a, the first peace waits (`war::support`, `ask_weeks`): a country entering a war waits
    /// the weeks between two proposals before its first, so the front decides before the table.
    /// Off: it may ask in its first week, and the side declared on at a third of the enemy's
    /// combat power (IA14) asks at once, which ended the wars of the full profile in 7 to 21
    /// days (docs/calibration-war.pt-BR.md).
    pub peace_ask_wait: bool,
    /// Only an agreement of the war itself ends it (`war::fight::peace_signed`), with `war`: one
    /// signed after the war began, or that same day if it gives the war's demand. Off: any
    /// agreement the two leaders signed in the seven days, a pact signed before the war included.
    pub peace_of_the_war: bool,
    /// The levels of mobilization (`war::levels`, `data/military/peace.ron`, `mobilization`): a war
    /// calls up a share of the reserve and may take a share of GDP by its size. Off: every war
    /// calls up the whole reserve and may take half of GDP.
    pub mobilization_levels: bool,
    /// The fire of a segment and the week's losses in one rounding (`war::fight::fire_part`,
    /// `take_men`), with `war`. Off: the share of the army is rounded to a thousandth first, so a
    /// segment with under one man in 2,000 of the army has no fire, and losses that small never
    /// leave the formations.
    pub exact_front_fire: bool,
    /// 3b, the refill by the class (`war::ByClassRule::refill`, with `peace_army_by_class`): the
    /// men a January brings in, the class that leaves and the growth together, are at most the
    /// share of the class the law takes. Off: 1a's step bounds only the net change, and an army
    /// halved by a war came back whole the next January (China 1998: 4.97 to 9.15 million).
    pub peace_refill_by_class: bool,
    /// C2, private debt as a stock (`econ::private_debt`, `docs/confidence.pt-BR.md`): what the
    /// banks lend the investment fund out of the idle savings is a loan with interest (the bond's
    /// rate plus a bank premium) and a term, paid back to the savers; nominal, so deflation
    /// raises it. Off: the lending is a flow that leaves no trace.
    pub private_debt: bool,
    /// C3, the confidence (`econ::confidence`, `docs/confidence.pt-BR.md`): investors', banks'
    /// and households' confidence per market, rising slowly in calm and falling at once with a
    /// loss, a panic past a threshold that fragility lowers, the bank run without deposit
    /// insurance or a lender of last resort, and the contagion through debts; it moves the
    /// hurdle, the banks' lending, the bonds the households buy, the savings lent abroad and the
    /// precautionary saving. Off: none of them moves.
    pub confidence: bool,
    /// The confidence's dead band (`econ::confidence`, `docs/confidence.pt-BR.md`, "A faixa
    /// morta"): a month's loss up to `deadband` of `data/economy/confidence.ron` takes no
    /// confidence away, and above it only the excess does, so a small fall of profit or a point of
    /// unemployment is the cycle's noise, not a panic. Needs `confidence`. Off: every loss counts
    /// whole.
    pub confidence_deadband: bool,
    /// The share market (`econ::shares`, `docs/confidence.pt-BR.md`, "A bolsa"): one price of the
    /// shares per country, pushed by the last twelve months' gains and by loans against shares,
    /// and turned by the cap of those loans and by the interest. Its falls count as losses of the
    /// investors, of the banks that lent and of the families that hold shares. Needs
    /// `confidence`. Off: no share has a price.
    pub share_market: bool,
    /// The mood of the share market (`econ::mood`, `docs/confidence.pt-BR.md`, "O humor"): how
    /// many buyers are hopeful and how many afraid, by the news, by the other countries and by
    /// the majority, which weighs more after a fright. It adds to what moves the price of the
    /// shares and to nothing else. Needs `share_market`. Off: only the last year's gains and the
    /// loans move the price.
    pub market_mood: bool,
    /// The confidence's contagion pulls toward the lower level (`econ::confidence::step_with`,
    /// `docs/confidence.pt-BR.md`, "O contágio que prende em −1000"): a market moves toward the
    /// confidence of its creditors, its debtors and the world's mean when they lie below its own,
    /// by the same weights. Needs `confidence`. Off: the contagion adds their level every month,
    /// and a world all at −1000 stays there.
    pub contagion_pull: bool,
    /// Fear keeps money (`docs/confidence.pt-BR.md`, "A contração da demanda de 1929"): the
    /// precautionary saving stays with the households instead of going to the investment fund the
    /// same week, and the investors' fear holds back the fund's money for new works and methods.
    /// Needs `confidence`. Off: a panic builds more.
    pub fear_keeps_money: bool,
    /// Tier 1 (food, fuel, clothes, a roof) is met as far as its own goods were found
    /// (docs/population.pt-BR.md, "Fome é falta da camada 1"). Off: by what was found of the
    /// whole basket, so that a shortage of banking or of services kills as hunger does.
    pub basics_by_own_goods: bool,
    /// The profit of the state's own firms reaches the treasury once (`econ::week`,
    /// docs/war.pt-BR.md, "O lucro da empresa do Estado saía do fundo"): the investment fund, which
    /// never received it, no longer pays it, nor gains by their loss. Off: the fund loses each
    /// week what those firms earn, and gains what they lose.
    pub state_firm_profit_once: bool,
    /// MT1 a (`economy::UpkeepRules::spare_ceiling_loose`, docs/economy.pt-BR.md, "A manutenção
    /// como reposição"): households spend what is left of their income after saving, whatever
    /// multiple of their needs it reaches. Off: what is above `spare_ceiling` times the upper
    /// needs goes to the investment fund.
    pub households_spend_spare: bool,
    /// FX1 (`economy::BuildingDef::capital_years`, docs/economy.pt-BR.md, "O custo da obra por
    /// prédio"): a new level costs the years of its value added that its own trade ties up. Off:
    /// three years for every building.
    pub cost_by_building: bool,
    /// MT1 b (`econ::last_plant::mend`, same section): the fund pays by month for what the
    /// private plants wear out, before any new work, and buys no general upkeep. Off: it spends
    /// 3 % of itself a week on upkeep that mends no plant, and the plants wear out in January.
    pub upkeep_replaces_wear: bool,
    /// CZ1 (`research::UnderSwitch`, same document, "A obra mecanizada e a técnica"): mechanized
    /// construction waits for the technology that lists it. Off: any builder may take it up from
    /// 1925 on.
    pub mechanized_works_by_technology: bool,
    /// Each lever of the player's country is the player's, its folder's or the law's
    /// (`delegation`, `docs/delegation.pt-BR.md`). So far money and trade: an autonomous central
    /// bank sets its own rate, and the government's stays aside until the bank answers to the
    /// treasury again. The trade folder moves the points by partner by the AI's rule
    /// (`ai_economic_pressure`), and embargoes and devaluations (`ai_currency`) come as offers to
    /// sign. Off: the government's rate holds with any bank, and nothing moves or is offered.
    pub folder_delegation: bool,
    /// Children per woman before the fall (docs/fertility-schooling.pt-BR.md, section 7): the
    /// states of the countries in `data/scenario/1925/fertility_before_fall.ron` have their own
    /// level instead of 6.5. Off: 6.5 everywhere.
    pub fertility_before_fall: bool,
    /// NE1-B (docs/fertility-schooling.pt-BR.md): of the weight schooling has on births, the gain
    /// since the start keeps 0.20 and the other 0.37 follows the custom of small families, which
    /// climbs over a generation towards how far the state's language families have gone. Off:
    /// schooling alone weighs 0.57.
    pub fertility_custom: bool,
    /// NT1 (docs/fertility-schooling.pt-BR.md, section 6): in the countries whose fertility was
    /// already falling, the custom of small families starts where the children per woman of 1925
    /// (`data/scenario/1925/fertility.ron`) put it. Needs `fertility_custom`. Off: it starts at
    /// the mothers' schooling everywhere.
    pub fertility_start_1925: bool,
    /// VP1 (docs/population.pt-BR.md): the countries whose life expectancy of 1925 is known from
    /// statistics (`data/scenario/1925/life.ron`) start at it. What it adds to the health of the
    /// rule fades over a generation; what it takes, over five years. Off: every country starts at
    /// the life its comfort, schooling and food give.
    pub life_start_1925: bool,
    /// H8, the starting rule "historical pressure" (`historical_pressure`;
    /// `docs/history-rails.pt-BR.md`, "Regras de partida", HR11): switches H2 to H7 on together
    /// (`casus_belli`, `characters`, `history_agendas`, `history_entries`, `history_pressure`,
    /// `history_war_push`). Only this configuration is meant to follow the century; off, the
    /// history follows the simulated causes alone, with no promise of a historical result.
    pub historical_pressure: bool,
    /// H2, historical entries that measure (`history_entries`, `data/history/entries.ron`,
    /// `docs/history-rails.pt-BR.md`): each entry opens in its window when its condition holds,
    /// records the month each milestone comes and closes; nothing else reads it yet. Off: no entry
    /// is followed.
    pub history_entries: bool,
    /// H3, the historical pressure (`history_pressure`, `data/history/pressure.ron`,
    /// `docs/history-rails.pt-BR.md`): an open historical entry multiplies the margin of the
    /// movements it pushes, up to as much again, by its proximity to the entry's preconditions
    /// and its window; a zero margin stays zero. Needs `history_entries`. Off: no factor.
    pub history_pressure: bool,
    /// H5, the popular pressure (`history_pressure::war_push`; `docs/history-rails.pt-BR.md`,
    /// "Casus belli e pressão popular"): an open entry's war milestone not reached yet adds its
    /// historical pressure to the value of the AI's demand on the target (IA13) and to the gain
    /// of entering a war against it (FN11), named `push` in the record; it never touches the
    /// result. Needs `casus_belli`, `history_entries` and `history_pressure`. Off: no term.
    pub history_war_push: bool,
    /// HS1 (docs/land-people.pt-BR.md, section 5): where few mothers went to school, hospitals
    /// free 23 % of the medicine that does not arrive by campaigns, and schooling the rest. Off:
    /// either of the two frees it all.
    pub hospital_needs_school: bool,
    /// H6, the agendas of wave 1 (`agendas`, `data/history/agendas.ron`;
    /// `docs/history-rails.pt-BR.md`, "IA estratégica", HR14): an agenda of GER, ITA, JAP, SOV,
    /// USA, GBR, FRA or CHN holds while its condition holds and adds a named term (`agenda`) to
    /// the value of IA13's demand and FN11's war against its targets, to IA15's drive to rearm,
    /// and to the hostility by which IA16 chooses the main enemy; it never picks the action.
    /// Off: no term.
    pub history_agendas: bool,
    /// The fractions of a birth and of a death are kept for the next month
    /// (`crate::remainders`, docs/rounding.pt-BR.md). Off: they are dropped, and small territories lose few people.
    pub carry_vital_rest: bool,
    /// H4, the casus belli (`war::casus_belli`, `relations.ron`, `casus_belli`;
    /// `docs/history-rails.pt-BR.md`, HR1 and HR2): a cause, an open claim or an open entry's
    /// war milestone gives a casus belli; a demand without one costs general reputation (with
    /// `reputation`) and a grudge of the others that enters the hostility and fades. The AI
    /// (IA13) counts the reputation in its cost. Loads the relations' data. Off: the casus belli
    /// is the cause alone and a demand without one costs nothing (W1).
    pub casus_belli: bool,
    /// H7, historical characters (`characters`, `data/history/characters.ron`,
    /// `docs/history-rails.pt-BR.md`): each appears with a chance of 1/24 a month in its window
    /// while its condition holds, dies with its country's mortality, and a head of government
    /// fills the country's slot. H7b, the effects: a living agitator leads its movement and adds
    /// `polity::AGITATOR_SHARE` of the margin of a cause that holds (`Enactor::Led`); a group
    /// leader moves its group's backing of its laws; a seated head adds to the legitimacy. Off:
    /// no character is followed.
    pub characters: bool,
    /// The state builds industry (`econ::industry`, owner's decisions E0 to E4): a productive
    /// level the treasury paid for (`AddWork`) is the state's, its share of the profit or loss
    /// goes to the treasury, it does not close for losses (only the player closes it,
    /// `CloseStateLevels`), and it wears out as any, the treasury replacing it. Off: the level joins the plant as a private one.
    pub state_industry: bool,
    /// CF1, the fleet's fuel (`war::fleet_fuel`, docs/war.pt-BR.md, "Combustível da esquadra"):
    /// the first generation of the coal-fired ships burns part of its fuel as coal, a navy at its
    /// station burns more the farther it is from its own ports, and short of the fuel its market
    /// delivers it fights worse. Needs `forces`; the distance and the combat, `war`. Off: every
    /// ship burns the oil of `units.ron` and fights with full fuel.
    pub fleet_fuel: bool,
    /// The player's fleet missions (`war::sea::FleetMission`; docs/war.pt-BR.md, "Comando da
    /// frota pelo jogador"): the whole navy holds a zone, blockades an enemy or stays in port.
    /// Read with the rules. Off: every navy follows the natural rule.
    pub fleet_missions: bool,
    /// FN4, the forces age (`war::aging`, docs/war.pt-BR.md, "As forças envelhecem (FN4)"):
    /// ships serve 20 years and aircraft 8, then retire; they no longer move to a newer
    /// generation in place, and the AI replaces what retired in the newest it can equip. Off:
    /// the 1925 fleets and air forces never leave and modernize in place.
    pub force_aging: bool,
    /// Armed forces in peace (`war`, docs/war.pt-BR.md, "Forças em paz"): the soldiers are the
    /// men of the formations. Off, the old rule of `data/military/peace.ron` (`soldiers`).
    pub forces: bool,
    /// The armies of 1925 that `forces.ron` leaves out (`data/scenario/1925/forces_minor.ron`): the
    /// standing forces of 18 countries, from The Statesman's Year-Book and, for Ethiopia, its own
    /// sources. Read at load. Off, and for the countries still without a source: no army.
    pub forces_1925_minor: bool,
    /// The quality of the armies of 1925 (`war::forces::apply_quality`, the owner's IA8): each army
    /// starts with the equipment its defence budget per soldier bought (the League's Armaments
    /// Year-Book 1924, in dollars at the League's rates) and the
    /// training its men's literacy gives. Off: every army of 1925 fully equipped and trained.
    pub forces_1925_quality: bool,
    /// GV3 (`war::training`, docs/war.pt-BR.md, "O treino melhora por classe"): with
    /// `forces_1925_quality`, each army keeps the training of 1925 as its standard, and the
    /// standard moves each January, a class at a time, toward what the recruits' schooling allows,
    /// at the pace of the budget per soldier. Off: every army is fully trained within months.
    pub training_by_class: bool,
    /// The standard of 1925 (the owner's IA10, `war::forces::Standard`): with
    /// `forces_1925_quality`, the 1925 share of each army's land equipment is what the peace rule
    /// makes good, until the army moves to a newer generation or reaches the doctrine. Off: the
    /// budget refills every army to the full equipment within `replace_weeks`.
    pub forces_1925_standard: bool,
    /// N8 by the burst (`war::nuclear_use::fallout`, Glasstone and Dolan, ch. IX): a countervalue
    /// strike bursts in the air over the cities and leaves `fallout_air` of a ground burst's
    /// local fallout; a counterforce strike bursts on the ground. Off: every strike as a ground
    /// burst.
    pub fallout_by_burst: bool,
    /// N11, the late deaths of the fallout (`war::late`, docs/war.pt-BR.md, "Mortes tardias pela
    /// precipitação (N11)"): each year the fallout of a region commits some of its people to a
    /// death by cancer, and the stock of committed deaths comes out over the years. Off: the
    /// fallout takes only productivity.
    pub fallout_deaths: bool,
    /// The contract and the expropriation of foreign plants, and the colony's plants that stay
    /// the old metropole's at independence (`foreign_stakes::january`, `colonial_stakes`,
    /// docs/foreign-capital.pt-BR.md, step 4a).
    pub foreign_contract: bool,
    /// Capital crosses borders (`econ::monthly::abroad`, docs/foreign-capital.pt-BR.md): the
    /// funds build abroad with what they have left at home; the stakes and the weekly
    /// remittance follow from what they build.
    pub foreign_flow: bool,
    /// Technique through the foreign plant (`docs/foreign-capital.pt-BR.md`, C5): imitation and
    /// diffusion of a technology run faster where foreign owners hold the levels it serves.
    pub foreign_technique: bool,
    /// Fronts drawn by the player and divisions sent one by one (`war::fronts`, docs/war.pt-BR.md,
    /// "Frentes desenhadas", the owner's FR1 to FR11): only the player's country; the AI keeps the
    /// rule of before.
    pub fronts: bool,
    /// The gold standard's regimes and rule (`econ::gold`, docs/state.pt-BR.md, gold standard
    /// slice 3): who is on gold in 1925 and at what parity (`data/economy/gold.ron`), the cover
    /// rule that raises the rate and withdraws money, exits by the floor and by contagion,
    /// returns by the AI's rule, and the loss of who holds a falling currency. Needs
    /// `payments_settle`; off (or without it) every currency floats as before.
    pub gold_standard: bool,
    /// DT1, the central bank by cause (`econ::bank`, docs/state.pt-BR.md): a bank is autonomous
    /// while its country is on gold, after an inflation above 20 % a year that fell, or after
    /// twelve years with most neighbours autonomous; leaving gold with no other door open, or a
    /// war, gives it back to the treasury. Off: every bank turns autonomous in 1990 or after a
    /// year above 200 %, and stays so.
    pub central_bank_by_cause: bool,
    /// GC8, the guerrilla grows where the garrison is short (`war::colonial`, docs/war.pt-BR.md):
    /// the irregulars of a colonial war recruit faster by the share of the unit's people that
    /// lives where the metropole's men fall short of the O3 cover. Read with the rules. Off: the
    /// recruitment of before.
    pub guerrilla_garrison: bool,
    /// The colony fights on (`war::colonial`), with `war` and `ai_peace`: a colony in revolt does
    /// not ask for peace because the metropole's whole army is stronger; it loses with no one
    /// under arms, by its own war support, or when its government falls. Off: it surrenders in
    /// its eighth week, before the war weighs on the metropole.
    pub colony_fights_on: bool,
    /// A revolt opens its war whatever the day (`war::colonial::open`), with `war`. Off: one that
    /// falls on a Monday, the day the forces run, opens none, and the colony goes free without a
    /// fight.
    pub colonial_war_any_day: bool,
    /// The metropole holds the first port of a colony in revolt even with no soldier there
    /// (`war::colonial::partition`), with `war`. Off: without a garrison the whole unit goes, the
    /// port included, and the metropole has nowhere to land its men.
    pub colony_port_held: bool,
    /// GC6, the loyal local forces (`war::colonial::local_forces`): with `community_support`, the
    /// loyal communities of a unit at colonial war raise local forces that count in the
    /// metropole's garrison at half a soldier. Off: only the metropole's men count.
    pub loyal_local_forces: bool,
    /// The technology `helicopter` (1936/1942; docs/war.pt-BR.md, "Helicóptero"): the helicopter units
    /// need it, and air assault needs it with `gas_turbine`. Read at load (the tree and
    /// `war::load`). Off: no such technology, and the helicopter units need `gas_turbine`.
    pub helicopter: bool,
    /// The household fuel the countryside gathered (`econ::biomass`, `data/economy/biomass.ron`):
    /// rural households buy only the part of their fuel they did not gather (firewood, dung,
    /// straw), each country's 1925 share falling as it grows richer. Acts on the week and when
    /// the world is made (`GameData::new_world`). Off: every household buys all its fuel.
    pub household_biomass: bool,
    /// Independence by movement (`borders::independence`, docs/borders.pt-BR.md section 11):
    /// colonial units demand, the metropole answers by account, a refusal can end in revolt.
    pub independence: bool,
    /// The influence's trade and investment channels (`influence::Ties`, docs/influence.pt-BR.md
    /// 13c) read trade by pair and the foreign stakes. Off, both stay dormant.
    pub influence_ties: bool,
    /// Jobs follow use (`econ::monthly::LAYOFF_PER_MONTH`): a plant that sells less than it
    /// could make lays off part of its crew each month. Off, every level employs its full crew
    /// whatever it sells.
    pub jobs_follow_use: bool,
    /// The laid off wait for a job (`econ::monthly::Labour::laid_off_wait`,
    /// docs/depression.pt-BR.md, "O demitido espera"): a plant keeps its whole crew down to 90 %
    /// of use, and whoever it lays off does no street work, and counts as unemployed, until a
    /// plant hires again or, 4 % a month, until the street is what he does. Needs
    /// `jobs_follow_use`; without it, nothing happens. Off: the laid off are on the street the
    /// same month.
    pub laid_off_wait: bool,
    /// FN3, the range of the nuclear launchers (`war::range`, docs/war.pt-BR.md, "Alcance dos
    /// lançadores"): each launcher type and generation reaches so many km from the country's
    /// states and the bases its agreements give it, the missile submarine from any coast; the
    /// balance counts only the launchers that reach the other side's capital. Off: every launcher
    /// reaches.
    pub launcher_range: bool,
    /// FN6, the staff school as a line of the military budget (`docs/war.pt-BR.md`, "Escola de
    /// estado-maior"): the government fixes a share of the military budget for its officers'
    /// schooling (`GameCommand::SetOfficerSchool`), bought in services before the rest; the class
    /// of each year leaves the schools faster or slower by that share, and an army without a
    /// recorded tradition founds one. Off: the schooling runs by the rule, at no cost.
    pub officer_school: bool,
    /// The overlord defends its subject (`docs/treaties.pt-BR.md`, section 7): when the bundle of
    /// the subject's grade holds a defence given by the overlord, a war or a demand against the
    /// subject calls the overlord in, as a defence agreement would. Read from the bond of the
    /// day, so it ends with it. Needs `crisis`. Off: the overlord of 1925 is never called.
    pub overlord_defends: bool,
    /// The record of each line of the ledger of debts between governments (`treaty::Ledger`,
    /// docs/treaties.pt-BR.md): what was paid and written off, and a line that ends stays in
    /// `Ledger::closed`. Off, a line that ends leaves the ledger and nothing is recorded.
    pub ledger_record: bool,
    /// FN18, the lost territory feeds politics (`relations::lost_territory`,
    /// docs/relations.pt-BR.md, "Território perdido"): each January the indicator
    /// `lost_territory` of the metropole is the 1925 land another holds and the country's people
    /// in a neighbour's metropole, per mille of its people, so `revisionism` grows where it and
    /// the unemployment pass their bars. Read at load (`data/diplomacy/relations.ron`). Off: the
    /// indicator is not measured and the movement does not grow.
    pub lost_territory: bool,
    /// Stocks by market (`econ::stock`, owner's decision U4): a storable good that finds no
    /// buyer is kept, up to some weeks of the market's output, and offered again with the next
    /// week's; its price does not fall below a floor. Off: what is not sold is lost.
    pub market_stock: bool,
    /// Monuments built by decision (`crate::monuments`, `data/history/monuments.ron`,
    /// docs/monuments.pt-BR.md): the country that owns the state of a monument may build it once,
    /// as a public work of the building `monument`; the AI does so inside its window, at peace,
    /// with the money at hand. Read at load too (the building's place in the catalogue). Off: no
    /// monument begins.
    pub monuments: bool,
    /// The reach of the mass media (`media`, slice 1; owner's decision MD1, reach measured): each
    /// country's newspapers, radio and television sets and internet users per thousand people as
    /// gradual stocks, and the share they reach (the indicator `media_reach`). Off: nothing is
    /// measured and the indicator stays unmeasured.
    pub media: bool,
    /// What the mass media do (`media`, slice 2, in draft: the owner's MD2, MD3 and MD6 at the
    /// recommended answer): movements grow faster where free media reach and slower where the
    /// state's do, the pressure the state's media hold back feeds the movement for a change of
    /// regime; the state's media add to war support and the free media hasten its move; the
    /// internet weakens censorship. Needs `media`. Off: the media are measured and read by
    /// nothing.
    pub media_effects: bool,
    /// MF5b (`war::grievance`, docs/ai.pt-BR.md, "O neutro prejudicado pelo bloqueio"): the
    /// submarines that raid an enemy's trade (MF5) sink the neutrals' merchant ships, by the
    /// raiders' submarines, and each thousand tonnes a neutral loses adds to its grievance
    /// against the raider. Needs `blockade_grievance`. Off: the raid only cuts.
    pub merchant_grievance: bool,
    /// The negotiation table (`treaty_table`, docs/treaties.pt-BR.md section 13): proposals
    /// answered by the AI in the first week by the same account the player sees, counters, and
    /// denunciations. Off: proposals wait on the table and nothing is answered.
    pub negotiation: bool,
    /// Works and occupied land (`econ::construction::held`, docs/war.pt-BR.md, "Funções que
    /// faltam à guerra", 3): the owner starts no work in a region it does not hold (private,
    /// public, a state firm, a request or a fund from abroad), and the works there wait in the
    /// queue, embargoed, until the land comes back; the occupier builds nothing. Off: the owner
    /// builds wherever its regions are, held or not.
    pub occupied_works: bool,
    /// The resistance in occupied land as a political movement (`war::resistance`,
    /// docs/war.pt-BR.md, "A resistência na terra ocupada (FN7)"): in each occupied region the
    /// share of the people who back the resistance follows their hostility a little each week,
    /// a part of them take up arms, the garrison needed grows with the armed and they ambush it.
    /// Off: the hostility alone, as before.
    pub occupation_resistance: bool,
    /// The occupier's works (`econ::occupier`, docs/war.pt-BR.md, "Obras do ocupante (OC1)"),
    /// with `occupied_works`: in the foreign regions it holds, an occupier builds railways and
    /// roads, paid by its treasury with its construction points; a finished level is the land's
    /// and stays with whoever keeps the region at the peace. Off: the occupier builds nothing.
    pub occupier_works: bool,
    /// Settlement in money and reserves (`econ::payments::settle`, docs/state.pt-BR.md, gold
    /// standard slice 2): each week goods and services move between the pools, the balance
    /// moves the reserves (gold and foreign exchange, from the 1925 stocks of
    /// `data/economy/reserves.ron`), and new gold from the mines joins them. Off: trade moves no
    /// money between countries and nobody holds reserves.
    pub payments_settle: bool,
    /// Radium (U4, docs/war.pt-BR.md, "Passo 3"): the uranium mines work for radium, which the
    /// hospitals take, and the uranium comes out as a by-product. Read at load: off, the good
    /// and its place in the methods are left out of the catalogue, which is then main's.
    pub radium: bool,
    /// Railways by their lines (`econ::setup`, `data/economy/rail.ron`): the 1925 railways are
    /// sized to what each country's lines carried, and the rest of the demand for transport goes
    /// to traditional transport (carts, pack animals, porters, river boats), which burns no coal;
    /// nobody builds new levels of it, and they wear and close as railways and roads come. It
    /// acts when the world is made (`GameData::new_world`): set it in `data/rules.ron` or
    /// `BF_RULES`. Off: every railway is sized by the whole demand for transport.
    pub rail_by_line: bool,
    /// The relations' measures (`relations`, docs/ai.pt-BR.md, slice 1): power (the CINC),
    /// lost territory, hostility by pair, threat and role, read only, for the interface. Read
    /// at load (`data/diplomacy/relations.ron`). Off: not loaded.
    pub relations: bool,
    /// The reputation of each country's breaches (`treaty::Reputation`, docs/treaties.pt-BR.md
    /// 9.4, owner's decisions P1–P3): a breach weighs on the reputation of its kind, a tenth of
    /// it is forgotten each year, a change of regime halves the security one, and the table
    /// discounts each promise by it. Off: breaches are recorded and give causes, nothing more.
    pub reputation: bool,
    /// The reserve by cohort (`war::reserve`, docs/war.pt-BR.md, item 9): the class that ends
    /// its service joins the reserve each January, the cohorts lose training and age out, the
    /// mobilization calls the youngest first, and the player sets the length of service
    /// (`SetServiceMonths`). Read at load (`GameData::war_rules`). Off: the reserve of 1925, as
    /// before.
    pub reserve_cohorts: bool,
    /// GC7, the resettlement of a colonial war (`war::resettle`, docs/war.pt-BR.md): the player
    /// moves the rural people of a state of the unit into guarded villages; the movement
    /// recruits less from them, at a cost in money, lives and the new country's support. Read
    /// with the rules. Off: the order is kept and does nothing.
    pub resettlement: bool,
    /// FN21 (`war::mobilise`, docs/ai.pt-BR.md, "O revisionismo no impulso"): the IA15 drive
    /// adds the support of the `revisionism` movement (FN18) times `revisionism_weight`. Needs
    /// `ai_mobilise`. Off: the drive is the budget's alone.
    pub revisionist_drive: bool,
    /// TG1, the metropole's rival in a colonial war (`war::rival_aid`, docs/war.pt-BR.md): with
    /// `war`, each month the country without a player most hostile to the metropole sends the
    /// new country's irregulars arms from its own stocks and presses the metropole, whose war
    /// support falls; it never joins the war.
    pub rival_aid: bool,
    /// Schooling by cohort and level and the adult literacy campaign (`demography::education`,
    /// docs/population.pt-BR.md, "Ensino por coorte"). Off, literacy follows the economy's yearly
    /// rule; a world that already has schooling keeps it.
    pub schooling: bool,
    /// Scorched earth (`war::scorch`, docs/war.pt-BR.md): a country that ordered it burns a
    /// share of each region that falls to the enemy, industry first (`SetScorchedEarth`). Read
    /// with the rules (`GameData::rules_with`). Off: the order is kept and does nothing.
    pub scorched_earth: bool,
    /// I2, self-rule by owner and bond (decision of 2026-11-18; `docs/borders.pt-BR.md`, "Ligar
    /// a regra"): the metropole's self-rule holds for its units of the same bond
    /// (`data/borders/colonial_bonds.ron`: crown colony, protectorate, mandate, integrated), not
    /// by the law for every colony. Read only with `independence`. Off: the law `trusteeship`.
    pub self_rule_by_bond: bool,
    /// LM1 (docs/borders.pt-BR.md, "Leis do país novo"): a country born of a secession starts with
    /// a volunteer army instead of the conscription law of its old owner; `ai_mobilise` raises the
    /// law if a threat lasts. Off: it keeps the old owner's law.
    pub born_volunteers: bool,
    /// NLD3, the debt at a secession (docs/borders.pt-BR.md, "Dívida na separação"): the public
    /// debt follows the income of every state that leaves, colonies included, as Indonesia took
    /// its share at the Round Table of 1949. Read with the rules (`GameData::rules_with`). Off:
    /// only the metropole states take debt, and a colony is born without.
    pub secession_debt: bool,
    /// NLD2, trade preference after a secession (docs/borders.pt-BR.md, "Comércio preferencial
    /// depois da separação"): a country born of a secession and its old owner buy from each other
    /// as from home at the separation, and the preference falls in a straight line to none in
    /// `econ::trade::SECESSION_PREFERENCE_MONTHS` (the Commonwealth's preferences, the franc
    /// zone). Needs `trade_gross` and `trade_by_pair`. Off: as any pair.
    pub secession_trade: bool,
    /// I1, self-rule slows the independence movement and does not end it
    /// (`docs/borders.pt-BR.md`, "Ligar a regra"): the bound of the cause's self-rule condition
    /// (`colonial_self_rule` at most 400) rises with the unit's literacy by
    /// `self_rule_per_literacy` of `data/borders/independence.ron`. Read only with
    /// `independence`. Off: the bound of `movements.ron`.
    pub self_rule_literacy: bool,
    /// The strategic AI's crisis and war in shadow (`shadow`, docs/ai.pt-BR.md, slice 4): every
    /// month the countries without a player weigh demands, answers and declarations and only
    /// record them, outside the save; the world is untouched. Read with the rules
    /// (`GameData::rules_with`). Off: nothing runs.
    pub shadow_ai: bool,
    /// The wage floor of a small market (`econ::monthly::MIN_HANDS_FOR_A_WAGE`): a market with
    /// too few plant workers to have a wage of its own reads the lowest of the others.
    pub small_market_wage_floor: bool,
    /// NLD1, the goods that do not travel settle apart (docs/borders.pt-BR.md, "A Holanda de
    /// 1995", item 1; `econ::split`): services, finance, construction, telecommunications and
    /// electricity once it flows across the country (`GoodDef::split`) clear in the metropole and
    /// in the colonies of a market separately; what each part leaves serves the country-wide
    /// buyers. Off: they clear across the market, and a colony's demand is the metropole's.
    pub split_nontradeables: bool,
    /// NLD1b, the country-wide buyers settle apart too (docs/borders.pt-BR.md, "Os não
    /// comerciáveis por parte do mercado"): with `split_nontradeables`, the demand of the state,
    /// the works and upkeep for the split goods weighs on the metropole's and the colonies' prices
    /// by their people's income (`econ::split::clear`); they still buy from what both parts leave
    /// over. Off: by each part's supply.
    pub split_state_buyers: bool,
    /// FN1, the supply by the path (`war::supply_path`, docs/war.pt-BR.md, "Suprimento: o que
    /// chega à frente"): with `war`, what reaches each front is what the route from the capital
    /// (or a port, overseas) through the states the country controls carries, by the transport
    /// of each state, times the ammunition the market delivered. Read with the rules. Off: the
    /// ammunition alone.
    pub supply_path: bool,
    /// ES1 (docs/tax-floor.pt-BR.md): a tax cut made with cash to spare is weighed against the
    /// revenue at the historical rates and taken back a step a year once the cash is at the
    /// reserve. Off: the cash is weighed against the revenue the cut left, and it stays cut.
    pub taxes_climb_back: bool,
    /// docs/tax-floor.pt-BR.md, section 6: a tax rise comes down a step a year to the historical
    /// rates once interest is cheap, the debt small and the cash at the reserve. Off: it comes
    /// down only with the cash half again above the reserve, which public works seldom leave.
    pub taxes_come_down: bool,
    /// FN17 (`war::ai_orders`, docs/war.pt-BR.md, "A IA encomenda navios e aviões"): each January
    /// a country without a player orders new ships and aircraft with `threat_share` of the room
    /// over its needs times its threat ratio (that room over the IA5 peace ceiling), instead of
    /// the fixed `share`. Needs `ai_budget`. Off: the fixed `share` (0 in the data).
    pub threat_orders: bool,
    /// Trade by pair (`econ::trade`, docs/trade.pt-BR.md): each buyer splits what it seeks among
    /// the sellers by the cost of arrival. Off, the world pool shares trade pro rata.
    pub trade_by_pair: bool,
    /// The treaties of 1925 in force as agreements (`treaty::TreatyState::seed_1925`,
    /// docs/treaties.pt-BR.md, "acordos em vigor"): their continuous clauses are what a crisis
    /// reads to call third parties, and what a breach is recorded against. Off: only the
    /// agreements signed in play are kept.
    pub treaties_in_force: bool,
    /// The agreements of 1925 end on the date already fixed or promised when the game starts
    /// (`diplomacy::Treaty::term_end`, docs/treaties.pt-BR.md, "O prazo previsto"), and an
    /// agreement whose every clause passed its end leaves the list. Needs `treaties_in_force`.
    /// Off: they last until someone denounces them.
    pub treaty_terms: bool,
    /// The treaties already signed when the game starts and not yet in force enter on their date
    /// (`treaty::Agreement::entering`, docs/treaties.pt-BR.md, "Assinado antes de 1925"): of the
    /// scenario, the Nine-Power Treaty. Needs `treaties_in_force`. Off: they never enter.
    pub signed_treaties_enter: bool,
    /// The payments between governments that a treaty signed by the start date already fixed for
    /// later years change on their date (`treaty::annuity_steps`, docs/treaties.pt-BR.md, "Os
    /// degraus da anuidade"): of the scenario, the Dawes plan's. A line whose payment an
    /// agreement changed is no longer moved. Off: the first year's payment lasts.
    pub annuity_steps: bool,
    /// NU1, the umbrella by the war's direction (`war::balance`, docs/war.pt-BR.md, "O
    /// guarda-chuva e a direção da guerra"): in the war a country declares, or the crisis where
    /// it demands, the bomb of an ally that only defends it does not count in the balance; only
    /// the allies that would join its attack do. The umbrella (N9) holds for the side attacked.
    /// The AI reads the same balance (IA13, FN11, N-IA). Off: each side counts its protectors.
    pub umbrella_direction: bool,
    /// Services across a customs union in force (`econ::week::union_services`,
    /// docs/trade.pt-BR.md, section 12): between two countries bound by the customs union
    /// clause of an agreement in force (`TreatyState::customs_unions`), services and finance
    /// trade by pair like the tradable goods. Off: they are sold only at home.
    pub union_services: bool,
    /// Gross trade (`econ::week::Week::gross`, docs/trade.pt-BR.md, section 14): every market
    /// buys abroad the share of what it both makes and uses that its preferences give the foreign
    /// sellers against its own product (Armington, with `trade.home_bias`), on top of its
    /// shortage. Needs `trade_by_pair`. Off: only shortages and surpluses trade.
    pub trade_gross: bool,
    /// The war on land in the tick (`war::fight`, docs/war.pt-BR.md, "A guerra no tick"):
    /// fronts, combat, advance and control. Needs `forces`; a declared war without it only
    /// mobilizes.
    pub war: bool,
    /// The war economy (EG1, `war::conversion`, docs/war.pt-BR.md, "Economia de guerra"):
    /// civilian plants of goods close to a military one convert to it, through months in
    /// conversion paid by the treasury, and come back in peace. Off: the military goods come
    /// only from the military plants.
    pub war_economy: bool,
    /// FN8, the memory of war (`war::memory`; the owner's FN8, 2026-12-03): with `war`, each
    /// country remembers its dead and its people under the enemy in a war against the other
    /// side's leader; the memory falls with the country's deaths (the cohort that lived it) and
    /// weighs on the relations' hostility and on revisionism. Saves the memories. Off: nothing is
    /// remembered.
    pub war_memory: bool,
    /// FN5, the warhead cap (`GameCommand::WarheadCap`, docs/war.pt-BR.md): the nuclear
    /// programme stops its warhead order at the cap the player set. Off: a cap set is kept but
    /// not read.
    pub warhead_cap: bool,
    /// The forces' orders, as the budget cuts them, are sought abroad with the plants' and
    /// households' orders (docs/war.pt-BR.md, "A encomenda das forças lá fora"). Only with
    /// `trade_by_pair`, which knows embargoes, wars and blockades. Off: they join the demand after
    /// trade, and arms the country does not make are never imported.
    pub forces_orders_trade: bool,
}

impl Switches {
    /// Rules switched on in `data/rules.ron` by a PR of their own, judged by the world's
    /// aggregates against the reshuffle band of main (`docs/wiki/principios.md`); every other
    /// rule ships off.
    pub const SHIPPED_ON: &'static [&'static str] = &[
        "forces",
        "trade_by_pair",
        "trade_gross",
        "treaties_in_force",
    ];

    /// The switches `data/rules.ron` ships with: [`Self::SHIPPED_ON`] on, the rest off.
    pub fn shipped() -> Self {
        let mut s = Self::default();
        for name in Self::SHIPPED_ON {
            s.switch_on(name).expect("a shipped switch is known");
        }
        s
    }

    /// The names `switch_on` knows, in the order of the fields. A slice, not an array: its
    /// length is not part of the type, so two PRs that each add a switch merge without breaking
    /// the build. `tests/trade_by_pair.rs` checks it against the fields and `data/rules.ron`.
    pub const NAMES: &'static [&'static str] = &[
        "account_by_people",
        "account_full_value",
        "agenda_tension",
        "power_rivalry",
        "rival_race",
        "ai_agreements",
        "ai_alliance",
        "ai_budget",
        "ai_cause",
        "ai_crisis",
        "ai_currency",
        "ai_denounce",
        "ai_deterrence",
        "ai_economic_pressure",
        "ai_fleet",
        "ai_fronts",
        "ai_honour",
        "ai_join_war",
        "ai_land_demands",
        "ai_mobilise",
        "ai_nuclear",
        "nuclear_doubt",
        "nuclear_from_powers",
        "nuclear_from_war",
        "nuclear_needs_fission",
        "nuclear_test_when_ready",
        "ai_peace",
        "annual_rate_compound",
        "annuity_steps",
        "anti_war",
        "arms_abroad",
        "arms_by_type",
        "arms_secret",
        "army_transport",
        "bank_output_by_census",
        "banking_law",
        "blockade_grievance",
        "builder_from_goods",
        "capital_brake",
        "capital_by_gap",
        "capital_follows_rate",
        "capital_local_payout",
        "caps_bind_conversions",
        "carry_vital_rest",
        "casus_belli",
        "central_bank_by_cause",
        "characters",
        "civil_war",
        "claim_fades",
        "claim_held",
        "claim_land",
        "claim_treaty",
        "clause_tests",
        "coalition_peace",
        "colonial_cost",
        "colonial_value",
        "colony_migration_distance",
        "colony_one_road",
        "commission_territory",
        "community_support",
        "computer_efficiency",
        "confidence",
        "confidence_deadband",
        "construction_loop_fix",
        "contagion_pull",
        "conversion_keeps_men",
        "crisis",
        "crisis_after_peace",
        "crisis_mobilise",
        "call_up_by_kit",
        "call_up_from_all",
        "conscript_payroll",
        "career_cadre",
        "customs_duties",
        "demand_rest_as_debt",
        "demob_follows_war",
        "depot_ammunition",
        "market_mood",
        "no_army_no_orders",
        "no_army_no_purchases",
        "peace_budget_pace",
        "peace_budget_gap",
        "founding_army",
        "depot_cap",
        "equip_abroad",
        "essential_men",
        "exact_front_fire",
        "fiscal_capacity",
        "fallout_by_burst",
        "fallout_deaths",
        "family_hours_unpaid",
        "farm_gap_closes",
        "farm_productivity_seed",
        "basics_by_own_goods",
        "state_firm_profit_once",
        "households_spend_spare",
        "cost_by_building",
        "upkeep_replaces_wear",
        "mechanized_works_by_technology",
        "fear_keeps_money",
        "fertility_before_fall",
        "fertility_custom",
        "fertility_start_1925",
        "fixed_methods",
        "fleet_fuel",
        "fleet_missions",
        "folder_delegation",
        "force_aging",
        "forces",
        "forces_1925_minor",
        "forces_1925_quality",
        "training_by_class",
        "forces_1925_standard",
        "forces_orders_trade",
        "foreign_contract",
        "foreign_flow",
        "foreign_technique",
        "fronts",
        "gold_standard",
        "gradual_switches",
        "guerrilla_garrison",
        "colony_fights_on",
        "colonial_war_any_day",
        "colony_port_held",
        "loyal_local_forces",
        "helicopter",
        "historical_pressure",
        "history_agendas",
        "history_entries",
        "history_pressure",
        "history_war_push",
        "hospital_needs_school",
        "host_share_risk",
        "household_biomass",
        "independence",
        "influence_ties",
        "jobs_beyond_town_room",
        "jobs_follow_use",
        "laid_off_wait",
        "land_not_for_sale",
        "land_price",
        "last_plant_upkeep",
        "launcher_range",
        "law_by_years",
        "ledger_record",
        "life_start_1925",
        "lost_living",
        "own_food_is_income",
        "farm_by_land",
        "temperate_orchards",
        "farm_levels_put_back",
        "hand_farms_last",
        "first_levels_by_remainder",
        "tractor_pace_by_gain",
        "trades_by_census",
        "port_needs_coast",
        "farm_wage_picks_method",
        "lost_territory",
        "market_orders_trade",
        "market_stock",
        "military_focus_in_time",
        "monuments",
        "media",
        "media_effects",
        "merchant_grievance",
        "method_by_input_loss",
        "migration_to_vacancy",
        "mothers_schooling_step",
        "negotiation",
        "new_level_family_hours",
        "occupation_resistance",
        "occupied_works",
        "occupier_works",
        "officer_school",
        "opening_at_rest",
        "overlord_defends",
        "own_input_fix",
        "own_plot_is_work",
        "payment_within_cash",
        "payments_settle",
        "peace_army_by_class",
        "peace_army_budget",
        "peace_ask_wait",
        "peace_dividend",
        "peace_of_the_war",
        "mobilization_levels",
        "peace_refill_by_class",
        "private_debt",
        "radium",
        "rail_by_line",
        "relations",
        "reputation",
        "reserve_cohorts",
        "resettlement",
        "revisionist_drive",
        "rival_aid",
        "savings_follow_people",
        "schooling",
        "schools_on_account",
        "share_market",
        "scorched_earth",
        "born_volunteers",
        "secession_debt",
        "secession_trade",
        "seed_state_budget",
        "seed_state_split",
        "self_rule_by_bond",
        "self_rule_literacy",
        "shadow_ai",
        "shop_staff_by_census",
        "signed_treaties_enter",
        "small_market_wage_floor",
        "split_nontradeables",
        "split_state_buyers",
        "staple_farms_switch_if_sold",
        "state_industry",
        "supply_path",
        "switch_by_level",
        "switch_by_real_loss",
        "taxes_climb_back",
        "taxes_come_down",
        "threat_orders",
        "tractor_cost_by_source",
        "tractor_hands_by_source",
        "tractor_harvest_by_source",
        "trade_by_pair",
        "trade_gross",
        "treaties_in_force",
        "treaty_terms",
        "umbrella_direction",
        "unemployment_law_apart",
        "union_services",
        "wage_by_scarcity",
        "war",
        "war_economy",
        "war_memory",
        "warhead_cap",
    ];

    /// Switches one rule on by name; unknown names are refused.
    pub fn switch_on(&mut self, name: &str) -> Result<(), String> {
        match name {
            "account_by_people" => self.account_by_people = true,
            "account_full_value" => self.account_full_value = true,
            "ai_agreements" => self.ai_agreements = true,
            "ai_alliance" => self.ai_alliance = true,
            "ai_denounce" => self.ai_denounce = true,
            "ai_budget" => self.ai_budget = true,
            "ai_cause" => self.ai_cause = true,
            "ai_crisis" => self.ai_crisis = true,
            "ai_land_demands" => self.ai_land_demands = true,
            "ai_currency" => self.ai_currency = true,
            "ai_deterrence" => self.ai_deterrence = true,
            "ai_economic_pressure" => self.ai_economic_pressure = true,
            "ai_fleet" => self.ai_fleet = true,
            "ai_fronts" => self.ai_fronts = true,
            "ai_honour" => self.ai_honour = true,
            "ai_join_war" => self.ai_join_war = true,
            "ai_mobilise" => self.ai_mobilise = true,
            "ai_nuclear" => self.ai_nuclear = true,
            "nuclear_doubt" => self.nuclear_doubt = true,
            "nuclear_from_powers" => self.nuclear_from_powers = true,
            "nuclear_from_war" => self.nuclear_from_war = true,
            "nuclear_needs_fission" => self.nuclear_needs_fission = true,
            "nuclear_test_when_ready" => self.nuclear_test_when_ready = true,
            "ai_peace" => self.ai_peace = true,
            "annual_rate_compound" => self.annual_rate_compound = true,
            "anti_war" => self.anti_war = true,
            "banking_law" => self.banking_law = true,
            "unemployment_law_apart" => self.unemployment_law_apart = true,
            "arms_by_type" => self.arms_by_type = true,
            "arms_secret" => self.arms_secret = true,
            "army_transport" => self.army_transport = true,
            "arms_abroad" => self.arms_abroad = true,
            "blockade_grievance" => self.blockade_grievance = true,
            "capital_brake" => self.capital_brake = true,
            "capital_by_gap" => self.capital_by_gap = true,
            "capital_follows_rate" => self.capital_follows_rate = true,
            "capital_local_payout" => self.capital_local_payout = true,
            "caps_bind_conversions" => self.caps_bind_conversions = true,
            "carry_vital_rest" => self.carry_vital_rest = true,
            "casus_belli" => self.casus_belli = true,
            "central_bank_by_cause" => self.central_bank_by_cause = true,
            "characters" => self.characters = true,
            "civil_war" => self.civil_war = true,
            "claim_held" => self.claim_held = true,
            "claim_land" => self.claim_land = true,
            "claim_treaty" => self.claim_treaty = true,
            "claim_fades" => self.claim_fades = true,
            "land_not_for_sale" => self.land_not_for_sale = true,
            "payment_within_cash" => self.payment_within_cash = true,
            "demand_rest_as_debt" => self.demand_rest_as_debt = true,
            "land_price" => self.land_price = true,
            "agenda_tension" => self.agenda_tension = true,
            "power_rivalry" => self.power_rivalry = true,
            "rival_race" => self.rival_race = true,
            "clause_tests" => self.clause_tests = true,
            "coalition_peace" => self.coalition_peace = true,
            "colonial_cost" => self.colonial_cost = true,
            "colonial_value" => self.colonial_value = true,
            "colony_migration_distance" => self.colony_migration_distance = true,
            "colony_one_road" => self.colony_one_road = true,
            "commission_territory" => self.commission_territory = true,
            "community_support" => self.community_support = true,
            "computer_efficiency" => self.computer_efficiency = true,
            "confidence" => self.confidence = true,
            "confidence_deadband" => self.confidence_deadband = true,
            "share_market" => self.share_market = true,
            "market_mood" => self.market_mood = true,
            "construction_loop_fix" => self.construction_loop_fix = true,
            "contagion_pull" => self.contagion_pull = true,
            "conversion_keeps_men" => self.conversion_keeps_men = true,
            "own_input_fix" => self.own_input_fix = true,
            "lost_living" => self.lost_living = true,
            "own_food_is_income" => self.own_food_is_income = true,
            "farm_by_land" => self.farm_by_land = true,
            "temperate_orchards" => self.temperate_orchards = true,
            "farm_levels_put_back" => self.farm_levels_put_back = true,
            "hand_farms_last" => self.hand_farms_last = true,
            "first_levels_by_remainder" => self.first_levels_by_remainder = true,
            "tractor_pace_by_gain" => self.tractor_pace_by_gain = true,
            "trades_by_census" => self.trades_by_census = true,
            "port_needs_coast" => self.port_needs_coast = true,
            "farm_wage_picks_method" => self.farm_wage_picks_method = true,
            "own_plot_is_work" => self.own_plot_is_work = true,
            "seed_state_budget" => self.seed_state_budget = true,
            "opening_at_rest" => self.opening_at_rest = true,
            "gradual_switches" => self.gradual_switches = true,
            "seed_state_split" => self.seed_state_split = true,
            "crisis" => self.crisis = true,
            "crisis_after_peace" => self.crisis_after_peace = true,
            "crisis_mobilise" => self.crisis_mobilise = true,
            "call_up_by_kit" => self.call_up_by_kit = true,
            "call_up_from_all" => self.call_up_from_all = true,
            "conscript_payroll" => self.conscript_payroll = true,
            "career_cadre" => self.career_cadre = true,
            "customs_duties" => self.customs_duties = true,
            "demob_follows_war" => self.demob_follows_war = true,
            "depot_ammunition" => self.depot_ammunition = true,
            "no_army_no_orders" => self.no_army_no_orders = true,
            "no_army_no_purchases" => self.no_army_no_purchases = true,
            "peace_budget_pace" => self.peace_budget_pace = true,
            "peace_budget_gap" => self.peace_budget_gap = true,
            "founding_army" => self.founding_army = true,
            "depot_cap" => self.depot_cap = true,
            "equip_abroad" => self.equip_abroad = true,
            "essential_men" => self.essential_men = true,
            "fiscal_capacity" => self.fiscal_capacity = true,
            "fallout_by_burst" => self.fallout_by_burst = true,
            "fallout_deaths" => self.fallout_deaths = true,
            "basics_by_own_goods" => self.basics_by_own_goods = true,
            "state_firm_profit_once" => self.state_firm_profit_once = true,
            "households_spend_spare" => self.households_spend_spare = true,
            "cost_by_building" => self.cost_by_building = true,
            "upkeep_replaces_wear" => self.upkeep_replaces_wear = true,
            "mechanized_works_by_technology" => self.mechanized_works_by_technology = true,
            "fear_keeps_money" => self.fear_keeps_money = true,
            "fertility_before_fall" => self.fertility_before_fall = true,
            "fertility_custom" => self.fertility_custom = true,
            "fertility_start_1925" => self.fertility_start_1925 = true,
            "life_start_1925" => self.life_start_1925 = true,
            "fixed_methods" => self.fixed_methods = true,
            "fleet_fuel" => self.fleet_fuel = true,
            "fleet_missions" => self.fleet_missions = true,
            "folder_delegation" => self.folder_delegation = true,
            "force_aging" => self.force_aging = true,
            "forces" => self.forces = true,
            "forces_1925_minor" => self.forces_1925_minor = true,
            "forces_1925_quality" => self.forces_1925_quality = true,
            "training_by_class" => self.training_by_class = true,
            "forces_1925_standard" => self.forces_1925_standard = true,
            "foreign_contract" => self.foreign_contract = true,
            "foreign_flow" => self.foreign_flow = true,
            "foreign_technique" => self.foreign_technique = true,
            "fronts" => self.fronts = true,
            "gold_standard" => self.gold_standard = true,
            "guerrilla_garrison" => self.guerrilla_garrison = true,
            "colony_fights_on" => self.colony_fights_on = true,
            "colonial_war_any_day" => self.colonial_war_any_day = true,
            "colony_port_held" => self.colony_port_held = true,
            "loyal_local_forces" => self.loyal_local_forces = true,
            "helicopter" => self.helicopter = true,
            "historical_pressure" => {
                self.historical_pressure = true;
                self.bundle_history();
            }
            "history_agendas" => self.history_agendas = true,
            "history_entries" => self.history_entries = true,
            "history_pressure" => self.history_pressure = true,
            "history_war_push" => self.history_war_push = true,
            "hospital_needs_school" => self.hospital_needs_school = true,
            "host_share_risk" => self.host_share_risk = true,
            "household_biomass" => self.household_biomass = true,
            "independence" => self.independence = true,
            "influence_ties" => self.influence_ties = true,
            "jobs_follow_use" => self.jobs_follow_use = true,
            "laid_off_wait" => self.laid_off_wait = true,
            "launcher_range" => self.launcher_range = true,
            "law_by_years" => self.law_by_years = true,
            "officer_school" => self.officer_school = true,
            "overlord_defends" => self.overlord_defends = true,
            "ledger_record" => self.ledger_record = true,
            "lost_territory" => self.lost_territory = true,
            "market_stock" => self.market_stock = true,
            "military_focus_in_time" => self.military_focus_in_time = true,
            "monuments" => self.monuments = true,
            "media" => self.media = true,
            "media_effects" => self.media_effects = true,
            "merchant_grievance" => self.merchant_grievance = true,
            "migration_to_vacancy" => self.migration_to_vacancy = true,
            "mothers_schooling_step" => self.mothers_schooling_step = true,
            "market_orders_trade" => self.market_orders_trade = true,
            "method_by_input_loss" => self.method_by_input_loss = true,
            "schools_on_account" => self.schools_on_account = true,
            "savings_follow_people" => self.savings_follow_people = true,
            "last_plant_upkeep" => self.last_plant_upkeep = true,
            "builder_from_goods" => self.builder_from_goods = true,
            "farm_productivity_seed" => self.farm_productivity_seed = true,
            "bank_output_by_census" => self.bank_output_by_census = true,
            "shop_staff_by_census" => self.shop_staff_by_census = true,
            "switch_by_level" => self.switch_by_level = true,
            "switch_by_real_loss" => self.switch_by_real_loss = true,
            "staple_farms_switch_if_sold" => self.staple_farms_switch_if_sold = true,
            "family_hours_unpaid" => self.family_hours_unpaid = true,
            "tractor_cost_by_source" => self.tractor_cost_by_source = true,
            "tractor_harvest_by_source" => self.tractor_harvest_by_source = true,
            "tractor_hands_by_source" => self.tractor_hands_by_source = true,
            "new_level_family_hours" => self.new_level_family_hours = true,
            "farm_gap_closes" => self.farm_gap_closes = true,
            "jobs_beyond_town_room" => self.jobs_beyond_town_room = true,
            "negotiation" => self.negotiation = true,
            "occupation_resistance" => self.occupation_resistance = true,
            "occupied_works" => self.occupied_works = true,
            "occupier_works" => self.occupier_works = true,
            "payments_settle" => self.payments_settle = true,
            "peace_dividend" => self.peace_dividend = true,
            "peace_of_the_war" => self.peace_of_the_war = true,
            "mobilization_levels" => self.mobilization_levels = true,
            "exact_front_fire" => self.exact_front_fire = true,
            "peace_refill_by_class" => self.peace_refill_by_class = true,
            "peace_army_by_class" => self.peace_army_by_class = true,
            "peace_army_budget" => self.peace_army_budget = true,
            "peace_ask_wait" => self.peace_ask_wait = true,
            "private_debt" => self.private_debt = true,
            "radium" => self.radium = true,
            "rail_by_line" => self.rail_by_line = true,
            "relations" => self.relations = true,
            "reputation" => self.reputation = true,
            "reserve_cohorts" => self.reserve_cohorts = true,
            "resettlement" => self.resettlement = true,
            "revisionist_drive" => self.revisionist_drive = true,
            "rival_aid" => self.rival_aid = true,
            "schooling" => self.schooling = true,
            "scorched_earth" => self.scorched_earth = true,
            "self_rule_by_bond" => self.self_rule_by_bond = true,
            "born_volunteers" => self.born_volunteers = true,
            "secession_debt" => self.secession_debt = true,
            "secession_trade" => self.secession_trade = true,
            "self_rule_literacy" => self.self_rule_literacy = true,
            "shadow_ai" => self.shadow_ai = true,
            "small_market_wage_floor" => self.small_market_wage_floor = true,
            "split_nontradeables" => self.split_nontradeables = true,
            "split_state_buyers" => self.split_state_buyers = true,
            "state_industry" => self.state_industry = true,
            "supply_path" => self.supply_path = true,
            "taxes_climb_back" => self.taxes_climb_back = true,
            "taxes_come_down" => self.taxes_come_down = true,
            "threat_orders" => self.threat_orders = true,
            "trade_by_pair" => self.trade_by_pair = true,
            "trade_gross" => self.trade_gross = true,
            "treaties_in_force" => self.treaties_in_force = true,
            "treaty_terms" => self.treaty_terms = true,
            "signed_treaties_enter" => self.signed_treaties_enter = true,
            "annuity_steps" => self.annuity_steps = true,
            "umbrella_direction" => self.umbrella_direction = true,
            "union_services" => self.union_services = true,
            "war" => self.war = true,
            "war_economy" => self.war_economy = true,
            "war_memory" => self.war_memory = true,
            "wage_by_scarcity" => self.wage_by_scarcity = true,
            "warhead_cap" => self.warhead_cap = true,
            "forces_orders_trade" => self.forces_orders_trade = true,
            other => {
                return Err(format!(
                    "unknown rule switch {other} (known: {})",
                    Self::NAMES.join(", ")
                ));
            }
        }
        Ok(())
    }

    /// These switches with the ones named in a comma-separated list on.
    pub fn with(mut self, names: &str) -> Result<Self, String> {
        for name in names.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            self.switch_on(name)?;
        }
        Ok(self)
    }

    /// H8: the switches the starting rule `historical_pressure` puts on together (H2 to H7).
    pub const HISTORICAL_PRESSURE: &'static [&'static str] = &[
        "casus_belli",
        "characters",
        "history_agendas",
        "history_entries",
        "history_pressure",
        "history_war_push",
    ];

    fn bundle_history(&mut self) {
        for name in Self::HISTORICAL_PRESSURE {
            self.switch_on(name).expect("a switch of H2 to H7");
        }
    }

    /// H8: with `historical_pressure` on (set in `data/rules.ron` too), the switches of H2 to H7
    /// on.
    pub fn bundled(mut self) -> Self {
        if self.historical_pressure {
            self.bundle_history();
        }
        self
    }

    /// The names of the switches that are on, in the order of `NAMES`, for a screen.
    pub fn names_on(&self) -> Vec<&'static str> {
        Self::NAMES
            .iter()
            .copied()
            .filter(|name| {
                // On already: switching it on changes nothing.
                let mut s = *self;
                s.switch_on(name).is_ok() && s == *self
            })
            .collect()
    }

    /// The switches named in a comma-separated list on, the others off.
    pub fn parse(names: &str) -> Result<Self, String> {
        Self::default().with(names)
    }
}

pub use crate::foreign_capital::CapitalDiag;

pub fn schedule(threads: usize, rules: Option<Rules>) -> Schedule<GameWorld> {
    schedule_with_diag(threads, rules, CapitalDiag::default())
}

/// [`schedule`] with the diagnostics of capital across borders a study asks for
/// (`docs/foreign-capital.pt-BR.md`, section 10): not a rule, not in the save.
pub fn schedule_with_diag(
    threads: usize,
    rules: Option<Rules>,
    diag: CapitalDiag,
) -> Schedule<GameWorld> {
    let mut s = Schedule::new(threads);
    s.add(Census);
    if let Some(Rules {
        // Read by the world itself (`Session::new`), not by a system.
        overlord_defends: _,
        catalogue: cat,
        tree,
        politics,
        communities,
        borders,
        influence,
        war,
        ai_budget,
        ai_mobilise,
        trade,
        duties,
        switches,
        education,
        fertility_1925,
        life_1925,
        fertility_before_fall,
        independence,
        crisis,
        treaties,
        fight,
        settle,
        gold,
        capital,
        biomass,
        admin,
        media,
        dividend,
        arms,
        war_economy,
        shadow,
        ai_crisis,
        ai_nuclear,
        pressure,
        folders,
        grievance,
        war_memory,
        ai_alliance,
        ai_denounce,
        ai_join,
        rival_aid,
        bank_borders,
        lost_territory,
        private_debt,
        confidence,
        shares,
        mood,
        history_entries,
        monuments,
        history_pressure,
        casus_belli,
        claim_memory,
        agenda_tension,
        rivalry,
        recorded_agendas,
        characters,
    }) = rules
    {
        // H2: the historical entries measure; they write only their own record.
        if let Some(setup) = history_entries {
            s.add(crate::history_entries::EntriesMonth { setup });
        }
        // H3: the open entries' factor on their movements, read by the politics next month.
        if let Some(setup) = history_pressure {
            s.add(crate::history_pressure::PressureMonth { setup });
        }
        // H4: the casus belli of the month and the cost of the demands without one.
        if let Some(setup) = casus_belli {
            s.add(crate::war::casus_belli::CasusBelliMonth { setup });
        }
        // RV2: what the ended claims leave in the hostility.
        if let Some(setup) = claim_memory {
            s.add(crate::claim_memory::ClaimMemoryMonth { setup });
        }
        // GV1: the tension of the agendas that rearm.
        if let Some(setup) = agenda_tension {
            s.add(crate::agenda_tension::AgendaTensionMonth { setup });
        }
        // GF1: the rivalry of the great powers.
        if let Some(setup) = rivalry {
            s.add(crate::rivalry::RivalryMonth { setup });
        }
        // What is kept only to be shown: the armies and the agendas.
        if war.is_some() || recorded_agendas.is_some() {
            s.add(crate::records::RecordsMonth {
                military: war.as_ref().map(|(m, _)| Arc::clone(m)),
                agendas: recorded_agendas,
            });
        }
        // H7: the characters appear and die; they write only their own record.
        if let Some(setup) = characters.clone() {
            s.add(crate::characters::CharactersMonth { setup });
        }
        // The AI's crisis and war in shadow: reads the world, writes only its record.
        if let Some(setup) = shadow {
            s.add(crate::shadow::ShadowMonth { setup });
        }
        // IA17: the AI's nuclear ladder.
        if let Some(setup) = ai_nuclear {
            s.add(crate::war::nuclear_ai::AiNuclear { setup });
        }
        // EP1: the AI's tariffs and embargoes as a weapon.
        if let Some(setup) = pressure {
            s.add(crate::pressure::AiPressure { setup });
        }
        // The folders of the player's government.
        if let Some(ai) = folders {
            s.add(crate::delegation::FolderWeek { ai });
        }
        // NB1: the grievance of the neutrals harmed by a blockade.
        if let Some(rules) = grievance {
            // MF5b: the military counts the raiders' submarines.
            let mil = rules
                .sunk
                .as_ref()
                .and(war.as_ref())
                .map(|(m, _)| Arc::clone(m));
            s.add(crate::war::grievance::GrievanceMonth { rules, mil });
        }
        // FN8: the memory of war.
        if let Some(rules) = war_memory {
            s.add(crate::war::memory::MemoryMonth { rules });
        }
        // IA13: the AI demands, escalates and declares (`Switches::ai_crisis`).
        if let Some(setup) = ai_crisis {
            s.add(crate::shadow::AiCrisis { setup });
        }
        // IA16: the AI's alliances against a common enemy (`Switches::ai_alliance`).
        if let Some(setup) = ai_alliance {
            s.add(crate::alliance::AiAlliance { setup });
        }
        // FN16: the AI leaves a defence it would not honour (`Switches::ai_denounce`).
        if let Some(setup) = ai_denounce {
            s.add(crate::denounce::AiDenounce { setup });
        }
        // FN11: the AI enters a war under way without a duty (`Switches::ai_join_war`).
        if let Some(setup) = ai_join {
            s.add(crate::war::join::AiJoin { setup });
        }
        // TG1: the metropole's rival helps the new country (`Switches::rival_aid`).
        if let Some(setup) = rival_aid {
            s.add(crate::war::rival_aid::RivalAid { setup });
        }
        if let Some(p) = &politics {
            s.add(
                crate::polity::PoliticsSystem::new(Arc::clone(p), Arc::clone(&cat))
                    .with_media(media.clone().filter(|_| switches.media_effects))
                    .with_lost_territory(lost_territory.clone())
                    .with_own_plot(switches.own_plot_is_work)
                    .with_lost_living(switches.lost_living)
                    // H7b: the characters' effects.
                    .with_characters(characters.clone()),
            );
        }
        let programme = fight.as_ref().and_then(|f| f.programme.clone());
        if let (Some(setup), Some((military, peace))) = (ai_mobilise, &war) {
            s.add(crate::war::mobilise::AiMobilise {
                setup,
                mil: Arc::clone(military),
                peace: Arc::clone(peace),
                cat: Arc::clone(&cat),
                politics: politics.clone(),
                tree: tree.clone(),
                combat: fight.is_some(),
            });
        }
        // The levels of mobilization read the great powers.
        let budget_relations = ai_budget.clone();
        if let (Some(setup), Some((military, peace))) = (ai_budget, &war) {
            s.add(crate::war::budget::AiBudget {
                setup,
                mil: Arc::clone(military),
                peace: Arc::clone(peace),
                cat: Arc::clone(&cat),
                communities: communities.clone(),
                combat: fight.is_some(),
                folders: switches.folder_delegation,
            });
        }
        // FN9: the table reads the end of the war from the war's support rules.
        let end_years = fight
            .as_ref()
            .and_then(|f| f.conduct.as_ref())
            .map_or(0, |k| k.rules.support.end_years);
        // OB1b: the week pays the conscripts by the same rule the cap reads.
        let conscripts = war
            .as_ref()
            .filter(|(_, peace)| peace.conscript_pay.is_some())
            .map(|(mil, peace)| {
                Arc::new(crate::war::conscript::ConscriptPay {
                    mil: Arc::clone(mil),
                    peace: Arc::clone(peace),
                    politics: politics.clone(),
                })
            });
        if let Some((military, peace)) = war {
            let mut forces = crate::war::Forces::new(
                Arc::clone(&cat),
                Arc::clone(&military),
                peace,
                politics.clone(),
                crisis,
                fight,
            );
            forces.arms = arms.clone();
            forces.folders = switches.folder_delegation;
            forces.relations = budget_relations;
            forces.communities = communities.clone();
            s.add(forces);
            // The caps by type in force (`Switches::arms_by_type`): denunciations and the test.
            if let Some(rules) = &arms {
                s.add(crate::war::arms::ArmsWeek {
                    rules: Arc::clone(rules),
                    military,
                });
            }
        }
        s.add(crate::econ::week::Week {
            by_level: switches.switch_by_level,
            tractor: switches.tractor_pace_by_gain,
            peace_dividend: switches.peace_dividend,
            annual_compound: switches.annual_rate_compound,
            rate_by_law: switches.folder_delegation,
            cat: Arc::clone(&cat),
            tree: tree.clone(),
            geo: trade.filter(|_| switches.trade_by_pair),
            by_pair: switches.trade_by_pair,
            treaty_tariffs: switches.treaties_in_force && switches.trade_by_pair,
            duties,
            union_services: switches.union_services && switches.trade_by_pair,
            war_closes: switches.war && switches.trade_by_pair,
            gross: switches.trade_gross && switches.trade_by_pair,
            secession_trade: switches.secession_trade
                && switches.trade_gross
                && switches.trade_by_pair,
            wage_floor: switches.small_market_wage_floor,
            // The week reads the stakes whenever a rule can make them: the funds abroad, or the
            // colony's plants at independence.
            foreign_flow: switches.foreign_flow || switches.foreign_contract,
            keep_profit: diag.keep_profit,
            remit_cap: diag.remit_cap,
            home_payout: diag.home_payout,
            local_payout: diag.local_payout
                || (switches.capital_local_payout && switches.foreign_flow),
            fiscal_capacity: switches.fiscal_capacity,
            wage_by_scarcity: switches.wage_by_scarcity,
            fear_keeps_money: switches.fear_keeps_money,
            basics_by_own_goods: switches.basics_by_own_goods,
            state_firm_profit_once: switches.state_firm_profit_once,
            orders_trade: switches.market_orders_trade,
            forces_trade: switches.forces_orders_trade && switches.trade_by_pair,
            gold: gold.filter(|_| switches.gold_standard && switches.payments_settle),
            capital: capital.filter(|_| switches.capital_follows_rate && switches.payments_settle),
            settle: settle.filter(|_| switches.payments_settle),
            stock: switches.market_stock,
            biomass,
            admin,
            occupied_works: switches.occupied_works,
            occupier_works: switches.occupier_works,
            state_industry: switches.state_industry,
            media: media.clone(),
            war_economy: war_economy.clone(),
            army_transport: switches.army_transport && switches.supply_path && switches.war,
            private_debt,
            split: switches.split_nontradeables,
            split_buyers: switches.split_state_buyers && switches.split_nontradeables,
            conscripts,
            monuments: monuments.clone(),
        });
        // The war economy (EG1): civilian plants convert to the military goods and back.
        if let Some(rules) = &war_economy {
            s.add(crate::war::conversion::WarEconomy {
                cat: Arc::clone(&cat),
                rules: Arc::clone(rules),
            });
        }
        s.add(crate::econ::monthly::Labour {
            cat: Arc::clone(&cat),
            jobs_follow_use: switches.jobs_follow_use,
            laid_off_wait: switches.laid_off_wait,
            colony_distance: switches.colony_migration_distance,
            colony_one_road: switches.colony_one_road,
            soldiers_follow: switches.demob_follows_war,
            to_vacancy: switches.migration_to_vacancy,
            savings_follow: switches.savings_follow_people,
            from_all: switches.call_up_from_all,
            lost_living: switches.lost_living,
            own_food: switches.own_food_is_income,
            farm_pay: switches
                .farm_wage_picks_method
                .then_some(crate::econ::monthly::WageFloor(
                    switches.small_market_wage_floor,
                )),
        });
        // C3a: the confidence reads the banking laws (`Switches::banking_law`).
        let insurance = politics.clone().filter(|_| switches.banking_law);
        s.add(
            crate::demography::Demography::new(Arc::clone(&cat), politics)
                .with_communities(communities)
                .with_education(education)
                .with_vacancy_pull(switches.migration_to_vacancy)
                .with_hospital_needs_school(switches.hospital_needs_school)
                .with_vital_rest(switches.carry_vital_rest)
                .with_small_schooling_steps(switches.mothers_schooling_step)
                .with_custom(switches.fertility_custom)
                .with_fertility_start(fertility_1925)
                .with_life_start(life_1925)
                .with_before_fall(fertility_before_fall),
        );
        // The works the governments asked for enter the queue the next day (D8).
        s.add(crate::econ::monthly::WorkRequests {
            cat: Arc::clone(&cat),
            tree: tree.clone(),
            occupied_works: switches.occupied_works,
            occupier_works: switches.occupier_works,
            state: state_rule(&switches),
            own_input: switches.own_input_fix,
            input_loss: switches.method_by_input_loss,
        });
        // The AI's monuments, before the public works spend what the treasury has to spare.
        if let (Some(setup), Some(construction)) = (monuments, cat.construction) {
            s.add(crate::monuments::MonumentsMonth {
                setup,
                construction,
            });
        }
        s.add(crate::econ::monthly::Investment {
            family_hours: switches.family_hours_unpaid && switches.new_level_family_hours,
            put_back: switches.farm_levels_put_back,
            hand_farms: switches.hand_farms_last,
            by_level: switches.switch_by_level,
            tractor: switches.tractor_pace_by_gain,
            cat: Arc::clone(&cat),
            tree: tree.clone(),
            wage_floor: switches.small_market_wage_floor,
            foreign_flow: switches.foreign_flow,
            capital_brake: switches.capital_brake,
            local_payout: switches.capital_local_payout && switches.foreign_flow,
            host_share_risk: switches.host_share_risk && switches.foreign_flow,
            by_gap: switches.capital_by_gap && switches.foreign_flow,
            no_crowding: diag.no_crowding,
            no_release: diag.no_release,
            occupied_works: switches.occupied_works,
            occupier_works: switches.occupier_works,
            fixed_methods: switches.fixed_methods,
            state_industry: switches.state_industry,
            loop_fix: switches.construction_loop_fix,
            schools_on_account: switches.schools_on_account,
            fear_keeps: switches.fear_keeps_money,
            dividend: dividend.clone(),
            own_input: switches.own_input_fix,
            input_loss: switches.method_by_input_loss,
            private_default: confidence.is_some() && !diag.no_private_default,
            scarcity: switches.wage_by_scarcity,
            builder_from_goods: switches.builder_from_goods,
        });
        // C3: the confidence, on the 1st, before the investment.
        if let Some(rule) = confidence {
            s.add(crate::econ::confidence::ConfidenceMonth {
                rule,
                insurance,
                opts: crate::econ::confidence::Options {
                    pull: switches.contagion_pull,
                    deadband: switches.confidence_deadband,
                },
                shares,
                mood,
            });
        }
        if let Some(tree) = &tree {
            s.add(crate::research_system::Research {
                cat: Arc::clone(&cat),
                tree: Arc::clone(tree),
                wage_floor: switches.small_market_wage_floor,
                foreign_technique: switches.foreign_technique,
                programme: programme.clone(),
            });
        }
        let borders = borders.map(|b| {
            if switches.foreign_contract {
                Arc::new(b.with_colonial_plants(&cat))
            } else {
                b
            }
        });
        if switches.tractor_pace_by_gain {
            // Before the switches of the month, which spend the quotas it opens.
            s.add(crate::econ::tractor::TractorPace {
                cat: Arc::clone(&cat),
                wage_floor: switches.small_market_wage_floor,
            });
        }
        if switches.gradual_switches {
            // Before `Yearly`, which with this on keeps the methods the plants have.
            s.add(crate::econ::yearly::MethodSwitches {
                rule: crate::econ::yearly::SwitchRule {
                    cat: Arc::clone(&cat),
                    tree: tree.clone(),
                    wage_floor: switches.small_market_wage_floor,
                    fixed_methods: switches.fixed_methods,
                    loop_fix: switches.construction_loop_fix,
                    fear_keeps: switches.fear_keeps_money,
                    own_input: switches.own_input_fix,
                    input_loss: switches.method_by_input_loss,
                    scarcity: switches.wage_by_scarcity,
                    by_level: switches.switch_by_level,
                    tractor: switches.tractor_pace_by_gain,
                    family_hours: switches.family_hours_unpaid,
                    real_loss: switches.switch_by_real_loss,
                    if_sold: switches.staple_farms_switch_if_sold,
                },
            });
        }
        s.add(crate::econ::yearly::Yearly {
            cat,
            tree,
            wage_floor: switches.small_market_wage_floor,
            foreign_contract: switches.foreign_contract,
            media,
            fixed_methods: switches.fixed_methods,
            loop_fix: switches.construction_loop_fix,
            fear_keeps: switches.fear_keeps_money,
            dividend,
            own_input: switches.own_input_fix,
            input_loss: switches.method_by_input_loss,
            scarcity: switches.wage_by_scarcity,
            gradual: switches.gradual_switches,
            last_plant_upkeep: switches.last_plant_upkeep,
            farm_gap: switches.farm_gap_closes,
            by_level: switches.switch_by_level,
            tractor: switches.tractor_pace_by_gain,
            family_hours: switches.family_hours_unpaid,
            real_loss: switches.switch_by_real_loss,
            if_sold: switches.staple_farms_switch_if_sold,
            taxes_climb_back: switches.taxes_climb_back,
            taxes_come_down: switches.taxes_come_down,
            hand_farms: switches.hand_farms_last,
            bank_borders,
        });
        // The agreements in force: tribute paid and tested, terms run out (off by default).
        if let Some(setup) = treaties {
            if let (true, Some(cat)) = (switches.negotiation, setup.clauses.clone()) {
                // RV3c: the AI proposes to buy and sell land (`Switches::land_price`).
                if switches.land_price && switches.land_not_for_sale {
                    s.add(crate::land_offers::LandOffers {
                        clauses: Arc::clone(&cat),
                    });
                }
                s.add(crate::treaty_table::TableWeek {
                    cat,
                    own_victory: switches.ai_peace,
                    // FN9: read from the war's support rules (0 with the switch off).
                    end_years,
                });
            }
            if switches.clause_tests
                || switches.reputation
                || switches.treaty_terms
                || switches.signed_treaties_enter
                || switches.annuity_steps
            {
                s.add(crate::treaty_system::TreatyMonth {
                    setup,
                    tests: switches.clause_tests,
                    terms: switches.treaty_terms,
                });
            }
        }
        // Last in the day: an operation sees the day's results and the next day sees its own.
        if let Some(setup) = influence {
            s.add(crate::influence::InfluenceSystem { setup });
        }
        if let Some(setup) = independence {
            s.add(crate::borders::independence::IndependenceSystem { setup });
        }
        if let Some(rules) = borders {
            s.add(crate::borders::op::Borders { rules });
        }
    }
    s
}

pub type GameSim = Simulation<GameWorld, GameCommand>;

/// A running campaign: the simulation and the commands applied before it was last loaded.
pub struct Session {
    pub sim: GameSim,
    earlier: Vec<Stamped<GameCommand>>,
    /// The country each issuer plays, by [`GameCommand::ChoosePlayer`] and
    /// [`GameCommand::SwitchCountry`]: session state, not the world's (the simulation never
    /// reads it, so a switch does not change the hash). Rebuilt from the command log on load.
    players: std::collections::BTreeMap<Issuer, String>,
    /// Keys of the catalogues the rules index by position, written with every save.
    catalog: Option<crate::save_format::CatalogKeys>,
    /// What checks a work the player asks for (`AddWork` → `QueueWork`); without rules the
    /// request waits for the daily `WorkRequests`.
    works: Option<WorkRules>,
    /// What checks a monument the player asks for (`BuildMonument` → `QueueMonument`).
    monuments: Option<Arc<crate::monuments::MonumentsSetup>>,
    /// What works out the weeks of a division sent (`SendDivisions` → `SendDivisionsTimed`);
    /// without it the weekly step works them out.
    fronts: Option<FrontsTransit>,
    /// `Switches::folder_delegation`: the first order of a campaign opens the folders before it
    /// (`OpenFolders`), or the lever it sets would not be marked as the player's.
    folders: bool,
}

/// The rules and map the weeks of transit of a division sent read (`war::fronts::transit_weeks`).
struct FrontsTransit {
    rules: Arc<crate::war::fronts::FrontRules>,
    fight: Arc<crate::war::fight::FightSetup>,
}

impl FrontsTransit {
    fn of(rules: &Rules) -> Option<Self> {
        let fight = rules.fight.clone()?;
        Some(Self {
            rules: fight.fronts.clone()?,
            fight,
        })
    }

    /// `SendDivisions` with each division's weeks, as the weekly step would count them: the
    /// step lowers every transit by a week before it works out those of the divisions just sent,
    /// so a division sent now arrives a week after the reckoning by rail.
    fn timed(
        &self,
        world: &GameWorld,
        tag: &str,
        divisions: &[u32],
        to: crate::war::fronts::Place,
    ) -> Option<GameCommand> {
        use crate::war::fronts::Place;
        let me = world.countries.iter().position(|(_, c)| c.tag == tag)?;
        let cf = world.war.fronts.of(me as u16)?;
        if to == Place::Idle {
            return None;
        }
        if let Place::Front(f) = to
            && cf.front(f).is_none()
        {
            return None;
        }
        let capital = self.fight.capitals.get(tag).copied();
        let timed = cf
            .divisions
            .iter()
            .filter(|d| divisions.contains(&d.id) && d.place != to)
            .map(|d| {
                let from = d.from.unwrap_or(d.place);
                let w = crate::war::fronts::transit_weeks(
                    &self.rules,
                    cf,
                    &self.fight.centre_km,
                    capital,
                    from,
                    to,
                );
                (d.id, w.saturating_add(1))
            })
            .collect();
        Some(GameCommand::SendDivisionsTimed {
            tag: tag.to_owned(),
            divisions: timed,
            to,
        })
    }
}

/// The catalogue, tree and switch a work asked for is checked with.
struct WorkRules {
    cat: Arc<Catalogue>,
    tree: Option<Arc<crate::research::TechTree>>,
    occupied_works: bool,
    /// `Switches::occupier_works` (OC1).
    occupier_works: bool,
    /// The state's factories (`Switches::state_industry`).
    state: Option<crate::econ::monthly::StateRule>,
}

impl WorkRules {
    fn of(rules: &Rules) -> Self {
        Self {
            cat: Arc::clone(&rules.catalogue),
            tree: rules.tree.clone(),
            occupied_works: rules.switches.occupied_works,
            occupier_works: rules.switches.occupier_works,
            state: state_rule(&rules.switches),
        }
    }

    /// The work `tag` asks for in `region`, as the daily `WorkRequests` would queue it now.
    fn check(
        &self,
        world: &GameWorld,
        year: i32,
        tag: &str,
        region: u32,
        kind: u16,
    ) -> Option<(crate::econ::state::Project, bool)> {
        let ci = world.countries.iter().position(|(_, c)| c.tag == tag)?;
        let theirs = world
            .econ
            .regions
            .get(region as usize)
            .is_some_and(|r| usize::from(r.market) == ci);
        if !theirs {
            return None;
        }
        let stopped = self
            .occupied_works
            .then(|| crate::econ::construction::stopped(world))
            .flatten();
        let is_stopped = |ri: usize| stopped.as_ref().is_some_and(|s| s[ri]);
        let unlocks =
            crate::econ::Unlocks::new(&self.cat, year, self.tree.as_deref(), &world.research);
        crate::econ::monthly::accept_one(
            &self.cat,
            world,
            &unlocks,
            year,
            &is_stopped,
            &[],
            &[],
            &crate::econ::levers::WorkRequest {
                market: ci as u16,
                region,
                kind,
            },
            self.state.as_ref(),
            false,
        )
    }

    /// Whether `tag` asks for a work on foreign land it holds, with the occupier's works on
    /// (OC1): it goes to the daily `WorkRequests` as asked, which queue it in the occupier's
    /// queue.
    fn abroad(&self, world: &GameWorld, tag: &str, region: u32) -> bool {
        self.occupied_works
            && self.occupier_works
            && world
                .countries
                .iter()
                .position(|(_, c)| c.tag == tag)
                .is_some_and(|ci| crate::econ::occupier::occupies(world, ci, region))
    }
}

/// The state's factories, when `state_industry` is on.
fn state_rule(switches: &Switches) -> Option<crate::econ::monthly::StateRule> {
    switches
        .state_industry
        .then_some(crate::econ::monthly::StateRule {
            fixed_methods: switches.fixed_methods,
            wage_floor: switches.small_market_wage_floor,
            tractor: switches.tractor_pace_by_gain,
        })
}

#[derive(Debug)]
pub enum LoadError {
    Save(SaveError),
    /// The save's technologies, goods or buildings no longer match the game's catalogues.
    Catalog(crate::save_format::CatalogError),
    /// The world was written in a newer format than this build reads.
    Newer {
        found: u32,
        supported: u32,
        /// Version of the game that wrote it.
        written_by: String,
    },
    /// The snapshot decoded, but its hash is not the one recorded when it was written.
    HashMismatch {
        recorded: StateHash,
        actual: StateHash,
    },
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Save(e) => write!(f, "{e}"),
            LoadError::Catalog(e) => write!(f, "{e}"),
            LoadError::Newer {
                found,
                supported,
                written_by,
            } => write!(
                f,
                "written by version {written_by} in world format {found}; this build reads up to {supported}"
            ),
            LoadError::HashMismatch { recorded, actual } => {
                write!(
                    f,
                    "state hash {actual} differs from the recorded {recorded}"
                )
            }
        }
    }
}

impl std::error::Error for LoadError {}

pub use crate::save_format::decode_world;

impl Session {
    pub fn new(
        world: GameWorld,
        seed: u64,
        start: Date,
        threads: usize,
        rules: Option<Rules>,
    ) -> Self {
        Self::new_with_diag(world, seed, start, threads, rules, CapitalDiag::default())
    }

    /// [`Session::new`] with the diagnostics of capital across borders a study asks for.
    pub fn new_with_diag(
        mut world: GameWorld,
        seed: u64,
        start: Date,
        threads: usize,
        rules: Option<Rules>,
        diag: CapitalDiag,
    ) -> Self {
        let catalog = rules.as_ref().map(crate::save_format::CatalogKeys::of);
        let works = rules.as_ref().map(WorkRules::of);
        let monuments = rules.as_ref().and_then(|r| r.monuments.clone());
        let fronts = rules.as_ref().and_then(FrontsTransit::of);
        let folders = rules.as_ref().is_some_and(|r| r.switches.folder_delegation);
        if let Some(r) = &rules {
            world.borders.defence = r.overlord_defends.clone();
        }
        Self {
            sim: Simulation::new(world, seed, start, schedule_with_diag(threads, rules, diag)),
            earlier: Vec::new(),
            players: Default::default(),
            catalog,
            works,
            monuments,
            fronts,
            folders,
        }
    }

    pub fn world(&self) -> &GameWorld {
        self.sim.world()
    }

    pub fn clock(&self) -> Clock {
        self.sim.clock()
    }

    pub fn state_hash(&self) -> StateHash {
        hash_of(self.sim.world())
    }

    /// Issues `command` for the local player. Freeing land is refused (dropped) unless the
    /// land is the player's own country (decision 3 of `docs/borders.pt-BR.md`); the simulation
    /// itself only checks that the states are `by`'s.
    pub fn submit(&mut self, command: GameCommand) {
        self.submit_as(PLAYER, command);
    }

    /// Issues `command` for `issuer` (a player slot of a multiplayer server).
    pub fn submit_as(&mut self, issuer: Issuer, command: GameCommand) {
        // A work asked for is checked now and joins the queue at once, as a line the player can
        // move or cancel; one the state may not build there is dropped, as the daily check would.
        let command = match (&command, &self.works) {
            (GameCommand::AddWork { tag, region, .. }, Some(w))
                if w.abroad(self.sim.world(), tag, *region) =>
            {
                command
            }
            (GameCommand::AddWork { tag, region, kind }, Some(w)) => {
                let year = self.sim.clock().date.year;
                match w.check(self.sim.world(), year, tag, *region, *kind) {
                    Some((work, false)) => GameCommand::QueueWork {
                        tag: tag.clone(),
                        work,
                    },
                    Some((work, true)) => GameCommand::QueueStateWork {
                        tag: tag.clone(),
                        work,
                    },
                    None => return,
                }
            }
            _ => command,
        };
        // A monument asked for is checked now and its work joins the queue at once.
        let command = match &command {
            GameCommand::BuildMonument { tag, monument } => {
                let world = self.sim.world();
                let work = self.monuments.as_ref().and_then(|s| {
                    let ci = world.countries.iter().position(|(_, c)| c.tag == *tag)?;
                    let m = s.monument(monument)?;
                    let region = s.check(world, self.sim.clock().date.year, ci, m).ok()?;
                    Some(s.work(m, region))
                });
                let Some(work) = work else {
                    return;
                };
                GameCommand::QueueMonument {
                    tag: tag.clone(),
                    monument: monument.clone(),
                    work,
                }
            }
            _ => command,
        };
        // A division sent gets its weeks of transit now, so the screens read them at the click.
        let command = match (&command, &self.fronts) {
            (GameCommand::SendDivisions { tag, divisions, to }, Some(f)) => f
                .timed(self.sim.world(), tag, divisions, *to)
                .unwrap_or(command),
            _ => command,
        };
        match &command {
            GameCommand::Liberate { by, .. } if self.player_of(issuer) != Some(by.as_str()) => {
                return;
            }
            GameCommand::ChoosePlayer { tag } | GameCommand::SwitchCountry { tag } => {
                if self.world().country_by_tag(tag).is_none() {
                    return;
                }
                self.players.insert(issuer, tag.clone());
            }
            // The world does not know the switch: this is where it is refused.
            GameCommand::OpenFoldersDelegated
                if !self.folders || !crate::delegation::unopened(self.sim.world()) =>
            {
                return;
            }
            _ => {}
        }
        // Until its first player, the AI set every lever of the country taken.
        let first_player = self.world().player.is_none()
            && matches!(
                command,
                GameCommand::ChoosePlayer { .. } | GameCommand::SwitchCountry { .. }
            );
        if self.folders
            && crate::delegation::unopened(self.sim.world())
            && !matches!(command, GameCommand::OpenFoldersDelegated)
        {
            self.sim.submit(issuer, GameCommand::OpenFolders);
        }
        self.sim.submit(issuer, command);
        if self.folders && first_player {
            self.sim.submit(issuer, GameCommand::OpenFoldersDelegated);
        }
        // A decision holds at once, even paused (`Simulation::apply_due`): the world after the
        // next tick is the same, and the screens show it now. With more than one issuer the
        // commands wait for their tick, so that each tick applies them in key order.
        if self.players.keys().all(|&i| i == issuer) {
            self.sim.apply_due();
        }
    }

    /// The country the local player plays now.
    pub fn player(&self) -> Option<&str> {
        self.player_of(PLAYER)
    }

    /// The country `issuer` plays now; for a save older than the switch, the world's choice.
    pub fn player_of(&self, issuer: Issuer) -> Option<&str> {
        self.players.get(&issuer).map(String::as_str).or_else(|| {
            (issuer == PLAYER)
                .then(|| self.world().player_tag())
                .flatten()
        })
    }

    /// Every command of the campaign: applied before the last load, applied since (those issued
    /// since the last tick among them), and queued for the next tick.
    pub fn history(&self) -> CommandLog<GameCommand> {
        let mut log = CommandLog::new();
        for entry in self
            .earlier
            .iter()
            .chain(self.sim.log().entries())
            .chain(self.sim.pending())
        {
            log.push(entry.clone());
        }
        log
    }

    /// Encodes a save: snapshot of the world now, plus the full command history.
    pub fn save(&self, game_version: &str, label: &str) -> Result<Vec<u8>, SaveError> {
        let mut header = SaveHeader::new(
            GAME_ID,
            game_version,
            self.sim.seed(),
            self.clock(),
            self.state_hash(),
        );
        header.label = label.to_owned();
        SaveFile {
            header,
            snapshot: crate::save_format::encode_world(self.sim.world(), self.catalog.as_ref())?,
            log: self.history(),
            applied: self.sim.applied_now(),
        }
        .encode()
    }

    /// Restores a campaign and checks the snapshot against its recorded hash.
    pub fn load(bytes: &[u8], threads: usize, rules: Option<Rules>) -> Result<Self, LoadError> {
        Self::load_with_diag(bytes, threads, rules, CapitalDiag::default())
    }

    /// [`Session::load`] with the diagnostics of capital across borders a study asks for.
    pub fn load_with_diag(
        bytes: &[u8],
        threads: usize,
        rules: Option<Rules>,
        diag: CapitalDiag,
    ) -> Result<Self, LoadError> {
        let file: SaveFile<GameCommand> =
            SaveFile::decode(bytes, GAME_ID).map_err(LoadError::Save)?;
        let (mut world, saved) =
            crate::save_format::decode(&file.snapshot).map_err(|e| match e {
                crate::save_format::WorldError::Newer { found, supported } => LoadError::Newer {
                    found,
                    supported,
                    written_by: file.header.game_version.clone(),
                },
                crate::save_format::WorldError::Malformed(e) => LoadError::Save(e),
            })?;
        let actual = hash_of(&world);
        if actual != file.header.state_hash {
            return Err(LoadError::HashMismatch {
                recorded: file.header.state_hash,
                actual,
            });
        }
        // The world indexes technologies, goods and buildings by position: fit it to today's
        // catalogues (by key when the save has them) or refuse it here, never in play.
        if let Some(r) = &rules {
            crate::save_format::catalog::fit(&mut world, saved.as_ref(), r)
                .map_err(LoadError::Catalog)?;
        }
        let catalog = rules.as_ref().map(crate::save_format::CatalogKeys::of);
        let works = rules.as_ref().map(WorkRules::of);
        let monuments = rules.as_ref().and_then(|r| r.monuments.clone());
        let fronts = rules.as_ref().and_then(FrontsTransit::of);
        let folders = rules.as_ref().is_some_and(|r| r.switches.folder_delegation);
        // A rule, not state: a save of before the switch takes it up on the bonds it holds.
        if let Some(r) = &rules {
            world.borders.defence = r.overlord_defends.clone();
        }
        let mut sim = Simulation::resume(
            world,
            file.header.seed,
            file.header.clock,
            schedule_with_diag(threads, rules, diag),
        );
        // Commands stamped for ticks not yet run go back into the queue, but for those the
        // snapshot already holds (applied as issued, `Session::submit_as`).
        sim.replay_applied(&file.log, &file.applied);
        let earlier = file
            .log
            .entries()
            .iter()
            .filter(|e| e.tick < file.header.clock.tick)
            .cloned()
            .collect();
        let mut players = std::collections::BTreeMap::new();
        for e in file.log.entries() {
            if let GameCommand::ChoosePlayer { tag } | GameCommand::SwitchCountry { tag } =
                &e.command
            {
                players.insert(e.issuer, tag.clone());
            }
        }
        Ok(Self {
            sim,
            earlier,
            players,
            catalog,
            works,
            monuments,
            fronts,
            folders,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::scenario::Status;
    use laplace_schelling::save::{decode_snapshot, encode_snapshot};

    /// A 1925 world written in every layout the saves had loads in this build with the hash it
    /// was saved with: this build; before the ledger; before the ledger and the border state;
    /// before the communities (and both). The ledger and the border state empty, as they were.
    #[test]
    fn every_version_loads_with_its_hash() {
        // `WarState` as the layouts before version 46 wrote it: without the reserves by cohort.
        #[derive(Serialize)]
        struct War45<'a> {
            countries: &'a Vec<crate::war::state::CountryWar>,
            soldiers: &'a Vec<i64>,
            conflicts: &'a crate::war::crisis::Conflicts,
            fighting: &'a crate::war::fight::Fighting,
            composition: &'a crate::war::composition::CompositionState,
            colonial: &'a Vec<crate::war::colonial::Colonial>,
            sea: &'a crate::war::sea::SeaWar,
            nuclear: &'a crate::war::programme::NuclearState,
        }
        fn war45(w: &crate::war::WarState) -> War45<'_> {
            War45 {
                countries: &w.countries,
                soldiers: &w.soldiers,
                conflicts: &w.conflicts,
                fighting: &w.fighting,
                composition: &w.composition,
                colonial: &w.colonial,
                sea: &w.sea,
                nuclear: &w.nuclear,
            }
        }
        // `WarState` as version 47 wrote it: without the movement against the war.
        #[derive(Serialize)]
        struct War47<'a> {
            countries: &'a Vec<crate::war::state::CountryWar>,
            soldiers: &'a Vec<i64>,
            conflicts: &'a crate::war::crisis::Conflicts,
            fighting: &'a crate::war::fight::Fighting,
            composition: &'a crate::war::composition::CompositionState,
            colonial: &'a Vec<crate::war::colonial::Colonial>,
            sea: &'a crate::war::sea::SeaWar,
            nuclear: &'a crate::war::programme::NuclearState,
            reserve: &'a crate::war::reserve::ReserveState,
            scorch: &'a crate::war::scorch::ScorchState,
        }
        fn war47(w: &crate::war::WarState) -> War47<'_> {
            War47 {
                countries: &w.countries,
                soldiers: &w.soldiers,
                conflicts: &w.conflicts,
                fighting: &w.fighting,
                composition: &w.composition,
                colonial: &w.colonial,
                sea: &w.sea,
                nuclear: &w.nuclear,
                reserve: &w.reserve,
                scorch: &w.scorch,
            }
        }
        // `WarState` as version 46 wrote it: without scorched earth.
        #[derive(Serialize)]
        struct War46<'a> {
            countries: &'a Vec<crate::war::state::CountryWar>,
            soldiers: &'a Vec<i64>,
            conflicts: &'a crate::war::crisis::Conflicts,
            fighting: &'a crate::war::fight::Fighting,
            composition: &'a crate::war::composition::CompositionState,
            colonial: &'a Vec<crate::war::colonial::Colonial>,
            sea: &'a crate::war::sea::SeaWar,
            nuclear: &'a crate::war::programme::NuclearState,
            reserve: &'a crate::war::reserve::ReserveState,
        }
        fn war46(w: &crate::war::WarState) -> War46<'_> {
            War46 {
                countries: &w.countries,
                soldiers: &w.soldiers,
                conflicts: &w.conflicts,
                fighting: &w.fighting,
                composition: &w.composition,
                colonial: &w.colonial,
                sea: &w.sea,
                nuclear: &w.nuclear,
                reserve: &w.reserve,
            }
        }
        // `WarState` as versions 49 and 50 wrote it: without the fronts drawn by the player.
        #[derive(Serialize)]
        struct War50<'a> {
            countries: &'a Vec<crate::war::state::CountryWar>,
            soldiers: &'a Vec<i64>,
            conflicts: &'a crate::war::crisis::Conflicts,
            fighting: &'a crate::war::fight::Fighting,
            composition: &'a crate::war::composition::CompositionState,
            colonial: &'a Vec<crate::war::colonial::Colonial>,
            sea: &'a crate::war::sea::SeaWar,
            nuclear: &'a crate::war::programme::NuclearState,
            reserve: &'a crate::war::reserve::ReserveState,
            scorch: &'a crate::war::scorch::ScorchState,
            antiwar: &'a crate::war::antiwar::AntiWarState,
        }
        fn war50(w: &crate::war::WarState) -> War50<'_> {
            War50 {
                countries: &w.countries,
                soldiers: &w.soldiers,
                conflicts: &w.conflicts,
                fighting: &w.fighting,
                composition: &w.composition,
                colonial: &w.colonial,
                sea: &w.sea,
                nuclear: &w.nuclear,
                reserve: &w.reserve,
                scorch: &w.scorch,
                antiwar: &w.antiwar,
            }
        }
        // `WarState` as version 51 wrote it: without the record the war screen reads.
        #[derive(Serialize)]
        struct War51<'a> {
            countries: &'a Vec<crate::war::state::CountryWar>,
            soldiers: &'a Vec<i64>,
            conflicts: &'a crate::war::crisis::Conflicts,
            fighting: &'a crate::war::fight::Fighting,
            composition: &'a crate::war::composition::CompositionState,
            colonial: &'a Vec<crate::war::colonial::Colonial>,
            sea: &'a crate::war::sea::SeaWar,
            nuclear: &'a crate::war::programme::NuclearState,
            reserve: &'a crate::war::reserve::ReserveState,
            scorch: &'a crate::war::scorch::ScorchState,
            antiwar: &'a crate::war::antiwar::AntiWarState,
            fronts: &'a crate::war::fronts::FrontsState,
        }
        fn war51(w: &crate::war::WarState) -> War51<'_> {
            War51 {
                countries: &w.countries,
                soldiers: &w.soldiers,
                conflicts: &w.conflicts,
                fighting: &w.fighting,
                composition: &w.composition,
                colonial: &w.colonial,
                sea: &w.sea,
                nuclear: &w.nuclear,
                reserve: &w.reserve,
                scorch: &w.scorch,
                antiwar: &w.antiwar,
                fronts: &w.fronts,
            }
        }
        // `WarState` as version 52 wrote it: without the resettlements.
        #[derive(Serialize)]
        struct War52<'a> {
            countries: &'a Vec<crate::war::state::CountryWar>,
            soldiers: &'a Vec<i64>,
            conflicts: &'a crate::war::crisis::Conflicts,
            fighting: &'a crate::war::fight::Fighting,
            composition: &'a crate::war::composition::CompositionState,
            colonial: &'a Vec<crate::war::colonial::Colonial>,
            sea: &'a crate::war::sea::SeaWar,
            nuclear: &'a crate::war::programme::NuclearState,
            reserve: &'a crate::war::reserve::ReserveState,
            scorch: &'a crate::war::scorch::ScorchState,
            antiwar: &'a crate::war::antiwar::AntiWarState,
            fronts: &'a crate::war::fronts::FrontsState,
            record: &'a crate::war::record::WarRecord,
        }
        // `MediaState` as versions 47 to 53 wrote it: without paid propaganda.
        #[derive(Serialize)]
        struct Media53<'a> {
            markets: &'a Vec<[Fixed; 4]>,
            bought: &'a Vec<Fixed>,
            reached: &'a Vec<i32>,
        }
        fn media53(m: &crate::media::MediaState) -> Media53<'_> {
            Media53 {
                markets: &m.markets,
                bought: &m.bought,
                reached: &m.reached,
            }
        }
        fn war52(w: &crate::war::WarState) -> War52<'_> {
            War52 {
                countries: &w.countries,
                soldiers: &w.soldiers,
                conflicts: &w.conflicts,
                fighting: &w.fighting,
                composition: &w.composition,
                colonial: &w.colonial,
                sea: &w.sea,
                nuclear: &w.nuclear,
                reserve: &w.reserve,
                scorch: &w.scorch,
                antiwar: &w.antiwar,
                fronts: &w.fronts,
                record: &w.record,
            }
        }
        // `WarState` as versions 53 and 54 wrote it: without the fleet missions.
        #[derive(Serialize)]
        struct War54<'a> {
            countries: &'a Vec<crate::war::state::CountryWar>,
            soldiers: &'a Vec<i64>,
            conflicts: &'a crate::war::crisis::Conflicts,
            fighting: &'a crate::war::fight::Fighting,
            composition: &'a crate::war::composition::CompositionState,
            colonial: &'a Vec<crate::war::colonial::Colonial>,
            sea: &'a crate::war::sea::SeaWar,
            nuclear: &'a crate::war::programme::NuclearState,
            reserve: &'a crate::war::reserve::ReserveState,
            scorch: &'a crate::war::scorch::ScorchState,
            antiwar: &'a crate::war::antiwar::AntiWarState,
            fronts: &'a crate::war::fronts::FrontsState,
            record: &'a crate::war::record::WarRecord,
            resettled: &'a Vec<crate::war::resettle::Resettlement>,
        }
        fn war54(w: &crate::war::WarState) -> War54<'_> {
            War54 {
                countries: &w.countries,
                soldiers: &w.soldiers,
                conflicts: &w.conflicts,
                fighting: &w.fighting,
                composition: &w.composition,
                colonial: &w.colonial,
                sea: &w.sea,
                nuclear: &w.nuclear,
                reserve: &w.reserve,
                scorch: &w.scorch,
                antiwar: &w.antiwar,
                fronts: &w.fronts,
                record: &w.record,
                resettled: &w.resettled,
            }
        }
        // `WarState` as versions 57 to 61 wrote it: without the late deaths (N11).
        #[derive(Serialize)]
        struct War59<'a> {
            countries: &'a Vec<crate::war::state::CountryWar>,
            soldiers: &'a Vec<i64>,
            conflicts: &'a crate::war::crisis::Conflicts,
            fighting: &'a crate::war::fight::Fighting,
            composition: &'a crate::war::composition::CompositionState,
            colonial: &'a Vec<crate::war::colonial::Colonial>,
            sea: &'a crate::war::sea::SeaWar,
            nuclear: &'a crate::war::programme::NuclearState,
            reserve: &'a crate::war::reserve::ReserveState,
            scorch: &'a crate::war::scorch::ScorchState,
            antiwar: &'a crate::war::antiwar::AntiWarState,
            fronts: &'a crate::war::fronts::FrontsState,
            record: &'a crate::war::record::WarRecord,
            resettled: &'a Vec<crate::war::resettle::Resettlement>,
            fleet_missions: &'a Vec<crate::war::sea::TaskForce>,
            bombard: &'a Vec<(u16, u16, Fixed)>,
        }
        fn war59(w: &crate::war::WarState) -> War59<'_> {
            War59 {
                countries: &w.countries,
                soldiers: &w.soldiers,
                conflicts: &w.conflicts,
                fighting: &w.fighting,
                composition: &w.composition,
                colonial: &w.colonial,
                sea: &w.sea,
                nuclear: &w.nuclear,
                reserve: &w.reserve,
                scorch: &w.scorch,
                antiwar: &w.antiwar,
                fronts: &w.fronts,
                record: &w.record,
                resettled: &w.resettled,
                fleet_missions: &w.fleet_missions,
                bombard: &w.bombard,
            }
        }
        #[derive(Serialize)]
        struct OldEconomy<'a> {
            regions: &'a Vec<crate::econ::Region>,
            markets: &'a Vec<crate::econ::compat::MarketBeforeResearch>,
            world_price: &'a Vec<laplace_schelling::Fixed>,
            history: &'a Vec<crate::econ::YearRecord>,
        }
        /// The economy of formats 10 to 15: the ledger without the record of each line.
        #[derive(Serialize)]
        struct Econ15<'a> {
            regions: &'a Vec<crate::econ::Region>,
            markets: &'a Vec<crate::econ::Market>,
            world_price: &'a Vec<laplace_schelling::Fixed>,
            history: &'a Vec<crate::econ::YearRecord>,
            ledger: crate::treaty::LedgerBeforeObligations,
            trade: &'a crate::econ::trade::TradeState,
        }
        fn econ15(e: &crate::econ::Economy) -> Econ15<'_> {
            Econ15 {
                regions: &e.regions,
                markets: &e.markets,
                world_price: &e.world_price,
                history: &e.history,
                ledger: crate::treaty::LedgerBeforeObligations::of(&e.ledger),
                trade: &e.trade,
            }
        }
        /// The treaty state of formats 16 to 21: no breaches nor causes.
        #[derive(Serialize)]
        struct Treaties21<'a> {
            recognition: &'a crate::treaty::Recognition,
            agreements: &'a Vec<crate::treaty::Agreement>,
            ended: &'a Vec<crate::treaty::Agreement>,
            next_agreement: u32,
        }
        fn treaties21(t: &crate::treaty::TreatyState) -> Treaties21<'_> {
            Treaties21 {
                recognition: &t.recognition,
                agreements: &t.agreements,
                ended: &t.ended,
                next_agreement: t.next_agreement,
            }
        }
        /// The treaty state of format 24: no negotiation table.
        #[derive(Serialize)]
        struct Treaties24<'a> {
            recognition: &'a crate::treaty::Recognition,
            agreements: &'a Vec<crate::treaty::Agreement>,
            ended: &'a Vec<crate::treaty::Agreement>,
            next_agreement: u32,
            breaches: &'a Vec<crate::treaty::Breach>,
            causes: &'a Vec<crate::treaty::Cause>,
            reputation: &'a std::collections::BTreeMap<String, crate::treaty::Reputation>,
            reputation_on: bool,
        }
        #[derive(Serialize)]
        struct BeforeTable<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: &'a crate::econ::Economy,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties24<'a>,
            war: WarV25<'a>,
            education: &'a crate::demography::education::EducationState,
            independence: &'a crate::borders::independence::IndependenceState,
            levers: &'a crate::econ::levers::LeversState,
        }
        /// The treaty state of formats 22 and 23: breaches, no reputation.
        #[derive(Serialize)]
        struct Treaties22<'a> {
            recognition: &'a crate::treaty::Recognition,
            agreements: &'a Vec<crate::treaty::Agreement>,
            ended: &'a Vec<crate::treaty::Agreement>,
            next_agreement: u32,
            breaches: &'a Vec<crate::treaty::Breach>,
            causes: &'a Vec<crate::treaty::Cause>,
        }
        /// Version 23: this build's world with the treaty state of then.
        #[derive(Serialize)]
        struct BeforeReputation<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: &'a crate::econ::Economy,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties22<'a>,
            war: WarV25<'a>,
            education: &'a crate::demography::education::EducationState,
            independence: &'a crate::borders::independence::IndependenceState,
            levers: &'a crate::econ::levers::LeversState,
        }
        /// Version 21: this build's world with the treaty state of then.
        #[derive(Serialize)]
        struct BeforeBreaches<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: &'a crate::econ::Economy,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties21<'a>,
            war: WarV22<'a>,
            education: &'a crate::demography::education::EducationState,
            independence: &'a crate::borders::independence::IndependenceState,
            levers: &'a crate::econ::levers::LeversState,
        }
        /// The treaty state of formats 8 to 15: recognition only.
        #[derive(Serialize)]
        struct Treaties15<'a> {
            recognition: &'a crate::treaty::Recognition,
        }
        /// Version 15: this build's world with the economy and the treaty state of then.
        #[derive(Serialize)]
        struct BeforeAgreements<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: Econ15<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties15<'a>,
            war: WarV17<'a>,
            education: &'a crate::demography::education::EducationState,
        }
        /// The economy of before research that costs: the ledger, markets of then.
        #[derive(Serialize)]
        struct EconomyWithLedger<'a> {
            regions: &'a Vec<crate::econ::Region>,
            markets: &'a Vec<crate::econ::compat::MarketBeforeResearch>,
            world_price: &'a Vec<laplace_schelling::Fixed>,
            history: &'a Vec<crate::econ::YearRecord>,
            ledger: crate::treaty::LedgerBeforeObligations,
        }
        /// The economy of before trade by pair: this build's fields without `trade`.
        #[derive(Serialize)]
        struct EconomyNoTrade<'a> {
            regions: &'a Vec<crate::econ::Region>,
            markets: &'a Vec<crate::econ::Market>,
            world_price: &'a Vec<laplace_schelling::Fixed>,
            history: &'a Vec<crate::econ::YearRecord>,
            ledger: crate::treaty::LedgerBeforeObligations,
        }
        /// The foreign state of versions 6 to 11, before the works paid from abroad.
        #[derive(Serialize)]
        struct ForeignWithoutWorks {
            stakes: Vec<crate::foreign_stakes::Stake>,
            expropriations: Vec<crate::foreign_stakes::Expropriation>,
        }
        fn foreign_then(w: &GameWorld) -> ForeignWithoutWorks {
            ForeignWithoutWorks {
                stakes: w.foreign.stakes().collect(),
                expropriations: w.foreign.expropriations.clone(),
            }
        }
        /// Version 11: schooling by cohort, before capital crossed borders.
        #[derive(Serialize)]
        struct BeforeWorksAbroad<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: Econ15<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: ForeignWithoutWorks,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties15<'a>,
            war: WarV8<'a>,
            education: &'a crate::demography::education::EducationState,
        }
        /// Version 9: this build's world with the economy of before trade by pair.
        #[derive(Serialize)]
        struct BeforeTrade<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: EconomyNoTrade<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: ForeignWithoutWorks,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties15<'a>,
            war: WarV8<'a>,
        }
        /// Version 11: this build's world without the independence state, its last field.
        #[derive(Serialize)]
        struct BeforeIndependence<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: &'a crate::econ::Economy,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties21<'a>,
            war: WarV17<'a>,
            education: &'a crate::demography::education::EducationState,
        }
        /// Version 7: version 8 without the treaty state, its last field, and its economy.
        #[derive(Serialize)]
        struct BeforeTreaties<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: EconomyNoTrade<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: ForeignWithoutWorks,
            influence: &'a crate::influence::InfluenceState,
        }
        /// The world of before the influence state: version 7 without its last field.
        #[derive(Serialize)]
        struct BeforeInfluence<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: EconomyNoTrade<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: ForeignWithoutWorks,
        }
        /// The world of before the foreign stakes: version 6 without its last field.
        #[derive(Serialize)]
        struct BeforeForeign<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: EconomyNoTrade<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
        }
        /// The world of before the forces (version 8): this build's fields without the last one.
        #[derive(Serialize)]
        struct BeforeForces<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: EconomyNoTrade<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: ForeignWithoutWorks,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties15<'a>,
        }
        #[derive(Serialize)]
        struct BeforeResearch<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: EconomyWithLedger<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
        }
        /// `DemographyState` without `communities` (its last field).
        #[derive(Serialize)]
        struct OldDemography<'a> {
            ages: &'a Vec<[i64; crate::demography::AGE_GROUPS]>,
            schooling: &'a Vec<laplace_schelling::Fixed>,
            land_1925: &'a Vec<laplace_schelling::Fixed>,
            vital: &'a Vec<crate::demography::Vital>,
            territories: &'a Vec<crate::demography::Territory>,
            diaspora: &'a Vec<crate::demography::migration::Diaspora>,
            homes: &'a Vec<crate::demography::migration::Home>,
            waves: &'a Vec<crate::demography::migration::Wave>,
            waves_ended: &'a Vec<crate::demography::migration::WaveRecord>,
        }
        #[derive(Serialize)]
        struct WithBorders<'a, D: Serialize> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: OldEconomy<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: D,
            borders: &'a crate::borders::BordersState,
        }
        #[derive(Serialize)]
        struct NoBorders<'a, D: Serialize> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: OldEconomy<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: D,
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut data = crate::data::GameData::load(&root).unwrap();
        data.enable_forces();
        // This build, with the 1925 ledger and forces.
        let with_ledger = data.new_world();
        assert!(!with_ledger.econ.ledger.is_empty());
        assert!(!with_ledger.war.is_empty());
        let now = decode_world(&encode_snapshot(&with_ledger).unwrap()).unwrap();
        assert_eq!(hash_of(&now), hash_of(&with_ledger));
        // The same layouts behind the header with their version number go through the chain
        // of migrations instead of the guesses.
        let headed = |v: u32, bytes: &[u8]| {
            let mut b = crate::save_format::WORLD_MAGIC.to_vec();
            b.extend(v.to_le_bytes());
            // No catalogue keys.
            b.extend(0u32.to_le_bytes());
            b.extend_from_slice(bytes);
            decode_world(&b).unwrap_or_else(|e| panic!("version {v}: {e}"))
        };
        let now_headed = crate::save_format::encode_world(&with_ledger, None).unwrap();
        assert_eq!(
            hash_of(&decode_world(&now_headed).unwrap()),
            hash_of(&with_ledger)
        );
        assert_eq!(
            hash_of(&headed(83, &encode_snapshot(&with_ledger).unwrap())),
            hash_of(&with_ledger)
        );
        assert_eq!(
            hash_of(&headed(82, &encode_snapshot(&with_ledger).unwrap())),
            hash_of(&with_ledger)
        );
        assert_eq!(
            hash_of(&headed(81, &encode_snapshot(&with_ledger).unwrap())),
            hash_of(&with_ledger)
        );
        assert_eq!(
            hash_of(&headed(80, &encode_snapshot(&with_ledger).unwrap())),
            hash_of(&with_ledger)
        );
        // Version 79, before `Enactor::Led` (H7b): the same layout.
        assert_eq!(
            hash_of(&headed(79, &encode_snapshot(&with_ledger).unwrap())),
            hash_of(&with_ledger)
        );
        // The war levers as versions 68 and 69 wrote them: without the staff school (FN6).
        #[derive(Serialize)]
        struct Levers69<'a> {
            requisition: &'a Vec<(u16, u16)>,
            threat_orders: &'a Vec<u16>,
        }
        fn levers69(l: &crate::war::levers::WarLevers) -> Levers69<'_> {
            Levers69 {
                requisition: &l.requisition,
                threat_orders: &l.threat_orders,
            }
        }
        // Version 78, before the historical characters (`GameWorld::characters`, H7).
        {
            #[derive(Serialize)]
            struct Before78Step<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
                war_levers: &'a crate::war::levers::WarLevers,
                force_ages: &'a crate::war::aging::ForceAges,
                warhead_caps: &'a Vec<(u16, u32)>,
                confidence_series: &'a crate::econ::confidence_series::ConfidenceSeries,
                private_debt: &'a crate::econ::private_debt::PrivateDebtState,
                confidence: &'a crate::econ::confidence::ConfidenceState,
                self_rule_grants: &'a Vec<(u16, crate::scenario::SubjectKind)>,
                history_entries: &'a crate::history_entries::EntriesState,
                split_goods: &'a Vec<Vec<crate::econ::state::LocalGood>>,
                history_pressure: &'a crate::history_pressure::PressureState,
                casus_belli: &'a crate::war::casus_belli::CasusBelliState,
            }
            let w = &with_ledger;
            let v78 = encode_snapshot(&Before78Step {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
                war_levers: &w.war_levers,
                force_ages: &w.force_ages,
                warhead_caps: &w.warhead_caps,
                confidence_series: &w.confidence_series,
                private_debt: &w.private_debt,
                confidence: &w.confidence,
                self_rule_grants: &w.self_rule_grants,
                history_entries: &w.history_entries,
                split_goods: &w.split_goods,
                history_pressure: &w.history_pressure,
                casus_belli: &w.casus_belli,
            })
            .unwrap();
            let read = headed(78, &v78);
            assert_eq!(hash_of(&read), hash_of(&with_ledger));
            assert!(read.characters.is_empty());
        }
        // Version 77, before the casus belli (`GameWorld::casus_belli`, H4).
        {
            #[derive(Serialize)]
            struct Before77Step<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
                war_levers: &'a crate::war::levers::WarLevers,
                force_ages: &'a crate::war::aging::ForceAges,
                warhead_caps: &'a Vec<(u16, u32)>,
                confidence_series: &'a crate::econ::confidence_series::ConfidenceSeries,
                private_debt: &'a crate::econ::private_debt::PrivateDebtState,
                confidence: &'a crate::econ::confidence::ConfidenceState,
                self_rule_grants: &'a Vec<(u16, crate::scenario::SubjectKind)>,
                history_entries: &'a crate::history_entries::EntriesState,
                split_goods: &'a Vec<Vec<crate::econ::state::LocalGood>>,
                history_pressure: &'a crate::history_pressure::PressureState,
            }
            let w = &with_ledger;
            let v77 = encode_snapshot(&Before77Step {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
                war_levers: &w.war_levers,
                force_ages: &w.force_ages,
                warhead_caps: &w.warhead_caps,
                confidence_series: &w.confidence_series,
                private_debt: &w.private_debt,
                confidence: &w.confidence,
                self_rule_grants: &w.self_rule_grants,
                history_entries: &w.history_entries,
                split_goods: &w.split_goods,
                history_pressure: &w.history_pressure,
            })
            .unwrap();
            let read = headed(77, &v77);
            assert_eq!(hash_of(&read), hash_of(&with_ledger));
            assert!(read.casus_belli.is_empty());
        }
        // Version 76, before the historical pressure (`GameWorld::history_pressure`, H3).
        {
            #[derive(Serialize)]
            struct Before76Step<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
                war_levers: &'a crate::war::levers::WarLevers,
                force_ages: &'a crate::war::aging::ForceAges,
                warhead_caps: &'a Vec<(u16, u32)>,
                confidence_series: &'a crate::econ::confidence_series::ConfidenceSeries,
                private_debt: &'a crate::econ::private_debt::PrivateDebtState,
                confidence: &'a crate::econ::confidence::ConfidenceState,
                self_rule_grants: &'a Vec<(u16, crate::scenario::SubjectKind)>,
                history_entries: &'a crate::history_entries::EntriesState,
                split_goods: &'a Vec<Vec<crate::econ::state::LocalGood>>,
            }
            let w = &with_ledger;
            let v76 = encode_snapshot(&Before76Step {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
                war_levers: &w.war_levers,
                force_ages: &w.force_ages,
                warhead_caps: &w.warhead_caps,
                confidence_series: &w.confidence_series,
                private_debt: &w.private_debt,
                confidence: &w.confidence,
                self_rule_grants: &w.self_rule_grants,
                history_entries: &w.history_entries,
                split_goods: &w.split_goods,
            })
            .unwrap();
            let read = headed(76, &v76);
            assert_eq!(hash_of(&read), hash_of(&with_ledger));
            assert!(read.history_pressure.is_empty());
        }
        // Version 75, before the goods that settle apart (`GameWorld::split_goods`, NLD1).
        {
            #[derive(Serialize)]
            struct Before75Step<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
                war_levers: &'a crate::war::levers::WarLevers,
                force_ages: &'a crate::war::aging::ForceAges,
                warhead_caps: &'a Vec<(u16, u32)>,
                confidence_series: &'a crate::econ::confidence_series::ConfidenceSeries,
                private_debt: &'a crate::econ::private_debt::PrivateDebtState,
                confidence: &'a crate::econ::confidence::ConfidenceState,
                self_rule_grants: &'a Vec<(u16, crate::scenario::SubjectKind)>,
                history_entries: &'a crate::history_entries::EntriesState,
            }
            let w = &with_ledger;
            let v75 = encode_snapshot(&Before75Step {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
                war_levers: &w.war_levers,
                force_ages: &w.force_ages,
                warhead_caps: &w.warhead_caps,
                confidence_series: &w.confidence_series,
                private_debt: &w.private_debt,
                confidence: &w.confidence,
                self_rule_grants: &w.self_rule_grants,
                history_entries: &w.history_entries,
            })
            .unwrap();
            let read = headed(75, &v75);
            assert_eq!(hash_of(&read), hash_of(&with_ledger));
            assert!(read.split_goods.is_empty());
        }
        // Version 74, before the historical entries (`GameWorld::history_entries`, H2).
        {
            #[derive(Serialize)]
            struct Before74Step<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
                war_levers: &'a crate::war::levers::WarLevers,
                force_ages: &'a crate::war::aging::ForceAges,
                warhead_caps: &'a Vec<(u16, u32)>,
                confidence_series: &'a crate::econ::confidence_series::ConfidenceSeries,
                private_debt: &'a crate::econ::private_debt::PrivateDebtState,
                confidence: &'a crate::econ::confidence::ConfidenceState,
                self_rule_grants: &'a Vec<(u16, crate::scenario::SubjectKind)>,
            }
            let w = &with_ledger;
            let v74 = encode_snapshot(&Before74Step {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
                war_levers: &w.war_levers,
                force_ages: &w.force_ages,
                warhead_caps: &w.warhead_caps,
                confidence_series: &w.confidence_series,
                private_debt: &w.private_debt,
                confidence: &w.confidence,
                self_rule_grants: &w.self_rule_grants,
            })
            .unwrap();
            let read = headed(74, &v74);
            assert_eq!(hash_of(&read), hash_of(&with_ledger));
            assert!(read.history_entries.is_empty());
        }
        // Version 73, the confidence (C3), before the self-rule granted by bond (I2).
        {
            #[derive(Serialize)]
            struct BeforeGrants73<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
                war_levers: &'a crate::war::levers::WarLevers,
                force_ages: &'a crate::war::aging::ForceAges,
                warhead_caps: &'a Vec<(u16, u32)>,
                confidence_series: &'a crate::econ::confidence_series::ConfidenceSeries,
                private_debt: &'a crate::econ::private_debt::PrivateDebtState,
                confidence: &'a crate::econ::confidence::ConfidenceState,
            }
            let w = &with_ledger;
            let v73 = encode_snapshot(&BeforeGrants73 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
                war_levers: &w.war_levers,
                force_ages: &w.force_ages,
                warhead_caps: &w.warhead_caps,
                confidence_series: &w.confidence_series,
                private_debt: &w.private_debt,
                confidence: &w.confidence,
            })
            .unwrap();
            let read = headed(73, &v73);
            assert_eq!(hash_of(&read), hash_of(&with_ledger));
            assert!(read.self_rule_grants.is_empty());
        }
        // Version 72, the private debt (C2), before the confidence (C3).
        {
            #[derive(Serialize)]
            struct BeforeConfidence72<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
                war_levers: &'a crate::war::levers::WarLevers,
                force_ages: &'a crate::war::aging::ForceAges,
                warhead_caps: &'a Vec<(u16, u32)>,
                confidence_series: &'a crate::econ::confidence_series::ConfidenceSeries,
                private_debt: &'a crate::econ::private_debt::PrivateDebtState,
            }
            let w = &with_ledger;
            let v72 = encode_snapshot(&BeforeConfidence72 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
                war_levers: &w.war_levers,
                force_ages: &w.force_ages,
                warhead_caps: &w.warhead_caps,
                confidence_series: &w.confidence_series,
                private_debt: &w.private_debt,
            })
            .unwrap();
            let read = headed(72, &v72);
            assert_eq!(hash_of(&read), hash_of(&with_ledger));
            assert!(read.confidence.is_empty());
        }
        // Version 71, the confidence series (C1), before the private debt (C2).
        {
            #[derive(Serialize)]
            struct BeforeDebt71<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
                war_levers: &'a crate::war::levers::WarLevers,
                force_ages: &'a crate::war::aging::ForceAges,
                warhead_caps: &'a Vec<(u16, u32)>,
                confidence_series: &'a crate::econ::confidence_series::ConfidenceSeries,
            }
            let w = &with_ledger;
            let v71 = encode_snapshot(&BeforeDebt71 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
                war_levers: &w.war_levers,
                force_ages: &w.force_ages,
                warhead_caps: &w.warhead_caps,
                confidence_series: &w.confidence_series,
            })
            .unwrap();
            let read = headed(71, &v71);
            assert_eq!(hash_of(&read), hash_of(&with_ledger));
            assert!(read.private_debt.is_empty());
        }
        // Version 70, the staff school in the war levers (FN6), before the confidence series (C1).
        {
            #[derive(Serialize)]
            struct BeforeConfidence70<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
                war_levers: &'a crate::war::levers::WarLevers,
                force_ages: &'a crate::war::aging::ForceAges,
                warhead_caps: &'a Vec<(u16, u32)>,
            }
            let w = &with_ledger;
            let v70 = encode_snapshot(&BeforeConfidence70 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
                war_levers: &w.war_levers,
                force_ages: &w.force_ages,
                warhead_caps: &w.warhead_caps,
            })
            .unwrap();
            let read = headed(70, &v70);
            assert_eq!(hash_of(&read), hash_of(&with_ledger));
            assert!(read.confidence_series.years.is_empty());
        }
        // Version 69, the forces' ages and the warhead caps (FN4, FN5), before the staff school
        // in the war levers (FN6).
        {
            #[derive(Serialize)]
            struct BeforeSchool69<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
                war_levers: Levers69<'a>,
                force_ages: &'a crate::war::aging::ForceAges,
                warhead_caps: &'a Vec<(u16, u32)>,
            }
            let w = &with_ledger;
            let v69 = encode_snapshot(&BeforeSchool69 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
                war_levers: levers69(&w.war_levers),
                force_ages: &w.force_ages,
                warhead_caps: &w.warhead_caps,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(69, &v69)), hash_of(&with_ledger));
        }
        // Version 68, the player's war levers (IU1), before the forces' ages and the warhead cap
        // (FN4, FN5).
        {
            #[derive(Serialize)]
            struct BeforeAging68<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
                war_levers: Levers69<'a>,
            }
            let w = &with_ledger;
            let v68 = encode_snapshot(&BeforeAging68 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
                war_levers: levers69(&w.war_levers),
            })
            .unwrap();
            assert_eq!(hash_of(&headed(68, &v68)), hash_of(&with_ledger));
        }
        // Version 67, the resistance as a movement (FN7), before the player's war levers (IU1).
        {
            #[derive(Serialize)]
            struct BeforeWarLevers67<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
                occupation_resistance: &'a crate::war::resistance::ResistanceState,
            }
            let w = &with_ledger;
            let v67 = encode_snapshot(&BeforeWarLevers67 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
                occupation_resistance: &w.occupation_resistance,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(67, &v67)), hash_of(&with_ledger));
        }
        // Version 66, the memory of war, before the resistance as a movement (FN7).
        {
            #[derive(Serialize)]
            struct BeforeResistance66<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
                war_memory: &'a crate::war::memory::WarMemory,
            }
            let w = &with_ledger;
            let v66 = encode_snapshot(&BeforeResistance66 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
                war_memory: &w.war_memory,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(66, &v66)), hash_of(&with_ledger));
        }
        // Version 65, the AI's currency memory, before the memory of war (FN8).
        {
            #[derive(Serialize)]
            struct BeforeMemory65<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
                ai_currency: &'a crate::econ::gold::AiMemory,
            }
            let w = &with_ledger;
            let v65 = encode_snapshot(&BeforeMemory65 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
                ai_currency: &w.ai_currency,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(65, &v65)), hash_of(&with_ledger));
        }
        // Version 64, the army's transport orders, before the AI's currency memory (FN19a).
        {
            #[derive(Serialize)]
            struct BeforeAiCurrency64<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
                army_transport: &'a crate::war::supply_path::ArmyTransport,
            }
            let w = &with_ledger;
            let v64 = encode_snapshot(&BeforeAiCurrency64 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
                army_transport: &w.army_transport,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(64, &v64)), hash_of(&with_ledger));
        }
        // Version 63, the secret breaches abroad, before the army's transport orders (FN1b).
        {
            #[derive(Serialize)]
            struct BeforeTransport63<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
                arms_abroad: &'a crate::war::arms::ArmsAbroad,
            }
            let w = &with_ledger;
            let v63 = encode_snapshot(&BeforeTransport63 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
                arms_abroad: &w.arms_abroad,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(63, &v63)), hash_of(&with_ledger));
        }
        // Version 62, the late deaths of the fallout, before the secret breaches abroad (AL10).
        {
            #[derive(Serialize)]
            struct BeforeAbroad62<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: &'a crate::war::WarState,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
            }
            let w = &with_ledger;
            let v62 = encode_snapshot(&BeforeAbroad62 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: &w.war,
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(62, &v62)), hash_of(&with_ledger));
        }
        // Version 61, the grievances of the neutrals, before the late deaths of the fallout (N11).
        {
            #[derive(Serialize)]
            struct BeforeLate61<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War59<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
                grievance: &'a crate::war::grievance::GrievanceState,
            }
            let w = &with_ledger;
            let v61 = encode_snapshot(&BeforeLate61 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war59(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
                grievance: &w.grievance,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(61, &v61)), hash_of(&with_ledger));
        }
        // Version 60, the war economy, before the grievances of the neutrals.
        {
            #[derive(Serialize)]
            struct BeforeGrievance60<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War59<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
                war_economy: &'a crate::war::conversion::WarEconomyState,
            }
            let w = &with_ledger;
            let v60 = encode_snapshot(&BeforeGrievance60 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war59(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
                war_economy: &w.war_economy,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(60, &v60)), hash_of(&with_ledger));
        }
        // Version 59, the support by community, before the war economy.
        {
            #[derive(Serialize)]
            struct BeforeWarEconomy59<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War59<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
                community_support: &'a crate::borders::independence::CommunityState,
            }
            let w = &with_ledger;
            let v59 = encode_snapshot(&BeforeWarEconomy59 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war59(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
                community_support: &w.community_support,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(59, &v59)), hash_of(&with_ledger));
        }
        // Version 58, secret rearmament, before the support by community.
        {
            #[derive(Serialize)]
            struct BeforeCommunity58<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War59<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
            }
            let w = &with_ledger;
            let v58 = encode_snapshot(&BeforeCommunity58 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war59(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(58, &v58)), hash_of(&with_ledger));
        }
        // Version 57, the fleet missions, before secret rearmament.
        {
            #[derive(Serialize)]
            struct Arms57<'a> {
                allowed: &'a Vec<(u16, crate::treaty::ArmsCategory)>,
                denounced: &'a Vec<(u32, u16, u16)>,
            }
            #[derive(Serialize)]
            struct BeforeSecret57<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War59<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: Arms57<'a>,
            }
            let w = &with_ledger;
            let v57 = encode_snapshot(&BeforeSecret57 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war59(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: Arms57 {
                    allowed: &w.arms.allowed,
                    denounced: &w.arms.denounced,
                },
            })
            .unwrap();
            assert_eq!(hash_of(&headed(57, &v57)), hash_of(&with_ledger));
        }
        // Version 56, the caps by type in force, before the fleet missions.
        {
            #[derive(Serialize)]
            struct BeforeFleet56<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War54<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
                arms: &'a crate::war::arms::ArmsState,
            }
            let w = &with_ledger;
            let v56 = encode_snapshot(&BeforeFleet56 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war54(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
                arms: &w.arms,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(56, &v56)), hash_of(&with_ledger));
        }
        // Version 55, the peace dividend's reference, before the caps by type in force.
        {
            #[derive(Serialize)]
            struct BeforeArms55<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War54<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
                dividend: &'a Vec<Fixed>,
            }
            let w = &with_ledger;
            let v55 = encode_snapshot(&BeforeArms55 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war54(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
                dividend: &w.dividend,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(55, &v55)), hash_of(&with_ledger));
        }
        // Version 54, paid propaganda, before the peace dividend's reference.
        {
            #[derive(Serialize)]
            struct BeforeDividend54<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War54<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: &'a crate::media::MediaState,
                industry: &'a crate::econ::industry::IndustryState,
            }
            let w = &with_ledger;
            let v54 = encode_snapshot(&BeforeDividend54 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war54(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: &w.media,
                industry: &w.industry,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(54, &v54)), hash_of(&with_ledger));
        }
        // Version 53, the resettlements, before paid propaganda: the media without it.
        {
            #[derive(Serialize)]
            struct BeforePropaganda53<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War54<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: Media53<'a>,
                industry: &'a crate::econ::industry::IndustryState,
            }
            let w = &with_ledger;
            let v53 = encode_snapshot(&BeforePropaganda53 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war54(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: media53(&w.media),
                industry: &w.industry,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(53, &v53)), hash_of(&with_ledger));
        }
        // Version 52, the record, before the resettlements: the war without them.
        {
            #[derive(Serialize)]
            struct BeforeResettle52<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War52<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: Media53<'a>,
                industry: &'a crate::econ::industry::IndustryState,
            }
            let w = &with_ledger;
            let v52 = encode_snapshot(&BeforeResettle52 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war52(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: media53(&w.media),
                industry: &w.industry,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(52, &v52)), hash_of(&with_ledger));
        }
        // Version 51, the fronts, before the record the war screen reads: the war without it.
        {
            #[derive(Serialize)]
            struct BeforeRecord51<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War51<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: Media53<'a>,
                industry: &'a crate::econ::industry::IndustryState,
            }
            let w = &with_ledger;
            let v51 = encode_snapshot(&BeforeRecord51 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war51(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: media53(&w.media),
                industry: &w.industry,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(51, &v51)), hash_of(&with_ledger));
        }
        // Version 50, industry, before the fronts drawn by the player: the war without them.
        {
            #[derive(Serialize)]
            struct BeforeFronts50<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War50<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: Media53<'a>,
                industry: &'a crate::econ::industry::IndustryState,
            }
            let w = &with_ledger;
            let v50 = encode_snapshot(&BeforeFronts50 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war50(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: media53(&w.media),
                industry: &w.industry,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(50, &v50)), hash_of(&with_ledger));
        }
        // Version 49, the movement against the war, before industry: the world without
        // `industry`.
        {
            #[derive(Serialize)]
            struct BeforeIndustry49<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War50<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: Media53<'a>,
            }
            let w = &with_ledger;
            let v49 = encode_snapshot(&BeforeIndustry49 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war50(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: media53(&w.media),
            })
            .unwrap();
            assert_eq!(hash_of(&headed(49, &v49)), hash_of(&with_ledger));
        }
        // Version 48, scorched earth, before the movement against the war.
        {
            #[derive(Serialize)]
            struct BeforeAntiWar48<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War47<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: Media53<'a>,
            }
            let w = &with_ledger;
            let v48 = encode_snapshot(&BeforeAntiWar48 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war47(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: media53(&w.media),
            })
            .unwrap();
            assert_eq!(hash_of(&headed(48, &v48)), hash_of(&with_ledger));
        }
        // Version 47, the media, before scorched earth: the war without it.
        {
            #[derive(Serialize)]
            struct BeforeScorch47<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War46<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
                media: Media53<'a>,
            }
            let w = &with_ledger;
            let v47 = encode_snapshot(&BeforeScorch47 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war46(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
                media: media53(&w.media),
            })
            .unwrap();
            assert_eq!(hash_of(&headed(47, &v47)), hash_of(&with_ledger));
        }
        // Version 46, the reserves by cohort, before the media: the world without `media`.
        {
            #[derive(Serialize)]
            struct BeforeMedia46<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War46<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
            }
            let w = &with_ledger;
            let v46 = encode_snapshot(&BeforeMedia46 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war46(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(46, &v46)), hash_of(&with_ledger));
        }
        // Version 45, the yearly series, before the reserves by cohort: the war without them.
        {
            #[derive(Serialize)]
            struct BeforeReserve45<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War45<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
                series: &'a crate::econ::series::SeriesState,
            }
            let w = &with_ledger;
            let v45 = encode_snapshot(&BeforeReserve45 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war45(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
                series: &w.series,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(45, &v45)), hash_of(&with_ledger));
        }
        // Version 44, the monetary base, before the yearly series: the world without `series`.
        {
            #[derive(Serialize)]
            struct BeforeSeries44<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War45<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldState,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
            }
            let w = &with_ledger;
            let v44 = encode_snapshot(&BeforeSeries44 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war45(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &w.gold,
                capital: &w.capital,
                stocks: &w.stocks,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(44, &v44)), hash_of(&with_ledger));
        }
        // Before version 44 the gold standings had no monetary base.
        let old_gold = crate::econ::gold::GoldStateBeforeBase::from(&with_ledger.gold);
        // Version 42, private capital, before the stocks by market: the world without `stocks`.
        {
            #[derive(Serialize)]
            struct BeforeStocks42<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War45<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldStateBeforeBase,
                capital: &'a crate::econ::capital::CapitalState,
            }
            let w = &with_ledger;
            let v42 = encode_snapshot(&BeforeStocks42 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war45(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &old_gold,
                capital: &w.capital,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(42, &v42)), hash_of(&with_ledger));
        }
        // Before version 42 the balance of payments had no lines of private capital.
        // Version 43, the stocks by market, before the monetary base.
        {
            #[derive(Serialize)]
            struct BeforeBase43<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War45<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsState,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldStateBeforeBase,
                capital: &'a crate::econ::capital::CapitalState,
                stocks: &'a crate::econ::stock::StockState,
            }
            let w = &with_ledger;
            let v43 = encode_snapshot(&BeforeBase43 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war45(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &w.payments,
                reserves: &w.reserves,
                gold: &old_gold,
                capital: &w.capital,
                stocks: &w.stocks,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(43, &v43)), hash_of(&with_ledger));
        }
        let old_payments =
            crate::econ::payments::PaymentsBeforeCapital::from(&with_ledger.payments);
        // Version 41, the gold standard's regimes, before private capital: the world without
        // `capital`.
        {
            #[derive(Serialize)]
            struct BeforeCapital41<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War45<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsBeforeCapital,
                reserves: &'a crate::econ::payments::ReservesState,
                gold: &'a crate::econ::gold::GoldStateBeforeBase,
            }
            let w = &with_ledger;
            let v41 = encode_snapshot(&BeforeCapital41 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war45(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &old_payments,
                reserves: &w.reserves,
                gold: &old_gold,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(41, &v41)), hash_of(&with_ledger));
        }
        // Version 40, the fallout, before the gold standard: the world without `gold`.
        {
            #[derive(Serialize)]
            struct BeforeGold40<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: War45<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsBeforeCapital,
                reserves: &'a crate::econ::payments::ReservesState,
            }
            let w = &with_ledger;
            let v40 = encode_snapshot(&BeforeGold40 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: war45(&w.war),
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &old_payments,
                reserves: &w.reserves,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(40, &v40)), hash_of(&with_ledger));
        }
        // Version 39, the nuclear use, before the fallout: `nuclear` without the fallout.
        {
            #[derive(Serialize)]
            struct NuclearV39<'a> {
                programmes: &'a Vec<crate::war::programme::Programme>,
                tested: &'a Vec<u16>,
                test_requests: &'a Vec<u16>,
                blocked: &'a Vec<(u16, u16)>,
                taboo: &'a u32,
                last_use: &'a Option<(i32, u8, u8)>,
                dead: &'a Vec<(u16, u64)>,
                uses: &'a Vec<crate::war::nuclear_use::Use>,
            }
            #[derive(Serialize)]
            struct WarV39<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: &'a crate::war::fight::Fighting,
                composition: &'a crate::war::composition::CompositionState,
                colonial: &'a Vec<crate::war::colonial::Colonial>,
                sea: &'a crate::war::sea::SeaWar,
                nuclear: NuclearV39<'a>,
            }
            #[derive(Serialize)]
            struct BeforeFallout39<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV39<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsBeforeCapital,
                reserves: &'a crate::econ::payments::ReservesState,
            }
            let w = &with_ledger;
            let v39 = encode_snapshot(&BeforeFallout39 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV39 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: &w.war.fighting,
                    composition: &w.war.composition,
                    colonial: &w.war.colonial,
                    sea: &w.war.sea,
                    nuclear: NuclearV39 {
                        programmes: &w.war.nuclear.programmes,
                        tested: &w.war.nuclear.tested,
                        test_requests: &w.war.nuclear.test_requests,
                        blocked: &w.war.nuclear.blocked,
                        taboo: &w.war.nuclear.taboo,
                        last_use: &w.war.nuclear.last_use,
                        dead: &w.war.nuclear.dead,
                        uses: &w.war.nuclear.uses,
                    },
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &old_payments,
                reserves: &w.reserves,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(39, &v39)), hash_of(&with_ledger));
        }

        // Version 38, the nuclear tests and the crisis rung, before the use: `nuclear` without the
        // taboo, the last use, the dead and the uses.
        {
            #[derive(Serialize)]
            struct NuclearV38<'a> {
                programmes: &'a Vec<crate::war::programme::Programme>,
                tested: &'a Vec<u16>,
                test_requests: &'a Vec<u16>,
                blocked: &'a Vec<(u16, u16)>,
            }
            #[derive(Serialize)]
            struct WarV38<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: &'a crate::war::fight::Fighting,
                composition: &'a crate::war::composition::CompositionState,
                colonial: &'a Vec<crate::war::colonial::Colonial>,
                sea: &'a crate::war::sea::SeaWar,
                nuclear: NuclearV38<'a>,
            }
            #[derive(Serialize)]
            struct BeforeUse38<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV38<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsBeforeCapital,
                reserves: &'a crate::econ::payments::ReservesState,
            }
            let w = &with_ledger;
            let v38 = encode_snapshot(&BeforeUse38 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV38 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: &w.war.fighting,
                    composition: &w.war.composition,
                    colonial: &w.war.colonial,
                    sea: &w.war.sea,
                    nuclear: NuclearV38 {
                        programmes: &w.war.nuclear.programmes,
                        tested: &w.war.nuclear.tested,
                        test_requests: &w.war.nuclear.test_requests,
                        blocked: &w.war.nuclear.blocked,
                    },
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &old_payments,
                reserves: &w.reserves,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(38, &v38)), hash_of(&with_ledger));
        }
        // Version 37, the nuclear programmes (#257), before the tests and the crisis rung:
        // `nuclear` with its programmes only.
        {
            #[derive(Serialize)]
            struct NuclearV37<'a> {
                programmes: &'a Vec<crate::war::programme::Programme>,
            }
            #[derive(Serialize)]
            struct WarV37<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: &'a crate::war::fight::Fighting,
                composition: &'a crate::war::composition::CompositionState,
                colonial: &'a Vec<crate::war::colonial::Colonial>,
                sea: &'a crate::war::sea::SeaWar,
                nuclear: NuclearV37<'a>,
            }
            #[derive(Serialize)]
            struct BeforeTests37<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV37<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsBeforeCapital,
                reserves: &'a crate::econ::payments::ReservesState,
            }
            let w = &with_ledger;
            let v37 = encode_snapshot(&BeforeTests37 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV37 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: &w.war.fighting,
                    composition: &w.war.composition,
                    colonial: &w.war.colonial,
                    sea: &w.war.sea,
                    nuclear: NuclearV37 {
                        programmes: &w.war.nuclear.programmes,
                    },
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &old_payments,
                reserves: &w.reserves,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(37, &v37)), hash_of(&with_ledger));
        }
        // Version 36, the reserves of settlement (#254), before the nuclear programmes: `war`
        // without `nuclear`.
        {
            #[derive(Serialize)]
            struct WarV36<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: &'a crate::war::fight::Fighting,
                composition: &'a crate::war::composition::CompositionState,
                colonial: &'a Vec<crate::war::colonial::Colonial>,
                sea: &'a crate::war::sea::SeaWar,
            }
            #[derive(Serialize)]
            struct BeforeNuclear36<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV36<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsBeforeCapital,
                reserves: &'a crate::econ::payments::ReservesState,
            }
            let w = &with_ledger;
            let v36 = encode_snapshot(&BeforeNuclear36 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV36 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: &w.war.fighting,
                    composition: &w.war.composition,
                    colonial: &w.war.colonial,
                    sea: &w.war.sea,
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &old_payments,
                reserves: &w.reserves,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(36, &v36)), hash_of(&with_ledger));
        }
        // Version 35, the war at sea (#245), before the nuclear programmes: `war` without
        // `nuclear`.
        {
            #[derive(Serialize)]
            struct WarV35<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: &'a crate::war::fight::Fighting,
                composition: &'a crate::war::composition::CompositionState,
                colonial: &'a Vec<crate::war::colonial::Colonial>,
                sea: &'a crate::war::sea::SeaWar,
            }
            #[derive(Serialize)]
            struct BeforeNuclear35<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV35<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsBeforeCapital,
            }
            let w = &with_ledger;
            let v35 = encode_snapshot(&BeforeNuclear35 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV35 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: &w.war.fighting,
                    composition: &w.war.composition,
                    colonial: &w.war.colonial,
                    sea: &w.war.sea,
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &old_payments,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(35, &v35)), hash_of(&with_ledger));
        }
        // Version 34, the colonial war (#241), before the war at sea: `war` without `sea`.
        {
            #[derive(Serialize)]
            struct WarV34<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: &'a crate::war::fight::Fighting,
                composition: &'a crate::war::composition::CompositionState,
                colonial: &'a Vec<crate::war::colonial::Colonial>,
            }
            #[derive(Serialize)]
            struct BeforeSea34<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV34<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsBeforeCapital,
            }
            let w = &with_ledger;
            let v34 = encode_snapshot(&BeforeSea34 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV34 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: &w.war.fighting,
                    composition: &w.war.composition,
                    colonial: &w.war.colonial,
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &old_payments,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(34, &v34)), hash_of(&with_ledger));
        }
        // Version 33, the generation of the armies (#230), before the colonial war: `war`
        // without `colonial`.
        {
            #[derive(Serialize)]
            struct WarV33<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: &'a crate::war::fight::Fighting,
                composition: &'a crate::war::composition::CompositionState,
            }
            #[derive(Serialize)]
            struct BeforeColonial33<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV33<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsBeforeCapital,
            }
            let w = &with_ledger;
            let v33 = encode_snapshot(&BeforeColonial33 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV33 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: &w.war.fighting,
                    composition: &w.war.composition,
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &old_payments,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(33, &v33)), hash_of(&with_ledger));
        }
        // Version 32, the balance of payments (#247), before the generation of the armies.
        {
            #[derive(Serialize)]
            struct FightingV32<'a> {
                control: &'a Vec<(u32, u16)>,
                advance: &'a Vec<(u32, u32, laplace_schelling::Fixed)>,
                postures: &'a Vec<(u16, u16, bool)>,
                losses: &'a Vec<(u16, u64)>,
                last_week: &'a Vec<crate::war::fight::SegmentWeek>,
                still: &'a Vec<(u32, u32, u16)>,
                support: &'a Vec<crate::war::support::Support>,
                occupied: &'a Vec<crate::war::occupation::Occupied>,
                wrecks: &'a Vec<crate::war::occupation::Wreck>,
            }
            #[derive(Serialize)]
            struct WarV32<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: FightingV32<'a>,
                composition: &'a crate::war::composition::CompositionState,
            }
            #[derive(Serialize)]
            struct BeforeDoctrine32<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV32<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
                payments: &'a crate::econ::payments::PaymentsBeforeCapital,
            }
            let w = &with_ledger;
            let f = &w.war.fighting;
            let v32 = encode_snapshot(&BeforeDoctrine32 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV32 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: FightingV32 {
                        control: &f.control,
                        advance: &f.advance,
                        postures: &f.postures,
                        losses: &f.losses,
                        last_week: &f.last_week,
                        still: &f.still,
                        support: &f.support,
                        occupied: &f.occupied,
                        wrecks: &f.wrecks,
                    },
                    composition: &w.war.composition,
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
                payments: &old_payments,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(32, &v32)), hash_of(&with_ledger));
        }
        // Version 31, the embargoes (#244), before the generation of the armies.
        {
            #[derive(Serialize)]
            struct FightingV31<'a> {
                control: &'a Vec<(u32, u16)>,
                advance: &'a Vec<(u32, u32, laplace_schelling::Fixed)>,
                postures: &'a Vec<(u16, u16, bool)>,
                losses: &'a Vec<(u16, u64)>,
                last_week: &'a Vec<crate::war::fight::SegmentWeek>,
                still: &'a Vec<(u32, u32, u16)>,
                support: &'a Vec<crate::war::support::Support>,
                occupied: &'a Vec<crate::war::occupation::Occupied>,
                wrecks: &'a Vec<crate::war::occupation::Wreck>,
            }
            #[derive(Serialize)]
            struct WarV31<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: FightingV31<'a>,
                composition: &'a crate::war::composition::CompositionState,
            }
            #[derive(Serialize)]
            struct BeforeDoctrine31<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV31<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: &'a crate::econ::customs::TariffState,
            }
            let w = &with_ledger;
            let f = &w.war.fighting;
            let v31 = encode_snapshot(&BeforeDoctrine31 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV31 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: FightingV31 {
                        control: &f.control,
                        advance: &f.advance,
                        postures: &f.postures,
                        losses: &f.losses,
                        last_week: &f.last_week,
                        still: &f.still,
                        support: &f.support,
                        occupied: &f.occupied,
                        wrecks: &f.wrecks,
                    },
                    composition: &w.war.composition,
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: &w.tariffs,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(31, &v31)), hash_of(&with_ledger));
        }
        // Version 30, the tariff tables (#242), before the embargoes and the generation of the armies.
        {
            #[derive(Serialize)]
            struct TariffsV30<'a> {
                countries: &'a Vec<crate::econ::customs::TariffTable>,
                revenue: &'a Vec<laplace_schelling::Fixed>,
            }
            #[derive(Serialize)]
            struct FightingV30<'a> {
                control: &'a Vec<(u32, u16)>,
                advance: &'a Vec<(u32, u32, laplace_schelling::Fixed)>,
                postures: &'a Vec<(u16, u16, bool)>,
                losses: &'a Vec<(u16, u64)>,
                last_week: &'a Vec<crate::war::fight::SegmentWeek>,
                still: &'a Vec<(u32, u32, u16)>,
                support: &'a Vec<crate::war::support::Support>,
                occupied: &'a Vec<crate::war::occupation::Occupied>,
                wrecks: &'a Vec<crate::war::occupation::Wreck>,
            }
            #[derive(Serialize)]
            struct WarV30<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: FightingV30<'a>,
                composition: &'a crate::war::composition::CompositionState,
            }
            #[derive(Serialize)]
            struct BeforeDoctrine30<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV30<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
                tariffs: TariffsV30<'a>,
            }
            let w = &with_ledger;
            let f = &w.war.fighting;
            let v30 = encode_snapshot(&BeforeDoctrine30 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV30 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: FightingV30 {
                        control: &f.control,
                        advance: &f.advance,
                        postures: &f.postures,
                        losses: &f.losses,
                        last_week: &f.last_week,
                        still: &f.still,
                        support: &f.support,
                        occupied: &f.occupied,
                        wrecks: &f.wrecks,
                    },
                    composition: &w.war.composition,
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
                tariffs: TariffsV30 {
                    countries: &w.tariffs.countries,
                    revenue: &w.tariffs.revenue,
                },
            })
            .unwrap();
            assert_eq!(hash_of(&headed(30, &v30)), hash_of(&with_ledger));
        }
        // Version 29, before the generation of the armies: `fighting` up to `wrecks`, with the composition.
        {
            #[derive(Serialize)]
            struct FightingV29<'a> {
                control: &'a Vec<(u32, u16)>,
                advance: &'a Vec<(u32, u32, laplace_schelling::Fixed)>,
                postures: &'a Vec<(u16, u16, bool)>,
                losses: &'a Vec<(u16, u64)>,
                last_week: &'a Vec<crate::war::fight::SegmentWeek>,
                still: &'a Vec<(u32, u32, u16)>,
                support: &'a Vec<crate::war::support::Support>,
                occupied: &'a Vec<crate::war::occupation::Occupied>,
                wrecks: &'a Vec<crate::war::occupation::Wreck>,
            }
            #[derive(Serialize)]
            struct WarV29<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: FightingV29<'a>,
                composition: &'a crate::war::composition::CompositionState,
            }
            #[derive(Serialize)]
            struct BeforeDoctrine29<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV29<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
            }
            let w = &with_ledger;
            let f = &w.war.fighting;
            let v29 = encode_snapshot(&BeforeDoctrine29 {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV29 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: FightingV29 {
                        control: &f.control,
                        advance: &f.advance,
                        postures: &f.postures,
                        losses: &f.losses,
                        last_week: &f.last_week,
                        still: &f.still,
                        support: &f.support,
                        occupied: &f.occupied,
                        wrecks: &f.wrecks,
                    },
                    composition: &w.war.composition,
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(29, &v29)), hash_of(&with_ledger));
        }
        // Version 28, before the composition and the generation of the armies.
        {
            #[derive(Serialize)]
            struct FightingV28<'a> {
                control: &'a Vec<(u32, u16)>,
                advance: &'a Vec<(u32, u32, laplace_schelling::Fixed)>,
                postures: &'a Vec<(u16, u16, bool)>,
                losses: &'a Vec<(u16, u64)>,
                last_week: &'a Vec<crate::war::fight::SegmentWeek>,
                still: &'a Vec<(u32, u32, u16)>,
                support: &'a Vec<crate::war::support::Support>,
                occupied: &'a Vec<crate::war::occupation::Occupied>,
                wrecks: &'a Vec<crate::war::occupation::Wreck>,
            }
            #[derive(Serialize)]
            struct WarV28<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: FightingV28<'a>,
            }
            #[derive(Serialize)]
            struct BeforeDoctrine<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV28<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
            }
            let w = &with_ledger;
            let f = &w.war.fighting;
            let v28 = encode_snapshot(&BeforeDoctrine {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV28 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: FightingV28 {
                        control: &f.control,
                        advance: &f.advance,
                        postures: &f.postures,
                        losses: &f.losses,
                        last_week: &f.last_week,
                        still: &f.still,
                        support: &f.support,
                        occupied: &f.occupied,
                        wrecks: &f.wrecks,
                    },
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(28, &v28)), hash_of(&with_ledger));
        }
        // Version 27, before the war support and the occupation: `fighting` with `still`.
        {
            #[derive(Serialize)]
            struct FightingV27<'a> {
                control: &'a Vec<(u32, u16)>,
                advance: &'a Vec<(u32, u32, laplace_schelling::Fixed)>,
                postures: &'a Vec<(u16, u16, bool)>,
                losses: &'a Vec<(u16, u64)>,
                last_week: &'a Vec<crate::war::fight::SegmentWeek>,
                still: &'a Vec<(u32, u32, u16)>,
            }
            #[derive(Serialize)]
            struct WarV27<'a> {
                countries: &'a Vec<crate::war::CountryWar>,
                soldiers: &'a Vec<i64>,
                conflicts: &'a crate::war::Conflicts,
                fighting: FightingV27<'a>,
            }
            #[derive(Serialize)]
            struct BeforeSupport<'a> {
                scenario: &'a String,
                player: &'a Option<Id<Country>>,
                countries: &'a Table<Country, CountryState>,
                census: &'a Vec<CensusRecord>,
                econ: &'a crate::econ::Economy,
                research: &'a crate::research::ResearchState,
                politics: &'a crate::polity::PoliticsState,
                demography: &'a crate::demography::DemographyState,
                borders: &'a crate::borders::BordersState,
                foreign: &'a crate::foreign_stakes::ForeignState,
                influence: &'a crate::influence::InfluenceState,
                treaties: &'a crate::treaty::TreatyState,
                war: WarV27<'a>,
                education: &'a crate::demography::education::EducationState,
                independence: &'a crate::borders::independence::IndependenceState,
                levers: &'a crate::econ::levers::LeversState,
            }
            let w = &with_ledger;
            let f = &w.war.fighting;
            let v27 = encode_snapshot(&BeforeSupport {
                scenario: &w.scenario,
                player: &w.player,
                countries: &w.countries,
                census: &w.census,
                econ: &w.econ,
                research: &w.research,
                politics: &w.politics,
                demography: &w.demography,
                borders: &w.borders,
                foreign: &w.foreign,
                influence: &w.influence,
                treaties: &w.treaties,
                war: WarV27 {
                    countries: &w.war.countries,
                    soldiers: &w.war.soldiers,
                    conflicts: &w.war.conflicts,
                    fighting: FightingV27 {
                        control: &f.control,
                        advance: &f.advance,
                        postures: &f.postures,
                        losses: &f.losses,
                        last_week: &f.last_week,
                        still: &f.still,
                    },
                },
                education: &w.education,
                independence: &w.independence,
                levers: &w.levers,
            })
            .unwrap();
            assert_eq!(hash_of(&headed(27, &v27)), hash_of(&with_ledger));
        }
        // Version 26, before the entrenchment: `fighting` without `still`.
        #[derive(Serialize)]
        struct FightingV26<'a> {
            control: &'a Vec<(u32, u16)>,
            advance: &'a Vec<(u32, u32, laplace_schelling::Fixed)>,
            postures: &'a Vec<(u16, u16, bool)>,
            losses: &'a Vec<(u16, u64)>,
            last_week: &'a Vec<crate::war::fight::SegmentWeek>,
        }
        #[derive(Serialize)]
        struct WarV26<'a> {
            countries: &'a Vec<crate::war::CountryWar>,
            soldiers: &'a Vec<i64>,
            conflicts: &'a crate::war::Conflicts,
            fighting: FightingV26<'a>,
        }
        #[derive(Serialize)]
        struct BeforeStill<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: &'a crate::econ::Economy,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: &'a crate::treaty::TreatyState,
            war: WarV26<'a>,
            education: &'a crate::demography::education::EducationState,
            independence: &'a crate::borders::independence::IndependenceState,
            levers: &'a crate::econ::levers::LeversState,
        }
        let w = &with_ledger;
        let f = &w.war.fighting;
        let v26 = encode_snapshot(&BeforeStill {
            scenario: &w.scenario,
            player: &w.player,
            countries: &w.countries,
            census: &w.census,
            econ: &w.econ,
            research: &w.research,
            politics: &w.politics,
            demography: &w.demography,
            borders: &w.borders,
            foreign: &w.foreign,
            influence: &w.influence,
            treaties: &w.treaties,
            war: WarV26 {
                countries: &w.war.countries,
                soldiers: &w.war.soldiers,
                conflicts: &w.war.conflicts,
                fighting: FightingV26 {
                    control: &f.control,
                    advance: &f.advance,
                    postures: &f.postures,
                    losses: &f.losses,
                    last_week: &f.last_week,
                },
            },
            education: &w.education,
            independence: &w.independence,
            levers: &w.levers,
        })
        .unwrap();
        assert_eq!(hash_of(&headed(26, &v26)), hash_of(&with_ledger));
        // Version 25, before the war on land: the forces without `fighting`.
        #[derive(Serialize)]
        struct BeforeFighting<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: &'a crate::econ::Economy,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: &'a crate::treaty::TreatyState,
            war: WarV25<'a>,
            education: &'a crate::demography::education::EducationState,
            independence: &'a crate::borders::independence::IndependenceState,
            levers: &'a crate::econ::levers::LeversState,
        }
        let w = &with_ledger;
        let v25 = encode_snapshot(&BeforeFighting {
            scenario: &w.scenario,
            player: &w.player,
            countries: &w.countries,
            census: &w.census,
            econ: &w.econ,
            research: &w.research,
            politics: &w.politics,
            demography: &w.demography,
            borders: &w.borders,
            foreign: &w.foreign,
            influence: &w.influence,
            treaties: &w.treaties,
            war: war_v25(w),
            education: &w.education,
            independence: &w.independence,
            levers: &w.levers,
        })
        .unwrap();
        assert_eq!(hash_of(&headed(25, &v25)), hash_of(&with_ledger));
        // Version 24, before the negotiation table.
        let t = &with_ledger.treaties;
        let before_table = encode_snapshot(&BeforeTable {
            scenario: &with_ledger.scenario,
            player: &with_ledger.player,
            countries: &with_ledger.countries,
            census: &with_ledger.census,
            econ: &with_ledger.econ,
            research: &with_ledger.research,
            politics: &with_ledger.politics,
            demography: &with_ledger.demography,
            borders: &with_ledger.borders,
            foreign: &with_ledger.foreign,
            influence: &with_ledger.influence,
            treaties: Treaties24 {
                recognition: &t.recognition,
                agreements: &t.agreements,
                ended: &t.ended,
                next_agreement: t.next_agreement,
                breaches: &t.breaches,
                causes: &t.causes,
                reputation: &t.reputation,
                reputation_on: t.reputation_on,
            },
            war: war_v25(&with_ledger),
            education: &with_ledger.education,
            independence: &with_ledger.independence,
            levers: &with_ledger.levers,
        })
        .unwrap();
        let loaded = headed(24, &before_table);
        assert_eq!(hash_of(&loaded), hash_of(&with_ledger));
        assert_eq!(loaded, with_ledger);
        // Version 23, before the reputation.
        let t = &with_ledger.treaties;
        let before_reputation = encode_snapshot(&BeforeReputation {
            scenario: &with_ledger.scenario,
            player: &with_ledger.player,
            countries: &with_ledger.countries,
            census: &with_ledger.census,
            econ: &with_ledger.econ,
            research: &with_ledger.research,
            politics: &with_ledger.politics,
            demography: &with_ledger.demography,
            borders: &with_ledger.borders,
            foreign: &with_ledger.foreign,
            influence: &with_ledger.influence,
            treaties: Treaties22 {
                recognition: &t.recognition,
                agreements: &t.agreements,
                ended: &t.ended,
                next_agreement: t.next_agreement,
                breaches: &t.breaches,
                causes: &t.causes,
            },
            war: war_v25(&with_ledger),
            education: &with_ledger.education,
            independence: &with_ledger.independence,
            levers: &with_ledger.levers,
        })
        .unwrap();
        let loaded = headed(23, &before_reputation);
        assert_eq!(hash_of(&loaded), hash_of(&with_ledger));
        assert_eq!(loaded, with_ledger);
        // Versions 20 to 22, before the calls of third parties: the conflicts without `calls`.
        #[derive(Serialize)]
        struct ConflictsV22<'a> {
            crises: &'a Vec<crate::war::Crisis>,
            wars: &'a Vec<crate::war::WarOn>,
            next_id: u32,
        }
        // Versions 23 to 25, before the war on land: the forces without `fighting`.
        #[derive(Serialize)]
        struct WarV25<'a> {
            countries: &'a Vec<crate::war::CountryWar>,
            soldiers: &'a Vec<i64>,
            conflicts: &'a crate::war::Conflicts,
        }
        fn war_v25(w: &GameWorld) -> WarV25<'_> {
            WarV25 {
                countries: &w.war.countries,
                soldiers: &w.war.soldiers,
                conflicts: &w.war.conflicts,
            }
        }
        #[derive(Serialize)]
        struct WarV22<'a> {
            countries: &'a Vec<crate::war::CountryWar>,
            soldiers: &'a Vec<i64>,
            conflicts: ConflictsV22<'a>,
        }
        fn war_v22(w: &GameWorld) -> WarV22<'_> {
            WarV22 {
                countries: &w.war.countries,
                soldiers: &w.war.soldiers,
                conflicts: ConflictsV22 {
                    crises: &w.war.conflicts.crises,
                    wars: &w.war.conflicts.wars,
                    next_id: w.war.conflicts.next_id,
                },
            }
        }
        #[derive(Serialize)]
        struct BeforeCalls<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: &'a crate::econ::Economy,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties22<'a>,
            war: WarV22<'a>,
            education: &'a crate::demography::education::EducationState,
            independence: &'a crate::borders::independence::IndependenceState,
            levers: &'a crate::econ::levers::LeversState,
        }
        let w = &with_ledger;
        let v22 = encode_snapshot(&BeforeCalls {
            scenario: &w.scenario,
            player: &w.player,
            countries: &w.countries,
            census: &w.census,
            econ: &w.econ,
            research: &w.research,
            politics: &w.politics,
            demography: &w.demography,
            borders: &w.borders,
            foreign: &w.foreign,
            influence: &w.influence,
            treaties: Treaties22 {
                recognition: &w.treaties.recognition,
                agreements: &w.treaties.agreements,
                ended: &w.treaties.ended,
                next_agreement: w.treaties.next_agreement,
                breaches: &w.treaties.breaches,
                causes: &w.treaties.causes,
            },
            war: war_v22(w),
            education: &w.education,
            independence: &w.independence,
            levers: &w.levers,
        })
        .unwrap();
        assert_eq!(hash_of(&headed(22, &v22)), hash_of(&with_ledger));
        // Version 21, before the breaches of clauses.
        let before_breaches = encode_snapshot(&BeforeBreaches {
            scenario: &with_ledger.scenario,
            player: &with_ledger.player,
            countries: &with_ledger.countries,
            census: &with_ledger.census,
            econ: &with_ledger.econ,
            research: &with_ledger.research,
            politics: &with_ledger.politics,
            demography: &with_ledger.demography,
            borders: &with_ledger.borders,
            foreign: &with_ledger.foreign,
            influence: &with_ledger.influence,
            treaties: treaties21(&with_ledger.treaties),
            war: war_v22(&with_ledger),
            education: &with_ledger.education,
            independence: &with_ledger.independence,
            levers: &with_ledger.levers,
        })
        .unwrap();
        let loaded = headed(21, &before_breaches);
        assert_eq!(hash_of(&loaded), hash_of(&with_ledger));
        assert_eq!(loaded, with_ledger);
        // Version 18, before the crises: the forces without their conflicts.
        #[derive(Serialize)]
        struct WarV17<'a> {
            countries: &'a Vec<crate::war::CountryWar>,
            soldiers: &'a Vec<i64>,
        }
        fn war_v17(w: &GameWorld) -> WarV17<'_> {
            WarV17 {
                countries: &w.war.countries,
                soldiers: &w.war.soldiers,
            }
        }
        #[derive(Serialize)]
        struct BeforeCrises<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: &'a crate::econ::Economy,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties21<'a>,
            war: WarV17<'a>,
            education: &'a crate::demography::education::EducationState,
            independence: &'a crate::borders::independence::IndependenceState,
            levers: &'a crate::econ::levers::LeversState,
        }
        let w = &with_ledger;
        let v17 = encode_snapshot(&BeforeCrises {
            scenario: &w.scenario,
            player: &w.player,
            countries: &w.countries,
            census: &w.census,
            econ: &w.econ,
            research: &w.research,
            politics: &w.politics,
            demography: &w.demography,
            borders: &w.borders,
            foreign: &w.foreign,
            influence: &w.influence,
            treaties: treaties21(&w.treaties),
            war: war_v17(w),
            education: &w.education,
            independence: &w.independence,
            levers: &w.levers,
        })
        .unwrap();
        assert_eq!(hash_of(&headed(18, &v17)), hash_of(&with_ledger));
        // Version 16, before the independence state: this build's fields without the last one.
        let before_independence = encode_snapshot(&BeforeIndependence {
            scenario: &with_ledger.scenario,
            player: &with_ledger.player,
            countries: &with_ledger.countries,
            census: &with_ledger.census,
            econ: &with_ledger.econ,
            research: &with_ledger.research,
            politics: &with_ledger.politics,
            demography: &with_ledger.demography,
            borders: &with_ledger.borders,
            foreign: &with_ledger.foreign,
            influence: &with_ledger.influence,
            treaties: treaties21(&with_ledger.treaties),
            war: war_v17(&with_ledger),
            education: &with_ledger.education,
        })
        .unwrap();
        assert_eq!(headed(16, &before_independence), with_ledger);
        fn before_agreements_world(data: &crate::data::GameData) -> GameWorld {
            let mut w = data.new_world();
            w.treaties.agreements.clear();
            w.treaties.next_agreement = 0;
            w
        }
        // The worlds of format 15 and before had no agreements: the treaties of 1925 in force
        // (shipped on since `treaties_in_force`) are not in them.
        let with_ledger = {
            let mut w = with_ledger;
            w.treaties.agreements.clear();
            w.treaties.next_agreement = 0;
            w
        };
        // Version 15, before the record of each line and the agreements.
        let before_agreements = encode_snapshot(&BeforeAgreements {
            scenario: &with_ledger.scenario,
            player: &with_ledger.player,
            countries: &with_ledger.countries,
            census: &with_ledger.census,
            econ: econ15(&with_ledger.econ),
            research: &with_ledger.research,
            politics: &with_ledger.politics,
            demography: &with_ledger.demography,
            borders: &with_ledger.borders,
            foreign: &with_ledger.foreign,
            influence: &with_ledger.influence,
            treaties: Treaties15 {
                recognition: &with_ledger.treaties.recognition,
            },
            war: war_v17(&with_ledger),
            education: &with_ledger.education,
        })
        .unwrap();
        let loaded = headed(15, &before_agreements);
        assert_eq!(hash_of(&loaded), hash_of(&with_ledger));
        assert_eq!(loaded, with_ledger);
        // Version 14, before the orders: formations without `raised`, countries without a queue.
        #[derive(Serialize)]
        struct FormationV8<'a> {
            unit: u16,
            generation: u8,
            elements: laplace_schelling::Fixed,
            colonial: bool,
            called_up: bool,
            equipment: &'a Vec<(u16, laplace_schelling::Fixed)>,
            training: laplace_schelling::Fixed,
        }
        #[derive(Serialize)]
        struct CountryWarV8<'a> {
            formations: Vec<FormationV8<'a>>,
            reserve: u64,
            peace_share: laplace_schelling::Fixed,
            law_then: i32,
            mobilized: bool,
            orders: &'a Vec<(u16, laplace_schelling::Fixed)>,
            repair: &'a Vec<(u16, laplace_schelling::Fixed)>,
            upgrade: &'a Vec<(u16, laplace_schelling::Fixed)>,
            depot: &'a Vec<(u16, laplace_schelling::Fixed)>,
        }
        #[derive(Serialize)]
        struct WarV8<'a> {
            countries: Vec<CountryWarV8<'a>>,
            soldiers: &'a Vec<i64>,
        }
        #[derive(Serialize)]
        struct BeforeOrders<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: Econ15<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties15<'a>,
            war: WarV8<'a>,
            education: &'a crate::demography::education::EducationState,
        }
        fn war_v8(w: &GameWorld) -> WarV8<'_> {
            WarV8 {
                countries: w
                    .war
                    .countries
                    .iter()
                    .map(|c| CountryWarV8 {
                        formations: c
                            .formations
                            .iter()
                            .map(|f| FormationV8 {
                                unit: f.unit,
                                generation: f.generation,
                                elements: f.elements,
                                colonial: f.colonial,
                                called_up: f.called_up,
                                equipment: &f.equipment,
                                training: f.training,
                            })
                            .collect(),
                        reserve: c.reserve,
                        peace_share: c.peace_share,
                        law_then: c.law_then,
                        mobilized: c.mobilized,
                        orders: &c.orders,
                        repair: &c.repair,
                        upgrade: &c.upgrade,
                        depot: &c.depot,
                    })
                    .collect(),
                soldiers: &w.war.soldiers,
            }
        }
        let w = &with_ledger;
        let v8 = encode_snapshot(&BeforeOrders {
            scenario: &w.scenario,
            player: &w.player,
            countries: &w.countries,
            census: &w.census,
            econ: econ15(&w.econ),
            research: &w.research,
            politics: &w.politics,
            demography: &w.demography,
            borders: &w.borders,
            foreign: &w.foreign,
            influence: &w.influence,
            treaties: Treaties15 {
                recognition: &w.treaties.recognition,
            },
            war: war_v8(w),
            education: &w.education,
        })
        .unwrap();
        assert_eq!(hash_of(&headed(14, &v8)), hash_of(&with_ledger));
        // Version 11, schooling by cohort, before the works paid from abroad and the reinvested
        // earnings.
        let before_works = encode_snapshot(&BeforeWorksAbroad {
            scenario: &with_ledger.scenario,
            player: &with_ledger.player,
            countries: &with_ledger.countries,
            census: &with_ledger.census,
            econ: econ15(&with_ledger.econ),
            research: &with_ledger.research,
            politics: &with_ledger.politics,
            demography: &with_ledger.demography,
            borders: &with_ledger.borders,
            foreign: foreign_then(&with_ledger),
            influence: &with_ledger.influence,
            treaties: Treaties15 {
                recognition: &with_ledger.treaties.recognition,
            },
            war: war_v8(&with_ledger),
            education: &with_ledger.education,
        })
        .unwrap();
        assert_eq!(headed(11, &before_works), with_ledger);
        fn no_trade(w: &GameWorld) -> EconomyNoTrade<'_> {
            EconomyNoTrade {
                regions: &w.econ.regions,
                markets: &w.econ.markets,
                world_price: &w.econ.world_price,
                history: &w.econ.history,
                ledger: crate::treaty::LedgerBeforeObligations::of(&w.econ.ledger),
            }
        }
        // Version 9, before trade by pair: the economy without its trade state.
        let before_trade = encode_snapshot(&BeforeTrade {
            scenario: &with_ledger.scenario,
            player: &with_ledger.player,
            countries: &with_ledger.countries,
            census: &with_ledger.census,
            econ: no_trade(&with_ledger),
            research: &with_ledger.research,
            politics: &with_ledger.politics,
            demography: &with_ledger.demography,
            borders: &with_ledger.borders,
            foreign: foreign_then(&with_ledger),
            influence: &with_ledger.influence,
            treaties: Treaties15 {
                recognition: &with_ledger.treaties.recognition,
            },
            war: war_v8(&with_ledger),
        })
        .unwrap();
        assert_eq!(headed(9, &before_trade), with_ledger);
        // Version 8, before the forces: no forces then.
        // Version 17, before the budget's levers: this build's fields without `levers`.
        #[derive(Serialize)]
        struct BeforeLevers<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: &'a crate::econ::Economy,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties21<'a>,
            war: WarV17<'a>,
            education: &'a crate::demography::education::EducationState,
            independence: &'a crate::borders::independence::IndependenceState,
        }
        let on_the_rule = before_agreements_world(&data);
        assert!(on_the_rule.levers.is_empty());
        let before_levers = encode_snapshot(&BeforeLevers {
            scenario: &on_the_rule.scenario,
            player: &on_the_rule.player,
            countries: &on_the_rule.countries,
            census: &on_the_rule.census,
            econ: &on_the_rule.econ,
            research: &on_the_rule.research,
            politics: &on_the_rule.politics,
            demography: &on_the_rule.demography,
            borders: &on_the_rule.borders,
            foreign: &on_the_rule.foreign,
            influence: &on_the_rule.influence,
            treaties: treaties21(&on_the_rule.treaties),
            war: war_v17(&on_the_rule),
            education: &on_the_rule.education,
            independence: &on_the_rule.independence,
        })
        .unwrap();
        let loaded = headed(17, &before_levers);
        assert_eq!(hash_of(&loaded), hash_of(&on_the_rule));
        assert_eq!(loaded, on_the_rule, "version 17");
        // Version 20, before the order of the public works: the levers without it.
        #[derive(Serialize)]
        struct LeversV18<'a> {
            countries: &'a Vec<crate::econ::levers::Levers>,
        }
        #[derive(Serialize)]
        struct BeforeWorks<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: &'a crate::econ::Economy,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: &'a crate::foreign_stakes::ForeignState,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties21<'a>,
            war: WarV22<'a>,
            education: &'a crate::demography::education::EducationState,
            independence: &'a crate::borders::independence::IndependenceState,
            levers: LeversV18<'a>,
        }
        let mut fixed = before_agreements_world(&data);
        let mut markets = std::mem::take(&mut fixed.econ.markets);
        fixed
            .levers
            .set(&mut markets, 0, |l| l.public_pay = Some(900));
        fixed.econ.markets = markets;
        let before_works = encode_snapshot(&BeforeWorks {
            scenario: &fixed.scenario,
            player: &fixed.player,
            countries: &fixed.countries,
            census: &fixed.census,
            econ: &fixed.econ,
            research: &fixed.research,
            politics: &fixed.politics,
            demography: &fixed.demography,
            borders: &fixed.borders,
            foreign: &fixed.foreign,
            influence: &fixed.influence,
            treaties: treaties21(&fixed.treaties),
            war: war_v22(&fixed),
            education: &fixed.education,
            independence: &fixed.independence,
            levers: LeversV18 {
                countries: &fixed.levers.countries,
            },
        })
        .unwrap();
        let loaded = headed(20, &before_works);
        assert_eq!(hash_of(&loaded), hash_of(&fixed));
        assert_eq!(
            loaded.econ.markets[0].levers.public_pay,
            Some(900),
            "version 18"
        );
        // Version 10, before schooling by cohort: this build's fields without `education`.
        #[derive(Serialize)]
        struct BeforeEducation<'a> {
            scenario: &'a String,
            player: &'a Option<Id<Country>>,
            countries: &'a Table<Country, CountryState>,
            census: &'a Vec<CensusRecord>,
            econ: Econ15<'a>,
            research: &'a crate::research::ResearchState,
            politics: &'a crate::polity::PoliticsState,
            demography: &'a crate::demography::DemographyState,
            borders: &'a crate::borders::BordersState,
            foreign: ForeignWithoutWorks,
            influence: &'a crate::influence::InfluenceState,
            treaties: Treaties15<'a>,
            war: WarV8<'a>,
        }
        let no_schooling = before_agreements_world(&data);
        assert!(no_schooling.education.is_empty());
        let before_education = encode_snapshot(&BeforeEducation {
            scenario: &no_schooling.scenario,
            player: &no_schooling.player,
            countries: &no_schooling.countries,
            census: &no_schooling.census,
            econ: econ15(&no_schooling.econ),
            research: &no_schooling.research,
            politics: &no_schooling.politics,
            demography: &no_schooling.demography,
            borders: &no_schooling.borders,
            foreign: foreign_then(&no_schooling),
            influence: &no_schooling.influence,
            treaties: Treaties15 {
                recognition: &no_schooling.treaties.recognition,
            },
            war: war_v8(&no_schooling),
        })
        .unwrap();
        let loaded = headed(10, &before_education);
        assert_eq!(hash_of(&loaded), hash_of(&no_schooling));
        assert_eq!(loaded, no_schooling, "version 10");
        let mut no_forces = before_agreements_world(&data);
        no_forces.war = Default::default();
        assert!(!no_forces.treaties.is_empty());
        let before_forces = encode_snapshot(&BeforeForces {
            scenario: &no_forces.scenario,
            player: &no_forces.player,
            countries: &no_forces.countries,
            census: &no_forces.census,
            econ: no_trade(&no_forces),
            research: &no_forces.research,
            politics: &no_forces.politics,
            demography: &no_forces.demography,
            borders: &no_forces.borders,
            foreign: foreign_then(&no_forces),
            influence: &no_forces.influence,
            treaties: Treaties15 {
                recognition: &no_forces.treaties.recognition,
            },
        })
        .unwrap();
        assert!(decode_snapshot::<GameWorld>(&before_forces).is_err());
        assert_eq!(headed(8, &before_forces), no_forces);
        let loaded = decode_world(&before_forces).expect("before the forces");
        assert_eq!(hash_of(&loaded), hash_of(&no_forces));
        assert_eq!(loaded, no_forces);
        // Version 7, before the treaty state: no forces and no treaties then.
        let no_forces = {
            let mut w = no_forces;
            w.treaties = Default::default();
            w
        };
        let before_treaties = encode_snapshot(&BeforeTreaties {
            scenario: &no_forces.scenario,
            player: &no_forces.player,
            countries: &no_forces.countries,
            census: &no_forces.census,
            econ: no_trade(&no_forces),
            research: &no_forces.research,
            politics: &no_forces.politics,
            demography: &no_forces.demography,
            borders: &no_forces.borders,
            foreign: foreign_then(&no_forces),
            influence: &no_forces.influence,
        })
        .unwrap();
        let loaded = headed(7, &before_treaties);
        assert_eq!(hash_of(&loaded), hash_of(&no_forces));
        assert_eq!(loaded, no_forces);
        // Version 6, before the influence state: this build's fields without the last one,
        // behind the header and without it (a version 6 file may have been written either way).
        let before_influence = encode_snapshot(&BeforeInfluence {
            scenario: &no_forces.scenario,
            player: &no_forces.player,
            countries: &no_forces.countries,
            census: &no_forces.census,
            econ: no_trade(&no_forces),
            research: &no_forces.research,
            politics: &no_forces.politics,
            demography: &no_forces.demography,
            borders: &no_forces.borders,
            foreign: foreign_then(&no_forces),
        })
        .unwrap();
        assert_eq!(headed(6, &before_influence), no_forces);
        assert_eq!(decode_world(&before_influence).unwrap(), no_forces);
        // Older layouts: the world of then had no ledger, no treaty state and no forces.
        let mut world = before_agreements_world(&data);
        world.econ.ledger = Default::default();
        world.treaties = Default::default();
        world.war = Default::default();
        let old_markets: Vec<_> = world
            .econ
            .markets
            .iter()
            .map(crate::econ::compat::MarketBeforeResearch::of)
            .collect();
        let econ = || OldEconomy {
            regions: &world.econ.regions,
            markets: &old_markets,
            world_price: &world.econ.world_price,
            history: &world.econ.history,
        };
        let check = |bytes: Vec<u8>, what: &str| {
            assert!(
                decode_snapshot::<GameWorld>(&bytes).is_err(),
                "{what}: the layout really differs"
            );
            let loaded = decode_world(&bytes).unwrap_or_else(|e| panic!("{what}: {e}"));
            assert_eq!(hash_of(&loaded), hash_of(&world), "{what}");
            loaded
        };
        // Before the foreign stakes (the main after research that costs).
        let before_foreign = encode_snapshot(&BeforeForeign {
            scenario: &world.scenario,
            player: &world.player,
            countries: &world.countries,
            census: &world.census,
            econ: no_trade(&world),
            research: &world.research,
            politics: &world.politics,
            demography: &world.demography,
            borders: &world.borders,
        })
        .unwrap();
        assert_eq!(headed(5, &before_foreign), world);
        assert_eq!(check(before_foreign, "before the foreign stakes"), world);
        // Before research that costs (the main after the ledger): markets with four public
        // works categories and no research priority.
        let before_research = encode_snapshot(&BeforeResearch {
            scenario: &world.scenario,
            player: &world.player,
            countries: &world.countries,
            census: &world.census,
            econ: EconomyWithLedger {
                regions: &world.econ.regions,
                markets: &old_markets,
                world_price: &world.econ.world_price,
                history: &world.econ.history,
                ledger: crate::treaty::LedgerBeforeObligations::of(&world.econ.ledger),
            },
            research: &world.research,
            politics: &world.politics,
            demography: &world.demography,
            borders: &world.borders,
        })
        .unwrap();
        // Versions 3 and 4 (4 only added enum variants at the end) wrote this layout.
        assert_eq!(headed(3, &before_research), world);
        assert_eq!(headed(4, &before_research), world);
        assert_eq!(check(before_research, "before research that costs"), world);
        // Before the ledger (the main after the borders).
        let before_ledger = encode_snapshot(&WithBorders {
            scenario: &world.scenario,
            player: &world.player,
            countries: &world.countries,
            census: &world.census,
            econ: econ(),
            research: &world.research,
            politics: &world.politics,
            demography: &world.demography,
            borders: &world.borders,
        })
        .unwrap();
        assert_eq!(headed(2, &before_ledger), world);
        assert_eq!(check(before_ledger, "before the ledger"), world);
        // Before the border state too (the main after the communities).
        let before_borders = encode_snapshot(&NoBorders {
            scenario: &world.scenario,
            player: &world.player,
            countries: &world.countries,
            census: &world.census,
            econ: econ(),
            research: &world.research,
            politics: &world.politics,
            demography: &world.demography,
        })
        .unwrap();
        assert_eq!(headed(1, &before_borders), world);
        assert_eq!(check(before_borders, "before the borders"), world);
        // Before the communities: the demography without them, refilled on the next month.
        let d = &world.demography;
        let before_communities = encode_snapshot(&NoBorders {
            scenario: &world.scenario,
            player: &world.player,
            countries: &world.countries,
            census: &world.census,
            econ: econ(),
            research: &world.research,
            politics: &world.politics,
            demography: OldDemography {
                ages: &d.ages,
                schooling: &d.schooling,
                land_1925: &d.land_1925,
                vital: &d.vital,
                territories: &d.territories,
                diaspora: &d.diaspora,
                homes: &d.homes,
                waves: &d.waves,
                waves_ended: &d.waves_ended,
            },
        })
        .unwrap();
        for loaded in [
            decode_world(&before_communities).expect("before the communities"),
            headed(0, &before_communities),
        ] {
            assert!(loaded.demography.communities.is_empty());
            assert_eq!(loaded.econ, world.econ);
            assert_eq!(loaded.demography.ages, world.demography.ages);
        }
    }

    fn def(tag: &str, population: u64) -> CountryDef {
        CountryDef {
            tag: tag.into(),
            color: (0, 0, 0),
            status: Status::Sovereign,
            government: "presidential_republic".into(),
            capital_lon_lat: (0.0, 0.0),
            population,
            gdp_per_capita: 1_000,
            source: String::new(),
            literacy: None,
            life_expectancy: None,
            urbanization: None,
            social_source: String::new(),
            colonies: None,
            flag: None,
        }
    }

    fn session(threads: usize) -> Session {
        let defs = [def("BRA", 30_000_000), def("ARG", 10_000_000)];
        let mut s = Session::new(
            GameWorld::from_scenario("1925", &defs),
            42,
            Date::new(1925, 1, 1),
            threads,
            None,
        );
        s.submit(GameCommand::ChoosePlayer { tag: "BRA".into() });
        s
    }

    #[test]
    fn choosing_the_player_and_counting_the_world() {
        let mut s = session(1);
        s.sim.run_until(Date::new(1927, 1, 2));
        assert_eq!(s.world().player_tag(), Some("BRA"));
        assert_eq!(s.world().census.len(), 3);
        assert_eq!(s.world().census[0].population, 40_000_000);
        assert_eq!(s.world().census[0].gdp, 40_000_000_000);
    }

    #[test]
    fn save_load_keeps_the_state_and_the_history() {
        let mut s = session(2);
        s.sim.run_until(Date::new(1926, 6, 1));
        let bytes = s.save("test", "BRA").unwrap();
        let mut loaded = Session::load(&bytes, 1, None).unwrap();
        assert_eq!(loaded.state_hash(), s.state_hash());
        assert_eq!(loaded.clock(), s.clock());
        assert_eq!(loaded.history().len(), 1);
        // Both continue identically.
        s.sim.run_until(Date::new(1930, 1, 2));
        loaded.sim.run_until(Date::new(1930, 1, 2));
        assert_eq!(loaded.state_hash(), s.state_hash());
    }

    /// A command issued before the next tick (the player's choice on the first day, a law
    /// changed while paused) is in the save and applies after the load.
    #[test]
    fn a_save_keeps_the_commands_not_yet_applied() {
        let mut s = session(2);
        let bytes = s.save("test", "first day").unwrap();
        let mut loaded = Session::load(&bytes, 1, None).unwrap();
        assert_eq!(loaded.history().len(), 1);
        s.sim.run_until(Date::new(1925, 3, 1));
        loaded.sim.run_until(Date::new(1925, 3, 1));
        assert_eq!(loaded.world().player_tag(), Some("BRA"));
        assert_eq!(loaded.state_hash(), s.state_hash());
    }

    /// A session where taxes can be set by command (two empty markets).
    fn taxed(threads: usize) -> Session {
        let mut s = session(threads);
        s.sim.run_until(Date::new(1925, 1, 2));
        let mut world = s.world().clone();
        world.econ.markets = vec![crate::econ::Market::empty(0), crate::econ::Market::empty(0)];
        let mut s = Session::new(world, 42, Date::new(1925, 1, 2), threads, None);
        s.submit(GameCommand::ChoosePlayer { tag: "BRA".into() });
        s
    }

    fn rates(r: [u16; 3]) -> GameCommand {
        GameCommand::SetTaxRates {
            tag: "BRA".into(),
            rates: Some(r),
        }
    }

    /// A command holds as it is issued, even paused, and the world after the next tick is the
    /// one it would be had the command waited for the tick.
    #[test]
    fn a_command_holds_at_once_and_the_next_tick_is_the_same() {
        let mut now = taxed(1);
        let mut waits = taxed(1);
        now.submit(rates([30, 80, 900]));
        assert!(
            !now.world().econ.markets[0].budget.tax_auto,
            "at once, paused"
        );
        waits.sim.submit(PLAYER, rates([30, 80, 900]));
        assert!(waits.world().econ.markets[0].budget.tax_auto);
        for s in [&mut now, &mut waits] {
            s.sim.run_until(Date::new(1925, 2, 1));
        }
        assert_eq!(now.state_hash(), waits.state_hash());
        assert_eq!(now.history(), waits.history());
    }

    /// A save made right after a command, with a second command of the same tick issued after
    /// the save: the load holds the first without applying it twice, and both runs agree.
    #[test]
    fn a_save_right_after_a_command_loads_with_it_once() {
        let mut s = taxed(1);
        s.submit(rates([30, 80, 900]));
        let bytes = s.save("test", "after a command").unwrap();
        let mut loaded = Session::load(&bytes, 1, None).unwrap();
        assert_eq!(loaded.state_hash(), s.state_hash());
        assert_eq!(loaded.history(), s.history());
        for x in [&mut s, &mut loaded] {
            x.submit(rates([50, 100, 400]));
            x.sim.run_until(Date::new(1925, 3, 1));
        }
        assert_eq!(loaded.state_hash(), s.state_hash());
        assert_eq!(loaded.history(), s.history());
        assert_eq!(
            loaded.world().econ.markets[0].budget.tax_rates,
            s.world().econ.markets[0].budget.tax_rates
        );
    }

    #[test]
    fn taxes_public_priorities_and_money_by_command() {
        use crate::econ::{Market, public};
        let mut s = session(1);
        s.sim.run_until(Date::new(1925, 1, 2));
        let mut world = s.world().clone();
        world.econ.markets = vec![Market::empty(0), Market::empty(0)];
        let mut s = Session::new(world, 42, Date::new(1925, 1, 2), 1, None);
        s.submit(GameCommand::SetTaxRates {
            tag: "BRA".into(),
            rates: Some([30, 80, 900]),
        });
        s.submit(GameCommand::SetPublicPriority {
            tag: "ARG".into(),
            weights: [0, 9, 99, 1, 4],
        });
        s.submit(GameCommand::SetMigrationLaw {
            tag: "ARG".into(),
            law: crate::econ::migration::MigrationLaw::Restricted,
        });
        s.submit(GameCommand::SetTaxRates {
            tag: "XXX".into(),
            rates: Some([1, 1, 1]),
        });
        s.submit(GameCommand::SetPolicyRate {
            tag: "BRA".into(),
            rate: Some(65_000),
        });
        s.submit(GameCommand::SetCentralBank {
            tag: "ARG".into(),
            bank: crate::econ::money::CentralBank::Autonomous,
        });
        s.sim.run_until(Date::new(1925, 1, 4));
        let bra = &s.world().econ.markets[0].budget;
        assert!(!bra.tax_auto);
        assert_eq!(
            bra.tax_rates,
            [Fixed::from_raw(30), Fixed::from_raw(80), public::MAX_TAX]
        );
        assert_eq!(
            s.world().econ.markets[1].budget.priority,
            [0, 9, public::MAX_PRIORITY, 1, 4]
        );
        assert_eq!(
            s.world().econ.markets[1].laws.migration,
            crate::econ::migration::MigrationLaw::Restricted
        );
        assert_eq!(
            s.world().econ.markets[0].money.rate_command,
            Some(crate::econ::money::MAX_RATE)
        );
        assert_eq!(
            s.world().econ.markets[1].money.bank,
            crate::econ::money::CentralBank::Autonomous
        );
        s.submit(GameCommand::SetTaxRates {
            tag: "BRA".into(),
            rates: None,
        });
        s.sim.run_until(Date::new(1925, 1, 6));
        let bra = &s.world().econ.markets[0].budget;
        assert!(bra.tax_auto);
        assert_eq!(bra.tax_rates, public::historical_rates(1925));
    }

    #[test]
    fn refuses_a_tampered_snapshot() {
        let s = session(1);
        let mut bytes = s.save("test", "").unwrap();
        let n = bytes.len();
        bytes[n / 2] ^= 0xFF;
        assert!(Session::load(&bytes, 1, None).is_err());
    }
}
