//! What the movements' causes measure: [`crate::politics::INDICATORS`] read from the pops, the
//! regions and the market of a country, for the metropole or for its colonial regions.

use laplace_schelling::Fixed;

use crate::econ::catalogue::Catalogue;
use crate::econ::migration::is_urban;
use crate::econ::prof::{self, P};
use crate::econ::state::Region;
use crate::econ::{public, workers};

/// Indicator indices, resolved at compile time against `politics::INDICATORS` by the test
/// below.
pub const LITERACY: usize = 0;
pub const URBANIZATION: usize = 1;
pub const UNEMPLOYMENT: usize = 2;
pub const NEEDS_MET: usize = 3;
pub const SCHOOL_COVERAGE: usize = 4;
pub const HOSPITAL_COVERAGE: usize = 5;
pub const RURAL_WAGE_GAP: usize = 6;
pub const TAX_BURDEN: usize = 7;
pub const IMPORT_SHARE: usize = 8;
pub const LANDOWNER_INCOME_SHARE: usize = 9;
/// Read from the politics state, not from the economy.
pub const LEGITIMACY: usize = 14;
pub const FISCAL_STRESS: usize = 16;
pub const GDP_GROWTH: usize = 17;
/// Measured by the war (`war::antiwar`), not here.
pub const WAR_WEARINESS: usize = 18;
pub const BANK_FEAR: usize = 19;
pub const IMMIGRANT_SHARE: usize = 13;
pub const MEDIA_REACH: usize = 12;
pub const LOST_TERRITORY: usize = 15;

/// Share of the people of `country` of foreign origin, per mille: the one place politics reads
/// it. The demography's stock of migrants by origin (metropole and colonies, as of the last
/// 15th); `None` in a world without demography (tools, old saves).
pub fn immigrant_share(world: &crate::game::GameWorld, country: usize) -> Option<i32> {
    if world.demography.diaspora.is_empty() && world.demography.ages.is_empty() {
        return None;
    }
    let share = world.demography.immigrant_share(&world.econ, country);
    Some((share.raw() * 1000 / Fixed::ONE.raw()) as i32)
}

fn one() -> i128 {
    i128::from(Fixed::ONE.raw())
}

/// Sums over the people of one country, metropole or colonies.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub size: [i64; P],
    pub employed: [i64; P],
    /// Peasant workers who live off a plot of their own ([`tillers`]), out of the unemployed
    /// with `Switches::own_plot_is_work`; zero while it is off.
    pub tillers: i64,
    /// Labourers no plant employs, who live off street work ([`street_workers`]): among the
    /// unemployed with the same switch; zero while it is off.
    pub street: i64,
    /// Who lost a living, by profession, with `Switches::lost_living` ([`lost_living`]): the only
    /// ones `unemployment` then counts. `None` while it is off.
    pub lost: Option<[i64; P]>,
    /// Raw [`Fixed`] sums: weekly income, size × (tiers 1 and 2 met) / 2, size × literacy.
    pub income: [i128; P],
    pub needs: [i128; P],
    pub literacy: [i128; P],
    /// Raw sums of population × coverage of schools and of hospitals.
    pub school: i128,
    pub hospital: i128,
    /// Per mille, of the market: taxes over GDP and imports over the supply of manufactures.
    pub tax_burden: i32,
    pub import_share: i32,
    pub fiscal_stress: i32,
    pub gdp_growth: i32,
    /// `None` while the simulation does not measure it ([`immigrant_share`]).
    pub immigrant_share: Option<i32>,
    /// The share of the people the media reach, per mille (`media::MediaState::reached`, with
    /// `Switches::media`); `None` while it is off, so the indicator stays unmeasured.
    pub media_reach: Option<i32>,
    /// The 1925 land another holds and the country's people in a neighbour's metropole, per
    /// mille of its people (`relations::lost_territory`, with `Switches::lost_territory`), in
    /// the metropole; `None` while it is off, so the indicator stays unmeasured.
    pub lost_territory: Option<i32>,
    /// The households' fear for their deposits, per mille (C3a, with `Switches::confidence`);
    /// `None` while the confidence is off, so the indicator stays unmeasured.
    pub bank_fear: Option<i32>,
}

impl Facts {
    pub fn population(&self) -> i64 {
        self.size.iter().sum()
    }

    pub(crate) fn add_region(
        &mut self,
        cat: &Catalogue,
        kinds: (Option<usize>, Option<usize>),
        r: &Region,
    ) {
        let lit = i128::from(r.literacy.raw());
        for (p, pop) in r.pops.iter().enumerate().take(P) {
            let n = pop.size.max(0);
            self.size[p] += n;
            self.employed[p] += pop.employed.max(0);
            self.income[p] += i128::from(pop.income.raw().max(0));
            let met = i128::from((pop.satisfaction[0] + pop.satisfaction[1]).raw()) / 2;
            self.needs[p] += met * i128::from(n);
            self.literacy[p] += lit * i128::from(n);
        }
        let n = i128::from(r.population());
        self.school +=
            i128::from(public::coverage(cat, r, kinds.0, public::PUPILS_PER_PERSON).raw()) * n;
        self.hospital +=
            i128::from(public::coverage(cat, r, kinds.1, public::CARE_PER_PERSON).raw()) * n;
    }

    /// Adds the part of region `r` that `part` holds (people by profession, at most the
    /// region's): every sum of [`Self::add_region`] in proportion, profession by profession. The
    /// support by community measures a community this way (`borders::independence`).
    pub(crate) fn add_region_part(
        &mut self,
        cat: &Catalogue,
        kinds: (Option<usize>, Option<usize>),
        r: &Region,
        part: &[i64; P],
    ) {
        let lit = i128::from(r.literacy.raw());
        let mut all = 0i128;
        for (p, pop) in r.pops.iter().enumerate().take(P) {
            let size = pop.size.max(0);
            let n = part[p].clamp(0, size);
            if n == 0 || size == 0 {
                continue;
            }
            let (n, size) = (i128::from(n), i128::from(size));
            all += n;
            self.size[p] += n as i64;
            self.employed[p] += (i128::from(pop.employed.max(0)) * n / size) as i64;
            self.income[p] += i128::from(pop.income.raw().max(0)) * n / size;
            let met = i128::from((pop.satisfaction[0] + pop.satisfaction[1]).raw()) / 2;
            self.needs[p] += met * n;
            self.literacy[p] += lit * n;
        }
        self.school +=
            i128::from(public::coverage(cat, r, kinds.0, public::PUPILS_PER_PERSON).raw()) * all;
        self.hospital +=
            i128::from(public::coverage(cat, r, kinds.1, public::CARE_PER_PERSON).raw()) * all;
    }

    /// Per mille share of `num` over `den`, `None` with nobody to measure.
    fn ratio(num: i128, den: i128) -> Option<i32> {
        (den > 0).then(|| (num * 1000 / den).clamp(0, 1_000_000) as i32)
    }

    /// Value of indicator `i` among the people `row` recruits (per mille of each profession),
    /// or `None` when the simulation does not measure it yet.
    pub fn indicator(&self, i: usize, row: &[u16; P]) -> Option<i32> {
        let w = |p: usize| i128::from(row[p]);
        let weighted = |v: &[i128; P]| -> Option<i32> {
            let den: i128 = (0..P).map(|p| w(p) * i128::from(self.size[p])).sum();
            let num: i128 = (0..P).map(|p| w(p) * v[p]).sum();
            Self::ratio(num, den * one())
        };
        let total = i128::from(self.population());
        let v = match i {
            LITERACY => weighted(&self.literacy)?,
            NEEDS_MET => weighted(&self.needs)?,
            UNEMPLOYMENT => {
                let (mut idle, mut force) = (0i128, 0i128);
                for p in 0..P {
                    let f = i128::from(workers(self.size[p]));
                    force += w(p) * f;
                    let mut out = f - i128::from(self.employed[p]);
                    if p == prof::PEASANT {
                        out -= i128::from(self.tillers);
                    }
                    if p == prof::LABORER {
                        out = (out + i128::from(self.street)).min(f);
                    }
                    if let Some(lost) = &self.lost {
                        out = i128::from(lost[p]).min(f);
                    }
                    idle += w(p) * out.max(0);
                }
                Self::ratio(idle, force)?
            }
            URBANIZATION => Self::ratio(
                (0..P)
                    .filter(|&p| is_urban(p))
                    .map(|p| i128::from(self.size[p]))
                    .sum(),
                total,
            )?,
            SCHOOL_COVERAGE => Self::ratio(self.school, total * one())?,
            HOSPITAL_COVERAGE => Self::ratio(self.hospital, total * one())?,
            RURAL_WAGE_GAP => {
                let rural = [prof::PEASANT, prof::FARM_LABORER];
                let per_head = |town: bool| -> Option<i128> {
                    let ps =
                        (0..P).filter(|&p| is_urban(p) == town && (town || rural.contains(&p)));
                    let (inc, n) = ps.fold((0i128, 0i128), |(a, b), p| {
                        (a + self.income[p], b + i128::from(self.size[p]))
                    });
                    (n > 0 && inc > 0).then(|| inc * 1_000_000 / n)
                };
                Self::ratio(per_head(true)?, per_head(false)?)?.min(10_000)
            }
            TAX_BURDEN => self.tax_burden,
            IMPORT_SHARE => self.import_share,
            FISCAL_STRESS => self.fiscal_stress,
            GDP_GROWTH => self.gdp_growth,
            IMMIGRANT_SHARE => self.immigrant_share?,
            MEDIA_REACH => self.media_reach?,
            LOST_TERRITORY => self.lost_territory?,
            BANK_FEAR => self.bank_fear?,
            // Measured by the war, every week (`war::antiwar::week`).
            WAR_WEARINESS => return None,
            LANDOWNER_INCOME_SHARE => Self::ratio(
                self.income[prof::LANDOWNER],
                self.income[prof::LANDOWNER]
                    + self.income[prof::PEASANT]
                    + self.income[prof::FARM_LABORER],
            )?,
            _ => return None,
        };
        Some(v.clamp(0, crate::politics::INDICATORS[i].max))
    }
}

/// Peasant workers of `r` no plant employs who live off a plot of their own: all of them where
/// the open land the farms leave free grows what the jobless would till, and in proportion where
/// it does not (`week::plot_share`). The others have no land and no job.
pub fn tillers(cat: &Catalogue, r: &Region, m: &crate::econ::state::Market) -> i64 {
    let p = &r.pops[prof::PEASANT];
    let idle = (workers(p.size) - p.employed.max(0)).max(0);
    (Fixed::from_int(idle) * crate::econ::week::plot_share(cat, r, m))
        .to_int_floor()
        .clamp(0, idle)
}

/// Labourers of `r` whom no plant employs and who work on their own in the town (street trade,
/// domestic service: `Catalogue::informal`). The labour market gives them that work the month
/// they lose their job, so they are where the town's jobless are.
pub fn street_workers(cat: &Catalogue, r: &Region) -> i64 {
    let Some(k) = cat.informal else { return 0 };
    let per_level = cat.buildings[usize::from(k)].methods[0].workers;
    let levels: i64 = r
        .plants
        .iter()
        .filter(|p| p.kind == k)
        .map(|p| p.levels)
        .sum();
    levels * per_level
}

/// Workers of `r` who lost a living (DEP1, `econ::livelihood`), by profession: the jobless of the
/// skilled trades as they are; the rest of the laid off among the labourers, whose street work is
/// what they fell to; and of the peasants and farm workers, the share their income fell.
pub fn lost_living(r: &Region, l: &crate::econ::livelihood::Livelihood) -> [i64; P] {
    let mut out = [0i64; P];
    let mut skilled = 0;
    for p in 0..P {
        let hands = workers(r.pops[p].size);
        out[p] = match p {
            prof::PEASANT | prof::FARM_LABORER => (Fixed::from_int(hands) * l.fall).to_int_floor(),
            prof::LABORER => 0,
            _ => (hands - r.pops[p].employed.max(0)).max(0),
        };
        if crate::econ::livelihood::WAGE_TRADES.contains(&p) {
            skilled += out[p];
        }
    }
    out[prof::LABORER] = (l.laid_off - skilled).clamp(0, workers(r.pops[prof::LABORER].size));
    out
}

/// Adds to `facts` who lost a living in each country ([`lost_living`]); nothing with the switch
/// `lost_living` off.
pub fn add_lost_living(facts: &mut [[Facts; 2]], world: &crate::game::GameWorld) {
    for (r, l) in world.econ.regions.iter().zip(&world.livelihood.regions) {
        let Some(f) = facts.get_mut(usize::from(r.market)) else {
            continue;
        };
        let lost = f[usize::from(r.colony)].lost.get_or_insert([0; P]);
        for (a, b) in lost.iter_mut().zip(lost_living(r, l)) {
            *a += b;
        }
    }
}

/// Facts of every country, `[metropole, colonies]`, in market order. `own_plot`
/// (`Switches::own_plot_is_work`) counts the [`tillers`], whom `unemployment` then leaves out,
/// and the [`street_workers`], whom it then takes in.
pub fn facts(
    cat: &Catalogue,
    kinds: (Option<usize>, Option<usize>),
    manufactures: &[usize],
    own_plot: bool,
    world: &crate::game::GameWorld,
) -> Vec<[Facts; 2]> {
    let (regions, markets) = (&world.econ.regions, &world.econ.markets);
    // GDP of the last two years on record, by market (the history is in year order).
    let mut last: Vec<[i128; 2]> = vec![[0; 2]; markets.len()];
    let mut found = vec![0u8; markets.len()];
    for rec in world.econ.history.iter().rev() {
        let mi = usize::from(rec.market);
        if mi < markets.len() && found[mi] < 2 {
            last[mi][usize::from(found[mi])] = i128::from(rec.gdp.raw());
            found[mi] += 1;
        }
        if found.iter().all(|&n| n == 2) {
            break;
        }
    }
    let mut out: Vec<[Facts; 2]> = vec![Default::default(); markets.len()];
    for r in regions {
        if let Some(f) = out.get_mut(usize::from(r.market)) {
            let f = &mut f[usize::from(r.colony)];
            f.add_region(cat, kinds, r);
            if own_plot {
                f.tillers += tillers(cat, r, &markets[usize::from(r.market)]);
                f.street += street_workers(cat, r);
            }
        }
    }
    for (out_index, (f, m)) in out.iter_mut().zip(markets).enumerate() {
        let gdp = i128::from(m.gdp_last_year.raw());
        let taxes = i128::from(m.budget.revenue_avg.raw()) * 52;
        let tax_burden = Facts::ratio(taxes, gdp).unwrap_or(0).min(1000);
        let (mut imports, mut supply) = (0i128, 0i128);
        for &g in manufactures {
            let price = i128::from(m.price[g].raw());
            imports += i128::from(m.net_import[g].raw().max(0)) * price;
            supply += i128::from(m.supply[g].raw().max(0)) * price;
        }
        let import_share = Facts::ratio(imports, supply).unwrap_or(0).min(1000);
        let austerity = i128::from(public::austerity(m).raw());
        let fiscal_stress = (1000 - austerity * 1000 / one()).clamp(0, 1000) as i32;
        let mi = out_index;
        let gdp_growth = if found[mi] == 2 && last[mi][1] > 0 {
            ((last[mi][0] - last[mi][1]) * 1000 / last[mi][1]).clamp(0, 1000) as i32
        } else {
            0
        };
        let immigrants = immigrant_share(world, mi);
        let reach = world.media.reached.get(mi).copied();
        for x in f.iter_mut() {
            x.media_reach = reach;
            x.tax_burden = tax_burden;
            x.import_share = import_share;
            x.fiscal_stress = fiscal_stress;
            x.gdp_growth = gdp_growth;
            x.immigrant_share = immigrants;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::politics::indicator_index;

    #[test]
    fn indices_match_the_catalogue() {
        for (i, key) in [
            (LITERACY, "literacy"),
            (URBANIZATION, "urbanization"),
            (UNEMPLOYMENT, "unemployment"),
            (NEEDS_MET, "needs_met"),
            (SCHOOL_COVERAGE, "school_coverage"),
            (HOSPITAL_COVERAGE, "hospital_coverage"),
            (RURAL_WAGE_GAP, "rural_wage_gap"),
            (TAX_BURDEN, "tax_burden"),
            (IMPORT_SHARE, "import_share"),
            (LANDOWNER_INCOME_SHARE, "landowner_income_share"),
            (LEGITIMACY, "legitimacy"),
            (FISCAL_STRESS, "fiscal_stress"),
            (GDP_GROWTH, "gdp_growth"),
            (IMMIGRANT_SHARE, "immigrant_share"),
            (LOST_TERRITORY, "lost_territory"),
            (MEDIA_REACH, "media_reach"),
            (WAR_WEARINESS, "war_weariness"),
            (BANK_FEAR, "bank_fear"),
        ] {
            assert_eq!(indicator_index(key), Some(i), "{key}");
        }
    }

    /// `own_plot_is_work`: the peasant on his own plot leaves the unemployed; the one without
    /// land, and the jobless of any other profession, stay.
    #[test]
    fn only_the_peasant_with_a_plot_leaves_the_unemployed() {
        let all = [1000u16; P];
        let mut f = Facts::default();
        f.size[prof::PEASANT] = 1_000_000;
        f.size[prof::LABORER] = 1_000_000;
        let hands = workers(1_000_000);
        f.employed[prof::LABORER] = hands / 2;
        assert_eq!(f.indicator(UNEMPLOYMENT, &all), Some(750), "off: everyone");
        // Four peasants in five have a plot: a tenth of the force is landless.
        f.tillers = hands * 4 / 5;
        let v = f.indicator(UNEMPLOYMENT, &all).unwrap();
        assert!((349..=351).contains(&v), "{v}");
        // The labourer's own unemployment does not move with the land.
        let mut town = [0u16; P];
        town[prof::LABORER] = 1000;
        let v = f.indicator(UNEMPLOYMENT, &town).unwrap();
        assert!((499..=501).contains(&v), "{v}");
        // A quarter of the labourers live off street work: no plant employs them.
        f.street = hands / 4;
        let v = f.indicator(UNEMPLOYMENT, &town).unwrap();
        assert!((749..=751).contains(&v), "{v}");
    }

    /// `lost_living`: the laid off count once, among the labourers; the street of always and the
    /// peasants do not, unless the income of the land fell.
    #[test]
    fn who_lost_a_living_is_the_unemployed() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let d = crate::data::GameData::load_with(&root, "").unwrap_or_else(|e| panic!("{e}"));
        let w = d.new_world();
        let mut r = w
            .econ
            .regions
            .iter()
            .find(|r| r.pops[prof::LABORER].size > 100_000 && r.pops[prof::PEASANT].size > 100_000)
            .expect("a region with town and land")
            .clone();
        for p in &mut r.pops {
            p.employed = workers(p.size);
        }
        r.pops[prof::SKILLED].size = 10_000;
        r.pops[prof::SKILLED].employed = workers(10_000) - 100;
        let mut l = crate::econ::livelihood::Livelihood {
            laid_off: 1_000,
            ..Default::default()
        };
        let lost = lost_living(&r, &l);
        assert_eq!((lost[prof::SKILLED], lost[prof::LABORER]), (100, 900));
        assert_eq!(lost[prof::PEASANT], 0);
        l.fall = Fixed::from_ratio(1, 4);
        let lost = lost_living(&r, &l);
        assert_eq!(lost[prof::PEASANT], workers(r.pops[prof::PEASANT].size) / 4);
    }

    /// Where the farms take the land, the peasants left without it are not [`tillers`].
    #[test]
    fn without_land_the_peasant_is_not_a_tiller() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let d = crate::data::GameData::load_with(&root, "").unwrap_or_else(|e| panic!("{e}"));
        let w = d.new_world();
        let cat = &d.catalogue;
        let r = w
            .econ
            .regions
            .iter()
            .find(|r| {
                let m = &w.econ.markets[usize::from(r.market)];
                r.pops[prof::PEASANT].size > 100_000 && tillers(cat, r, m) > 0
            })
            .expect("a region with tillers");
        let m = &w.econ.markets[usize::from(r.market)];
        let before = tillers(cat, r, m);
        let mut bare = r.clone();
        for l in &mut bare.land {
            l.1 = 0;
        }
        assert_eq!(tillers(cat, &bare, m), 0, "no land, no plot");
        let mut crowded = r.clone();
        crowded.pops[prof::PEASANT].size *= 1000;
        let (n, share) = (
            tillers(cat, &crowded, m),
            crate::econ::week::plot_share(cat, &crowded, m),
        );
        assert!(
            share < Fixed::ONE,
            "a thousand times the people run short of land"
        );
        assert!(n >= before && n < workers(crowded.pops[prof::PEASANT].size));
    }
}
