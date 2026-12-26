//! Trade by partner (`docs/trade.pt-BR.md`), for the country panel: what each country sold to
//! and bought from each other in the last full year (the year so far before the first one
//! closes), at base prices, its own tariff, and the tariff relations of the agreements in force
//! between each pair (customs union, preference, cap). Read once a month in the simulation's
//! thread, for every country; `None` with trade by pair off.

use bf_sim::econ::trade::Geography;
use bf_sim::game::GameWorld;
use bf_sim::treaty::TariffTerm;
use laplace_schelling::calendar::Date;

/// Partners shown for each country, the largest first.
pub const PARTNERS: usize = 8;
/// Pairs kept for the routes on the map: more than it draws, for those that stay by a little.
const BY_SEA: usize = 80;

/// What goes by sea between two countries, both ways, in a year.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeaPair {
    /// The lesser index first.
    pub countries: [usize; 2],
    pub value: f64,
}

/// One partner of a country.
#[derive(Clone, Debug, PartialEq)]
pub struct Partner {
    /// Index into the countries (the map's and the simulation's order).
    pub country: usize,
    /// What the country sold to the partner, and bought from it.
    pub exports: f64,
    pub imports: f64,
    /// What the agreements in force do to the country's tariff on the partner's goods.
    pub charges: Vec<TariffTerm>,
    /// What they do to the partner's tariff on the country's goods.
    pub charged: Vec<TariffTerm>,
    /// `secession_trade`: one side was born of the other's secession less than 25 years ago;
    /// the weight of the preference, a fraction (`trade::secession_pairs`).
    pub secession: Option<f64>,
}

impl Partner {
    /// Inside one customs territory: no tariff either way.
    pub fn union(&self) -> bool {
        self.charges.contains(&TariffTerm::Union)
    }
}

/// One country's trade.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CountryTrade {
    pub exports: f64,
    pub imports: f64,
    /// Its own tariff, a fraction, before the agreements.
    pub tariff: f64,
    pub partners: Vec<Partner>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TradeView {
    pub month: (i32, u8),
    /// The year the figures are of; `so_far`: the year running, before the first one closed.
    pub year: i32,
    pub so_far: bool,
    pub countries: Vec<CountryTrade>,
    /// The pairs that trade most by sea, the largest first, and what all of them trade. Before the
    /// first year closes, what the year would come to at its pace so far.
    pub by_sea: Vec<SeaPair>,
    pub all_by_sea: f64,
}

/// Every country's trade; `None` before trade by pair has anything to show.
pub fn read(
    world: &GameWorld,
    date: Date,
    secession_trade: bool,
    geography: Option<&Geography>,
) -> Option<TradeView> {
    let t = &world.econ.trade;
    let n = usize::from(t.n);
    if n == 0 {
        return None;
    }
    // The last full year, or the year so far before the first one closed.
    let any = |v: &[laplace_schelling::Fixed]| v.iter().any(|x| x.is_positive());
    let (flows, year, so_far) = if any(&t.last_year) {
        (&t.last_year, date.year - 1, false)
    } else if any(&t.year) {
        (&t.year, date.year, true)
    } else {
        return None;
    };
    let at = |s: usize, b: usize| flows.get(s * n + b).map_or(0.0, |x| x.to_f64_lossy());
    let tags: Vec<String> = world.countries.iter().map(|(_, c)| c.tag.clone()).collect();
    let day = format!("{:04}-{:02}-{:02}", date.year, date.month, date.day);
    let links = world.treaties.tariff_relations(&tags, &day);
    let terms = |giver: usize, receiver: usize| -> Vec<TariffTerm> {
        links
            .iter()
            .filter(|l| usize::from(l.giver) == giver && usize::from(l.receiver) == receiver)
            .map(|l| l.rule)
            .collect()
    };
    let pairs = if secession_trade {
        bf_sim::econ::trade::secession_pairs(world, &date)
    } else {
        Vec::new()
    };
    let secession = |a: usize, b: usize| {
        pairs
            .iter()
            .find(|(o, c, _)| (*o == a && *c == b) || (*o == b && *c == a))
            .map(|(_, _, w)| w.to_f64_lossy())
    };
    let countries = (0..n.min(tags.len()))
        .map(|c| {
            let mut partners: Vec<Partner> = (0..n)
                .filter(|p| *p != c)
                .map(|p| Partner {
                    country: p,
                    exports: at(c, p),
                    imports: at(p, c),
                    charges: Vec::new(),
                    charged: Vec::new(),
                    secession: None,
                })
                .filter(|p| p.exports > 0.0 || p.imports > 0.0)
                .collect();
            partners.sort_by(|a, b| {
                (b.exports + b.imports)
                    .total_cmp(&(a.exports + a.imports))
                    .then(a.country.cmp(&b.country))
            });
            partners.truncate(PARTNERS);
            for p in &mut partners {
                p.charges = terms(c, p.country);
                p.charged = terms(p.country, c);
                p.secession = secession(c, p.country);
            }
            CountryTrade {
                exports: (0..n).map(|b| at(c, b)).sum(),
                imports: (0..n).map(|s| at(s, c)).sum(),
                tariff: world
                    .econ
                    .markets
                    .get(c)
                    .and_then(|m| m.laws.effects.first())
                    .map_or(0.0, |e| e.tariff.to_f64_lossy()),
                partners,
            }
        })
        .collect();
    let year_part = if so_far { part_of_year(date) } else { 1.0 };
    let mut by_sea: Vec<SeaPair> = Vec::new();
    for a in 0..n {
        for b in a + 1..n {
            let value = (at(a, b) + at(b, a)) / year_part;
            if value > 0.0 && geography.is_some_and(|g| g.by_sea(a, b)) {
                by_sea.push(SeaPair {
                    countries: [a, b],
                    value,
                });
            }
        }
    }
    let all_by_sea = by_sea.iter().map(|p| p.value).sum();
    by_sea.sort_by(|a, b| {
        b.value
            .total_cmp(&a.value)
            .then(a.countries.cmp(&b.countries))
    });
    by_sea.truncate(BY_SEA);
    Some(TradeView {
        month: (date.year, date.month),
        year,
        so_far,
        countries,
        by_sea,
        all_by_sea,
    })
}

/// How much of the year has gone by, never none.
fn part_of_year(date: Date) -> f64 {
    let days = f64::from(date.month - 1) * 30.4 + f64::from(date.day);
    (days / 365.0).clamp(7.0 / 365.0, 1.0)
}

/// The pairs whose trade is closed now, the lesser index first: the embargoes and, with `war`, the
/// pairs at war and those a blockade cuts. What the simulation closes each week
/// (`econ::week`), but for the dated closures of the scenario.
pub fn closed(world: &GameWorld, war: bool) -> Vec<(u16, u16)> {
    let mut out: Vec<(u16, u16)> = world
        .tariffs
        .embargoes
        .iter()
        .map(|&(a, b)| (a.min(b), a.max(b)))
        .collect();
    if war {
        out.extend(bf_sim::war::fight::war_pairs(world));
        out.extend(bf_sim::war::fight::blockaded_pairs(world));
    }
    out.sort_unstable();
    out.dedup();
    out
}
