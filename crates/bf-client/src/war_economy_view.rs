//! The war economy (EG1, `docs/war.pt-BR.md`, "Economia de guerra"), for its line of the Budget:
//! the historical rule or the share of the civilian sources' levels the government fixed, and by
//! pair of buildings (a civilian plant and the military one it turns into) the levels the country
//! has at the source, those in conversion each way with the months left, and those converted
//! that go back at peace; with the retooling the treasury buys this week. Read with the
//! government's view (`WarEconomyState`: `fixed`, `batches`, `converted`, `calm`, `retool`).

use bf_sim::econ::Catalogue;
use bf_sim::game::GameWorld;
use bf_sim::war::conversion::WarEconomyRules;

/// One pair of buildings in the country.
#[derive(Clone, Debug, PartialEq)]
pub struct PairRow {
    /// Building keys (`building-<key>`): the civilian source and the military plant.
    pub from: String,
    pub to: String,
    /// Levels of the source the country has now, outside the conversion.
    pub sources: i64,
    /// Levels on their way to the military plant, and the fewest and most months left.
    pub going: i64,
    pub going_months: Option<(u16, u16)>,
    /// Levels on their way back to the civilian plant, and the months left.
    pub back: i64,
    pub back_months: Option<(u16, u16)>,
    /// Levels of the military plant that came from the source and go back at peace.
    pub converted: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WarEconomyView {
    /// The rule runs in this game (`war_economy`): without it a fixed value is kept and does
    /// nothing.
    pub on: bool,
    /// What the government fixed, per mille of the sources' levels; `None`: the rule.
    pub fixed: Option<u16>,
    pub at_war: bool,
    /// The rule's values: a military good bought below `short` of what was asked converts
    /// `per_month` of the sources a month, up to `ceiling` of each; `months` idle each way;
    /// back after `calm_months` of calm, `per_month` a month.
    pub short: f64,
    pub per_month: f64,
    pub ceiling: f64,
    pub months: u16,
    pub calm_months: u16,
    /// Months of calm in a row so far.
    pub calm: u16,
    /// Pairs with levels at the source or in the conversion, in the rules' order.
    pub pairs: Vec<PairRow>,
    /// The retooling the treasury buys this week, money.
    pub retool: f64,
}

impl WarEconomyView {
    pub fn going(&self) -> i64 {
        self.pairs.iter().map(|p| p.going).sum()
    }

    pub fn back(&self) -> i64 {
        self.pairs.iter().map(|p| p.back).sum()
    }

    pub fn converted(&self) -> i64 {
        self.pairs.iter().map(|p| p.converted).sum()
    }
}

fn span(a: Option<(u16, u16)>, m: u16) -> Option<(u16, u16)> {
    Some(a.map_or((m, m), |(lo, hi)| (lo.min(m), hi.max(m))))
}

/// The view of country `ci`; `None` without the rules (switch off) and nothing fixed or under
/// way.
pub fn read(
    world: &GameWorld,
    cat: &Catalogue,
    ci: usize,
    rules: Option<&WarEconomyRules>,
) -> Option<WarEconomyView> {
    let st = &world.war_economy;
    let rules = rules?;
    let key = |k: u16| {
        cat.buildings
            .get(usize::from(k))
            .map_or_else(String::new, |b| b.key.clone())
    };
    let mine = |ri: u32| {
        world
            .econ
            .regions
            .get(ri as usize)
            .is_some_and(|r| usize::from(r.market) == ci)
    };
    let mut pairs: Vec<PairRow> = Vec::new();
    for &(from, to) in &rules.pairs {
        let sources: i64 = world
            .econ
            .regions
            .iter()
            .filter(|r| usize::from(r.market) == ci)
            .flat_map(|r| r.plants.iter().filter(|p| p.kind == from))
            .map(|p| p.levels)
            .sum();
        let mut row = PairRow {
            from: key(from),
            to: key(to),
            sources,
            going: 0,
            going_months: None,
            back: 0,
            back_months: None,
            converted: 0,
        };
        for b in st
            .batches
            .iter()
            .filter(|b| (b.from, b.to) == (from, to) && mine(b.region))
        {
            if b.back {
                row.back += b.levels;
                row.back_months = span(row.back_months, b.months_left);
            } else {
                row.going += b.levels;
                row.going_months = span(row.going_months, b.months_left);
            }
        }
        row.converted = st
            .converted
            .iter()
            .filter(|c| (c.from, c.to) == (from, to) && mine(c.region))
            .map(|c| c.levels)
            .sum();
        if row.sources + row.going + row.back + row.converted > 0 {
            pairs.push(row);
        }
    }
    Some(WarEconomyView {
        on: true,
        fixed: st.fixed(ci),
        at_war: bf_sim::war::budget::at_war(world, ci),
        short: rules.short_ratio.to_f64_lossy(),
        per_month: rules.per_month.to_f64_lossy(),
        ceiling: rules.ceiling.to_f64_lossy(),
        months: rules.months,
        calm_months: rules.calm_months,
        calm: st.calm.get(ci).copied().unwrap_or(0),
        pairs,
        retool: st.retool.get(ci).map_or(0.0, |r| r.to_f64_lossy()),
    })
}
