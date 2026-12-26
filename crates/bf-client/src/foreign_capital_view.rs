//! Capital across borders (`foreign_flow`) and its brake (`capital_brake`), read for the
//! External section of the money tab: the plants foreign funds own here and this country's
//! funds own abroad, the earnings kept to reinvest, the last year's direct investment, and the
//! caps the brake sets (`foreign_capital::caps`, the same function the month runs).

use bf_sim::game::GameWorld;
use laplace_schelling::Fixed;

fn f(x: Fixed) -> f64 {
    x.to_f64_lossy()
}

/// What a country's past takings of foreign plants still cost it: the premium the month adds to
/// the return a foreign fund asks here (`foreign_capital::expropriation_premium`).
#[derive(Clone, Debug, PartialEq)]
pub struct PastTakings {
    /// The premium today, in return a year.
    pub premium: f64,
    /// The latest year of taking, and the share of the country's foreign capital taken in it.
    pub year: i32,
    pub share: f64,
    /// Years for the memory of each taking to halve.
    pub half_life: i64,
}

/// The takings of country `ci` seen from `year`; `None` when none weighs any more.
fn past_takings(
    all: &[bf_sim::foreign_stakes::Expropriation],
    ci: usize,
    year: i32,
) -> Option<PastTakings> {
    use bf_sim::foreign_capital::{EXPROPRIATION_HALF_LIFE, Expropriation, expropriation_premium};
    let here = || all.iter().filter(|e| usize::from(e.host) == ci);
    let last = here().map(|e| e.year).max()?;
    // As the month counts them (`econ::monthly`).
    let past: Vec<Expropriation> = here()
        .map(|e| Expropriation {
            years_ago: i64::from(year - e.year),
            share: e.share,
        })
        .collect();
    let premium = expropriation_premium(&past);
    (premium > Fixed::ZERO).then(|| PastTakings {
        premium: f(premium),
        year: last,
        // One record per owner the plants were taken from.
        share: here().filter(|e| e.year == last).map(|e| f(e.share)).sum(),
        half_life: EXPROPRIATION_HALF_LIFE,
    })
}

/// One country's side of foreign capital.
#[derive(Clone, Debug, PartialEq)]
pub struct ForeignCapitalView {
    /// Levels foreign funds own in this country's states, the countries that own them, the
    /// largest owner's tag and its levels, and every level of plant here (for the share).
    pub here_levels: i64,
    pub here_owners: usize,
    pub top_owner: Option<(String, i64)>,
    pub all_levels: i64,
    /// Levels paid from abroad still in the queue here.
    pub building_here: usize,
    /// Earnings foreign owners keep here to build with, local real units.
    pub retained_here: f64,
    /// Levels this country's funds own abroad, in how many hosts, and what they keep there.
    pub abroad_levels: i64,
    pub abroad_hosts: usize,
    pub retained_abroad: f64,
    /// Last full year: works paid here by foreign funds and abroad by this country's (0 before
    /// a full year), and that year's GDP.
    pub year: i32,
    pub fdi_in: f64,
    pub fdi_out: f64,
    pub gdp: f64,
    /// The brake on, and the two caps in force: the share of the money left at home a fund
    /// sends abroad in a month, and the most a host takes in a year over its GDP.
    pub brake: bool,
    pub abroad_cap: f64,
    pub max_inflow: f64,
    /// The owners' payout of a foreign plant stays in the host (`capital_local_payout`).
    pub local_payout: bool,
    /// `capital_by_gap`: what leaves a fund follows the gap in return, at most this share of
    /// its free money a month (`foreign_capital::GAP_CAP`); `None` off.
    pub gap_cap: Option<f64>,
    /// `host_share_risk`: the yearly return a fund asks more of a site here for this country's
    /// foreign share (`foreign_capital::host_share_premium`, the stakes the month counts), and
    /// the slope (`HOST_SHARE_PREMIUM`); `None` off.
    pub share_risk: Option<(f64, f64)>,
    /// The premium for the plants taken in the past, added to the one above; it holds with or
    /// without `host_share_risk`.
    pub takings: Option<PastTakings>,
}

/// The view of country `ci` on a date of calendar year `year`; `None` without `foreign_flow`.
pub fn read(
    world: &GameWorld,
    ci: usize,
    year: i32,
    switches: &bf_sim::game::Switches,
) -> Option<ForeignCapitalView> {
    if !switches.foreign_flow {
        return None;
    }
    let (brake, local_payout) = (switches.capital_brake, switches.capital_local_payout);
    let econ = &world.econ;
    let host_of = |region: u32| econ.regions.get(region as usize).map(|r| r.market as usize);
    let fs = &world.foreign;
    let mut owners: Vec<(usize, i64)> = Vec::new();
    let mut hosts: Vec<usize> = Vec::new();
    let (mut here_levels, mut abroad_levels) = (0i64, 0i64);
    for s in fs.stakes() {
        let Some(host) = host_of(s.region) else {
            continue;
        };
        let owner = s.owner as usize;
        if owner == host {
            continue;
        }
        if host == ci {
            here_levels += s.levels;
            match owners.iter_mut().find(|o| o.0 == owner) {
                Some(o) => o.1 += s.levels,
                None => owners.push((owner, s.levels)),
            }
        } else if owner == ci {
            abroad_levels += s.levels;
            if !hosts.contains(&host) {
                hosts.push(host);
            }
        }
    }
    let top_owner = owners
        .iter()
        .max_by_key(|o| (o.1, std::cmp::Reverse(o.0)))
        .and_then(|&(o, l)| {
            world
                .countries
                .iter()
                .nth(o)
                .map(|(_, c)| (c.tag.to_string(), l))
        });
    let all_levels: i64 = econ
        .regions
        .iter()
        .filter(|r| r.market as usize == ci)
        .flat_map(|r| r.plants.iter())
        .map(|p| p.levels)
        .sum();
    let building_here = fs
        .building
        .iter()
        .filter(|((region, _), _)| host_of(*region) == Some(ci))
        .map(|(_, owners)| owners.iter().filter(|&&o| o as usize != ci).count())
        .sum();
    let (mut retained_here, mut retained_abroad) = (Fixed::ZERO, Fixed::ZERO);
    for (&(owner, host), &amount) in &fs.retained {
        if owner == host {
            continue;
        }
        if host as usize == ci {
            retained_here += amount;
        } else if owner as usize == ci {
            retained_abroad += amount;
        }
    }
    let pv = bf_sim::econ::payments::view(world, ci, year);
    let last = bf_sim::econ::payments::last_full_year(world, ci, year)
        .map_or_else(Default::default, |l| l.0);
    let (abroad_cap, max_inflow) = bf_sim::foreign_capital::caps(brake);
    // The host's risk counts every stake in its states, as the month does (`econ::monthly`).
    let share_risk = switches.host_share_risk.then(|| {
        let stakes: i64 = fs
            .stakes
            .iter()
            .filter(|(k, _)| host_of(k.region) == Some(ci))
            .map(|(_, l)| *l)
            .sum();
        (
            f(bf_sim::foreign_capital::host_share_premium(
                stakes, all_levels,
            )),
            f(bf_sim::foreign_capital::HOST_SHARE_PREMIUM),
        )
    });
    Some(ForeignCapitalView {
        here_levels,
        here_owners: owners.len(),
        top_owner,
        all_levels,
        building_here,
        retained_here: f(retained_here),
        abroad_levels,
        abroad_hosts: hosts.len(),
        retained_abroad: f(retained_abroad),
        year: pv.year,
        fdi_in: f(last.fdi_in),
        fdi_out: f(last.fdi_out),
        gdp: f(pv.gdp),
        brake,
        abroad_cap: f(abroad_cap),
        max_inflow: f(max_inflow),
        local_payout,
        gap_cap: switches
            .capital_by_gap
            .then(|| f(bf_sim::foreign_capital::GAP_CAP)),
        share_risk,
        takings: past_takings(&fs.expropriations, ci, year),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_sim::foreign_stakes::Expropriation;

    /// The latest year sums its owners, the premium counts every taking of this country alone,
    /// and it halves with the half-life.
    #[test]
    fn past_takings_sum_the_owners_and_fade() {
        let e = |host: u16, year: i32, percent: i64| Expropriation {
            host,
            year,
            share: Fixed::from_ratio(percent, 100),
        };
        let all = [e(3, 1930, 40), e(3, 1930, 20), e(5, 1931, 90)];
        assert_eq!(past_takings(&all, 4, 1932), None);
        let now = past_takings(&all, 3, 1930).expect("takings");
        assert_eq!(now.year, 1930);
        assert!((now.share - 0.6).abs() < 1e-4);
        assert!((now.premium - 0.09).abs() < 1e-4, "{}", now.premium);
        let later = past_takings(&all, 3, 1930 + now.half_life as i32).expect("takings");
        assert!((later.premium - 0.045).abs() < 1e-4, "{}", later.premium);
    }
}
