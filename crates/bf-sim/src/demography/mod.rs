//! Births, deaths, ageing and migration between countries. Rules in
//! `docs/population.pt-BR.md` ("Demografia").
//!
//! Every state carries an age pyramid in five-year groups. Mortality by age follows one world
//! schedule moved by a health level that comes from the state's own living standard, schooling,
//! hospitals and the medicine its country uses; fertility follows one world curve moved by
//! child survival, the schooling of the mothers, work off the farm, comfort and contraception.
//! No rate is set by country or by date: the differences come from each state's economy.
//!
//! Migration between countries runs on the same monthly tick: people leave where income is low
//! for where it is several times higher, more toward countries of their language family and
//! within their empire, less far away, and only as far as the laws of both sides let them.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::{Access, Cadence, ResourceId, System, TickCtx};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use self::communities::{CommunityTable, Diffusion, RegionRows};
use crate::econ::migration::is_urban;
use crate::econ::public::{CARE_PER_PERSON, PublicKinds, coverage};
use crate::econ::week::ECON;
use crate::econ::{Catalogue, Economy, Region, milli, prof, workers};
use crate::game::GameWorld;
use crate::politics::{Politics, Scope};
use crate::polity::{POLITY, effects_in_force};
use crate::remainders::VitalRest;
use crate::research_system::RESEARCH;

pub mod communities;
pub mod education;
pub mod migration;
pub use migration::{Diaspora, Home, Push, Wave, WaveEnd, WaveRecord};

pub const DEMOGRAPHY: ResourceId = ResourceId(13);

/// A country's metropole or its colonies: the unit of migration between countries and of the
/// history series. The one place that knows how a territory maps to a market and back.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct TerritoryId(pub u16);

impl TerritoryId {
    pub const fn new(market: u16, colony: bool) -> Self {
        Self(market * 2 + colony as u16)
    }

    /// The territory of a region.
    pub fn of(r: &Region) -> Self {
        Self::new(r.market, r.colony)
    }

    /// From a dense index (`0..count`).
    pub fn from_index(i: usize) -> Self {
        Self(i as u16)
    }

    pub const fn index(self) -> usize {
        self.0 as usize
    }

    pub const fn market(self) -> usize {
        (self.0 / 2) as usize
    }

    pub const fn colony(self) -> bool {
        self.0 % 2 == 1
    }

    /// Territories of `markets` markets.
    pub const fn count(markets: usize) -> usize {
        markets * 2
    }
}

impl HashState for TerritoryId {
    fn hash_state(&self, h: &mut StateHasher) {
        self.0.hash_state(h);
    }
}

/// Five-year age groups: 0–4, 5–9, …, 75–79 and 80 and over.
pub const AGE_GROUPS: usize = 17;
/// First and last group of the mothers (15–19 to 45–49).
const FERTILE: std::ops::RangeInclusive<usize> = 3..=9;
/// Share of a woman's births in each fertile group, per mille (a standard schedule).
const FERTILITY_SHAPE: [i64; 7] = [80, 230, 250, 200, 140, 80, 20];
/// Groups whose people leave and arrive as migrants (20–34).
const MIGRANT_AGES: std::ops::RangeInclusive<usize> = 4..=6;

/// Deaths per 100,000 a year by age group, at health level 0, ¼, ½, ¾ and 1: a world
/// schedule (child deaths, an adult floor and a Gompertz rise with age) whose life expectancy
/// at birth is about 28, 39, 52, 68 and 82 years. Between knots the rates are linear.
const MORTALITY: [[i64; AGE_GROUPS]; 5] = [
    [
        13087, 1431, 627, 1167, 1184, 1211, 1254, 1323, 1434, 1612, 1899, 2361, 3103, 4297, 6216,
        9302, 19442,
    ],
    [
        8529, 938, 414, 820, 834, 857, 894, 954, 1049, 1202, 1449, 1845, 2482, 3507, 5155, 7805,
        16512,
    ],
    [
        4681, 523, 234, 506, 518, 537, 568, 618, 697, 825, 1031, 1363, 1895, 2751, 4128, 6342,
        13616,
    ],
    [
        1709, 201, 95, 237, 247, 262, 287, 327, 391, 493, 659, 925, 1352, 2040, 3146, 4923, 10765,
    ],
    [
        83, 25, 17, 52, 59, 71, 89, 119, 168, 245, 370, 571, 893, 1412, 2247, 3589, 7997,
    ],
];
/// Life expectancy at birth of each knot of [`MORTALITY`], in tenths of a year.
const LIFE_AT_KNOT: [i64; 5] = [277, 389, 525, 680, 820];

/// Health level from living standard alone: comfort (tier 3 needs met), the mothers'
/// schooling, and hunger.
const H_COMFORT: Fixed = milli(380);
const H_SCHOOLING: Fixed = milli(350);
const H_OFFSET: Fixed = milli(50);
const H_HUNGER: Fixed = milli(250);
/// Health level modern medicine reaches: a base, comfort and hospital care.
const H_MODERN: Fixed = milli(700);
const H_MODERN_COMFORT: Fixed = milli(250);
const H_MODERN_CARE: Fixed = milli(130);
/// Share of the medicine a country uses that reaches a state with no hospitals and no schools
/// (mass campaigns: vaccines, DDT, penicillin for yaws, at cents a head); the rest follows care
/// or schooling. Preston (1975): income explains 10 to 25 % of the gain in life expectancy
/// between the 1930s and the 1960s; India went from 32 to 51 years between 1941 and 1975 with
/// a sixth of its women literate and 0.5 hospital beds per thousand.
const MEDICINE_REACH: Fixed = milli(550);
/// HS1 (`Switches::hospital_needs_school`): what the hospitals free, where no mother went to
/// school, of the medicine beyond [`MEDICINE_REACH`]. From two Nigerian villages: the health
/// service alone cut infant mortality by 20 %, with an educated mother by 87 %. A weak source,
/// one case read second hand (Ahonsi 1992); no source was found for the hospital alone in years
/// of life.
const CARE_ALONE: Fixed = Fixed::from_raw(230);
/// Strength of the medicine the richest countries already used in 1925 (vaccination, sanitation,
/// antisepsis): it is part of the living standard in [`health`], so only what comes after it
/// counts as modern medicine.
const MEDICINE_1925: Fixed = milli(200);
/// Strength at which modern medicine is complete: antibiotics, vaccines and insecticides are
/// half of the tree's medicine and did most of the work.
const MEDICINE_FULL: Fixed = milli(800);

/// Children per woman before and after the transition; without modern contraception the
/// transition stops this much higher (withdrawal, late marriage).
pub const TFR_HIGH: Fixed = milli(6500);
const TFR_LOW: Fixed = milli(1750);
const TFR_WITHOUT_PILL: Fixed = milli(500);
/// Land hunger, the preventive check: where the cropland a farmer has (open and still to clear,
/// farm levels per thousand farmers) is below `LAND_SCARCE` and below the state's own of 1925,
/// fertility falls in proportion to what was lost, by `LAND_BRAKE` at most. Brazil, Argentina
/// and Africa have land to clear and do not brake; rural Asia does. An absolute measure alone
/// would brake the irrigated Nile in 1925, where fertility was 6.5.
const LAND_BRAKE: Fixed = milli(500);
const LAND_SCARCE: Fixed = milli(20_000);
/// Weights of the transition score and where the transition starts and ends.
const F_SURVIVAL: Fixed = milli(300);
const F_SCHOOLING: Fixed = milli(570);
const F_OFF_FARM: Fixed = milli(30);
const F_COMFORT: Fixed = milli(100);
const F_CONTRACEPTION: Fixed = milli(170);
/// Weight of the diffusion of the transition along language families. Centred on the world
/// mean, it moves no one on average; between a family wholly in transition and one not at all
/// it is 0.10 of score, about ten years at the median rise of the score where the fall starts
/// (0.0095 a year; docs, "Cultura e religião na natalidade": Spolaore and Wacziarg 2022 give 7 to
/// 12 years per standard deviation of linguistic distance).
pub const F_DIFFUSION: Fixed = milli(100);
/// With `Switches::fertility_custom` (docs/fertility-schooling.pt-BR.md, "NE1-B"): the part of
/// [`F_SCHOOLING`] that the schooling gained since the start hands over to the custom of small
/// families. What stays with the school, 0.20, is what Indian panels with controls find (0.020
/// to 0.030 children per point of women's literacy; the full weight gives 0.071). The reach of
/// contraception is split the same way: those panels do not take it out of the school's effect.
pub const F_CUSTOM: Fixed = milli(370);
/// Months for the custom to close its gap to how far the peoples of the same language families
/// have gone: a generation. Worked out on a stored century, India's births then fall by 0.30 per
/// woman in the 1980s beyond schooling and survival; Drèze and Murthi (2001) find 0.35.
const CUSTOM_MONTHS: i64 = 360;
/// The custom is kept in millionths: a month moves it by less than a thousandth.
pub const CUSTOM_WHOLE: i32 = 1_000_000;
/// The most the custom may start at (`Switches::fertility_start_1925`): a country whose families
/// were smaller than its schools explain (Portugal, Romania, Greece) starts above the 1 the
/// custom climbs to.
const CUSTOM_START_MAX: i32 = 2 * CUSTOM_WHOLE;
const F_START: Fixed = milli(450);
const F_END: Fixed = milli(900);
/// Child deaths before 5 (per mille) at which survival counts as 0 and as 1 in the score.
const Q5_HIGH: i64 = 500;
const Q5_LOW: i64 = 20;

/// Share of the contraception a country uses that reaches mothers with neither schooling nor a
/// health service; the rest arrives with whichever of the two the state has more of: family
/// planning came through clinics and health posts as much as through schools (barefoot doctors
/// in China, Indonesia, Bangladesh).
const CONTRACEPTION_REACH: Fixed = milli(50);
/// Months for the mothers' schooling to close the gap with today's literacy: girls at school
/// now are mothers in 15 to 20 years.
const SCHOOLING_MONTHS: i64 = 240;
/// Spreads the months of [`schooling_step`] over the [`SCHOOLING_MONTHS`]: no common factor with
/// 240, and any run of months falls evenly among them.
const STEP_SPREAD: u64 = 89;

/// A month of the mothers' schooling towards `women`, a 240th of the gap
/// (`Switches::mothers_schooling_step`). [`Fixed`] keeps thousandths, so the gap's 240th is
/// rarely a whole one: the part left over is the share of the months that move one thousandth
/// more. `turn` says which months, and nothing has to be kept from one to the next.
fn schooling_step(now: Fixed, women: Fixed, turn: u64) -> Fixed {
    let gap = (women - now).raw();
    let phase = ((turn % SCHOOLING_MONTHS as u64) * STEP_SPREAD % SCHOOLING_MONTHS as u64) as i64;
    let more = i64::from(gap.abs() % SCHOOLING_MONTHS > phase);
    now + Fixed::from_raw((gap.abs() / SCHOOLING_MONTHS + more) * gap.signum())
}

/// Girls go to school after boys where schooling is scarce: women's literacy is
/// `literacy × (1 − GIRLS_GAP × (1 − literacy))`. Census literacy, total and women (World Bank
/// WDI, SE.ADT.LITR.ZS and .FE.ZS): India 1991 48 and 34 %, Egypt 1986 44 and 31 %, Algeria 1987
/// 50 and 36 %, Nigeria 1991 56 and 44 %, Turkey 1990 79 and 69 % (a gap of 0.5 to 0.65); Mexico
/// 1990 88 and 85 % and Brazil 1980 75 and 73 % have less.
const GIRLS_GAP: Fixed = milli(500);

/// Literacy of the women of a region whose literacy is `l`.
pub fn women_literacy(l: Fixed) -> Fixed {
    l * (Fixed::ONE - GIRLS_GAP * (Fixed::ONE - l))
}

/// `data/scenario/1925/fertility.ron` (`Switches::fertility_start_1925`): children per woman in
/// 1925 of the countries whose fertility was already falling and is known from statistics. Read
/// in the first month alone, to set where their custom of small families starts.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FertilityStart {
    pub units: Vec<FertilityUnit>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FertilityUnit {
    pub tag: String,
    /// Children per woman in 1925, the metropole alone.
    pub tfr: Fixed,
    /// Who else gives the number: `HFD`, `other` (a second source that is not named here, see
    /// SOURCES.md) or `none`.
    pub checked: String,
}

/// Life expectancy at birth in 1925 of the countries where it is known from statistics
/// (`Switches::life_start_1925`). Read in the first month alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LifeStart {
    pub units: Vec<LifeUnit>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifeUnit {
    pub tag: String,
    /// Years, the metropole alone.
    pub life: Fixed,
}

/// `GameWorld::life_start` is kept in millionths of the health level: a month moves it by less
/// than a thousandth.
pub const LIFE_WHOLE: i32 = 1_000_000;
/// Months in which what 1925 adds to the health of the rule fades: a generation, as the custom.
const LIFE_MORE_MONTHS: i32 = 360;
/// Months in which what 1925 takes from it fades. Read from the series: without the rule, the
/// median excess of the seven countries over their life of 1925 falls from 6.4 to 0.6 years by
/// 1935, a pace of about four years, rounded to five. So 1935 does not test this number.
const LIFE_LESS_MONTHS: i32 = 60;
/// The least life a start aims at: a tenth of a year over the table's end, below which a lower
/// health changes nothing.
const LIFE_LEAST: Fixed = milli(LIFE_AT_KNOT[0] * 100 + 100);

/// A month of what 1925 adds to the health of a region. It reaches zero.
fn life_next(now: i32) -> i32 {
    let months = if now > 0 {
        LIFE_MORE_MONTHS
    } else {
        LIFE_LESS_MONTHS
    };
    let step = now / months;
    now - if step == 0 { now.signum() } else { step }
}

/// `data/scenario/1925/fertility_before_fall.ron` (`Switches::fertility_before_fall`): children per
/// woman before the fall in the countries of 1925 where a study of the period gives them. The
/// others have [`TFR_HIGH`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FertilityBeforeFall {
    pub units: Vec<BeforeFallUnit>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeforeFallUnit {
    pub tag: String,
    /// Children per woman while no family limits its births, the metropole alone.
    pub tfr: Fixed,
}

/// Age pyramid and migration links of every state, saved and hashed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemographyState {
    /// People in each age group, by region. Rescaled every month to the region's population
    /// (which other systems move: internal migration). Empty before the first month.
    pub ages: Vec<[i64; AGE_GROUPS]>,
    /// Literacy of the mothers: the women's literacy of the region followed with a lag of a generation.
    pub schooling: Vec<Fixed>,
    /// Land per farmer of each region in its first month, the measure of land hunger.
    #[serde(default)]
    pub land_1925: Vec<Fixed>,
    /// Last month's rates by region.
    pub vital: Vec<Vital>,
    /// Territories (`market * 2 + colony`): centre of population and language family.
    pub territories: Vec<Territory>,
    /// People abroad by origin, destination and culture, sorted by them.
    #[serde(default)]
    pub diaspora: Vec<Diaspora>,
    /// Minorities with a road of their own abroad, sorted by origin and culture.
    #[serde(default)]
    pub homes: Vec<Home>,
    /// Mass migrations under way, and those that ended.
    #[serde(default)]
    pub waves: Vec<Wave>,
    #[serde(default)]
    pub waves_ended: Vec<WaveRecord>,
    /// People by community and profession, by region (`communities::RegionRows`). Empty in a
    /// world without communities and in saves from before them (filled on the next month).
    #[serde(default)]
    pub communities: Vec<RegionRows>,
}

/// One term of the fertility score of a territory ([`DemographyState::fertility_breakdown`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FertilityTerm {
    pub key: &'static str,
    pub value: Fixed,
    pub weight: Fixed,
    pub contribution: Fixed,
}

/// Rates of a region, per thousand people a year, and what produced them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vital {
    pub births: Fixed,
    pub deaths: Fixed,
    /// Immigrants minus emigrants.
    pub migration: Fixed,
    /// Life expectancy at birth of this month's mortality, years.
    pub life: Fixed,
    /// Children per woman at this month's fertility.
    pub tfr: Fixed,
    /// Values of [`FERTILITY_TERMS`] this month.
    #[serde(default)]
    pub fertility_terms: [Fixed; 5],
    /// Children per woman of each profession (`prof`), at its own comfort and work; `tfr` is
    /// their mean weighted by the size of each pop. An output for the screen and the history
    /// that nothing in the simulation reads: recomputed every month, it is not saved nor
    /// hashed, so saves keep their format and are zero until the first month after a load.
    #[serde(skip)]
    pub tfr_by_class: [Fixed; prof::P],
    /// The diffusion term (`F_DIFFUSION`): its value, the people-weighted mean over the
    /// region's communities, and the world mean it is centred on. An output like
    /// `tfr_by_class`: not saved, not hashed.
    #[serde(skip)]
    pub diffusion: [Fixed; 2],
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Territory {
    /// Latitude and longitude of the population centre, degrees.
    pub lat: Fixed,
    pub lon: Fixed,
    /// Index into [`crate::communities::CULTURE_FAMILIES`] of the largest language family;
    /// `u8::MAX` when unknown.
    pub family: u8,
    /// Index into the scenario's cultures of the largest culture; `u16::MAX` when unknown.
    #[serde(default = "no_culture")]
    pub culture: u16,
}

fn no_culture() -> u16 {
    u16::MAX
}

/// [`DemographyState`] as saves wrote it before the communities (`game::decode_world`).
#[derive(Deserialize)]
pub(crate) struct DemographyBeforeCommunities {
    ages: Vec<[i64; AGE_GROUPS]>,
    schooling: Vec<Fixed>,
    land_1925: Vec<Fixed>,
    vital: Vec<Vital>,
    territories: Vec<Territory>,
    diaspora: Vec<Diaspora>,
    homes: Vec<Home>,
    waves: Vec<Wave>,
    waves_ended: Vec<WaveRecord>,
}

impl From<DemographyBeforeCommunities> for DemographyState {
    fn from(d: DemographyBeforeCommunities) -> Self {
        Self {
            ages: d.ages,
            schooling: d.schooling,
            land_1925: d.land_1925,
            vital: d.vital,
            territories: d.territories,
            diaspora: d.diaspora,
            homes: d.homes,
            waves: d.waves,
            waves_ended: d.waves_ended,
            // Filled from the 1925 compositions on the next demography month.
            communities: Vec::new(),
        }
    }
}

impl HashState for Vital {
    fn hash_state(&self, h: &mut StateHasher) {
        for v in [
            self.births,
            self.deaths,
            self.migration,
            self.life,
            self.tfr,
        ] {
            v.hash_state(h);
        }
        self.fertility_terms.as_slice().hash_state(h);
    }
}

impl HashState for Territory {
    fn hash_state(&self, h: &mut StateHasher) {
        self.lat.hash_state(h);
        self.lon.hash_state(h);
        self.family.hash_state(h);
        self.culture.hash_state(h);
    }
}

impl HashState for DemographyState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.ages.len());
        for a in &self.ages {
            a.as_slice().hash_state(h);
        }
        self.schooling.hash_state(h);
        self.land_1925.hash_state(h);
        self.vital.hash_state(h);
        self.territories.hash_state(h);
        self.diaspora.hash_state(h);
        self.homes.hash_state(h);
        self.waves.hash_state(h);
        self.waves_ended.hash_state(h);
        // Worlds without communities keep their old hash, and old saves load.
        if !self.communities.is_empty() {
            h.write_len(self.communities.len());
            for c in &self.communities {
                c.hash_state(h);
            }
        }
    }
}

impl DemographyState {
    /// Share of a country's people (metropole and colonies) who came from another country or
    /// descend from those who did, 0–1: the diaspora stock whose destination is the country.
    /// Moves within a country (metropole and colonies) do not count. The `immigrant_share` the
    /// politics measures.
    pub fn immigrant_share(&self, econ: &Economy, country: usize) -> Fixed {
        let people: i64 = econ
            .regions
            .iter()
            .filter(|r| usize::from(r.market) == country)
            .map(|r| r.population())
            .sum();
        if people <= 0 {
            return Fixed::ZERO;
        }
        let abroad: i64 = self
            .immigrants_by_origin(country)
            .iter()
            .map(|(_, n)| *n)
            .sum();
        Fixed::from_ratio(abroad.min(people), people)
    }

    /// People of foreign origin in a country by origin country (index of the market), largest
    /// first.
    pub fn immigrants_by_origin(&self, country: usize) -> Vec<(usize, i64)> {
        let mut by = std::collections::BTreeMap::new();
        for d in &self.diaspora {
            let (o, t) = (d.origin.market(), d.dest.market());
            if t == country && o != country && d.people > 0 {
                *by.entry(o).or_insert(0i64) += d.people;
            }
        }
        let mut out: Vec<(usize, i64)> = by.into_iter().collect();
        out.sort_by_key(|&(o, n)| (-n, o));
        out
    }

    /// Why women have the children they have in a territory (`market`, `colony`): every term
    /// of the fertility score with its value (0–1, weighted by population), its weight and its
    /// contribution (value × weight); the transition starts at a score of `F_START` and ends at
    /// `F_END`. Empty before the first month. `custom` is `GameWorld::family_custom`: with it the
    /// school keeps part of its weight and the custom, one more term, has the rest.
    pub fn fertility_breakdown(
        &self,
        econ: &Economy,
        market: u16,
        colony: bool,
        custom: &[i32],
    ) -> Vec<FertilityTerm> {
        let mut sum = [0i128; 5];
        let mut people = 0i128;
        let mut diffusion = [0i128; 2];
        let mut custom_sum = 0i128;
        for (ri, (r, v)) in econ.regions.iter().zip(&self.vital).enumerate() {
            if r.market != market || r.colony != colony {
                continue;
            }
            let n = i128::from(r.population());
            people += n;
            custom_sum += custom.get(ri).map_or(0, |&c| i128::from(c) * n);
            for (s, x) in sum.iter_mut().zip(v.fertility_terms) {
                *s += i128::from(x.raw()) * n;
            }
            for (s, x) in diffusion.iter_mut().zip(v.diffusion) {
                *s += i128::from(x.raw()) * n;
            }
        }
        if people == 0 {
            return Vec::new();
        }
        // With the custom, the school keeps part of its weight and the custom has the rest.
        let mut out: Vec<FertilityTerm> = FERTILITY_TERMS
            .iter()
            .zip(sum)
            .map(|(&(key, weight), s)| {
                let value = Fixed::from_raw((s / people) as i64);
                let weight = if key == "schooling" && !custom.is_empty() {
                    weight - F_CUSTOM
                } else {
                    weight
                };
                FertilityTerm {
                    key,
                    value,
                    weight,
                    contribution: value * weight,
                }
            })
            .collect();
        if !custom.is_empty() {
            let value = Fixed::from_raw((custom_sum / people / 1000) as i64);
            out.push(FertilityTerm {
                key: "custom",
                value,
                weight: F_CUSTOM,
                contribution: value * F_CUSTOM,
            });
        }
        // Diffusion, with the communities: its contribution is centred on the world mean.
        if self.communities.iter().any(|c| !c.ids.is_empty()) {
            let value = Fixed::from_raw((diffusion[0] / people) as i64);
            let mean = Fixed::from_raw((diffusion[1] / people) as i64);
            out.push(FertilityTerm {
                key: "diffusion",
                value,
                weight: F_DIFFUSION,
                contribution: (value - mean) * F_DIFFUSION,
            });
        }
        out
    }

    pub fn is_empty(&self) -> bool {
        self.territories.is_empty() && self.ages.is_empty()
    }

    /// Life expectancy and children per woman of a territory (`market`, `colony`), weighted by
    /// population; `None` before the first month.
    pub fn territory_rates(&self, econ: &Economy, market: u16, colony: bool) -> Option<Vital> {
        let mut sum = [0i128; 5];
        let mut people = 0i128;
        for (r, v) in econ.regions.iter().zip(&self.vital) {
            if r.market != market || r.colony != colony {
                continue;
            }
            let n = i128::from(r.population());
            people += n;
            for (s, x) in sum
                .iter_mut()
                .zip([v.births, v.deaths, v.migration, v.life, v.tfr])
            {
                *s += i128::from(x.raw()) * n;
            }
        }
        (people > 0).then(|| {
            let f = |s: i128| Fixed::from_raw((s / people) as i64);
            Vital {
                births: f(sum[0]),
                deaths: f(sum[1]),
                migration: f(sum[2]),
                life: f(sum[3]),
                tfr: f(sum[4]),
                // The terms by territory: `fertility_breakdown`.
                fertility_terms: [Fixed::ZERO; 5],
                tfr_by_class: [Fixed::ZERO; prof::P],
                diffusion: [Fixed::ZERO; 2],
            }
        })
    }
}

/// Static facts of the territories, from the map and the communities, at the start.
pub fn territories(
    econ: &Economy,
    map: &crate::scenario::MapFile,
    communities: Option<&crate::communities::Communities>,
) -> Vec<Territory> {
    let n = TerritoryId::count(econ.markets.len());
    // (people, Σ lat × people, Σ lon × people) and people by language family.
    let mut acc = vec![(0f64, 0f64, 0f64); n];
    let families = crate::communities::CULTURE_FAMILIES.len();
    let mut by_family = vec![vec![0f64; families]; n];
    let cultures = communities.map_or(0, |c| c.cultures.len());
    let mut by_culture = vec![vec![0f64; cultures]; n];
    let meta = &map.meta;
    let miller = |lat: f64| {
        1.25 * (std::f64::consts::FRAC_PI_4 + 0.4 * lat.to_radians())
            .tan()
            .ln()
    };
    let (top, bottom) = (miller(meta.lat_top), miller(meta.lat_bottom));
    for r in &econ.regions {
        let t = TerritoryId::of(r).index();
        let Some(def) = map.states.iter().find(|d| d.id == r.state) else {
            continue;
        };
        let people = r.population() as f64;
        let lon = f64::from(def.center.0) / f64::from(meta.width.max(1)) * 360.0 - 180.0;
        let y = top - f64::from(def.center.1) / f64::from(meta.height.max(1)) * (top - bottom);
        let lat = ((y / 1.25).exp().atan() - std::f64::consts::FRAC_PI_4) / 0.4;
        let a = &mut acc[t];
        a.0 += people;
        a.1 += lat.to_degrees() * people;
        a.2 += lon * people;
        if let Some(c) = communities
            && let Some(mix) = c.states.iter().find(|m| m.state == def.key)
        {
            for &(id, share) in &mix.shares {
                let culture = c.communities[id as usize].0 as usize;
                let fam = &c.cultures[culture].family;
                if let Some(f) = crate::communities::CULTURE_FAMILIES
                    .iter()
                    .position(|k| k == fam)
                {
                    by_family[t][f] += people * f64::from(share);
                }
                by_culture[t][culture] += people * f64::from(share);
            }
        }
    }
    acc.iter()
        .zip(&by_family)
        .zip(&by_culture)
        .map(|((&(p, lat, lon), fam), cul)| {
            let (lat, lon) = if p > 0.0 {
                (lat / p, lon / p)
            } else {
                (0.0, 0.0)
            };
            let family = fam
                .iter()
                .enumerate()
                .filter(|(_, v)| **v > 0.0)
                .max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(&a.0)))
                .map_or(u8::MAX, |(i, _)| i as u8);
            let culture = cul
                .iter()
                .enumerate()
                .filter(|(_, v)| **v > 0.0)
                .max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(&a.0)))
                .map_or(u16::MAX, |(i, _)| i as u16);
            Territory {
                lat: Fixed::from_ratio((lat * 10.0).round() as i64, 10),
                lon: Fixed::from_ratio((lon * 10.0).round() as i64, 10),
                family,
                culture,
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Rules

/// Health level 0–1 of a region.
pub struct HealthInputs {
    pub comfort: Fixed,
    pub food: Fixed,
    pub schooling: Fixed,
    pub care: Fixed,
    /// Strength of the medicine the country uses, 0–1.
    pub medicine: Fixed,
    /// `Switches::hospital_needs_school`: hospitals alone free little of the medicine.
    pub needs_school: bool,
    /// What the place still has of its life of 1925 beyond the rule's
    /// (`Switches::life_start_1925`): water, sewers, infant care, local diseases. It counts
    /// before modern medicine, which brings every place towards the same level. Zero without the
    /// rule.
    pub start: Fixed,
}

pub fn health(i: &HealthInputs) -> Fixed {
    let before = (i.comfort * H_COMFORT + i.schooling * H_SCHOOLING
        - H_OFFSET
        - (Fixed::ONE - i.food.min(Fixed::ONE)) * H_HUNGER
        + i.start)
        .clamp(Fixed::ZERO, Fixed::ONE);
    let modern = (H_MODERN + i.comfort * H_MODERN_COMFORT + i.care * H_MODERN_CARE).min(Fixed::ONE);
    let freed = if i.needs_school {
        i.schooling + i.care * CARE_ALONE * (Fixed::ONE - i.schooling)
    } else {
        i.care.max(i.schooling)
    };
    let reach = MEDICINE_REACH + (Fixed::ONE - MEDICINE_REACH) * freed;
    let modern_medicine = ((i.medicine - MEDICINE_1925) / (MEDICINE_FULL - MEDICINE_1925))
        .clamp(Fixed::ZERO, Fixed::ONE);
    let medicine = modern_medicine * reach;
    (before + (modern - before).max(Fixed::ZERO) * medicine).clamp(Fixed::ZERO, Fixed::ONE)
}

/// Deaths per 100,000 a year in each age group at health level `h`.
pub fn mortality(h: Fixed) -> [i64; AGE_GROUPS] {
    let x = h.clamp(Fixed::ZERO, Fixed::ONE).raw() * 4; // 0..4000
    let k = (x / 1000).min(3) as usize;
    let f = x - k as i64 * 1000;
    std::array::from_fn(|g| (MORTALITY[k][g] * (1000 - f) + MORTALITY[k + 1][g] * f + 500) / 1000)
}

/// Life expectancy at birth at health level `h`, years.
pub fn life_expectancy(h: Fixed) -> Fixed {
    let x = h.clamp(Fixed::ZERO, Fixed::ONE).raw() * 4;
    let k = (x / 1000).min(3) as usize;
    let f = x - k as i64 * 1000;
    Fixed::from_raw((LIFE_AT_KNOT[k] * (1000 - f) + LIFE_AT_KNOT[k + 1] * f) / 10)
}

/// Children per woman.
pub struct FertilityInputs {
    /// Deaths before age 5, per 100,000 a year in the 0–4 group.
    pub child_deaths: i64,
    pub schooling: Fixed,
    pub off_farm: Fixed,
    pub comfort: Fixed,
    /// Contraception the country uses, 0–1, as far as the mothers went to school.
    pub contraception: Fixed,
    /// The diffusion term centred on the world mean: positive where the mother's language
    /// family is further into the transition than the world, negative where it is behind
    /// (`communities::Diffusion`). Zero without communities.
    pub diffusion: Fixed,
    /// The custom of small families less the mothers' schooling
    /// (`Switches::fertility_custom`). Zero without the rule.
    pub custom: Fixed,
    /// Children per woman before the fall: [`TFR_HIGH`], or the country's own
    /// (`Switches::fertility_before_fall`).
    pub before_fall: Fixed,
}

/// What moves fertility, in the order of [`FERTILITY_TERMS`]: each value is 0–1, and the
/// transition score is the sum of value × weight. A new cause (the diffusion of the transition
/// across a language family, a religion's measured effect) enters as one more term here.
pub const FERTILITY_TERMS: [(&str, Fixed); 5] = [
    ("child_survival", F_SURVIVAL),
    ("schooling", F_SCHOOLING),
    ("off_farm", F_OFF_FARM),
    ("comfort", F_COMFORT),
    ("contraception", F_CONTRACEPTION),
];

/// Values of [`FERTILITY_TERMS`] for these inputs.
pub fn fertility_values(i: &FertilityInputs) -> [Fixed; 5] {
    // Share of children dead before 5, per mille: 1 − (1 − 2.5m)/(1 + 2.5m).
    let m = i.child_deaths; // per 100,000
    let q5 = 1000 - (100_000 - 250 * m / 100).max(0) * 1000 / (100_000 + 250 * m / 100);
    let survival = Fixed::from_ratio((Q5_HIGH - q5).clamp(0, Q5_HIGH - Q5_LOW), Q5_HIGH - Q5_LOW);
    [
        survival,
        i.schooling,
        i.off_farm,
        i.comfort,
        i.contraception,
    ]
}

pub fn fertility(i: &FertilityInputs) -> Fixed {
    let values = fertility_values(i);
    let score = values
        .iter()
        .zip(FERTILITY_TERMS)
        .fold(Fixed::ZERO, |acc, (v, (_, w))| acc + *v * w)
        + i.diffusion * F_DIFFUSION
        + i.custom * F_CUSTOM;
    let t = ((score - F_START) / (F_END - F_START)).clamp(Fixed::ZERO, Fixed::ONE);
    let smooth = t * t * (Fixed::from_int(3) - t * 2);
    let floor = TFR_LOW + TFR_WITHOUT_PILL * (Fixed::ONE - i.contraception.min(Fixed::ONE));
    floor + (i.before_fall - floor) * (Fixed::ONE - smooth)
}

/// A share as the custom keeps it.
fn custom_of(share: Fixed) -> i32 {
    (share.clamp(Fixed::ZERO, Fixed::ONE).raw() * 1000) as i32
}

/// A month of the custom towards `target` ([`CUSTOM_WHOLE`]ths). It does not fall back: no people
/// that took to small families is known to have left them for good.
fn custom_next(now: i32, target: i32) -> i32 {
    now + (i64::from((target - now).max(0)) / CUSTOM_MONTHS) as i32
}

/// The parts of a birth and of a death that [`month`] counts in: women are half the group, a
/// group spans five years, and the month is a twelfth of the yearly rates.
pub const BIRTH_UNIT: i128 = 2 * 5 * 12 * 1_000_000;
pub const DEATH_UNIT: i128 = 12 * 100_000;

/// One month of births, deaths and ageing on a pyramid: returns births and deaths. With `rest`
/// (`Switches::carry_vital_rest`) the fractions of a person wait for the next month; without it
/// they are dropped.
fn month(
    ages: &mut [i64; AGE_GROUPS],
    deaths_per_100k: &[i64; AGE_GROUPS],
    tfr: Fixed,
    mut rest: Option<&mut VitalRest>,
) -> (i64, i64) {
    let tfr = tfr.raw(); // thousandths of a child
    let mut births = rest.as_ref().map_or(0, |r| i128::from(r.births));
    for (g, shape) in FERTILE.zip(FERTILITY_SHAPE) {
        births += i128::from(ages[g]) * i128::from(tfr) * i128::from(shape);
    }
    if let Some(r) = rest.as_deref_mut() {
        r.births = (births % BIRTH_UNIT) as u32;
    }
    let births = (births / BIRTH_UNIT) as i64;
    let mut deaths = 0;
    for (a, &m) in ages.iter_mut().zip(deaths_per_100k) {
        let mut d = i128::from(*a) * i128::from(m);
        if let Some(r) = rest.as_deref_mut() {
            // To the next group, and from the last one to the next month.
            d += i128::from(r.deaths);
            r.deaths = (d % DEATH_UNIT) as u32;
        }
        let d = (d / DEATH_UNIT) as i64;
        *a -= d;
        deaths += d;
    }
    // A sixtieth of each group grows into the next every month.
    let mut moving = [0i64; AGE_GROUPS];
    for g in 0..AGE_GROUPS - 1 {
        moving[g] = ages[g] / 60;
    }
    for g in 0..AGE_GROUPS - 1 {
        ages[g] -= moving[g];
        ages[g + 1] += moving[g];
    }
    ages[0] += births;
    (births, deaths)
}

/// Years of the past a pyramid is grown over, and the share of today's development (comfort,
/// schooling, work off the farm) the region had at their start.
const PAST_YEARS: i64 = 60;
const PAST_DEVELOPMENT: Fixed = milli(650);

/// The age structure of the start: a population stable at the rates of `PAST_YEARS` ago, when
/// it had `PAST_DEVELOPMENT` of today's development, then grown through those years as the
/// development rose to today's. `rates(d)` gives mortality and fertility at development share
/// `d` of today's.
pub fn initial_pyramid(
    people: i64,
    rates: impl Fn(Fixed) -> ([i64; AGE_GROUPS], Fixed),
) -> [i64; AGE_GROUPS] {
    let mut ages = [1_000_000i64; AGE_GROUPS];
    let (m, f) = rates(PAST_DEVELOPMENT);
    for _ in 0..150 {
        for _ in 0..12 {
            month(&mut ages, &m, f, None);
        }
        ages = rescale(&ages, 17_000_000);
    }
    for y in 0..PAST_YEARS {
        let d = PAST_DEVELOPMENT + (Fixed::ONE - PAST_DEVELOPMENT).mul_ratio(y, PAST_YEARS);
        let (m, f) = rates(d);
        for _ in 0..12 {
            month(&mut ages, &m, f, None);
        }
        ages = rescale(&ages, 17_000_000);
    }
    rescale(&ages, people)
}

/// Scales a pyramid to `people`, rounding so that the groups add up exactly.
pub fn rescale(ages: &[i64; AGE_GROUPS], people: i64) -> [i64; AGE_GROUPS] {
    let total: i64 = ages.iter().sum();
    if total <= 0 {
        let mut out = [0; AGE_GROUPS];
        out[5] = people.max(0);
        return out;
    }
    let mut out: [i64; AGE_GROUPS] = std::array::from_fn(|g| {
        (i128::from(ages[g]) * i128::from(people) / i128::from(total)) as i64
    });
    let missing = people - out.iter().sum::<i64>();
    // The remainder goes to the largest group.
    let big = (0..AGE_GROUPS)
        .max_by_key(|&g| (out[g], std::cmp::Reverse(g)))
        .unwrap_or(0);
    out[big] += missing;
    out
}

// ---------------------------------------------------------------------------------------------
// System

pub struct Demography {
    pub cat: Arc<Catalogue>,
    kinds: PublicKinds,
    /// The law catalogue and the indices of the `immigration` and `emigration` effects.
    laws: Option<(Arc<Politics>, usize, usize)>,
    /// Whether each farm of `resources::FARMS` is cropland (not pasture, forest or fishery).
    crop: Vec<bool>,
    /// The community catalogue; without it the population has no communities.
    table: Option<Arc<CommunityTable>>,
    /// Schooling of 1925, the literacy campaign and the school buildings; without them literacy
    /// follows the economy's yearly rule.
    education: Option<Arc<education::EducationRules>>,
    /// Base price of the good `schooling` (a primary pupil-year), resolved at load: the
    /// literacy campaign's cost.
    schooling_price: Fixed,
    /// EW1 B: migrants abroad also follow the empty manual places (`Switches::migration_to_vacancy`).
    to_vacancy: bool,
    /// `Switches::hospital_needs_school` (HS1).
    needs_school: bool,
    /// The fractions of births and deaths wait for the next month (`Switches::carry_vital_rest`).
    vital_rest: bool,
    /// Part of the school's weight goes to the custom (`Switches::fertility_custom`).
    custom: bool,
    /// Children per woman of 1925 that the custom starts from (`Switches::fertility_start_1925`).
    start_1925: Option<Arc<FertilityStart>>,
    /// Life expectancy of 1925 that countries start from (`Switches::life_start_1925`).
    life_1925: Option<Arc<LifeStart>>,
    /// Small gaps move the mothers' schooling too (`Switches::mothers_schooling_step`).
    small_steps: bool,
    /// Children per woman before the fall, by state id less one, where a country has its own
    /// (`Switches::fertility_before_fall`).
    before_fall: Option<Arc<Vec<Fixed>>>,
}

impl Demography {
    /// With the children per woman before the fall of the countries that have their own.
    pub fn with_before_fall(mut self, by_state: Option<Arc<Vec<Fixed>>>) -> Self {
        self.before_fall = by_state;
        self
    }

    /// Children per woman before the fall in a region. It goes with the state, not with its owner.
    fn before_fall(&self, r: &Region) -> Fixed {
        self.before_fall
            .as_ref()
            .and_then(|v| v.get(usize::from(r.state).wrapping_sub(1)))
            .copied()
            .unwrap_or(TFR_HIGH)
    }

    /// With the pull of the empty manual places on migrants from abroad.
    pub fn with_vacancy_pull(mut self, on: bool) -> Self {
        self.to_vacancy = on;
        self
    }

    /// With hospitals that need schooling to free the medicine (HS1).
    pub fn with_hospital_needs_school(mut self, on: bool) -> Self {
        self.needs_school = on;
        self
    }

    /// With the fractions of births and deaths kept for the next month.
    pub fn with_vital_rest(mut self, on: bool) -> Self {
        self.vital_rest = on;
        self
    }

    /// With the custom of small families in the fertility score.
    pub fn with_custom(mut self, on: bool) -> Self {
        self.custom = on;
        self
    }

    /// With the custom starting where the children per woman of 1925 put it. Needs the custom.
    pub fn with_fertility_start(mut self, start: Option<Arc<FertilityStart>>) -> Self {
        self.start_1925 = start;
        self
    }

    /// What each country's custom starts above (below, if negative) the mothers' schooling, in
    /// thousandths: the least shift, the same in all its metropole, that brings its children per
    /// woman down to those of 1925. `tfr` gives a region's children per woman at a shift.
    fn start_shifts(
        &self,
        world: &GameWorld,
        tfr: impl Fn(usize, &Region, i32) -> Fixed + Sync,
    ) -> Vec<i32> {
        let mut out = vec![0; world.econ.markets.len()];
        let Some(start) = self.start_1925.as_ref().filter(|_| self.custom) else {
            return out;
        };
        for (m, (_, c)) in world.countries.iter().enumerate().take(out.len()) {
            let Some(unit) = start.units.iter().find(|u| u.tag == c.tag) else {
                continue;
            };
            let regions: Vec<(usize, &Region)> = world
                .econ
                .regions
                .iter()
                .enumerate()
                .filter(|(_, r)| usize::from(r.market) == m && !r.colony && r.population() > 0)
                .collect();
            let people: i128 = regions
                .iter()
                .map(|(_, r)| i128::from(r.population()))
                .sum();
            if people == 0 {
                continue;
            }
            let above = |shift: i32| {
                let sum: i128 = regions
                    .par_iter()
                    .map(|&(ri, r)| {
                        i128::from(tfr(ri, r, shift).raw()) * i128::from(r.population())
                    })
                    .sum();
                sum > i128::from(unit.tfr.raw()) * people
            };
            let (mut low, mut high) = (-1000, CUSTOM_START_MAX / 1000);
            while low < high {
                let mid = (low + high).div_euclid(2);
                if above(mid) {
                    low = mid + 1;
                } else {
                    high = mid;
                }
            }
            out[m] = low;
        }
        out
    }

    /// With the countries of `start` starting at their life expectancy of 1925.
    pub fn with_life_start(mut self, start: Option<Arc<LifeStart>>) -> Self {
        self.life_1925 = start;
        self
    }

    /// What 1925 adds to the health of each region, in [`LIFE_WHOLE`]ths: in every country of the
    /// list the most, the same in all its metropole, that keeps its life expectancy from passing
    /// the one of 1925. `life` gives a region's life expectancy at a shift.
    fn life_shifts(
        &self,
        world: &GameWorld,
        start: &LifeStart,
        life: impl Fn(&Region, Fixed) -> Fixed + Sync,
    ) -> Vec<i32> {
        let regions = &world.econ.regions;
        let mut out = vec![0; regions.len()];
        for (m, (_, c)) in world.countries.iter().enumerate() {
            let Some(unit) = start.units.iter().find(|u| u.tag == c.tag) else {
                continue;
            };
            let own: Vec<(usize, &Region)> = regions
                .iter()
                .enumerate()
                .filter(|(_, r)| usize::from(r.market) == m && !r.colony)
                .collect();
            let people: i128 = own.iter().map(|(_, r)| i128::from(r.population())).sum();
            if people == 0 {
                continue;
            }
            let goal = i128::from(unit.life.max(LIFE_LEAST).raw()) * people;
            let above = |shift: i64| {
                let sum: i128 = own
                    .iter()
                    .map(|(_, r)| {
                        i128::from(life(r, milli(shift)).raw()) * i128::from(r.population())
                    })
                    .sum();
                sum > goal
            };
            let (mut low, mut high) = (-1000, 1000);
            while low < high {
                let mid = (low + high + 1i64).div_euclid(2);
                if above(mid) {
                    high = mid - 1;
                } else {
                    low = mid;
                }
            }
            for (ri, _) in own {
                out[ri] = low as i32 * (LIFE_WHOLE / 1000);
            }
        }
        out
    }

    /// With the mothers' schooling moving at any gap.
    pub fn with_small_schooling_steps(mut self, on: bool) -> Self {
        self.small_steps = on;
        self
    }

    /// With schooling by cohort and level.
    pub fn with_education(mut self, rules: Option<Arc<education::EducationRules>>) -> Self {
        self.education = rules;
        self
    }

    /// One school year of every region, in January (and the start's schooling the first time):
    /// places from the school buildings, targets from the education law (primary as the
    /// economy reads it, with mission schools in the colonies; secondary and tertiary from the
    /// law's effects), the country's campaign.
    fn school_year(&self, world: &GameWorld, month: u8) -> Option<Vec<education::Schooling>> {
        use education::{SCHOOL_LEVELS, WHOLE};
        let rules = self.education.as_ref()?;
        if !rules.enabled && world.education.regions.is_empty() {
            return None;
        }
        let econ = &world.econ;
        let state = &world.demography;
        if state.ages.len() != econ.regions.len() {
            return None;
        }
        let start = world.education.regions.len() != econ.regions.len();
        let index = [
            crate::politics::effect_index("secondary_enrolment_target"),
            crate::politics::effect_index("tertiary_enrolment_target"),
        ];
        let targets: Vec<[u32; 2]> = (0..econ.markets.len())
            .map(|c| match &self.laws {
                Some((p, _, _)) if c < world.politics.laws.len() => {
                    let e = effects_in_force(p, &world.politics, c, Scope::Metropole);
                    index.map(|i| i.map_or(WHOLE, |i| (e[i].max(0) as u32 * 10).min(WHOLE)))
                }
                _ => [WHOLE, WHOLE],
            })
            .collect();
        // GDP per head of each country last year (dollars of 2011, the economy's base prices).
        let mut people = vec![0i64; econ.markets.len()];
        for r in &econ.regions {
            people[usize::from(r.market)] += r.population();
        }
        let gdp_per_head: Vec<i64> = econ
            .markets
            .iter()
            .zip(&people)
            .map(|(m, &n)| {
                // In the first year there is no last year: this year's so far, annualised
                // (the demography runs on the 15th).
                let gdp = if m.gdp_last_year > Fixed::ZERO {
                    m.gdp_last_year
                } else {
                    m.gdp_running
                        .mul_ratio(365, i64::from(month.max(1) - 1) * 30 + 15)
                };
                if n > 0 { (gdp / n).to_int_floor() } else { 0 }
            })
            .collect();
        let tag = |m: u16| {
            world
                .countries
                .iter()
                .nth(usize::from(m))
                .map(|(_, c)| c.tag.clone())
                .unwrap_or_default()
        };
        Some(
            econ.regions
                .par_iter()
                .enumerate()
                .map(|(ri, r)| {
                    let ages = &state.ages[ri];
                    if start {
                        let path = rules
                            .start
                            .path(&tag(r.market), r.colony)
                            .unwrap_or_default();
                        let attained = rules
                            .start
                            .units
                            .iter()
                            .find(|u| u.tag == tag(r.market) && u.colonies == r.colony)
                            .map(|u| {
                                let (_, p, s, t) = u.attainment_15_64;
                                let per = |v: f32| (f64::from(v) * 100.0).round() as u32;
                                [per(p + s + t), per(s + t), per(t)]
                            });
                        let lit = (r.literacy.raw().clamp(0, 1000) * 10) as u32;
                        let mut s = education::initial(ages, &path, attained, lit);
                        let asked = education::demand(gdp_per_head[usize::from(r.market)]);
                        s.gap = std::array::from_fn(|l| {
                            asked[l]
                                .saturating_sub(u32::from(s.enrolment[l]))
                                .min(education::WHOLE) as u16
                        });
                        return s;
                    }
                    let mut s = world.education.regions[ri].clone();
                    let laws = &econ.markets[usize::from(r.market)].laws;
                    let religious = if r.colony {
                        crate::econ::yearly::RELIGIOUS_SCHOOLS
                            * laws.effects[0].church_privilege.max(Fixed::ZERO)
                    } else {
                        Fixed::ZERO
                    };
                    let places: [u32; SCHOOL_LEVELS] = std::array::from_fn(|l| {
                        let pupils: i64 =
                            education::ENROLS[l].clone().map(|g| ages[g].max(0)).sum();
                        let offered = rules.kinds[l].map_or(Fixed::ZERO, |k| {
                            crate::econ::public::yearly_output(&self.cat, r, k)
                        });
                        let mut share = if pupils > 0 {
                            (offered / pupils).min(Fixed::ONE)
                        } else {
                            Fixed::ZERO
                        };
                        // Mission schools in the colonies are a floor: the start's enrolment
                        // already counts them.
                        if l == 0 {
                            share = share.max(religious).min(Fixed::ONE);
                        }
                        (share.raw().clamp(0, 1000) * 10) as u32
                    });
                    // What the state builds toward: the law's target, or what families ask for
                    // at the country's income, whichever is higher.
                    let law_primary =
                        (laws.of(r).enrolment_target.raw().clamp(0, 1000) * 10) as u32;
                    let [law_secondary, law_tertiary] = targets[usize::from(r.market)];
                    let asked = education::demand(gdp_per_head[usize::from(r.market)]);
                    let primary = law_primary.max(asked[0]);
                    let secondary = law_secondary.max(asked[1]);
                    let tertiary = law_tertiary.max(asked[2]);
                    let campaign = world
                        .education
                        .campaigns
                        .get(usize::from(r.market))
                        .is_some_and(|&y| y > 0);
                    s.year(
                        ages,
                        &education::SchoolYear {
                            places,
                            asked,
                            target: [primary, secondary, tertiary],
                            campaign: if campaign { rules.campaign.yearly() } else { 0 },
                            informal: u32::from(s.informal),
                        },
                    );
                    s
                })
                .collect(),
        )
    }

    /// With the communities in the population.
    pub fn with_communities(mut self, table: Option<Arc<CommunityTable>>) -> Self {
        self.table = table;
        self
    }

    /// Who assimilates into what this January, by territory: the primary culture and the
    /// majority religion of each (from the rows at the start of the month), the pull of the
    /// country's religion law, and the assimilation and discrimination its targeted laws put
    /// on the communities they name. `None` outside January or without communities.
    fn assimilation_laws(
        &self,
        world: &GameWorld,
        changes: &DemographyChanges,
    ) -> Option<Vec<communities::AssimilationLaw>> {
        let table = self.table.as_ref()?;
        if !changes.regions.iter().any(|m| m.rows.is_some()) {
            return None;
        }
        let econ = &world.econ;
        let nt = TerritoryId::count(econ.markets.len());
        let mut cultures: Vec<std::collections::BTreeMap<u16, i64>> = vec![Default::default(); nt];
        let mut religions: Vec<std::collections::BTreeMap<u16, i64>> = vec![Default::default(); nt];
        for (r, m) in econ.regions.iter().zip(&changes.regions) {
            let Some(rr) = &m.rows else { continue };
            let t = TerritoryId::of(r).index();
            for (id, n) in rr.by_community() {
                *cultures[t].entry(table.culture(id)).or_default() += n;
                *religions[t].entry(table.religion(id)).or_default() += n;
            }
        }
        let largest = |m: &std::collections::BTreeMap<u16, i64>| {
            m.iter()
                .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
                .map_or(u16::MAX, |(&k, _)| k)
        };
        let effect = |k: &str| crate::politics::effect_index(k);
        Some(
            (0..nt)
                .map(|t| {
                    let id = TerritoryId::from_index(t);
                    let country = id.market();
                    let (church, targeted) = match &self.laws {
                        Some((p, _, _)) if country < world.politics.laws.len() => {
                            let all =
                                effects_in_force(p, &world.politics, country, Scope::Metropole);
                            let church = effect("church_privilege").map_or(0, |e| all[e]);
                            let on = effects_in_force(p, &world.politics, country, Scope::Targeted);
                            let a = effect("assimilation").map_or(1000, |e| i128::from(on[e]));
                            let d = effect("discrimination").map_or(0, |e| i128::from(on[e]));
                            let mut targeted = std::collections::BTreeMap::new();
                            for (_, ids) in
                                world.politics.targets.get(country).into_iter().flatten()
                            {
                                for key in ids {
                                    if let Some(c) = table.keys.iter().position(|k| k == key) {
                                        targeted.insert(c as u16, (a, d));
                                    }
                                }
                            }
                            (church, targeted)
                        }
                        _ => (0, Default::default()),
                    };
                    let mut law = communities::AssimilationLaw::new(
                        largest(&cultures[t]),
                        largest(&religions[t]),
                        id.colony(),
                        church,
                    );
                    law.targeted = targeted;
                    law
                })
                .collect(),
        )
    }
    pub fn new(cat: Arc<Catalogue>, politics: Option<Arc<Politics>>) -> Self {
        let kinds = PublicKinds::new(&cat);
        let laws = politics.map(|p| {
            let index = |k| crate::politics::effect_index(k).expect("migration law effect");
            (p, index("immigration"), index("emigration"))
        });
        let crop = crate::resources::FARMS
            .iter()
            .map(|f| !matches!(*f, "livestock_ranch" | "forestry" | "fishery"))
            .collect();
        Self {
            kinds,
            laws,
            crop,
            schooling_price: cat
                .goods
                .iter()
                .find(|g| g.key == "schooling")
                .map_or(Fixed::ZERO, |g| g.base_price),
            cat,
            to_vacancy: false,
            needs_school: false,
            vital_rest: false,
            custom: false,
            start_1925: None,
            life_1925: None,
            small_steps: false,
            before_fall: None,
            table: None,
            education: None,
        }
    }

    /// Cropland a region has and could still clear, in farm levels: open cropland and the
    /// farming frontier (`Region::frontier`). Levels of the state's own size (`Region::land_size`).
    fn cropland(&self, r: &Region) -> i64 {
        let crop = |f: u8| self.crop.get(usize::from(f)).copied().unwrap_or(false);
        r.land
            .iter()
            .filter(|l| crop(l.0))
            .map(|l| l.1)
            .sum::<i64>()
            + r.frontier
                .iter()
                .filter(|l| crop(l.0))
                .map(|l| l.1)
                .sum::<i64>()
    }

    /// What the laws in force in `country` let through, per mille of the open flow:
    /// immigration and emigration. Without the politics data, everything is open.
    fn migration_laws(&self, world: &GameWorld, country: usize) -> (i64, i64) {
        match &self.laws {
            Some((p, imm, emi)) if country < world.politics.laws.len() => {
                let e = effects_in_force(p, &world.politics, country, Scope::Metropole);
                (i64::from(e[*imm]), i64::from(e[*emi]))
            }
            _ => (1000, 1000),
        }
    }
}

/// What a region contributes to its territory's migration, and its own month.
pub(crate) struct RegionMonth {
    ages: [i64; AGE_GROUPS],
    schooling: Fixed,
    births: i64,
    deaths: i64,
    /// The fractions left for the next month; `None` with the rule off.
    rest: Option<VitalRest>,
    /// The custom of small families, in [`CUSTOM_WHOLE`]ths; `None` with the rule off.
    custom: Option<i32>,
    life: Fixed,
    tfr: Fixed,
    tfr_by_class: [Fixed; prof::P],
    /// This month's births by profession: every pop has its own children.
    births_by_class: [i64; prof::P],
    /// The region's rows by community, matched to the pops at the start of the month, and
    /// their births by profession.
    rows: Option<RegionRows>,
    births_by_row: Vec<[i64; prof::P]>,
    diffusion: [Fixed; 2],
    fertility_terms: [Fixed; 5],
    land_then: Fixed,
    people: i64,
    income: Fixed,
    literacy_people: Fixed,
    /// Basic needs met (tier 1) times people.
    food_people: Fixed,
    idle_workers: i64,
    workers: i64,
    urban: i64,
    /// Labourers able to work, and those in jobs.
    labourers: i64,
    labourers_employed: i64,
    /// The land's ceiling in farm levels, and the people who work the land.
    land_total: i64,
    farmers: i64,
}

pub struct DemographyChanges {
    regions: Vec<RegionMonth>,
    plan: migration::Plan,
    /// January: every region's new school year.
    schooling: Option<Vec<education::Schooling>>,
    /// `GameWorld::life_start` of the month, empty without the rule.
    life_start: Vec<i32>,
}

fn average(r: &Region, tier: usize) -> Fixed {
    let total = r.population().max(1);
    r.pops
        .iter()
        .map(|p| p.satisfaction[tier] * p.size)
        .sum::<Fixed>()
        / total
}

impl System<GameWorld> for Demography {
    type Changes = DemographyChanges;

    fn name(&self) -> &'static str {
        "demography"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 15 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(ECON)
            .write(ECON)
            .read(RESEARCH)
            .read(POLITY)
            .read(DEMOGRAPHY)
            .write(DEMOGRAPHY)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> DemographyChanges {
        let econ = &world.econ;
        let state = &world.demography;
        let year = ctx.date.year;
        let first = state.ages.len() != econ.regions.len();
        // Communities: last month's rows, or the 1925 rows on the first month and after loading
        // a save from before them.
        let rows_now: Option<std::borrow::Cow<[RegionRows]>> = self.table.as_ref().map(|t| {
            if state.communities.len() == econ.regions.len() {
                std::borrow::Cow::Borrowed(state.communities.as_slice())
            } else {
                std::borrow::Cow::Owned(t.initial_rows(&econ.regions, |id| {
                    t.catalogue
                        .states
                        .get(usize::from(id).wrapping_sub(1))
                        .map(|m| m.state.clone())
                }))
            }
        });
        let level = |ri: usize| self.before_fall(&econ.regions[ri]);
        let diffusion = match (&self.table, &rows_now) {
            (Some(t), Some(rows)) if state.vital.len() == rows.len() => {
                let tfr: Vec<Fixed> = state.vital.iter().map(|v| v.tfr).collect();
                Some(Diffusion::new(t, rows, &tfr, level))
            }
            (Some(_), Some(rows)) => (!rows.is_empty()).then(|| Diffusion {
                people: Vec::new(),
                moving: Vec::new(),
                mean: Fixed::ZERO,
            }),
            _ => None,
        };
        let advance = self.custom.then(|| {
            communities::Advance::new(
                self.table.as_deref(),
                rows_now.as_deref(),
                econ,
                &state.vital,
                level,
            )
        });
        // What 1925 still adds to each region's health; read before the births, which count the
        // children who survive.
        let medicine_of = |r: &Region| match world.research.effects.get(usize::from(r.market)) {
            Some(e) => e[0],
            // Without research data, medicine spreads from 1935 to 1970.
            None => Fixed::from_ratio(i64::from((year - 1935).clamp(0, 35)), 35),
        };
        let life_start: Vec<i32> = match &self.life_1925 {
            Some(start) if first => self.life_shifts(world, start, |r, shift| {
                life_expectancy(health(&HealthInputs {
                    comfort: average(r, 2),
                    food: average(r, 0),
                    schooling: women_literacy(r.literacy),
                    care: coverage(&self.cat, r, self.kinds.hospital, CARE_PER_PERSON),
                    medicine: medicine_of(r),
                    needs_school: self.needs_school,
                    start: shift,
                }))
            }),
            // A game begun without the rule has nothing to fade.
            Some(_) => world.life_start.iter().map(|&s| life_next(s)).collect(),
            None => Vec::new(),
        };
        // A region's month; `shift` is what its custom starts above the schooling, in
        // thousandths, and counts in the first month alone; `spread` is the diffusion of the first
        // month, with the children per woman it was read from, for the start of 1925.
        let month_of = |ri: usize,
                        r: &Region,
                        shift: i32,
                        spread: Option<&(Diffusion, Vec<Fixed>)>|
         -> RegionMonth {
            let people = r.population();
            let before_fall = self.before_fall(r);
            // The mothers' schooling: with schooling by cohort, the literacy of the women of
            // 15–49 now (no lag: the cohort is the lag); without it, the state's literacy
            // followed with a generation's delay.
            let cohort = world.education.regions.get(ri).filter(|_| !first).map(|s| {
                let lit = s.literacy_of(&state.ages[ri], 3..=9);
                women_literacy(Fixed::from_ratio(
                    i64::from(lit),
                    i64::from(education::WHOLE),
                ))
            });
            let women = women_literacy(r.literacy);
            let schooling = match (cohort, state.schooling.get(ri)) {
                (Some(c), _) => c,
                (None, Some(&s)) if !first && self.small_steps => {
                    // The region is in the turn so that they do not all step together.
                    let month = i64::from(year) * 12 + i64::from(ctx.date.month);
                    schooling_step(s, women, month.unsigned_abs() + ri as u64)
                }
                (None, Some(&s)) if !first => s + (women - s).mul_ratio(1, SCHOOLING_MONTHS),
                _ => women,
            };
            // The custom starts at the schooling the mothers have, so the first month has the
            // births it would have without it, and climbs towards its language families.
            let custom =
                advance
                    .as_ref()
                    .map(|adv| match world.family_custom.get(ri).filter(|_| !first) {
                        Some(&c) => custom_next(c, adv.of(rows_now.as_deref(), ri)),
                        None if shift != 0 => {
                            (custom_of(schooling) + shift * 1000).clamp(0, CUSTOM_START_MAX)
                        }
                        None => custom_of(schooling),
                    });
            let custom_gap = custom.map_or(Fixed::ZERO, |c| {
                Fixed::from_raw(i64::from(c) / 1000) - schooling
            });
            // Family planning reaches mothers by what they learnt and by what is customary, in
            // the shares that the school and the custom have in the score.
            let taught = (schooling + custom_gap * (F_CUSTOM / F_SCHOOLING)).min(Fixed::ONE);
            let care = coverage(&self.cat, r, self.kinds.hospital, CARE_PER_PERSON);
            let medicine = medicine_of(r);
            let contraception = match world.research.effects.get(usize::from(r.market)) {
                Some(e) => {
                    e[1] * (CONTRACEPTION_REACH
                        + (Fixed::ONE - CONTRACEPTION_REACH) * taught.max(care))
                }
                None => Fixed::ZERO,
            };
            let start = life_start
                .get(ri)
                .map_or(Fixed::ZERO, |&s| Fixed::from_raw(i64::from(s) / 1000));
            let comfort = average(r, 2);
            let food = average(r, 0);
            let off_farm = r.urban_share();
            // Children per woman of every pop at a share `d` of today's development: the
            // region's child survival, schooling and contraception, the pop's own comfort,
            // and whether it works off the farm.
            let class_tfr_of =
                |d: Fixed, child_deaths: i64, diffusion: Fixed| -> [Fixed; prof::P] {
                    std::array::from_fn(|pi| {
                        let p = &r.pops[pi];
                        fertility(&FertilityInputs {
                            child_deaths,
                            schooling: schooling * d,
                            off_farm: if is_urban(pi) { d } else { Fixed::ZERO },
                            comfort: p.satisfaction[2] * d,
                            contraception: contraception * d,
                            diffusion,
                            custom: custom_gap * d,
                            before_fall,
                        })
                    })
                };
            let class_tfr =
                |d: Fixed, child_deaths: i64| class_tfr_of(d, child_deaths, Fixed::ZERO);
            // Mortality and fertility at a share `d` of today's development; the region's
            // fertility is the mean of its pops'.
            let rates_at = |d: Fixed| {
                let h = health(&HealthInputs {
                    comfort: comfort * d,
                    food,
                    schooling: schooling * d,
                    care: care * d,
                    medicine: medicine * d,
                    needs_school: self.needs_school,
                    // Of the place, not of its development: whole in the past too.
                    start,
                });
                let rates = mortality(h);
                let by_class = class_tfr(d, rates[0]);
                (h, rates, mean_by_size(r, &by_class))
            };
            let (h, rates, _) = rates_at(Fixed::ONE);
            let mut by_class = class_tfr(Fixed::ONE, rates[0]);
            // Land hunger: as the land per farmer falls below the state's own of 1925, sons
            // wait for land to marry and families stop earlier (the preventive check).
            let land_total = self.cropland(r);
            let farmers = r.pops[prof::PEASANT].size + r.pops[prof::FARM_LABORER].size;
            let land_now = if farmers > 0 {
                Fixed::from_ratio(land_total * 1000, farmers) * r.land_size()
            } else {
                Fixed::ZERO
            };
            let land_then = match state.land_1925.get(ri) {
                Some(&l) if !first => l,
                _ => land_now,
            };
            let lost = if land_then > Fixed::ZERO && land_now < LAND_SCARCE {
                (Fixed::ONE - land_now / land_then).clamp(Fixed::ZERO, Fixed::ONE)
            } else {
                Fixed::ZERO
            };
            // The brake falls on every class of the state: braking only those who farm let the
            // poor of the crowded Asian cities escape it, and India's peasants ended with
            // fewer children than its labourers (docs, "Natalidade por classe").
            let brake = |t: Fixed| (t * (Fixed::ONE - lost * LAND_BRAKE)).max(TFR_LOW.min(t));
            for t in by_class.iter_mut() {
                *t = brake(*t);
            }
            // With communities, every row has its own children: the class's rate moved by
            // the diffusion of its language family (`communities::Diffusion`).
            let rows = rows_now
                .as_ref()
                .map(|all| {
                    let mut x = all.get(ri).cloned().unwrap_or_default();
                    x.reconcile(r);
                    x
                })
                .filter(|x| !x.ids.is_empty());
            let mut cells: Vec<[Fixed; prof::P]> = Vec::new();
            let mut diffusion_shown = [Fixed::ZERO; 2];
            let last = match spread {
                Some((_, tfr)) => tfr.get(ri).copied(),
                None => state.vital.get(ri).map(|v| v.tfr),
            };
            let diffusion = spread.map(|s| &s.0).or(diffusion.as_ref());
            if let (Some(rr), Some(table), Some(dif)) = (&rows, &self.table, diffusion) {
                let own = last.is_some_and(|t| communities::in_transition(t, before_fall));
                let values = dif.row_values(table, rr, own);
                cells = values
                    .iter()
                    .map(|&v| class_tfr_of(Fixed::ONE, rates[0], v - dif.mean).map(brake))
                    .collect();
                let total = rr.total();
                if total > 0 {
                    let mut num = [0i128; prof::P];
                    let mut den = [0i128; prof::P];
                    let mut mean = 0i128;
                    for (k, row) in rr.people.iter().enumerate() {
                        for p in 0..prof::P {
                            num[p] += i128::from(cells[k][p].raw()) * i128::from(row[p]);
                            den[p] += i128::from(row[p]);
                        }
                        mean += i128::from(values[k].raw()) * i128::from(rr.row_total(k));
                    }
                    for p in 0..prof::P {
                        if den[p] > 0 {
                            by_class[p] = Fixed::from_raw((num[p] / den[p]) as i64);
                        }
                    }
                    diffusion_shown =
                        [Fixed::from_raw((mean / i128::from(total)) as i64), dif.mean];
                }
            }
            let tfr = mean_by_size(r, &by_class);
            let fertility_terms = fertility_values(&FertilityInputs {
                child_deaths: rates[0],
                schooling,
                off_farm,
                comfort,
                contraception,
                diffusion: Fixed::ZERO,
                custom: custom_gap,
                before_fall,
            });
            let mut ages = if first {
                initial_pyramid(people, |d| {
                    let (_, m, f) = rates_at(d);
                    (m, f)
                })
            } else {
                rescale(&state.ages[ri], people)
            };
            let mut rest = self
                .vital_rest
                .then(|| world.remainders.vital.get(ri).copied().unwrap_or_default());
            let (births, deaths) = month(&mut ages, &rates, tfr, rest.as_mut());
            let (births_by_class, births_by_row) = match &rows {
                Some(rr) if !cells.is_empty() => {
                    let weights: Vec<i128> = rr
                        .people
                        .iter()
                        .zip(&cells)
                        .flat_map(|(row, t)| {
                            (0..prof::P).map(move |p| i128::from(row[p]) * i128::from(t[p].raw()))
                        })
                        .collect();
                    let flat = communities::apportion(births.max(0), &weights);
                    let by_row: Vec<[i64; prof::P]> = flat
                        .chunks(prof::P)
                        .map(|c| std::array::from_fn(|p| c[p]))
                        .collect();
                    let by_class = std::array::from_fn(|p| by_row.iter().map(|b| b[p]).sum());
                    (by_class, by_row)
                }
                _ => (split_births(r, births, &by_class), Vec::new()),
            };
            let p = &r.pops[prof::PEASANT];
            let land_total = self.cropland(r);
            let farmers = r.pops[prof::PEASANT].size + r.pops[prof::FARM_LABORER].size;
            let urban: i64 = r
                .pops
                .iter()
                .enumerate()
                .filter(|(pi, _)| crate::econ::migration::is_urban(*pi))
                .map(|(_, p)| p.size)
                .sum();
            RegionMonth {
                ages,
                schooling,
                births,
                deaths,
                rest,
                custom,
                life: life_expectancy(h),
                tfr,
                tfr_by_class: by_class,
                births_by_class,
                rows,
                births_by_row,
                diffusion: diffusion_shown,
                fertility_terms,
                land_then,
                people,
                income: r.pops.iter().map(|p| p.income).sum(),
                literacy_people: r.literacy * people,
                food_people: food * people,
                idle_workers: (workers(p.size) - p.employed).max(0),
                workers: r.pops.iter().map(|p| workers(p.size)).sum(),
                urban,
                labourers: workers(r.pops[prof::LABORER].size),
                labourers_employed: r.pops[prof::LABORER].employed,
                land_total,
                farmers,
            }
        };
        let shift_of = |shifts: &[i32], r: &Region| {
            shifts
                .get(usize::from(r.market))
                .filter(|_| !r.colony)
                .copied()
                .unwrap_or(0)
        };
        let mut shifts = if first {
            self.start_shifts(world, |ri, r, shift| month_of(ri, r, shift, None).tfr)
        } else {
            Vec::new()
        };
        // The first month has no month before it to read the diffusion from. Without one, the
        // start solves the custom with no diffusion, February brings all of it, and the children
        // of 1925 are gone in a month (Japan 5.2 to 4.4). So the start reads the diffusion of its
        // own births and solves the custom again with it.
        let spread = match (&self.table, &rows_now) {
            (Some(table), Some(rows)) if first && self.custom && self.start_1925.is_some() => {
                let tfr: Vec<Fixed> = econ
                    .regions
                    .par_iter()
                    .enumerate()
                    .map(|(ri, r)| month_of(ri, r, shift_of(&shifts, r), None).tfr)
                    .collect();
                Some((Diffusion::new(table, rows, &tfr, level), tfr))
            }
            _ => None,
        };
        if let Some(s) = &spread {
            shifts = self.start_shifts(world, |ri, r, shift| month_of(ri, r, shift, Some(s)).tfr);
        }
        let regions: Vec<RegionMonth> = econ
            .regions
            .par_iter()
            .enumerate()
            .map(|(ri, r)| month_of(ri, r, shift_of(&shifts, r), spread.as_ref()))
            .collect();
        let laws: Vec<(i64, i64)> = (0..econ.markets.len())
            .map(|c| self.migration_laws(world, c))
            .collect();
        let now = ctx.date.year * 12 + i32::from(ctx.date.month) - 1;
        let plan = migration::plan(
            world,
            &regions,
            &laws,
            now,
            self.to_vacancy.then_some(&*self.cat),
        );
        let schooling =
            if ctx.date.month == 1 || world.education.regions.len() != econ.regions.len() {
                self.school_year(world, ctx.date.month)
            } else {
                None
            };
        DemographyChanges {
            regions,
            plan,
            schooling,
            life_start,
        }
    }

    fn apply(&self, ctx: &TickCtx, mut changes: DemographyChanges, world: &mut GameWorld) {
        let laws = if ctx.date.month == 1 {
            self.assimilation_laws(world, &changes)
        } else {
            None
        };
        let rests = changes.regions.iter().filter_map(|m| m.rest);
        world.remainders.vital = rests.collect();
        let customs = changes.regions.iter().filter_map(|m| m.custom);
        world.family_custom = customs.collect();
        world.life_start = std::mem::take(&mut changes.life_start);
        let state = &mut world.demography;
        let n = world.econ.regions.len();
        let linked = changes.regions.iter().any(|m| m.rows.is_some());
        if linked {
            state.communities.resize(n, RegionRows::default());
        }
        state.ages.resize(n, [0; AGE_GROUPS]);
        state.schooling.resize(n, Fixed::ZERO);
        state.land_1925.resize(n, Fixed::ZERO);
        state.vital.resize(n, Vital::default());
        state.diaspora = std::mem::take(&mut changes.plan.diaspora);
        state.waves = std::mem::take(&mut changes.plan.waves);
        state.waves_ended.append(&mut changes.plan.ended);
        for (ri, (r, m)) in world
            .econ
            .regions
            .iter_mut()
            .zip(changes.regions)
            .enumerate()
        {
            let mut ages = m.ages;
            let moved = changes.plan.moves[ri];
            shift_migrants(&mut ages, moved);
            let target: i64 = ages.iter().sum();
            distribute(r, target - m.people, moved, &m.births_by_class);
            if let (Some(mut rr), Some(table)) = (m.rows, &self.table) {
                // Births to their rows, immigrants to the row of their culture; then deaths,
                // emigrants and rounding by matching the pops.
                for (row, b) in rr.people.iter_mut().zip(&m.births_by_row) {
                    for (v, x) in row.iter_mut().zip(b) {
                        *v += x;
                    }
                }
                if moved > 0 {
                    let by = &changes.plan.arrivals[TerritoryId::of(r).index()];
                    let weights: Vec<i128> = by.iter().map(|e| i128::from(e.1)).collect();
                    for (&(culture, _), n) in by.iter().zip(communities::apportion(moved, &weights))
                    {
                        let id = table
                            .arrival
                            .get(usize::from(culture))
                            .copied()
                            .unwrap_or(communities::OTHERS);
                        if id != communities::OTHERS {
                            rr.add(id, prof::LABORER, n);
                        }
                    }
                }
                state.communities[ri] = rr;
            }
            // The pyramid and the pops agree on the total.
            state.ages[ri] = rescale(&ages, r.population());
            state.schooling[ri] = m.schooling;
            state.land_1925[ri] = m.land_then;
            let per_year = |n: i64| {
                if m.people > 0 {
                    Fixed::from_ratio(n * 12_000, m.people)
                } else {
                    Fixed::ZERO
                }
            };
            state.vital[ri] = Vital {
                births: per_year(m.births),
                deaths: per_year(m.deaths),
                migration: per_year(moved),
                life: m.life,
                tfr: m.tfr,
                fertility_terms: m.fertility_terms,
                tfr_by_class: m.tfr_by_class,
                diffusion: m.diffusion,
            };
        }
        // The rows meet the pops (deaths, emigrants, rounding), and in January people
        // assimilate; each region on its own, in parallel.
        if let (true, Some(table)) = (linked, &self.table) {
            let regions = &world.econ.regions;
            world
                .demography
                .communities
                .par_iter_mut()
                .zip(regions.par_iter())
                .for_each(|(rr, r)| {
                    rr.reconcile(r);
                    if let Some(law) = laws
                        .as_ref()
                        .and_then(|l| l.get(TerritoryId::of(r).index()))
                    {
                        communities::assimilate(table, law, rr);
                    }
                });
        }
        self.apply_schooling(ctx, changes.schooling, world);
    }
}

impl Demography {
    /// The school year (January): the new schooling, the literacy it gives every state, and the
    /// campaigns' countdown. Every month: what each running campaign costs the treasury.
    fn apply_schooling(
        &self,
        ctx: &TickCtx,
        schooling: Option<Vec<education::Schooling>>,
        world: &mut GameWorld,
    ) {
        let Some(rules) = &self.education else { return };
        let markets = world.econ.markets.len();
        let ed = &mut world.education;
        ed.campaigns.resize(markets, 0);
        ed.campaign_cost.resize(markets, Fixed::ZERO);
        for y in ed.campaigns.iter_mut() {
            if *y == education::CAMPAIGN_STARTS {
                *y = rules.campaign.years.min(200) as u8;
            }
        }
        if let Some(new) = schooling {
            let january = ctx.date.month == 1 && !ed.regions.is_empty();
            let start = ed.regions.is_empty();
            ed.regions = new;
            // The start's schools: every level gets the places its enrolment of the start fills
            // (the economy of 1925 sized primary schools by literacy and had no secondary
            // schools or universities as buildings).
            if start {
                for ((r, s), ages) in world
                    .econ
                    .regions
                    .iter_mut()
                    .zip(&ed.regions)
                    .zip(&world.demography.ages)
                {
                    for (l, kind) in rules.kinds.iter().enumerate() {
                        let Some(kind) = *kind else { continue };
                        let pupils: i64 =
                            education::ENROLS[l].clone().map(|g| ages[g].max(0)).sum();
                        let want = Fixed::from_int(
                            pupils * i64::from(s.enrolment[l]) / i64::from(education::WHOLE),
                        );
                        let have = crate::econ::public::yearly_output(&self.cat, r, kind);
                        let per = crate::econ::public::level_output(&self.cat, r, kind, 0);
                        if want > have && per > Fixed::ZERO {
                            let add = ((want - have) / per).to_int_floor() + 1;
                            r.plant_mut(kind as u16).levels += add;
                        }
                    }
                }
            }
            for ((r, s), ages) in world
                .econ
                .regions
                .iter_mut()
                .zip(&ed.regions)
                .zip(&world.demography.ages)
            {
                r.literacy =
                    Fixed::from_ratio(i64::from(s.literacy(ages)), i64::from(education::WHOLE));
            }
            if january {
                for y in ed.campaigns.iter_mut() {
                    *y = y.saturating_sub(1);
                }
            }
        }
        // Cost: a year's participants (the illiterate 15–49 the campaign reaches) at a share of
        // a primary pupil-year each, paid a twelfth a month.
        let price = self.schooling_price;
        let mut illiterate = vec![0i64; markets];
        for ((r, s), ages) in world
            .econ
            .regions
            .iter()
            .zip(&ed.regions)
            .zip(&world.demography.ages)
        {
            let m = usize::from(r.market);
            if ed.campaigns.get(m).is_some_and(|&y| y > 0) {
                for row in &s.people(ages)[education::ADULT..=9] {
                    illiterate[m] += row[0];
                }
            }
        }
        let reach = Fixed::from_ratio(
            (f64::from(rules.campaign.reach) * 1000.0).round() as i64,
            1000,
        );
        let per = Fixed::from_ratio(
            (f64::from(rules.campaign.cost) * 1000.0).round() as i64,
            1000,
        );
        for (m, n) in illiterate.into_iter().enumerate() {
            let cost = if n > 0 {
                (reach * per * price * n) / 12
            } else {
                Fixed::ZERO
            };
            ed.campaign_cost[m] = cost;
            if cost > Fixed::ZERO {
                world.econ.markets[m].treasury -= cost;
            }
        }
    }
}

/// Adds or takes migrants from the 20–34 groups, in proportion to their size.
fn shift_migrants(ages: &mut [i64; AGE_GROUPS], moved: i64) {
    let pool: i64 = ages[MIGRANT_AGES].iter().sum();
    if moved == 0 {
        return;
    }
    let mut left = moved;
    for g in MIGRANT_AGES {
        let share = if pool > 0 {
            (i128::from(moved) * i128::from(ages[g]) / i128::from(pool)) as i64
        } else {
            moved / 3
        };
        ages[g] = (ages[g] + share).max(0);
        left -= share;
    }
    ages[5] = (ages[5] + left).max(0);
}

/// Mean of `by_class` weighted by the size of each pop of `r`.
fn mean_by_size(r: &Region, by_class: &[Fixed; prof::P]) -> Fixed {
    let total = r.population();
    if total <= 0 {
        return by_class[prof::PEASANT];
    }
    let sum: i128 = r
        .pops
        .iter()
        .zip(by_class)
        .map(|(p, t)| i128::from(t.raw()) * i128::from(p.size))
        .sum();
    Fixed::from_raw((sum / i128::from(total)) as i64)
}

/// A region's births by profession: each pop's share of the women times its own children per
/// woman (every pop has the region's age structure). The rounding goes to the pop with most.
fn split_births(r: &Region, births: i64, by_class: &[Fixed; prof::P]) -> [i64; prof::P] {
    let mut out = [0i64; prof::P];
    let weight: [i128; prof::P] =
        std::array::from_fn(|pi| i128::from(r.pops[pi].size) * i128::from(by_class[pi].raw()));
    let total: i128 = weight.iter().sum();
    if total <= 0 || births <= 0 {
        return out;
    }
    for (o, w) in out.iter_mut().zip(weight) {
        *o = (i128::from(births) * w / total) as i64;
    }
    let left = births - out.iter().sum::<i64>();
    let big = (0..prof::P)
        .max_by_key(|&i| (weight[i], std::cmp::Reverse(i)))
        .unwrap_or(0);
    out[big] += left;
    out
}

/// Applies a region's net change to its pops: each pop gets its own births (`births`) and loses
/// deaths in proportion to its size; emigrants leave the land and the labourers, immigrants
/// arrive as labourers.
fn distribute(r: &mut Region, change: i64, moved: i64, births: &[i64; prof::P]) {
    let natural = change - moved;
    let born: i64 = births.iter().sum();
    // Deaths, with the rounding of the pyramid's rescale.
    let died = born - natural;
    let total = r.population();
    if total > 0 && (natural != 0 || born != 0) {
        let mut left = natural;
        for (p, b) in r.pops.iter_mut().zip(births) {
            let d = *b - (i128::from(died) * i128::from(p.size) / i128::from(total)) as i64;
            p.size = (p.size + d).max(0);
            left -= d;
        }
        let big = (0..r.pops.len())
            .max_by_key(|&i| r.pops[i].size)
            .unwrap_or(0);
        r.pops[big].size = (r.pops[big].size + left).max(0);
    }
    if moved > 0 {
        r.pops[prof::LABORER].size += moved;
    } else if moved < 0 {
        let poor = [prof::PEASANT, prof::FARM_LABORER, prof::LABORER];
        let pool: i64 = poor.iter().map(|&p| r.pops[p].size).sum();
        let mut left = -moved;
        if pool > 0 {
            for &p in &poor {
                let d =
                    ((i128::from(-moved) * i128::from(r.pops[p].size)) / i128::from(pool)) as i64;
                let d = d.min(r.pops[p].size).min(left);
                r.pops[p].size -= d;
                left -= d;
            }
        }
        // What the poor could not cover leaves from the largest pop.
        if left > 0 {
            let big = (0..r.pops.len())
                .max_by_key(|&i| r.pops[i].size)
                .unwrap_or(0);
            r.pops[big].size = (r.pops[big].size - left).max(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region_of(sizes: [i64; prof::P]) -> Region {
        let mut pops = crate::econ::state::empty_pops();
        for (p, n) in pops.iter_mut().zip(sizes) {
            p.size = n;
        }
        Region {
            market: 0,
            colony: false,
            pops,
            plants: Vec::new(),
            literacy: Fixed::ZERO,
            deposits: Vec::new(),
            land: Vec::new(),
            frontier: Vec::new(),
            wild_km2: [0; 2],
            cleared_km2: [0; 2],
            pioneer_km2: Fixed::ZERO,
            subsistence: Fixed::ZERO,
            tfp: Fixed::ONE,
            tfp_start: Fixed::ONE,
            farm_tfp: Fixed::ZERO,
            farm_land: Fixed::ZERO,
            trade_tfp: [Fixed::ZERO; 2],
            state: 0,
            neighbours: Vec::new(),
            local: Vec::new(),
        }
    }

    #[test]
    fn each_class_has_its_own_children() {
        let mut sizes = [0; prof::P];
        sizes[prof::PEASANT] = 600_000;
        sizes[prof::LABORER] = 300_000;
        sizes[prof::PROFESSIONAL] = 100_000;
        let mut r = region_of(sizes);
        let mut tfr = [Fixed::from_int(2); prof::P];
        tfr[prof::PEASANT] = Fixed::from_int(6);
        tfr[prof::LABORER] = Fixed::from_int(4);
        // The region's rate is the mean of its pops' weighted by size.
        assert_eq!(mean_by_size(&r, &tfr), milli(5000));
        let births = split_births(&r, 10_001, &tfr);
        assert_eq!(births.iter().sum::<i64>(), 10_001);
        // Peasants are 60 % of the women with 6 children: 3.6 of every 5 births.
        assert!((births[prof::PEASANT] - 7_200).abs() <= 1);
        assert_eq!(births[prof::LABORER], 2_400);
        assert_eq!(births[prof::PROFESSIONAL], 400);
        // Births go to their own pop, deaths in proportion to size.
        distribute(&mut r, 10_001 - 5_000, 0, &births);
        assert_eq!(r.population(), 1_005_001);
        assert_eq!(r.pops[prof::LABORER].size, 300_000 + 2_400 - 1_500);
        assert_eq!(r.pops[prof::PROFESSIONAL].size, 100_000 + 400 - 500);
    }

    #[test]
    fn mortality_falls_and_life_rises_with_health() {
        let mut last = mortality(Fixed::ZERO);
        let mut life = life_expectancy(Fixed::ZERO);
        for k in 1..=20 {
            let h = Fixed::from_ratio(k, 20);
            let m = mortality(h);
            assert!(m.iter().zip(&last).all(|(a, b)| a <= b));
            assert!(life_expectancy(h) > life);
            last = m;
            life = life_expectancy(h);
        }
        assert_eq!(life_expectancy(Fixed::ONE), Fixed::from_ratio(82, 1));
    }

    fn crude(h: Fixed, tfr: Fixed) -> (i64, i64) {
        let rates = mortality(h);
        let mut ages = initial_pyramid(10_000_000, |_| (rates, tfr));
        let (mut b, mut d) = (0, 0);
        for _ in 0..12 {
            let (x, y) = month(&mut ages, &rates, tfr, None);
            b += x;
            d += y;
        }
        (b / 10_000, d / 10_000)
    }

    /// Half a century of the same rates: a village of 5,000 grows as a country of
    /// fifty million when the fractions of a person are kept, and grows apart when they are
    /// dropped.
    #[test]
    fn a_small_place_lives_as_a_large_one() {
        let h = Fixed::from_ratio(1, 2);
        let rates = mortality(h);
        let tfr = Fixed::from_int(4);
        let grown = |people: i64, keep: bool| {
            let mut ages = initial_pyramid(people, |_| (rates, tfr));
            let mut rest = VitalRest::default();
            for _ in 0..600 {
                month(&mut ages, &rates, tfr, keep.then_some(&mut rest));
            }
            ages.iter().sum::<i64>() as f64 / people as f64
        };
        let large = grown(50_000_000, false);
        let (kept, dropped) = (grown(5_000, true) / large, grown(5_000, false) / large);
        println!("5,000 people against 50 million: kept {kept}, dropped {dropped}");
        // What is left of the gap is the ageing, whose sixtieths are still dropped: 0.2 % with
        // them kept too.
        assert!((kept - 1.0).abs() < 0.04, "{kept}");
        assert!((dropped - 1.0).abs() > 0.2, "{dropped}");
    }

    #[test]
    fn crude_rates_of_old_and_new_regimes() {
        // A poor agrarian population of 1925: births in the 40s, deaths around 30.
        let (b, d) = crude(milli(70), milli(6000));
        assert!((40..=47).contains(&b) && (26..=35).contains(&d), "{b} {d}");
        // Medicine without the fertility transition: growth near 3 % a year.
        let (b, d) = crude(milli(500), milli(6000));
        assert!(b - d >= 22, "{b} {d}");
        // An old rich population: few births, deaths above them.
        let (b, d) = crude(milli(950), milli(1600));
        assert!(b < d, "{b} {d}");
    }

    #[test]
    fn diffusion_moves_the_transition_both_ways_around_the_world_mean() {
        let at = |diffusion: Fixed| {
            fertility(&FertilityInputs {
                child_deaths: mortality(milli(600))[0],
                schooling: milli(500),
                off_farm: milli(500),
                comfort: milli(500),
                contraception: milli(200),
                diffusion,
                custom: Fixed::ZERO,
                before_fall: TFR_HIGH,
            })
        };
        // Ahead of the world: fewer children; behind it: more; at the mean, as without it.
        assert!(at(milli(500)) < at(Fixed::ZERO));
        assert!(at(-milli(500)) > at(Fixed::ZERO));
    }

    #[test]
    fn fertility_falls_through_the_transition() {
        let high = fertility(&FertilityInputs {
            child_deaths: mortality(milli(70))[0],
            schooling: milli(150),
            off_farm: milli(250),
            comfort: milli(200),
            contraception: Fixed::ZERO,
            diffusion: Fixed::ZERO,
            custom: Fixed::ZERO,
            before_fall: TFR_HIGH,
        });
        let low = fertility(&FertilityInputs {
            child_deaths: mortality(milli(950))[0],
            schooling: milli(990),
            off_farm: milli(900),
            comfort: milli(900),
            contraception: milli(900),
            diffusion: Fixed::ZERO,
            custom: Fixed::ZERO,
            before_fall: TFR_HIGH,
        });
        assert_eq!(high, TFR_HIGH);
        // Past the transition, fertility sits on the floor that contraception allows.
        let floor = TFR_LOW + TFR_WITHOUT_PILL * (Fixed::ONE - milli(900));
        assert_eq!(low, floor);
        assert!(low < TFR_LOW + TFR_WITHOUT_PILL);
    }

    #[test]
    fn rescale_keeps_the_total() {
        let ages: [i64; AGE_GROUPS] = std::array::from_fn(|g| 1000 - g as i64 * 37);
        for people in [0, 1, 999, 123_457, 10_000_001] {
            assert_eq!(rescale(&ages, people).iter().sum::<i64>(), people);
        }
    }

    #[test]
    fn cosine() {
        assert_eq!(migration::cos_deg(Fixed::ZERO), Fixed::ONE);
        let c60 = migration::cos_deg(Fixed::from_int(60));
        assert!((milli(490)..=milli(510)).contains(&c60), "{c60:?}");
        assert!(migration::cos_deg(Fixed::from_int(90)) <= milli(20));
    }

    /// HS1: with modern medicine, a hospital where a third of the mothers read adds half the years
    /// it adds today; where all read, or without hospitals, nothing changes.
    #[test]
    fn a_hospital_alone_saves_fewer() {
        let life = |care: i64, schooling: i64, needs_school: bool| {
            life_expectancy(health(&HealthInputs {
                comfort: milli(200),
                food: Fixed::ONE,
                schooling: milli(schooling),
                care: milli(care),
                medicine: milli(800),
                needs_school,
                start: Fixed::ZERO,
            }))
        };
        let gain = |s, rule| life(1000, s, rule) - life(0, s, rule);
        println!("{:?} {:?}", gain(350, false), gain(350, true));
        assert!(gain(350, true) < gain(350, false) * milli(700));
        assert!(gain(350, true) > Fixed::ONE);
        assert_eq!(life(0, 350, true), life(0, 350, false));
        assert_eq!(life(1000, 1000, true), life(1000, 1000, false));
    }

    /// What 1925 adds halves in about 21 years, what it takes in about 3 and a half, and both end.
    #[test]
    fn the_life_of_1925_fades() {
        let after = |from: i32, months: usize| (0..months).fold(from, |s, _| life_next(s));
        for (from, half) in [(200_000, 249), (-200_000, 41)] {
            let left = f64::from(after(from, half)) / f64::from(from);
            assert!((left - 0.5).abs() < 0.01, "{from}: {left}");
            assert_eq!(after(from, 10_000), 0);
        }
    }

    /// Rounded, a gap under 0.12 never closes; with the small steps it closes at the pace of the
    /// exact sum, both ways, wherever the months start.
    #[test]
    fn small_gaps_of_the_mothers_schooling_close() {
        let rounded = |s: Fixed, w: Fixed| s + (w - s).mul_ratio(1, SCHOOLING_MONTHS);
        assert_eq!(rounded(milli(131), milli(250)), milli(131));
        assert_eq!(rounded(milli(131), milli(251)), milli(132));

        for (from, to) in [(131, 250), (250, 131), (60, 900), (926, 975), (500, 501)] {
            for start in [0, 7, 100, 23_100, 23_239] {
                let (mut now, mut exact) = (milli(from), from as f64);
                for t in 0..1200 {
                    now = schooling_step(now, milli(to), start + t);
                    exact += (to as f64 - exact) / SCHOOLING_MONTHS as f64;
                    let off = (now.raw() as f64 - exact).abs();
                    assert!(off < 5.0, "{from} to {to} from {start}, month {t}: {off}");
                }
            }
        }
        assert_eq!(schooling_step(milli(400), milli(400), 0), milli(400));
    }

    #[test]
    fn women_read_less_where_few_read() {
        assert_eq!(women_literacy(Fixed::ONE), Fixed::ONE);
        assert_eq!(women_literacy(Fixed::ZERO), Fixed::ZERO);
        // India 1991: 48 % of all, 34 % of women.
        let w = women_literacy(milli(482));
        assert!((milli(330)..=milli(370)).contains(&w), "{w:?}");
    }
}
