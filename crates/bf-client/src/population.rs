//! What the population panel reads: the player's country's age pyramid (whole and by state),
//! its rates, why women have the children they have, and where its people came from and went,
//! copied out of the simulation once a month (`sim::Monthly`).

use std::collections::BTreeMap;

use bf_sim::demography::communities::CommunityTable;
use bf_sim::demography::{AGE_GROUPS, FertilityTerm, TerritoryId};
use bf_sim::econ::prof;
use bf_sim::game::GameWorld;
use laplace_schelling::calendar::Date;

pub use bf_sim::demography::{Push, WaveEnd};

/// Roads listed in each direction.
pub const ROADS: usize = 6;
/// Ended waves listed.
pub const ENDED: usize = 4;

/// One term of the fertility score, in plain numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct Term {
    pub key: &'static str,
    pub value: f64,
    pub weight: f64,
    pub contribution: f64,
}

impl From<&FertilityTerm> for Term {
    fn from(t: &FertilityTerm) -> Self {
        Self {
            key: t.key,
            value: t.value.to_f64_lossy(),
            weight: t.weight.to_f64_lossy(),
            contribution: t.contribution.to_f64_lossy(),
        }
    }
}

/// The rates of a territory (metropole or colonies), per thousand a year, of last month.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rates {
    pub births: f64,
    pub deaths: f64,
    pub migration: f64,
    pub life: f64,
    pub tfr: f64,
}

/// Children per woman of one profession, and its share of the people.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClassTfr {
    /// Index of the profession (`bf_sim::economy::PROFESSIONS`).
    pub prof: usize,
    pub share: f64,
    pub tfr: f64,
}

/// Children per woman by profession: Σ TFR × people and people, by profession.
#[derive(Clone, Copy, Debug, Default)]
struct ClassSum([(f64, f64); prof::P]);

impl ClassSum {
    fn add(&mut self, r: &bf_sim::econ::Region, tfr: &[laplace_schelling::Fixed; prof::P]) {
        for (acc, (p, t)) in self.0.iter_mut().zip(r.pops.iter().zip(tfr)) {
            let n = p.size as f64;
            acc.0 += t.to_f64_lossy() * n;
            acc.1 += n;
        }
    }

    /// Professions with people, in the order of the professions.
    fn lines(&self) -> Vec<ClassTfr> {
        let total: f64 = self.0.iter().map(|a| a.1).sum();
        self.0
            .iter()
            .enumerate()
            .filter(|(_, a)| a.1 > 0.0 && total > 0.0)
            .map(|(prof, a)| ClassTfr {
                prof,
                share: a.1 / total,
                tfr: a.0 / a.1,
            })
            .collect()
    }
}

/// How the households of one profession live: last week's figures of the simulation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HouseholdLine {
    /// Index of the profession (`bf_sim::economy::PROFESSIONS`).
    pub prof: usize,
    pub people: i64,
    /// Money income after tax of a person, a year at the week's pace.
    pub income: f64,
    /// Share of the income put aside, 0–1: the profession's rate and the fear on top.
    pub saved: f64,
    /// The money at hand, in weeks of the income; `None` without income.
    pub cash_weeks: Option<f64>,
    /// Share of each need tier met, 0–1.
    pub met: [f64; 4],
}

/// Sums of a place by profession: people, income, savings and the tiers met × people.
#[derive(Clone, Copy, Debug, Default)]
struct HouseholdSum([(i64, f64, f64, [f64; 4]); prof::P]);

impl HouseholdSum {
    fn add(&mut self, pops: &[bf_sim::econ::Pop]) {
        for (acc, p) in self.0.iter_mut().zip(pops) {
            acc.0 += p.size;
            acc.1 += p.income.to_f64_lossy().max(0.0);
            acc.2 += p.savings.to_f64_lossy().max(0.0);
            for (a, s) in acc.3.iter_mut().zip(&p.satisfaction) {
                *a += s.to_f64_lossy() * p.size as f64;
            }
        }
    }

    /// Professions with people, the most numerous first. `fear`: the precautionary saving.
    fn lines(&self, fear: f64) -> Vec<HouseholdLine> {
        let mut v: Vec<_> = self
            .0
            .iter()
            .enumerate()
            .filter(|(_, a)| a.0 > 0)
            .map(|(prof, a)| {
                let n = a.0 as f64;
                HouseholdLine {
                    prof,
                    people: a.0,
                    income: a.1 * 52.0 / n,
                    saved: (bf_sim::econ::SAVE_RATE[prof].to_f64_lossy() + fear).min(1.0),
                    cash_weeks: (a.1 > 0.0).then(|| a.2 / a.1),
                    met: a.3.map(|m| m / n),
                }
            })
            .collect();
        v.sort_by_key(|l| (-l.people, l.prof));
        v
    }
}

/// Schooling of a place (country or state), summed over its regions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Schooling {
    /// Share of those 15 and over who read.
    pub literacy: f64,
    /// Pupils of primary, secondary and higher education, and the share of the ages each level
    /// enrols that they are.
    pub pupils: [i64; 3],
    pub enrolment: [f64; 3],
    /// Mean years of schooling of those 25–64.
    pub mean_years: f64,
    /// People of each age group by highest level: none, reads without school, primary,
    /// secondary, tertiary.
    pub by_age: [[i64; 5]; AGE_GROUPS],
    /// Open jobs waiting for graduates, by level asked (primary, secondary, tertiary).
    pub missing_graduates: [i64; 3],
}

#[derive(Default)]
struct SchoolingSum {
    s: Schooling,
    ages_of_level: [i64; 3],
    years: (f64, f64),
    adults: (i64, i64),
}

impl SchoolingSum {
    fn add(
        &mut self,
        sc: &bf_sim::demography::education::Schooling,
        ages: &[i64; AGE_GROUPS],
        missing: [i64; 3],
    ) {
        use bf_sim::demography::education as ed;
        let people = sc.people(ages);
        for (g, row) in people.iter().enumerate() {
            for k in 0..5 {
                self.s.by_age[g][k] += row[k];
            }
            if g >= ed::ADULT {
                self.adults.0 += row.iter().sum::<i64>();
                self.adults.1 += row[1..].iter().sum::<i64>();
            }
        }
        for (l, p) in sc.pupils(ages).iter().enumerate() {
            self.s.pupils[l] += p;
            self.ages_of_level[l] += ed::ENROLS[l].clone().map(|g| ages[g].max(0)).sum::<i64>();
        }
        let working: f64 = ed::WORKING.map(|g| ages[g] as f64).sum();
        self.years.0 += sc.mean_years(ages) * working;
        self.years.1 += working;
        for (m, x) in self.s.missing_graduates.iter_mut().zip(missing) {
            *m += x;
        }
    }

    fn done(mut self) -> Schooling {
        self.s.literacy = if self.adults.0 > 0 {
            self.adults.1 as f64 / self.adults.0 as f64
        } else {
            0.0
        };
        self.s.enrolment = std::array::from_fn(|l| {
            if self.ages_of_level[l] > 0 {
                self.s.pupils[l] as f64 / self.ages_of_level[l] as f64
            } else {
                0.0
            }
        });
        self.s.mean_years = if self.years.1 > 0.0 {
            self.years.0 / self.years.1
        } else {
            0.0
        };
        self.s
    }
}

/// Communities listed by name in the composition; the rest are summed.
pub const COMMUNITIES: usize = 8;

/// One community of a composition: its culture and religion keys, people and share.
#[derive(Clone, Debug, PartialEq)]
pub struct CommunityLine {
    /// `None` for everyone not listed by name.
    pub keys: Option<(String, String)>,
    pub people: i64,
    pub share: f64,
}

/// The `COMMUNITIES` largest communities of `by` (people by community id), largest first,
/// then everyone else in one line.
fn composition(table: &CommunityTable, by: &BTreeMap<u16, i64>) -> Vec<CommunityLine> {
    let total: i64 = by.values().sum();
    if total <= 0 {
        return Vec::new();
    }
    let mut v: Vec<(u16, i64)> = by
        .iter()
        .map(|(&k, &n)| (k, n))
        .filter(|e| e.1 > 0)
        .collect();
    v.sort_by_key(|&(id, n)| (-n, id));
    let rest: i64 = v.iter().skip(COMMUNITIES).map(|e| e.1).sum();
    let mut out: Vec<CommunityLine> = v
        .iter()
        .take(COMMUNITIES)
        .map(|&(id, n)| {
            let (cu, re) = table.catalogue.communities[id as usize];
            CommunityLine {
                keys: Some((
                    table.catalogue.cultures[cu as usize].key.clone(),
                    table.catalogue.religions[re as usize].key.clone(),
                )),
                people: n,
                share: n as f64 / total as f64,
            }
        })
        .collect();
    if rest > 0 {
        out.push(CommunityLine {
            keys: None,
            people: rest,
            share: rest as f64 / total as f64,
        });
    }
    out
}

/// The metropole or the colonies of the country.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub colony: bool,
    pub people: i64,
    pub rates: Rates,
    pub terms: Vec<Term>,
    /// `migration_to_vacancy`; `None` with the switch off or without a manual place.
    pub vacancy: Option<Vacancy>,
}

/// The manual places of a territory and what the empty ones do to the pull on migrants from
/// abroad (`econ::scarcity`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vacancy {
    pub places: i64,
    pub empty: i64,
    /// Times the pull, 1 with none empty.
    pub pull: f64,
}

impl Vacancy {
    /// Summed as the monthly migration does, over the regions of the territory.
    fn of<'a>(
        cat: &bf_sim::econ::Catalogue,
        regions: impl Iterator<Item = &'a bf_sim::econ::Region>,
    ) -> Option<Self> {
        use bf_sim::econ::scarcity;
        let (places, filled) = regions
            .map(|r| scarcity::manual_places(cat, r))
            .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        let empty = (places - filled).max(0);
        (places > 0).then(|| Self {
            places,
            empty,
            pull: scarcity::vacancy_pull(laplace_schelling::Fixed::from_ratio(empty, places))
                .to_f64_lossy(),
        })
    }
}

/// A road of the diaspora, by country.
#[derive(Clone, Debug, PartialEq)]
pub struct Road {
    /// Tag of the other country.
    pub tag: String,
    /// The community: the 1925 stock, everyone who came since and their children.
    pub people: i64,
    /// Arrivals since 1925, without children.
    pub arrived: i64,
}

/// A wave of the country, in or out.
#[derive(Clone, Debug, PartialEq)]
pub struct WaveLine {
    pub from: String,
    pub to: String,
    /// Year and month it opened.
    pub since: (i32, u8),
    pub cause: Push,
    pub people: i64,
    /// For ended waves of one road: when and why the last one ended.
    pub ended: Option<((i32, u8), WaveEnd)>,
    /// Waves of the road it sums (1 for an open wave).
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopulationView {
    pub month: (i32, u8),
    pub tag: String,
    /// The country's pyramid (metropole and colonies), people by age group.
    pub pyramid: [i64; AGE_GROUPS],
    /// By map state id: its name's index is the state, its pyramid.
    pub states: Vec<(u16, [i64; AGE_GROUPS])>,
    /// Children per woman by profession, of the country and by map state id; empty in a save
    /// from before the rates by class.
    pub classes: Vec<ClassTfr>,
    pub state_classes: Vec<(u16, Vec<ClassTfr>)>,
    /// How the households live by profession, of the country and by map state id.
    pub households: Vec<HouseholdLine>,
    pub state_households: Vec<(u16, Vec<HouseholdLine>)>,
    /// The switch `households_spend_spare`: what they do not put aside they spend.
    pub spend_spare: bool,
    /// People by community, of the country and by map state id; empty without communities.
    pub communities: Vec<CommunityLine>,
    pub state_communities: Vec<(u16, Vec<CommunityLine>)>,
    /// Schooling of the country and by map state id; `None` without schooling.
    pub schooling: Option<Schooling>,
    pub state_schooling: Vec<(u16, Schooling)>,
    pub parts: Vec<Part>,
    /// Communities of foreign origin living here, by origin, largest first.
    pub immigrants: Vec<Road>,
    /// Communities from here living abroad, by destination, largest first.
    pub emigrants: Vec<Road>,
    pub waves: Vec<WaveLine>,
    /// Ended waves by road, the latest ended first: first opening to last end, all moved.
    pub ended: Vec<WaveLine>,
}

fn month_of(m: i32) -> (i32, u8) {
    (m.div_euclid(12), (m.rem_euclid(12) + 1) as u8)
}

/// Reads the player's country; `None` without a player or before the first demography month.
/// `table` names the communities; without it the composition is empty. `to_vacancy`: the switch
/// `migration_to_vacancy`; `spend_spare`: `households_spend_spare`.
pub fn read(
    world: &GameWorld,
    tag: Option<&str>,
    date: Date,
    table: Option<&CommunityTable>,
    cat: Option<&bf_sim::econ::Catalogue>,
    to_vacancy: bool,
    spend_spare: bool,
) -> Option<PopulationView> {
    let tag = tag?;
    let c = world.countries.iter().position(|(_, c)| c.tag == tag)?;
    read_country(world, c, date, table, cat, to_vacancy, spend_spare)
}

/// Reads country `c` (index in the simulation's order).
pub fn read_country(
    world: &GameWorld,
    c: usize,
    date: Date,
    table: Option<&CommunityTable>,
    cat: Option<&bf_sim::econ::Catalogue>,
    to_vacancy: bool,
    spend_spare: bool,
) -> Option<PopulationView> {
    let d = &world.demography;
    let econ = &world.econ;
    if d.ages.is_empty() {
        return None;
    }
    let tag_of = |m: usize| {
        world
            .countries
            .iter()
            .nth(m)
            .map_or_else(|| "?".into(), |(_, c)| c.tag.clone())
    };
    let mut pyramid = [0i64; AGE_GROUPS];
    let mut states: Vec<(u16, [i64; AGE_GROUPS])> = Vec::new();
    for (r, ages) in econ.regions.iter().zip(&d.ages) {
        if usize::from(r.market) != c {
            continue;
        }
        for (p, a) in pyramid.iter_mut().zip(ages) {
            *p += a;
        }
        match states.iter_mut().find(|(s, _)| *s == r.state) {
            Some((_, sum)) => {
                for (p, a) in sum.iter_mut().zip(ages) {
                    *p += a;
                }
            }
            None => states.push((r.state, *ages)),
        }
    }
    states.sort_by_key(|(s, _)| *s);
    let mut country = ClassSum::default();
    let mut by_state: BTreeMap<u16, ClassSum> = BTreeMap::new();
    for (r, v) in econ.regions.iter().zip(&d.vital) {
        if usize::from(r.market) != c || v.tfr_by_class.iter().all(|t| t.raw() == 0) {
            continue;
        }
        country.add(r, &v.tfr_by_class);
        by_state.entry(r.state).or_default().add(r, &v.tfr_by_class);
    }
    let classes = country.lines();
    let mut all = HouseholdSum::default();
    let mut households_by: BTreeMap<u16, HouseholdSum> = BTreeMap::new();
    for r in econ.regions.iter().filter(|r| usize::from(r.market) == c) {
        all.add(&r.pops);
        households_by.entry(r.state).or_default().add(&r.pops);
    }
    let fear = econ
        .markets
        .get(c)
        .and_then(|m| m.confidence)
        .map_or(0.0, |e| e.precaution.to_f64_lossy());
    let households = all.lines(fear);
    let state_households = households_by
        .into_iter()
        .map(|(s, h)| (s, h.lines(fear)))
        .collect();
    // Schooling, with the jobs waiting for graduates.
    let (schooling, state_schooling) = if world.education.regions.len() == econ.regions.len() {
        let mut all = SchoolingSum::default();
        let mut by_state: BTreeMap<u16, SchoolingSum> = BTreeMap::new();
        for (ri, ((r, sc), ages)) in econ
            .regions
            .iter()
            .zip(&world.education.regions)
            .zip(&d.ages)
            .enumerate()
        {
            if usize::from(r.market) != c {
                continue;
            }
            let missing = match (cat, bf_sim::demography::education::qualified(world, ri)) {
                (Some(cat), Some(q)) => {
                    let by_prof = bf_sim::econ::monthly::graduates_missing(cat, r, q);
                    let mut out = [0i64; 3];
                    for (pi, n) in by_prof.iter().enumerate() {
                        if let Some(l) = bf_sim::econ::monthly::SCHOOLING_ASKED[pi] {
                            out[l] += n;
                        }
                    }
                    out
                }
                _ => [0; 3],
            };
            all.add(sc, ages, missing);
            by_state.entry(r.state).or_default().add(sc, ages, missing);
        }
        (
            Some(all.done()),
            by_state.into_iter().map(|(s, x)| (s, x.done())).collect(),
        )
    } else {
        (None, Vec::new())
    };
    let (communities, state_communities) = match table {
        Some(t) if d.communities.len() == econ.regions.len() => {
            let mut all: BTreeMap<u16, i64> = BTreeMap::new();
            let mut by_state: BTreeMap<u16, BTreeMap<u16, i64>> = BTreeMap::new();
            for (r, rr) in econ.regions.iter().zip(&d.communities) {
                if usize::from(r.market) != c {
                    continue;
                }
                for (id, n) in rr.by_community() {
                    *all.entry(id).or_default() += n;
                    *by_state.entry(r.state).or_default().entry(id).or_default() += n;
                }
            }
            (
                composition(t, &all),
                by_state
                    .iter()
                    .map(|(&s, m)| (s, composition(t, m)))
                    .collect(),
            )
        }
        _ => (Vec::new(), Vec::new()),
    };
    let state_classes = by_state.into_iter().map(|(s, c)| (s, c.lines())).collect();
    let parts = [false, true]
        .into_iter()
        .filter_map(|colony| {
            let v = d.territory_rates(econ, c as u16, colony)?;
            let here = || {
                let all = econ.regions.iter();
                all.filter(|r| usize::from(r.market) == c && r.colony == colony)
            };
            let people = here().map(|r| r.population()).sum();
            Some(Part {
                colony,
                people,
                rates: Rates {
                    births: v.births.to_f64_lossy(),
                    deaths: v.deaths.to_f64_lossy(),
                    migration: v.migration.to_f64_lossy(),
                    life: v.life.to_f64_lossy(),
                    tfr: v.tfr.to_f64_lossy(),
                },
                terms: d
                    .fertility_breakdown(econ, c as u16, colony, &world.family_custom)
                    .iter()
                    .map(Term::from)
                    .collect(),
                vacancy: cat
                    .filter(|_| to_vacancy)
                    .and_then(|cat| Vacancy::of(cat, here())),
            })
        })
        .collect();
    // The diaspora by the other country, in and out (moves within the country do not count).
    let mut in_by: BTreeMap<usize, (i64, i64)> = BTreeMap::new();
    let mut out_by: BTreeMap<usize, (i64, i64)> = BTreeMap::new();
    for x in &d.diaspora {
        let (o, t) = (x.origin.market(), x.dest.market());
        let side = if t == c && o != c {
            in_by.entry(o)
        } else if o == c && t != c {
            out_by.entry(t)
        } else {
            continue;
        };
        let e = side.or_insert((0, 0));
        e.0 += x.people;
        e.1 += x.arrived;
    }
    let roads = |by: BTreeMap<usize, (i64, i64)>| -> Vec<Road> {
        let mut v: Vec<_> = by.into_iter().filter(|(_, (n, _))| *n > 0).collect();
        v.sort_by_key(|&(m, (n, _))| (-n, m));
        v.into_iter()
            .take(ROADS)
            .map(|(m, (people, arrived))| Road {
                tag: tag_of(m),
                people,
                arrived,
            })
            .collect()
    };
    let immigrants = roads(in_by);
    let emigrants = roads(out_by);
    let ours = |o: TerritoryId, t: TerritoryId| o.market() == c || t.market() == c;
    let waves = d
        .waves
        .iter()
        .filter(|w| ours(w.origin, w.dest))
        .map(|w| WaveLine {
            from: tag_of(w.origin.market()),
            to: tag_of(w.dest.market()),
            since: month_of(w.since),
            cause: w.cause,
            people: w.people,
            ended: None,
            count: 1,
        })
        .collect();
    // Ended waves by road (country to country): first opening, last end, everyone they moved.
    let mut by_road: Vec<((usize, usize), WaveLine, i32)> = Vec::new();
    for r in d
        .waves_ended
        .iter()
        .filter(|r| ours(r.wave.origin, r.wave.dest))
    {
        let road = (r.wave.origin.market(), r.wave.dest.market());
        match by_road.iter_mut().find(|(k, _, _)| *k == road) {
            Some((_, line, until)) => {
                line.people += r.wave.people;
                line.count += 1;
                if r.wave.since < (line.since.0 * 12 + i32::from(line.since.1) - 1) {
                    line.since = month_of(r.wave.since);
                    line.cause = r.wave.cause;
                }
                if r.until >= *until {
                    *until = r.until;
                    line.ended = Some((month_of(r.until), r.end));
                }
            }
            None => by_road.push((
                road,
                WaveLine {
                    from: tag_of(road.0),
                    to: tag_of(road.1),
                    since: month_of(r.wave.since),
                    cause: r.wave.cause,
                    people: r.wave.people,
                    ended: Some((month_of(r.until), r.end)),
                    count: 1,
                },
                r.until,
            )),
        }
    }
    by_road.sort_by_key(|(k, _, until)| (std::cmp::Reverse(*until), *k));
    let ended = by_road
        .into_iter()
        .take(ENDED)
        .map(|(_, line, _)| line)
        .collect();
    Some(PopulationView {
        month: (date.year, date.month),
        tag: tag_of(c),
        pyramid,
        states,
        classes,
        state_classes,
        households,
        state_households,
        spend_spare,
        communities,
        state_communities,
        schooling,
        state_schooling,
        parts,
        immigrants,
        emigrants,
        waves,
        ended,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use laplace_schelling::Fixed;

    #[test]
    fn a_household_line_weighs_the_regions_by_people() {
        let mut a = vec![bf_sim::econ::Pop::default(); prof::P];
        let mut b = vec![bf_sim::econ::Pop::default(); prof::P];
        for (r, size, income, met) in [(&mut a, 100, 10, 1), (&mut b, 300, 10, 0)] {
            r[2].size = size;
            r[2].income = Fixed::from_int(income);
            r[2].savings = Fixed::from_int(40);
            r[2].satisfaction[0] = Fixed::from_int(met);
        }
        let mut sum = HouseholdSum::default();
        sum.add(&a);
        sum.add(&b);
        let lines = sum.lines(0.1);
        assert_eq!(lines.len(), 1, "professions without people are left out");
        let l = lines[0];
        assert_eq!((l.prof, l.people), (2, 400));
        assert!((l.income - 20.0 * 52.0 / 400.0).abs() < 1e-6);
        assert!((l.met[0] - 0.25).abs() < 1e-6);
        assert!((l.cash_weeks.unwrap() - 4.0).abs() < 1e-6);
        let rate = bf_sim::econ::SAVE_RATE[2].to_f64_lossy();
        assert!((l.saved - rate - 0.1).abs() < 1e-6, "fear comes on top");
    }
}
