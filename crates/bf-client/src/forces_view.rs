//! The player's armed forces, read from the simulation once a month for the government's
//! forces tab and the journal: what is under arms by unit type, how full its equipment is, how
//! trained it is, the reserve and how much of it has reported.

use bf_sim::econ::{Catalogue, WORKER_SHARE, prof};
use bf_sim::game::GameWorld;
use bf_sim::war::conscript::{ConscriptReading, conscript_reading};
use bf_sim::war::{CallUpRoom, CountryWar, Domain, Military, PeaceRules, men};
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;
use laplace_schelling::schedule::Clock;

/// One unit type of the player's forces.
#[derive(Clone, Debug, PartialEq)]
pub struct ForceRow {
    /// Unit key (`unit-<key>` in the Fluent files).
    pub unit: String,
    pub domain: Domain,
    /// Generation of the equipment, 1 for that of 1925.
    pub generation: u8,
    /// Elements: thousands of men, ships or aircraft.
    pub elements: f64,
    pub men: i64,
    /// Equipment held over equipment needed, by value; above 1 with equipment bought beyond the
    /// needs.
    pub equipment: f64,
    /// Training, 0–1, weighted by men.
    pub training: f64,
    /// Reservists called up.
    pub called_up: bool,
    /// IA10 (`forces_1925_standard`): the share of the full equipment the type makes good while
    /// it keeps the 1925 standard, below 1; `None` when it makes the whole good.
    pub standard: Option<f64>,
}

/// The standard of 1925 (IA10, switch `forces_1925_standard`): the army makes good only the
/// share of land equipment it had in 1925 until it modernizes.
#[derive(Clone, Debug, PartialEq)]
pub struct StandardLine {
    /// The 1925 share, below 1.
    pub share: f64,
    /// The doctrine that ends it (`command.doctrine_tech`), by tree index, and its key once the
    /// tree is known.
    pub doctrine: Option<u16>,
    pub doctrine_key: Option<String>,
    /// The doctrine is industrial: the standard is over for every type.
    pub modern: bool,
}

/// A part of the men in service. Each formation counts in one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MenOf {
    /// The land army in peace of the metropole ([`in_peace_army`]), the one a law sizes.
    Home,
    /// Raised by an order, on land in the metropole.
    Raised,
    /// On land in the colonies.
    Colonial,
    /// Reservists who have reported.
    CalledUp,
    Sea,
    Air,
    Strategic,
}

impl MenOf {
    fn of(military: &Military, x: &bf_sim::war::Formation) -> Self {
        match military.types[x.unit as usize].domain {
            Domain::Sea => Self::Sea,
            Domain::Air => Self::Air,
            Domain::Strategic => Self::Strategic,
            Domain::Land if x.called_up => Self::CalledUp,
            Domain::Land if x.colonial => Self::Colonial,
            Domain::Land if x.raised => Self::Raised,
            Domain::Land => Self::Home,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Home => "forces-men-home",
            Self::Raised => "forces-men-raised",
            Self::Colonial => "forces-men-colonial",
            Self::CalledUp => "forces-men-called",
            Self::Sea => "forces-men-sea",
            Self::Air => "forces-men-air",
            Self::Strategic => "forces-men-strategic",
        }
    }
}

/// The men in service by part ([`ForcesView::men_by`]).
fn men_by(military: &Military, formations: &[bf_sim::war::Formation]) -> Vec<(MenOf, i64)> {
    let mut parts = std::collections::BTreeMap::new();
    for x in formations {
        *parts.entry(MenOf::of(military, x)).or_insert(0) += men(military, x);
    }
    parts.into_iter().filter(|(_, n)| *n > 0).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct ForcesView {
    pub month: (i32, u8),
    /// The composition, while the war is switched on and the rule is in the data.
    pub composition: Option<CompositionView>,
    pub rows: Vec<ForceRow>,
    pub men: i64,
    /// The parts of `men`, those with anyone, in the order of [`MenOf`].
    pub men_by: Vec<(MenOf, i64)>,
    pub reserve: i64,
    /// Reservists who have reported.
    pub called_up: i64,
    pub mobilized: bool,
    /// The country is at war, mobilized or not.
    pub at_war: bool,
    /// What the state spends on the forces' goods this week, real dollars.
    pub weekly_goods: f64,
    /// Men under arms over the men of service age (measured each January), 0 before.
    pub peace_share: f64,
    /// The war reserve in store, at this week's prices, real dollars.
    pub depot: f64,
    /// The orders of forces and what can be ordered.
    pub orders: Option<crate::orders_view::OrdersView>,
    /// The queue and the formations when read: a change (an order placed or cancelled, a
    /// formation disbanded or grown) reads the forces again before the month ends.
    pub stock: Stock,
    /// Each formation, as the disband step needs it.
    pub formations: Vec<FormationRef>,
    /// The country's forces when read, for the simulation's own account of what a disband sends
    /// to the depot (`war::disband_preview`).
    pub war: CountryWar,
    /// This week's price of each good, real dollars.
    pub prices: Vec<f64>,
    /// The army's generation and readiness, with the war rule on.
    pub army: Option<crate::army_view::ArmyView>,
    /// IA10, the standard of 1925, while it holds the country back.
    pub standard: Option<StandardLine>,
    /// The nuclear programme (N1), while the war is switched on and the rule is in the data.
    pub programme: Option<ProgrammeView>,
    /// N-IA: the ally whose tested arsenal shelters the country (a defence or border guarantee
    /// it gives), and whether the AI reads the shelter (`ai_deterrence`: no programme, no test).
    pub umbrella: Option<(String, bool)>,
    /// The length of service and the reserve by cohort, with the switch `reserve_cohorts`.
    pub service: Option<ServiceView>,
    /// 1a (`peace_army_by_class`): where the army in peace goes next January; `None` off.
    pub by_class: Option<ByClassLine>,
    /// 1a on the laws screen: the army in peace under each law of the conscription group, in
    /// catalogue order; empty off.
    pub by_law: Vec<LawArmy>,
    /// 3b (`peace_refill_by_class`): a January refills the army only with the share of the
    /// class the law takes.
    pub refill: bool,
    /// OB1 A (`peace_army_budget`): the men the budget pays; `None` off.
    pub budget: Option<BudgetLine>,
    /// OB1 B (`call_up_by_kit`): the reservists the depot equips as infantry (`None` when the
    /// infantry needs no equipment) and the reserve; `None` off.
    pub kit: Option<(Option<u64>, u64)>,
    /// OB1 B: the goods of the equipment short of the reserve, the shortest first.
    pub kit_short: Vec<bf_sim::war::system::KitShort>,
    /// D2 (`depot_cap`): the depot against its ceiling, the equipment by the value of the
    /// ceiling and the ammunition last; `None` off.
    pub depot_cap: Option<Vec<DepotRow>>,
    /// D2: the money for the depot in a week and the part the ceilings keep unspent, in real
    /// dollars; `None` off or when nothing is left for the depot.
    pub depot_unspent: Option<(f64, f64)>,
    /// The trades the soldiers left (`call_up_from_all`); `None` off.
    pub came_from: Option<CameFrom>,
    /// OB1b (`conscript_payroll`): the conscripts' and the reservists' pay; `None` off.
    pub pay: Option<ConscriptReading>,
    /// CV1 (`essential_men`): the ceiling of the call-up; `None` off.
    pub room: Option<CallUpRoom>,
    /// MU1 (`depot_ammunition`): the front's ammunition; `None` off or in peace.
    pub ammunition: Option<AmmunitionLine>,
    /// The levels of mobilization (`mobilization_levels`); `None` off.
    pub levels: Option<LevelsView>,
    /// The week read, while a number above moves every week ([`week_read`]).
    pub week: Option<i64>,
}

/// The levels of mobilization on screen (`bf_sim::war::levels`): the one in force and what each
/// calls up, costs and lets the war spend.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelsView {
    /// The level in force; `None` in peace without a mobilization, which is level 0.
    pub now: Option<u8>,
    /// The country calls its reserve up. In the first week the level is still to come, and `now`
    /// is `None`.
    pub mobilized: bool,
    /// The reservists under arms, and those at home.
    pub called: i64,
    pub home: i64,
    pub at_war: bool,
    /// The wars are all colonial, the country is the metropole, and the reservists under arms add
    /// to the weariness (G8).
    pub colonial: bool,
    /// The level from which the ministry of peace stops.
    pub suspends_from: u8,
    /// The ceiling of the call-up (`essential_men`) cuts what the top level asks for.
    pub capped: bool,
    /// More reservists are under arms than the level in force keeps: the excess is going home.
    pub returning: bool,
    /// The monthly installments they go home in (`demob_follows_war`); `None`: all in a week.
    pub back_in: Option<u32>,
    /// From 0, the army in service, up.
    pub steps: Vec<LevelStep>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LevelStep {
    /// The most reservists the level keeps under arms: its share of today's reserve, within the
    /// ceiling of the call-up.
    pub men: i64,
    /// An estimate of the screen, not a number of the simulation: their pay, consumption and wear
    /// for a year as equipped infantry, real dollars, without the ammunition of combat; `None`
    /// when the country can equip no infantry.
    pub cost_year: Option<f64>,
    /// The ceiling of war spending, per mille of GDP; `None` at 0, the budget of peace.
    pub war_cap: Option<u32>,
    /// At this level some of those under arms today would go home: they pass its share of the
    /// reserve by over a tenth, as in the step 3 of `war::system`.
    pub returns: bool,
    /// Those under arms today pass the level's share by a tenth or less: they all stay.
    pub slack: bool,
    /// The land power with the level's reserve under arms (`war::levels::power_at`), per cent of
    /// that of the army in service (level 0); `None` when the army in service has none.
    pub power: Option<f64>,
}

impl LevelsView {
    pub fn level(&self) -> u8 {
        self.now.unwrap_or(0)
    }

    /// The most reservists the level in force keeps; `None` in the first week of a mobilization.
    pub fn keeps(&self) -> Option<i64> {
        if self.mobilized && self.now.is_none() {
            return None;
        }
        self.steps.get(usize::from(self.level())).map(|s| s.men)
    }
}

/// The levels for country `ci`; `None` with the switch off. `per_man`: a year of a reservist.
fn levels_view(
    world: &GameWorld,
    military: &Military,
    peace: &PeaceRules,
    cat: &Catalogue,
    ci: usize,
    per_man: Option<f64>,
    room: Option<&CallUpRoom>,
) -> Option<LevelsView> {
    let rule = peace.mobilization.as_ref()?;
    let c = world.war.countries.get(ci)?;
    let me = ci as u16;
    let called = bf_sim::war::levels::called_men(military, c);
    let most = room.map_or(u64::MAX, |r| called.saturating_add(r.left()));
    // The power reads neither the wars nor the relations, which only the choice of a level does.
    let setup = bf_sim::war::levels::LevelSetup {
        rule,
        mil: military,
        peace,
        cat,
        infantry: military.unit("infantry"),
        colonial: None,
        relations: None,
        communities: None,
    };
    let power = |l| bf_sim::war::levels::power_at(&setup, world, ci, l).to_f64_lossy();
    let service = power(0);
    let steps: Vec<LevelStep> = (0..=rule.top())
        .map(|l| {
            let goal = rule.target(l, called, c.reserve);
            let men = goal.min(most) as i64;
            let returns = l < rule.top() && called > goal + goal / 10;
            LevelStep {
                men,
                cost_year: per_man.map(|x| x * men as f64),
                war_cap: rule.war_cap(l),
                returns,
                slack: l < rule.top() && called > goal && !returns,
                power: (service > 0.0).then(|| power(l) / service * 100.0),
            }
        })
        .collect();
    let now = world.mobilization.of(me);
    // In the first week of a mobilization the level is still to come, and nobody goes home.
    let known = now.is_some() || !c.mobilized;
    let step = steps.get(usize::from(now.unwrap_or(0)));
    let returning = known && step.is_some_and(|s| s.returns);
    let mut wars = world
        .war
        .conflicts
        .wars
        .iter()
        .filter(|w| w.side_a.contains(&me) || w.side_b.contains(&me))
        .peekable();
    let at_war = wars.peek().is_some();
    let colonial = &world.war.colonial;
    let metropole = |war| {
        let mut all = colonial.iter();
        all.any(|k| k.war == war && k.owner == me && !k.peace)
    };
    Some(LevelsView {
        now,
        mobilized: c.mobilized,
        called: called as i64,
        home: c.reserve as i64,
        at_war,
        colonial: at_war && wars.all(|w| metropole(w.id)),
        suspends_from: rule.suspends_from,
        capped: rule.target(rule.top(), called, c.reserve) > most,
        returning,
        back_in: peace.demob.as_ref().map(|d| d.months),
        steps,
    })
}

/// A year of a reservist called up: a man of equipped infantry, on the pay of the conscripts'
/// rule when it is on (OB1b).
fn reservist_year(
    orders: Option<&crate::orders_view::OrdersView>,
    pay: Option<&ConscriptReading>,
) -> Option<f64> {
    let types = &orders?.orderable;
    let o = types
        .iter()
        .find(|o| o.unit == "infantry" && !o.no_maker && o.men > 0)?;
    let pay = pay.map_or(1.0, |p| f64::from(p.pay_mille + p.family_mille) / 1000.0);
    Some((o.upkeep_year + o.pay_year * pay) / f64::from(o.men))
}

/// MU1 on screen (`bf_sim::war::ammunition_reading`): the front's ammunition in the coming week.
#[derive(Clone, Debug, PartialEq)]
pub struct AmmunitionLine {
    /// What the market delivers of the front's order, 0–1, and what the front gets with the
    /// depot's.
    pub delivered: f64,
    pub share: f64,
    /// The weeks of combat in the depot, were the front to live on it alone.
    pub weeks_alone: f64,
    /// The weeks it makes up what the market leaves missing; `None` when nothing is missing.
    pub weeks_left: Option<f64>,
    pub rationed: bool,
}

impl AmmunitionLine {
    pub(crate) fn of(r: &bf_sim::war::AmmunitionReading) -> Self {
        AmmunitionLine {
            delivered: f(r.delivered / r.asked).clamp(0.0, 1.0),
            share: f(r.share()),
            weeks_alone: f(r.weeks_alone()),
            weeks_left: r.weeks_left().map(f),
            rationed: r.rationed(),
        }
    }
}

/// The week of `date` when the forces of `ci` are read every week and not every month: the pay,
/// the ceiling and the ammunition of OB1b, CV1 and MU1 move week by week in a mobilization and at
/// war. A week starts on Tuesday, with Monday's tick done.
pub fn week_read(world: &GameWorld, peace: &PeaceRules, ci: usize, date: Date) -> Option<i64> {
    let ruled = peace.conscript_pay.is_some()
        || peace.essential_men
        || peace.depot_ammunition
        || peace.mobilization.is_some();
    let moving = || {
        let mobilized = world.war.countries.get(ci).is_some_and(|c| c.mobilized);
        mobilized || bf_sim::war::budget::at_war(world, ci)
    };
    // Day 0, 1/1/1970, was a Thursday.
    (ruled && moving()).then(|| (date.to_days() + 2).div_euclid(7))
}

/// Where the men in uniform came from (`GameWorld::called`), in men, not people. The three parts
/// add up to every soldier of the country.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameFrom {
    /// The metropole's by the trade they left (`econ::prof`), largest first, and the share of the
    /// trade they are: of those still in it there and those in uniform.
    pub trades: Vec<(usize, i64, f64)>,
    /// The metropole's without a recorded trade: the soldiers of the start and of an old save.
    pub unrecorded: i64,
    /// All those of the colonies.
    pub colonies: i64,
    /// Those of the colonies by the trade they left there, as `trades`, and without a recorded one.
    pub colony_trades: Vec<(usize, i64, f64)>,
    pub colony_unrecorded: i64,
    /// The last monthly settlement in these numbers ([`last_settlement`]).
    pub settled: Option<Date>,
}

impl CameFrom {
    /// Whether the colonies' trades say something: at least 1 % of the men there have one. The
    /// colonial troops of the start have none, and only new ones ordered bring them; the monthly
    /// shuffle of the garrisons between states records a man or two.
    pub fn colonies_by_trade(&self) -> bool {
        let recorded: i64 = self.colony_trades.iter().map(|t| t.1).sum();
        recorded > 0 && recorded * 100 >= self.colonies
    }
}

/// The last 1st of a month `clock` has run, when `econ::monthly` settles who took and who left the
/// uniform; `None` before the first of the campaign. The clock's date is the next day to run, so a
/// reading made on the 1st still shows the settlement of the month before.
pub fn last_settlement(clock: Clock) -> Option<Date> {
    let last = Date::from_days(clock.date.to_days() - 1);
    let days_ago = u64::from(last.day - 1);
    (clock.tick > days_ago).then(|| Date::new(last.year, last.month, 1))
}

/// The same of one state, a colony or not (its people by trade and those of the record): there
/// `unrecorded` is all the rest and `colonies` is 0.
pub fn state_came_from(people: [i64; prof::P], called: [i64; prof::P]) -> CameFrom {
    came_from(std::iter::once((false, people, called)))
}

/// `regions`: whether it is a colony, its people by trade and those of the record.
fn came_from(regions: impl Iterator<Item = (bool, [i64; prof::P], [i64; prof::P])>) -> CameFrom {
    let men = |people: f64| (people * f(WORKER_SHARE)).round() as i64;
    let (mut unrecorded, mut colonies) = ([0.0; 2], 0.0);
    // By trade, of the metropole and of the colonies: in uniform and still in the trade.
    let mut sides = [([0.0; prof::P], [0.0; prof::P]); 2];
    for (colony, people, called) in regions {
        let uniform = people[prof::SOLDIER].max(0) as f64;
        let (by, stayed) = &mut sides[usize::from(colony)];
        let all = called.iter().sum::<i64>() as f64;
        // The dead of the month leave the record only at the next draft (`econ::called::draft`).
        let alive = if all > uniform { uniform / all } else { 1.0 };
        for (b, n) in by.iter_mut().zip(called) {
            *b += n as f64 * alive;
        }
        for (s, n) in stayed.iter_mut().zip(people) {
            *s += n.max(0) as f64;
        }
        if colony {
            colonies += uniform;
        }
        unrecorded[usize::from(colony)] += (uniform - all).max(0.0);
    }
    let [trades, colony_trades] = sides.map(|(by, stayed)| {
        let mut trades: Vec<(usize, i64, f64)> = by
            .iter()
            .enumerate()
            .map(|(i, &n)| (i, men(n), n / (n + stayed[i]).max(1.0)))
            .filter(|&(_, n, _)| n > 0)
            .collect();
        trades.sort_by_key(|&(i, n, _)| (std::cmp::Reverse(n), i));
        trades
    });
    CameFrom {
        trades,
        colony_trades,
        unrecorded: men(unrecorded[0]),
        colony_unrecorded: men(unrecorded[1]),
        colonies: men(colonies),
        settled: None,
    }
}

/// D2 on screen (`bf_sim::war::depot_reading`): a good in the depot and the ceiling its purchases
/// stop at.
#[derive(Clone, Debug, PartialEq)]
pub struct DepotRow {
    pub good: u16,
    /// Real dollars at this week's prices; for the ammunition, weeks of combat.
    pub held: f64,
    /// As `held`; 0 for a good no standing formation uses.
    pub top: f64,
    /// The row counts weeks of combat.
    pub weeks: bool,
    /// What it gains or loses in the coming week, as `held`.
    pub week: f64,
}

impl DepotRow {
    /// The depot is as full as it gets: the purchases stop at the ceiling and the wear comes after
    /// them, so a full depot rests a little under it.
    pub fn full(&self) -> bool {
        self.top > 0.0 && (self.top * 0.99..=self.top).contains(&self.held)
    }

    /// Weeks to the ceiling at the pace of the coming one; `None` when it does not get closer.
    pub fn to_top(&self) -> Option<f64> {
        (self.week > 0.0 && self.held < self.top && !self.full())
            .then(|| ((self.top - self.held) / self.week).ceil())
    }
}

/// The rows of [`ForcesView::depot_cap`].
fn depot_rows(
    world: &GameWorld,
    military: &Military,
    peace: &PeaceRules,
    ci: usize,
    price: &[Fixed],
) -> Option<Vec<DepotRow>> {
    let mut rows: Vec<DepotRow> = bf_sim::war::depot_reading(world, military, peace, ci)?
        .into_iter()
        .map(|l| {
            let p = f(price[usize::from(l.good)]);
            // The ammunition in weeks, unless no formation fires any: then by its value.
            match l.weeks.filter(|_| l.top.is_positive()) {
                Some(w) => DepotRow {
                    good: l.good,
                    held: f(l.held) / f(l.top) * f64::from(w),
                    top: f64::from(w),
                    weeks: true,
                    week: f(l.week) / f(l.top) * f64::from(w),
                },
                None => DepotRow {
                    good: l.good,
                    held: f(l.held) * p,
                    top: f(l.top) * p,
                    weeks: false,
                    week: f(l.week) * p,
                },
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        a.weeks
            .cmp(&b.weeks)
            .then(b.top.total_cmp(&a.top))
            .then(a.good.cmp(&b.good))
    });
    Some(rows)
}

/// OB1 A on screen (`bf_sim::war::budget_reading`): the land army in peace now, the men the
/// budget pays, the share of GDP it gives them, a man's cost a year and the most a January cuts.
#[derive(Clone, Debug, PartialEq)]
pub struct BudgetLine {
    pub here: i64,
    pub afford: i64,
    /// `budget.land_mille`, per mille of GDP.
    pub mille: u32,
    pub per_man_year: f64,
    pub step: i64,
}

impl BudgetLine {
    /// The size the budget lets next January keep (`war::system::budget_target`): what it pays,
    /// but a cut no deeper than the step.
    pub fn floor(&self) -> i64 {
        self.afford.max(self.here - self.step)
    }
}

/// OB1 A for country `ci`; `None` off.
pub fn budget_line(
    world: &GameWorld,
    military: &Military,
    peace: &PeaceRules,
    politics: Option<&bf_sim::politics::Politics>,
    ci: usize,
    date: Date,
) -> Option<BudgetLine> {
    let cap = peace.budget.as_ref()?;
    let r = bf_sim::war::budget_reading(world, military, peace, politics, ci, date)?;
    Some(BudgetLine {
        here: r.land_men,
        afford: r.afford,
        mille: cap.land_mille,
        per_man_year: f(r.per_man) * 52.0,
        step: r.step,
    })
}

/// The nuclear programme as the forces tab shows it (`war::programme`).
#[derive(Clone, Debug, PartialEq)]
pub struct ProgrammeView {
    /// Share of GDP a year, per mille; 0 without a programme. And the most it may be.
    pub share: u16,
    pub max_share: u16,
    /// What it costs a year at this share, and what it delivered so far, real dollars.
    pub money_year: f64,
    pub spent: f64,
    /// Each technology of the chain: its key, stage and progress (0–1).
    pub steps: Vec<(String, bf_sim::research::Stage, f64)>,
    /// Months to finish the step under way at the month's credit; `None` without credit yet or
    /// with the chain done.
    pub months_left: Option<f64>,
    /// Warheads in the forces, and ordered not yet delivered.
    pub warheads: f64,
    pub ordered: f64,
    /// The weapon core plants by method (high enrichment, production reactor): levels and the
    /// cores they make a year at this week's pace.
    pub core_plants: Vec<CorePlant>,
    /// The warhead's core (its main equipment): the price and the share the market delivered.
    pub fissile_price: f64,
    pub fissile_delivered: f64,
    /// Where the plants' uranium ore comes from; `None` when no method of the plant takes ore.
    pub ore: Option<OreView>,
    /// The assembly of the warhead (rule `assembly`); `None` when the rule has no assembly plant.
    pub assembly: Option<AssemblyView>,
    /// What holds the warheads back this week (`war::programme::limit`); `None` without a
    /// programme or without the core and assembly goods in the catalogue.
    pub limit: Option<bf_sim::war::programme::ProgrammeLimit>,
    /// The open warhead order: warheads still to make, and the cores and assemblies it holds.
    /// It stays in the queue, stopped, when the programme ends; `None` without one.
    pub order: Option<WarheadOrder>,
    /// N3: the country tested a weapon; or asked for a test, to go through next week.
    pub tested: bool,
    pub test_asked: bool,
    /// FN5: the switch `warhead_cap` is on (the cap is read), and the cap the player set.
    pub cap_rule: bool,
    pub cap: Option<u32>,
}

/// The weapon core plants of one method.
#[derive(Clone, Debug, PartialEq)]
pub struct CorePlant {
    /// Method key (`method-<key>`).
    pub method: String,
    pub levels: i64,
    pub cores_year: f64,
}

/// The open warhead order (`ForceOrder` of the warhead): what is left to make and what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct WarheadOrder {
    pub to_make: f64,
    pub cores: f64,
    pub assemblies: f64,
}

/// The assembly of the warhead: the assembly plants by method, the assemblies on the market
/// (price and the share delivered), and the cores already bought for the warhead order that
/// wait for their assembly.
#[derive(Clone, Debug, PartialEq)]
pub struct AssemblyView {
    pub plants: Vec<CorePlant>,
    pub price: f64,
    pub delivered: f64,
    pub cores_waiting: f64,
}

/// The uranium ore of the programme: what the country mines, what its core plants take, the
/// market's stock (`econ::stock`, with `market_stock`), its price and the share delivered.
#[derive(Clone, Debug, PartialEq)]
pub struct OreView {
    pub mined_year: f64,
    pub used_year: f64,
    pub stock: f64,
    pub price: f64,
    pub delivered: f64,
}

/// The programme of country `ci`, with its rule and the tree.
pub fn programme_view(
    world: &GameWorld,
    cat: &Catalogue,
    military: &Military,
    setup: &bf_sim::war::programme::ProgrammeSetup,
    tree: &bf_sim::research::TechTree,
    ci: usize,
) -> Option<ProgrammeView> {
    use bf_sim::research::Stage;
    let rule = &setup.rule;
    let m = world.econ.markets.get(ci)?;
    let p = world.war.nuclear.of(ci as u16);
    let share = p.map_or(0, |p| p.share.min(rule.max_share as u16));
    let stage = |t: usize| world.research.stage.get(ci).and_then(|s| s.get(t)).copied();
    let progress = |t: usize| {
        world
            .research
            .progress
            .get(ci)
            .and_then(|s| s.get(t))
            .map_or(0.0, |x| f(*x))
    };
    let steps: Vec<(String, Stage, f64)> = setup
        .chain
        .iter()
        .filter_map(|&t| Some((tree.techs[t].key.clone(), stage(t)?, progress(t))))
        .collect();
    // The step under way: the first still to understand or to prototype.
    let months_left = p.and_then(|p| {
        let credit = f(p.month);
        let &t = setup
            .chain
            .iter()
            .find(|&&t| matches!(stage(t), Some(Stage::Unknown | Stage::Science)))?;
        let base = if stage(t) == Some(Stage::Unknown) {
            1.0
        } else {
            0.5
        };
        let cost = f64::from(tree.techs[t].cost) * f64::from(rule.dollars_per_cost) * base;
        (credit > 0.0).then(|| (1.0 - progress(t)).max(0.0) * cost / credit)
    });
    let warhead = military.unit(&rule.warhead);
    let c = world.war.countries.get(ci)?;
    let warheads = c
        .formations
        .iter()
        .filter(|x| Some(x.unit) == warhead)
        .map(|x| f(x.elements))
        .sum();
    let ordered = c
        .queue
        .iter()
        .filter(|o| o.unit == rule.warhead)
        .map(|o| f(o.ordered - o.delivered))
        .sum();
    // The core plants by method, and the ore: what the country's plants make of each good and
    // take of it a year, at this week's pace.
    let plant = cat.building(&rule.plant);
    let ore = plant.and_then(|k| {
        cat.buildings[k]
            .methods
            .iter()
            .flat_map(|m| m.inputs.iter().map(|(g, _)| usize::from(*g)))
            .find(|&g| cat.goods.get(g).is_some_and(|d| d.key == "uranium_ore"))
    });
    let assembly = rule.assembly.as_deref().and_then(|k| cat.building(k));
    let mut core_plants: Vec<CorePlant> = Vec::new();
    let mut assembly_plants: Vec<CorePlant> = Vec::new();
    let (mut mined, mut used) = (0.0, 0.0);
    for r in world
        .econ
        .regions
        .iter()
        .filter(|r| usize::from(r.market) == ci)
    {
        for x in &r.plants {
            let Some(b) = cat.buildings.get(usize::from(x.kind)) else {
                continue;
            };
            let Some(method) = b.methods.get(usize::from(x.method)) else {
                continue;
            };
            let tfp = bf_sim::econ::plant_tfp(r, m, b);
            let scale =
                f(Fixed::from_int(x.levels) * x.staffing * tfp * x.utilization * x.input_ratio)
                    * 52.0;
            if let Some(g) = ore {
                mined += method
                    .outputs
                    .iter()
                    .filter(|(o, _)| usize::from(*o) == g)
                    .map(|(_, q)| f(*q) * scale)
                    .sum::<f64>();
            }
            let into = if Some(usize::from(x.kind)) == plant {
                &mut core_plants
            } else if Some(usize::from(x.kind)) == assembly {
                &mut assembly_plants
            } else {
                continue;
            };
            let made: f64 = method.outputs.iter().map(|(_, q)| f(*q) * scale).sum();
            match into.iter_mut().find(|c| c.method == method.key) {
                Some(c) => {
                    c.levels += x.levels;
                    c.cores_year += made;
                }
                None => into.push(CorePlant {
                    method: method.key.clone(),
                    levels: x.levels,
                    cores_year: made,
                }),
            }
            if Some(usize::from(x.kind)) != plant {
                continue;
            }
            if let Some(g) = ore {
                used += method
                    .inputs
                    .iter()
                    .filter(|(i, _)| usize::from(*i) == g)
                    .map(|(_, q)| f(*q) * scale)
                    .sum::<f64>();
            }
        }
    }
    let ore = ore.map(|g| OreView {
        mined_year: mined,
        used_year: used,
        stock: f(world.stocks.of(ci, g)),
        price: f(m.price[g]),
        delivered: f(m.buy_ratio[g]),
    });
    // The core: the core plant's output (the warhead takes as many assemblies as cores).
    let fissile = plant.and_then(|k| {
        cat.buildings[k]
            .methods
            .first()
            .and_then(|m| m.outputs.first())
            .map(|(g, _)| usize::from(*g))
    });
    // The assembly (the assembly plant's first output) and the cores bought for the warhead
    // order that have no assembly yet.
    let assembly = assembly.map(|k| {
        let good = cat.buildings[k]
            .methods
            .first()
            .and_then(|m| m.outputs.first())
            .map(|(g, _)| usize::from(*g));
        // Per order, in the order's generation: the cores bought beyond what the assemblies
        // bought so far can take (a thermonuclear warhead takes 0.73 of a core and one assembly).
        let waiting: f64 = match (warhead, fissile, good) {
            (Some(ty), Some(core), Some(asm)) => c
                .queue
                .iter()
                .filter(|o| o.unit == rule.warhead)
                .map(|o| {
                    let spec = military.spec(ty, usize::from(o.generation.unwrap_or(0)));
                    let per = |g: usize| {
                        spec.equipment
                            .iter()
                            .find(|(e, _)| usize::from(*e) == g)
                            .map_or(0.0, |(_, q)| f(*q))
                    };
                    let had = |g: usize| -> f64 {
                        o.built
                            .iter()
                            .filter(|(b, _)| usize::from(*b) == g)
                            .map(|(_, q)| f(*q))
                            .sum()
                    };
                    let (core_per, asm_per) = (per(core), per(asm));
                    if asm_per <= 0.0 {
                        return 0.0;
                    }
                    (had(core) - had(asm) / asm_per * core_per).max(0.0)
                })
                .sum(),
            _ => 0.0,
        };
        AssemblyView {
            plants: assembly_plants,
            price: good.map_or(0.0, |g| f(m.price[g])),
            delivered: good.map_or(0.0, |g| f(m.buy_ratio[g])),
            cores_waiting: waiting,
        }
    });
    let assembly_good = rule
        .assembly
        .as_deref()
        .and_then(|k| cat.building(k))
        .and_then(|k| cat.buildings[k].methods.first())
        .and_then(|m| m.outputs.first())
        .map(|(g, _)| *g);
    let limit = match (fissile, assembly_good) {
        (Some(core), Some(asm)) if share > 0 => {
            Some(bf_sim::war::programme::limit(world, ci, core as u16, asm))
        }
        _ => None,
    };
    let orders: Vec<_> = c.queue.iter().filter(|o| o.unit == rule.warhead).collect();
    let held = |g: Option<usize>| -> f64 {
        g.map_or(0.0, |g| {
            orders
                .iter()
                .flat_map(|o| o.built.iter())
                .filter(|(b, _)| usize::from(*b) == g)
                .map(|(_, q)| f(*q))
                .sum()
        })
    };
    let order = (!orders.is_empty()).then(|| WarheadOrder {
        to_make: ordered,
        cores: held(fissile),
        assemblies: held(assembly_good.map(usize::from)),
    });
    Some(ProgrammeView {
        share,
        max_share: rule.max_share as u16,
        money_year: f(m.gdp_last_year) * f64::from(share) / 1000.0,
        spent: p.map_or(0.0, |p| f(p.spent)),
        steps,
        months_left,
        warheads,
        ordered,
        core_plants,
        ore,
        assembly,
        limit,
        order,
        fissile_price: fissile.map_or(0.0, |g| f(m.price[g])),
        fissile_delivered: fissile.map_or(0.0, |g| f(m.buy_ratio[g])),
        tested: world.war.nuclear.tested(ci as u16),
        test_asked: world.war.nuclear.test_requests.contains(&(ci as u16)),
        cap_rule: false,
        cap: world
            .warhead_caps
            .binary_search_by_key(&(ci as u16), |(c, _)| *c)
            .ok()
            .map(|i| world.warhead_caps[i].1),
    })
}

/// What [`stock`] reads: the queue's length, the formations' number and their elements.
pub type Stock = (usize, usize, Fixed);

/// The composition of the land forces (`war::composition`): what the army has on wheels and on
/// tracks, the target, and the infantry in conversion.
#[derive(Clone, Debug, PartialEq)]
pub struct CompositionView {
    /// Shares of the land men at home on wheels and on tracks, 0–1, each formation counted by
    /// the vehicles it holds.
    pub wheels: f64,
    pub tracks: f64,
    /// The government's target, per mille, when fixed.
    pub fixed: Option<[u16; 2]>,
    /// The target that applies (the government's or the rule's), per mille; `None` without the
    /// rule or before the country makes the infantry's first generation.
    pub target: Option<(u32, u32)>,
    /// The rule's target, per mille, whether or not the government fixed its own.
    pub rule_target: Option<(u32, u32)>,
    pub converting: Vec<Converting>,
    /// A type the country equips moves on wheels, and one on tracks: without one, that part
    /// of the target stays unconverted.
    pub wheels_type: bool,
    pub tracks_type: bool,
}

/// A conversion under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Converting {
    pub unit: String,
    /// Elements ordered and delivered.
    pub ordered: f64,
    pub delivered: f64,
    /// Weeks in a row it got nothing, and the likeliest reason, read from the forces as they
    /// stand (the simulation keeps only the count).
    pub stalled: u32,
    pub why: Option<Stall>,
}

/// Why a conversion gets nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stall {
    /// The country cannot yet equip the new type.
    NoMaker,
    /// Nothing left of the military budget after the forces' needs and the orders.
    NoRoom,
    /// No infantry left to convert.
    NoInfantry,
    /// The room left does not pay the vehicles at this week's prices.
    Prices,
}

/// The queue and the formations of `c`, to know when the forces changed.
pub fn stock(c: &CountryWar) -> Stock {
    (
        c.queue.len(),
        c.formations.len(),
        c.formations.iter().map(|f| f.elements).sum(),
    )
}

/// One formation of the player's forces.
#[derive(Clone, Debug, PartialEq)]
pub struct FormationRef {
    /// Index in `CountryWar::formations`: what `DisbandForces` names.
    pub index: u32,
    /// The row of [`ForcesView::rows`] it is counted in.
    pub row: usize,
    pub elements: Fixed,
    /// Men in one element.
    pub men_each: u32,
    /// Raised by an order: its men join the reserve when disbanded. The others are of the peace
    /// army, which the January rule brings back to its size in peace.
    pub raised: bool,
    pub called_up: bool,
}

/// What disbanding some elements of a row does, before the click.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Disband {
    /// `(formation, elements)` to send as `DisbandForces`, the highest index first, so a
    /// formation left empty and taken off the list does not move the ones still to come.
    pub commands: Vec<(u32, u32)>,
    pub domain: Option<Domain>,
    /// Elements that leave.
    pub elements: f64,
    /// Equipment to the depot by good: `(good, quantity, value)`, the dearest first.
    pub goods: Vec<(u16, f64, f64)>,
    /// Value of all of it, at this week's prices.
    pub value: f64,
    /// Men of raised formations, who join the reserve.
    pub to_reserve: i64,
    /// Men of the peace army, who go home until January brings the army back to its size.
    pub home: i64,
}

impl ForcesView {
    /// The most elements of row `row` a disband can take (called-up reservists go home by
    /// demobilization, not here).
    pub fn disbandable(&self, row: usize) -> u32 {
        let total: Fixed = self
            .formations
            .iter()
            .filter(|f| f.row == row && !f.called_up)
            .map(|f| f.elements.max(Fixed::ZERO))
            .sum();
        total.to_f64_lossy().ceil() as u32
    }

    /// Disbanding `count` elements of row `row`: raised formations first (their men keep their
    /// training in the reserve, and the peace army would come back in January), the largest
    /// first, so the count is met in whole elements and a sliver left by modernization does not
    /// take an element's place. `None` when nothing would leave.
    pub fn disband(&self, row: usize, count: u32) -> Option<Disband> {
        let mut of: Vec<&FormationRef> = self
            .formations
            .iter()
            .filter(|f| f.row == row && !f.called_up && f.elements.is_positive())
            .collect();
        of.sort_by_key(|f| std::cmp::Reverse((f.raised, f.elements, f.index)));
        let mut left = Fixed::from_int(i64::from(count));
        let mut d = Disband::default();
        let mut goods: Vec<(u16, Fixed)> = Vec::new();
        for f in of {
            if !left.is_positive() {
                break;
            }
            // `DisbandForces` takes whole elements, as many as the formation holds at most.
            let n = left.min(f.elements).to_f64_lossy().ceil().max(1.0) as u32;
            let taken = f.elements.min(Fixed::from_int(i64::from(n)));
            left -= taken;
            let taken = taken.to_f64_lossy();
            d.elements += taken;
            let men = (taken * f64::from(f.men_each)).round() as i64;
            if self.rows.get(row).map(|r| r.domain) == Some(Domain::Land) {
                if f.raised {
                    d.to_reserve += men;
                } else {
                    d.home += men;
                }
            }
            for (g, q) in bf_sim::war::disband_preview(&self.war, f.index as usize, n) {
                match goods.iter_mut().find(|(k, _)| *k == g) {
                    Some(e) => e.1 += q,
                    None => goods.push((g, q)),
                }
            }
            d.commands.push((f.index, n));
        }
        if d.commands.is_empty() {
            return None;
        }
        d.commands.sort_by_key(|(i, _)| std::cmp::Reverse(*i));
        d.domain = self.rows.get(row).map(|r| r.domain);
        d.goods = goods
            .into_iter()
            .map(|(g, q)| {
                let q = f(q);
                (
                    g,
                    q,
                    q * self.prices.get(g as usize).copied().unwrap_or(0.0),
                )
            })
            .collect();
        d.goods
            .sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        d.value = d.goods.iter().map(|g| g.2).sum();
        Some(d)
    }
}

fn f(x: Fixed) -> f64 {
    x.to_f64_lossy()
}

/// The player's forces; `None` without a player or without forces.
#[allow(clippy::too_many_arguments)]
pub fn read(
    world: &GameWorld,
    tag: &str,
    date: Date,
    cat: &Catalogue,
    military: &Military,
    peace: &PeaceRules,
    politics: Option<&bf_sim::politics::Politics>,
    wage_floor: bool,
) -> Option<ForcesView> {
    let ci = world.countries.iter().position(|(_, c)| c.tag == tag)?;
    let c = world.war.countries.get(ci)?;
    let m = world.econ.markets.get(ci)?;
    let mut rows: Vec<ForceRow> = Vec::new();
    for form in &c.formations {
        let ty = &military.types[form.unit as usize];
        let spec = military.spec(form.unit, form.generation as usize);
        let need: Vec<(u16, Fixed)> = spec
            .equipment
            .iter()
            .map(|(g, q)| (*g, *q * form.elements))
            .collect();
        let need_value = f(military.value_lots(&need));
        let held_value = f(military.value_lots(&form.equipment));
        let n = men(military, form);
        let row = rows.iter_mut().find(|r| {
            r.unit == ty.key && r.called_up == form.called_up && r.generation == form.generation + 1
        });
        let equipment = if need_value > 0.0 {
            held_value / need_value
        } else {
            1.0
        };
        match row {
            Some(r) => {
                let total = (r.men + n).max(1) as f64;
                r.equipment = (r.equipment * r.men as f64 + equipment * n as f64) / total;
                r.training = (r.training * r.men as f64 + f(form.training) * n as f64) / total;
                r.elements += f(form.elements);
                r.men += n;
            }
            None => rows.push(ForceRow {
                unit: ty.key.clone(),
                domain: ty.domain,
                generation: form.generation + 1,
                elements: f(form.elements),
                men: n,
                equipment,
                training: f(form.training),
                called_up: form.called_up,
                standard: peace
                    .standard
                    .as_deref()
                    .filter(|_| ty.domain == Domain::Land)
                    .map(|st| f(st.of(world, ci, form.unit, form.generation)))
                    .filter(|x| *x < 1.0),
            }),
        }
    }
    rows.sort_by(|a, b| {
        (a.domain, a.called_up, &a.unit, a.generation).cmp(&(
            b.domain,
            b.called_up,
            &b.unit,
            b.generation,
        ))
    });
    let formations = c
        .formations
        .iter()
        .enumerate()
        .filter_map(|(i, form)| {
            let ty = &military.types[form.unit as usize];
            let row = rows.iter().position(|r| {
                r.unit == ty.key
                    && r.called_up == form.called_up
                    && r.generation == form.generation + 1
            })?;
            Some(FormationRef {
                index: i as u32,
                row,
                elements: form.elements,
                men_each: military.spec(form.unit, form.generation as usize).men,
                raised: form.raised,
                called_up: form.called_up,
            })
        })
        .collect();
    let weekly_goods = c
        .orders
        .iter()
        .map(|(g, q)| f(*q * m.price[*g as usize]))
        .sum();
    let depot = c
        .depot
        .iter()
        .map(|(g, q)| f(*q * m.price[*g as usize]))
        .sum();
    let orders = crate::orders_view::read(world, date, ci, cat, military, peace, wage_floor);
    let composition = peace.composition.as_ref().map(|rule| {
        let list: Vec<_> = world.war.composition.of(ci as u16).cloned().collect();
        // What the army moves on: the formations by the equipment they hold.
        let vehicles = bf_sim::war::composition::vehicle_goods(rule, cat);
        let (w, t, all) = bf_sim::war::composition::equipped(military, &vehicles, c);
        let share = |x: Fixed| {
            if all.is_positive() {
                f(x) / f(all)
            } else {
                0.0
            }
        };
        let fixed = world.war.composition.fixed_of(ci as u16);
        let newest = military
            .unit(&rule.from_unit)
            .and_then(|ty| bf_sim::war::system::newest_generation(military, world, ci, ty));
        let newest_of = |ty: u16| bf_sim::war::system::newest_generation(military, world, ci, ty);
        let has = |class| {
            bf_sim::war::composition::class_unit(military, rule, class, &newest_of).is_some()
        };
        CompositionView {
            wheels_type: has(bf_sim::war::Mobility::Wheeled),
            tracks_type: has(bf_sim::war::Mobility::Tracked),
            wheels: share(w),
            tracks: share(t),
            fixed,
            target: bf_sim::war::composition::target(rule, fixed, newest),
            rule_target: bf_sim::war::composition::target(rule, None, newest),
            converting: list
                .iter()
                .map(|x| {
                    let source: Fixed = military.unit(&x.from).map_or(Fixed::ZERO, |ty| {
                        c.formations
                            .iter()
                            .filter(|g| g.unit == ty)
                            .map(|g| g.elements)
                            .sum()
                    });
                    let why = (x.stalled > 0).then(|| {
                        if x.generation.is_none() {
                            Stall::NoMaker
                        } else if !source.is_positive() {
                            Stall::NoInfantry
                        } else if orders.as_ref().is_none_or(|o| o.spare_week <= 0.0) {
                            Stall::NoRoom
                        } else {
                            Stall::Prices
                        }
                    });
                    Converting {
                        unit: x.unit.clone(),
                        ordered: f(x.ordered),
                        delivered: f(x.delivered),
                        stalled: x.stalled,
                        why,
                    }
                })
                .collect(),
        }
    });
    let pay = conscript_reading(world, military, peace, politics, ci, date);
    let per_man = reservist_year(orders.as_ref(), pay.as_ref());
    let room = bf_sim::war::call_up_reading(world, military, peace, ci);
    Some(ForcesView {
        month: (date.year, date.month),
        levels: levels_view(world, military, peace, cat, ci, per_man, room.as_ref()),
        composition,
        orders,
        stock: stock(c),
        formations,
        war: c.clone(),
        prices: m.price.iter().map(|p| f(*p)).collect(),
        men: rows.iter().map(|r| r.men).sum(),
        men_by: men_by(military, &c.formations),
        called_up: rows.iter().filter(|r| r.called_up).map(|r| r.men).sum(),
        reserve: c.reserve as i64,
        mobilized: c.mobilized,
        at_war: bf_sim::war::budget::at_war(world, ci),
        weekly_goods,
        peace_share: f(c.peace_share),
        depot,
        army: None,
        standard: peace.standard.as_deref().and_then(|st| {
            let share = f(st.share.get(ci).copied().unwrap_or(Fixed::ONE));
            (share < 1.0).then(|| StandardLine {
                share,
                doctrine: st.doctrine,
                doctrine_key: None,
                // A type on its 1925 generation keeps the share only without the doctrine.
                modern: !rows.iter().any(|r| r.standard.is_some()),
            })
        }),
        rows,
        programme: None,
        umbrella: None,
        service: service_view(world, cat, military, peace, politics, ci, wage_floor, date),
        by_class: by_class_line(world, military, peace, politics, ci, date).map(|mut b| {
            // OB1 A caps what the class gives (`budget_target` after `by_class`).
            if let Some(cap) = budget_line(world, military, peace, politics, ci, date) {
                b.cap_by(&cap);
            }
            b
        }),
        by_law: by_law(world, military, peace, politics, ci),
        refill: peace.by_class.as_ref().is_some_and(|b| b.refill),
        budget: budget_line(world, military, peace, politics, ci, date),
        kit: bf_sim::war::kit_reading(world, military, peace, ci)
            .map(|(k, r)| ((k != u64::MAX).then_some(k), r)),
        kit_short: bf_sim::war::system::kit_short(world, military, peace, ci),
        depot_cap: depot_rows(world, military, peace, ci, &m.price),
        depot_unspent: bf_sim::war::depot_unspent(world, military, peace, cat, ci)
            .filter(|u| u.left.is_positive())
            .map(|u| (f(u.left), f(u.unspent))),
        pay,
        room,
        ammunition: bf_sim::war::ammunition_reading(world, military, peace, ci)
            .map(|r| AmmunitionLine::of(&r)),
        week: week_read(world, peace, ci, date),
        came_from: peace.call_up_from_all.then(|| {
            let regions = world.econ.regions.iter().enumerate();
            came_from(
                regions
                    .filter(|(_, r)| r.market as usize == ci)
                    .map(|(i, r)| {
                        (
                            r.colony,
                            std::array::from_fn(|k| r.pops[k].size),
                            world.called.of(i),
                        )
                    }),
            )
        }),
    })
}

/// The length of service and the reserve by cohort (`war::reserve`, switch `reserve_cohorts`):
/// what the Forces tab shows and the Agendas' decision to lengthen or shorten the service reads.
#[derive(Clone, Debug, PartialEq)]
pub struct ServiceView {
    /// The length of service by law, and the one in effect now, months; 0, no conscription.
    pub law_months: u16,
    pub serving_months: u16,
    /// The bounds of the decision.
    pub min_months: u16,
    pub max_months: u16,
    /// Years a cohort stays in the reserve.
    pub reserve_years: u32,
    /// The land men of the army in peace: the metropole's, colonial forces, those raised by
    /// order and reservists called up apart.
    pub peace_men: i64,
    /// A year of a land man in service: pay, upkeep and wear of his formation's equipment, real
    /// dollars, weighted by the land formations held.
    pub cost_per_man: f64,
    /// (year it left service, men, training 0–1), youngest first.
    pub cohorts: Vec<(i32, u64, f64)>,
    /// The reserve at home, and what the country could put under arms: land men in service and
    /// called up, and the reserve.
    pub reserve: u64,
    pub mobilizable: i64,
    /// 1a (`peace_army_by_class`); `None` off.
    pub by_class: Option<ServiceByClass>,
}

/// 1a: what each choice of months of service (`min_months..=max_months` by 6) makes of the land
/// army in peace of the metropole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceByClass {
    pub here: i64,
    /// The law's target at the months in effect.
    pub target: i64,
    /// Months, the law's target at them and the size after [`JANUARIES`].
    pub choices: Vec<(u16, i64, i64)>,
    /// OB1 A: the men this week's budget pays; `None` off.
    pub paid: Option<i64>,
}

/// 1a: a choice of months against the ones in effect.
#[derive(Clone, Debug, PartialEq)]
pub struct ServiceChange {
    /// What the law's target gains (negative when it shrinks), and its cost a year.
    pub men: i64,
    pub cost: f64,
    pub here: i64,
    /// The size after [`JANUARIES`], before the budget's cap.
    pub later: i64,
    /// OB1 A: the men this week's budget pays, when they are fewer than `later`.
    pub paid: Option<i64>,
}

/// 1a on screen (`bf_sim::war::by_class_reading`): the land men of the army in peace, the target
/// of the law in force, the yearly class and the months it reads, the size next January gives
/// and, with 3b, the room the class leaves.
#[derive(Clone, Debug, PartialEq)]
pub struct ByClassLine {
    pub here: i64,
    pub target: i64,
    pub class: i64,
    pub months: u16,
    pub next: i64,
    /// The size after [`JANUARIES`]; `None` when the next one moves nothing, or the budget
    /// holds it.
    pub later: Option<i64>,
    /// The year of the next January that sizes the army ([`next_sizing`]) and the size each of
    /// the [`JANUARIES`] from it gives; no size when `later` is not told.
    pub next_year: i32,
    pub ahead: Vec<i64>,
    pub room: Option<i64>,
    /// OB1 A holds next January under what the class gives.
    pub held_by_budget: bool,
}

impl ByClassLine {
    /// Next January under the budget's cap (`war::system::budget_target`): no more than the
    /// budget keeps, and then the later ones are not told. A size later on is no more than what
    /// this week's budget pays either.
    pub fn cap_by(&mut self, cap: &BudgetLine) {
        let floor = cap.floor();
        if self.next > floor {
            self.next = floor;
            self.held_by_budget = true;
            self.later = None;
            self.ahead.clear();
        }
        self.later = self.later.map(|x| x.min(floor));
        for x in &mut self.ahead {
            *x = (*x).min(floor);
        }
    }
}

/// The year of the next January that sizes the army in peace, on the week of the year's first
/// Monday (`war::system`). `date` is the next day to run: on that Monday the size is still to come.
pub fn next_sizing(date: Date) -> i32 {
    let monday = (1..=7)
        .map(|day| Date::new(date.year, 1, day))
        // Day 0, 1/1/1970, was a Thursday.
        .find(|d| (d.to_days() + 3).rem_euclid(7) == 0);
    date.year + i32::from(monday.is_some_and(|m| date.to_days() > m.to_days()))
}

/// The size next January gives (`war::system::by_class`, the same clamps).
fn next_january(here: i64, p: &bf_sim::war::ByClassParts) -> i64 {
    let here_f = Fixed::from_int(here);
    let mut up = here_f + p.step;
    if let Some(room) = p.room {
        up = up.min(here_f + Fixed::from_int(room));
    }
    p.target
        .max(here_f - p.step)
        .min(up)
        .max(Fixed::ZERO)
        .to_int_floor()
}

/// The `conscription` effect in force in the metropole, per mille (0 without laws), as the
/// simulation reads it.
fn conscription(
    world: &GameWorld,
    politics: Option<&bf_sim::politics::Politics>,
    ci: usize,
) -> i32 {
    let scope = bf_sim::politics::Scope::Metropole;
    match (politics, bf_sim::politics::effect_index("conscription")) {
        (Some(p), Some(e)) if !world.politics.laws.is_empty() => {
            bf_sim::polity::effects_in_force(p, &world.politics, ci, scope)[e]
        }
        _ => 0,
    }
}

pub fn by_class_line(
    world: &GameWorld,
    military: &Military,
    peace: &PeaceRules,
    politics: Option<&bf_sim::politics::Politics>,
    ci: usize,
    date: Date,
) -> Option<ByClassLine> {
    let (here, p) = bf_sim::war::by_class_reading(world, military, peace, politics, ci, None)?;
    let target = p.target.to_int_floor();
    let next = next_january(here, &p);
    let law = conscription(world, politics, ci);
    let ahead = bf_sim::war::by_class_ahead(world, military, peace, ci, law, None, JANUARIES)
        .filter(|_| next != here)
        .map_or_else(Vec::new, |a| a.sizes);
    Some(ByClassLine {
        here,
        target,
        class: p.class,
        months: p.months,
        next,
        later: ahead.last().copied(),
        next_year: next_sizing(date),
        ahead,
        room: p.room,
        held_by_budget: false,
    })
}

/// Januaries the screens look ahead.
pub const JANUARIES: usize = 5;

/// 1a: the land army in peace of the metropole under a conscription law, in force or not
/// (`bf_sim::war::by_class_ahead`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LawArmy {
    /// Index of the law in the catalogue.
    pub law: usize,
    pub here: i64,
    pub target: i64,
    pub next: i64,
    /// After [`JANUARIES`]. With 3b the class that leaves grows with the army and each
    /// January adds less than the one before, so a count of Januaries at the first one's pace
    /// would fall short.
    pub later: i64,
}

/// [`LawArmy`] of each law of the conscription group, with the country's other laws as they are.
fn by_law(
    world: &GameWorld,
    military: &Military,
    peace: &PeaceRules,
    politics: Option<&bf_sim::politics::Politics>,
    ci: usize,
) -> Vec<LawArmy> {
    let read = || {
        let p = politics.filter(|_| ci < world.politics.laws.len())?;
        let effect = bf_sim::politics::effect_index("conscription")?;
        let group = p.groups.iter().position(|g| g.key == "conscription")?;
        let mut laws = world.politics.laws_in_force(ci).to_vec();
        let mut out = Vec::new();
        for &law in &p.groups[group].laws {
            *laws.get_mut(group)? = Some(law);
            let taken = p.effects(&laws, bf_sim::politics::Scope::Metropole)[effect];
            let a =
                bf_sim::war::by_class_ahead(world, military, peace, ci, taken, None, JANUARIES)?;
            out.push(LawArmy {
                law: usize::from(law),
                here: a.here,
                target: a.target,
                next: *a.sizes.first()?,
                later: *a.sizes.last()?,
            });
        }
        Some(out)
    };
    read().unwrap_or_default()
}

impl ServiceView {
    /// 1a: the change at `months`; `None` with it off, without conscription in effect, or at
    /// months that are no choice.
    pub fn by_class_change(&self, months: u16) -> Option<ServiceChange> {
        let c = self.by_class.as_ref().filter(|_| self.serving_months > 0)?;
        let &(_, target, later) = c.choices.iter().find(|(m, _, _)| *m == months)?;
        let men = target - c.target;
        Some(ServiceChange {
            men,
            cost: men as f64 * self.cost_per_man,
            here: c.here,
            later,
            paid: c.paid.filter(|&p| p < later),
        })
    }
}

impl ServiceView {
    /// The army in peace at `months` of service, against now: the men it gains (negative when
    /// it shrinks), the years to get there (a longer service grows 12 months a year; a shorter
    /// one applies next January, 0) and the cost a year of the change. `None` without
    /// conscription in effect, where the army does not scale with the months. With 1a on, read
    /// [`ServiceView::by_class_change`] instead.
    pub fn change(&self, months: u16) -> Option<(i64, u32, f64)> {
        if self.serving_months == 0 {
            return None;
        }
        let men = self.peace_men * (i64::from(months) - i64::from(self.serving_months))
            / i64::from(self.serving_months);
        let years = if months > self.serving_months {
            u32::from(months - self.serving_months).div_ceil(12)
        } else {
            0
        };
        Some((men, years, men as f64 * self.cost_per_man))
    }
}

/// A formation the months of service size: the metropole's land army in peace, without the
/// colonial forces, those raised by order and the reservists called up.
pub fn in_peace_army(military: &Military, x: &bf_sim::war::Formation) -> bool {
    military.types[x.unit as usize].domain == Domain::Land
        && !x.called_up
        && !x.colonial
        && !x.raised
}

fn service_by_class(
    world: &GameWorld,
    military: &Military,
    peace: &PeaceRules,
    politics: Option<&bf_sim::politics::Politics>,
    ci: usize,
    rule: &bf_sim::war::reserve::ReserveRule,
    date: Date,
) -> Option<ServiceByClass> {
    let law = conscription(world, politics, ci);
    let at =
        |months| bf_sim::war::by_class_ahead(world, military, peace, ci, law, months, JANUARIES);
    let now = at(None)?;
    let choices = (rule.min_months..=rule.max_months)
        .step_by(6)
        .filter_map(|m| at(Some(m)).and_then(|a| Some((m, a.target, *a.sizes.last()?))));
    Some(ServiceByClass {
        here: now.here,
        target: now.target,
        choices: choices.collect(),
        paid: budget_line(world, military, peace, politics, ci, date).map(|b| b.afford),
    })
}

/// The service and reserve of country `ci`; `None` with the switch off or without a reserve.
#[allow(clippy::too_many_arguments)]
pub fn service_view(
    world: &GameWorld,
    cat: &Catalogue,
    military: &Military,
    peace: &PeaceRules,
    politics: Option<&bf_sim::politics::Politics>,
    ci: usize,
    wage_floor: bool,
    date: Date,
) -> Option<ServiceView> {
    let rule = peace.reserve_cohorts.as_ref()?;
    let r = world.war.reserve.of(ci as u16)?;
    let c = world.war.countries.get(ci)?;
    let tag = &world.countries.iter().nth(ci)?.1.tag;
    let offers = bf_sim::war::orders_view(world, cat, military, peace, ci, wage_floor);
    let land = |x: &bf_sim::war::Formation| military.types[x.unit as usize].domain == Domain::Land;
    let (mut held, mut cost) = (0i64, 0.0);
    for x in c.formations.iter().filter(|x| in_peace_army(military, x)) {
        let m = men(military, x);
        held += m;
        if let Some(o) = offers
            .as_ref()
            .and_then(|v| v.offers.iter().find(|o| o.unit == x.unit))
            .filter(|o| o.men > 0)
        {
            cost += m as f64 * (f(o.upkeep_year) + f(o.pay_year)) / f64::from(o.men);
        }
    }
    let called: i64 = c
        .formations
        .iter()
        .filter(|x| land(x) && x.called_up)
        .map(|x| men(military, x))
        .sum();
    Some(ServiceView {
        law_months: r.service_months,
        serving_months: r.serving_months,
        min_months: rule.min_months,
        max_months: rule.max_months,
        reserve_years: rule.years(tag),
        peace_men: held,
        cost_per_man: if held > 0 { cost / held as f64 } else { 0.0 },
        cohorts: r
            .cohorts
            .iter()
            .map(|k| (k.year, k.men, f(k.training)))
            .collect(),
        reserve: c.reserve,
        mobilizable: held + called + c.reserve as i64,
        by_class: service_by_class(world, military, peace, politics, ci, rule, date),
    })
}

#[cfg(test)]
mod tests {
    /// 1931's first Monday was 5 January: until it has run, that January is still the next one.
    #[test]
    fn the_january_that_sizes_the_army() {
        for (date, year) in [
            (Date::new(1930, 12, 31), 1931),
            (Date::new(1931, 1, 5), 1931),
            (Date::new(1931, 1, 6), 1932),
            (Date::new(1931, 7, 1), 1932),
        ] {
            assert_eq!(next_sizing(date), year, "{date:?}");
        }
    }

    /// OB1 A: the budget holds next January at what it pays, a cut no deeper than the step.
    #[test]
    fn the_budget_holds_next_january() {
        let line = |next: i64| ByClassLine {
            here: 100_000,
            target: 120_000,
            class: 50_000,
            months: 12,
            next,
            later: Some(118_000),
            next_year: 1931,
            ahead: vec![next, 118_000],
            room: None,
            held_by_budget: false,
        };
        let cap = |afford: i64| BudgetLine {
            here: 100_000,
            afford,
            mille: 20,
            per_man_year: 1.0,
            step: 5_000,
        };
        // The budget pays more than the class gives: nothing changes.
        let mut b = line(105_000);
        b.cap_by(&cap(130_000));
        assert_eq!(
            (b.next, b.held_by_budget, b.later),
            (105_000, false, Some(118_000))
        );
        // It pays next January, and not the size of the later ones.
        let mut b = line(105_000);
        b.cap_by(&cap(110_000));
        assert_eq!(
            (b.next, b.held_by_budget, b.later),
            (105_000, false, Some(110_000))
        );
        assert_eq!(b.ahead, [105_000, 110_000]);
        // It pays less than the army has: a cut of a step at most.
        let mut b = line(105_000);
        b.cap_by(&cap(80_000));
        assert_eq!((b.next, b.held_by_budget, b.later), (95_000, true, None));
        assert!(b.ahead.is_empty());
        // It pays between: held there.
        let mut b = line(105_000);
        b.cap_by(&cap(102_000));
        assert_eq!(b.next, 102_000);
    }

    use super::*;
    use bf_sim::war::Formation;

    /// Men by the trade they left, the dead of the month out of the record; those without a
    /// record and those of the colonies apart; the three parts are all the soldiers. The share of
    /// a trade counts those still in it in the metropole alone.
    #[test]
    fn the_soldiers_by_the_trade_they_left() {
        let called = |list: &[(usize, i64)]| {
            let mut by = [0; prof::P];
            for &(i, n) in list {
                by[i] = n;
            }
            by
        };
        // Peasants, clerks and soldiers.
        let people = |peasants: i64, clerks: i64, soldiers: i64| {
            let list = [
                (prof::PEASANT, peasants),
                (prof::CLERK, clerks),
                (prof::SOLDIER, soldiers),
            ];
            called(&list)
        };
        let v = came_from(
            [
                (
                    false,
                    people(4_000, 0, 1_000),
                    called(&[(prof::PEASANT, 200), (prof::CLERK, 300)]),
                ),
                // Half of its record died this month.
                (
                    false,
                    people(2_300, 900, 500),
                    called(&[(prof::PEASANT, 1_000)]),
                ),
                (
                    true,
                    people(9_000, 9_000, 250),
                    called(&[(prof::PEASANT, 50)]),
                ),
            ]
            .into_iter(),
        );
        // 700 of 7,000 peasants, 300 of 1,200 clerks.
        assert_eq!(
            v.trades,
            [(prof::PEASANT, 280, 0.1), (prof::CLERK, 120, 0.25)]
        );
        assert_eq!((v.unrecorded, v.colonies), (200, 100));
        // 50 of the colony's 9,050 peasants.
        assert_eq!(v.colony_trades, [(prof::PEASANT, 20, 50.0 / 9_050.0)]);
        assert_eq!(v.colony_unrecorded, 80);
        assert!(v.colonies_by_trade());
        let few = CameFrom {
            colonies: 2_001,
            ..v
        };
        assert!(!few.colonies_by_trade() && !CameFrom::default().colonies_by_trade());
    }

    /// A state reads its own, a colony's by trade too: 100 of its 400 peasants.
    #[test]
    fn the_soldiers_of_a_state() {
        let (mut people, mut called) = ([0; prof::P], [0; prof::P]);
        (people[prof::PEASANT], people[prof::SOLDIER]) = (300, 150);
        called[prof::PEASANT] = 100;
        let v = state_came_from(people, called);
        assert_eq!(v.trades, [(prof::PEASANT, 40, 0.25)]);
        assert_eq!((v.unrecorded, v.colonies), (20, 0));
    }

    /// Read on the 1st, before the day runs, the numbers are those of the month before; before the
    /// campaign's first settlement there is no date.
    #[test]
    fn the_settlement_in_the_numbers_read() {
        let start = Date::new(1925, 1, 1);
        let at = |start: Date, date: Date| {
            last_settlement(Clock {
                tick: (date.to_days() - start.to_days()) as u64,
                date,
            })
        };
        assert_eq!(at(start, start), None);
        assert_eq!(at(start, Date::new(1925, 1, 2)), Some(start));
        assert_eq!(
            at(start, Date::new(1925, 8, 1)),
            Some(Date::new(1925, 7, 1))
        );
        assert_eq!(
            at(start, Date::new(1925, 8, 2)),
            Some(Date::new(1925, 8, 1))
        );
        assert_eq!(
            at(start, Date::new(1926, 1, 1)),
            Some(Date::new(1925, 12, 1))
        );
        // A campaign that starts mid-month waits for the next 1st.
        let mid = Date::new(1925, 3, 10);
        assert_eq!(at(mid, Date::new(1925, 4, 1)), None);
        assert_eq!(at(mid, Date::new(1925, 4, 2)), Some(Date::new(1925, 4, 1)));
    }

    fn formation(elements: i64, raised: bool, steel: i64) -> Formation {
        Formation {
            unit: 0,
            generation: 0,
            elements: Fixed::from_int(elements),
            colonial: false,
            called_up: false,
            equipment: vec![(3, Fixed::from_int(steel))],
            training: Fixed::ONE,
            raised,
        }
    }

    fn view(formations: Vec<Formation>) -> ForcesView {
        let war = CountryWar {
            formations,
            ..CountryWar::default()
        };
        ForcesView {
            month: (1926, 1),
            composition: None,
            rows: vec![ForceRow {
                unit: "infantry".into(),
                domain: Domain::Land,
                generation: 1,
                elements: war
                    .formations
                    .iter()
                    .map(|f| f.elements.to_f64_lossy())
                    .sum(),
                men: 0,
                equipment: 1.0,
                training: 1.0,
                called_up: false,
                standard: None,
            }],
            men_by: Vec::new(),
            men: 0,
            reserve: 0,
            called_up: 0,
            mobilized: false,
            at_war: false,
            weekly_goods: 0.0,
            peace_share: 0.0,
            depot: 0.0,
            army: None,
            standard: None,
            orders: None,
            stock: stock(&war),
            formations: war
                .formations
                .iter()
                .enumerate()
                .map(|(i, f)| FormationRef {
                    index: i as u32,
                    row: 0,
                    elements: f.elements,
                    men_each: 1000,
                    raised: f.raised,
                    called_up: false,
                })
                .collect(),
            prices: vec![0.0, 0.0, 0.0, 2.0],
            programme: None,
            umbrella: None,
            service: None,
            by_class: None,
            by_law: Vec::new(),
            refill: false,
            budget: None,
            kit: None,
            kit_short: Vec::new(),
            depot_cap: None,
            depot_unspent: None,
            came_from: None,
            pay: None,
            room: None,
            ammunition: None,
            levels: None,
            week: None,
            war,
        }
    }

    /// The base of the service's growth and cost: only the metropole's land army in peace;
    /// colonial, raised and called-up formations stay out.
    #[test]
    fn the_service_sizes_only_the_metropoles_land_army_in_peace() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let data = bf_sim::data::GameData::load(&root).expect("game data");
        let mil = &data.war.as_ref().expect("war data").military;
        let infantry = mil.unit("infantry").expect("infantry");
        let form = |colonial, raised, called_up| Formation {
            unit: infantry,
            generation: 0,
            elements: Fixed::from_int(10),
            colonial,
            called_up,
            equipment: Vec::new(),
            training: Fixed::ONE,
            raised,
        };
        assert!(in_peace_army(mil, &form(false, false, false)));
        assert!(!in_peace_army(mil, &form(true, false, false)), "colonial");
        assert!(!in_peace_army(mil, &form(false, true, false)), "raised");
        assert!(!in_peace_army(mil, &form(false, false, true)), "called up");
        let navy = mil
            .types
            .iter()
            .position(|t| t.domain != Domain::Land)
            .expect("a type off land") as u16;
        assert!(
            !in_peace_army(
                mil,
                &Formation {
                    unit: navy,
                    ..form(false, false, false)
                }
            ),
            "off land"
        );
        // The parts of the men in service: each formation in one, the army in peace's apart.
        let sea = Formation {
            unit: mil.unit("destroyer").expect("destroyer"),
            ..form(true, true, false)
        };
        let all = [
            form(false, false, false),
            form(false, true, false),
            form(true, true, false),
            form(true, false, false),
            form(false, false, true),
            sea,
        ];
        let one = men(mil, &all[0]);
        let ships = men(mil, &all[5]);
        assert_eq!(
            men_by(mil, &all),
            [
                (MenOf::Home, one),
                (MenOf::Raised, one),
                (MenOf::Colonial, 2 * one),
                (MenOf::CalledUp, one),
                (MenOf::Sea, ships),
            ]
        );
    }

    #[test]
    fn a_disband_takes_the_raised_first_and_sends_the_highest_index_first() {
        // The peace army (10 elements) and two orders (4 and 6), all of one row.
        let v = view(vec![
            formation(10, false, 100),
            formation(4, true, 40),
            formation(6, true, 30),
        ]);
        assert_eq!(v.disbandable(0), 20);
        let d = v.disband(0, 12).unwrap();
        // The raised ones whole (index 2 then 1), and 2 of the peace army.
        assert_eq!(d.commands, vec![(2, 6), (1, 4), (0, 2)]);
        assert_eq!(d.to_reserve, 10_000);
        assert_eq!(d.home, 2_000);
        // The same account as the simulation's: 30 + 40 + 2/10 of 100 of steel at 2 each.
        assert_eq!(d.goods.len(), 1);
        assert!((d.goods[0].1 - 90.0).abs() < 1e-6, "{:?}", d.goods);
        assert!((d.value - 180.0).abs() < 1e-6);
        assert!(v.disband(0, 0).is_none());
    }

    #[test]
    fn a_sliver_does_not_take_an_elements_place() {
        // A peace formation of 3 and a sliver of 0.25 left by modernization.
        let mut sliver = formation(0, false, 1);
        sliver.elements = Fixed::from_ratio(1, 4);
        let v = view(vec![formation(3, false, 30), sliver]);
        assert_eq!(v.disbandable(0), 4);
        let d = v.disband(0, 1).unwrap();
        assert_eq!(d.commands, vec![(0, 1)]);
        assert!((d.elements - 1.0).abs() < 1e-9);
        // All of it: the sliver goes in one asked element.
        let d = v.disband(0, 4).unwrap();
        assert_eq!(d.commands, vec![(1, 1), (0, 3)]);
        assert!((d.elements - 3.25).abs() < 1e-9);
    }

    #[test]
    fn called_up_reservists_are_not_disbanded_here() {
        let mut v = view(vec![formation(5, false, 10)]);
        v.formations[0].called_up = true;
        assert_eq!(v.disbandable(0), 0);
        assert!(v.disband(0, 3).is_none());
    }

    /// 1a: the change of the months reads the law's targets and the size five Januaries on; off,
    /// the army scales with the months.
    #[test]
    fn the_depot_reaches_its_ceiling_only_while_it_gains() {
        let row = |held, week| DepotRow {
            good: 0,
            held,
            top: 100.0,
            weeks: false,
            week,
        };
        assert_eq!(row(70.0, 4.0).to_top(), Some(8.0));
        assert_eq!(row(70.0, -4.0).to_top(), None);
        assert_eq!(row(70.0, 0.0).to_top(), None);
        // The wear leaves a full depot just under the ceiling.
        assert_eq!(row(99.7, 0.1).to_top(), None);
        let full = [98.0, 99.7, 100.0, 101.0].map(|held| row(held, 0.1).full());
        assert_eq!(full, [false, true, true, false]);
    }

    #[test]
    fn the_months_change_by_the_class_with_1a() {
        let mut s = ServiceView {
            law_months: 12,
            serving_months: 12,
            min_months: 6,
            max_months: 24,
            reserve_years: 10,
            peace_men: 100_000,
            cost_per_man: 2.0,
            cohorts: Vec::new(),
            reserve: 0,
            mobilizable: 0,
            by_class: None,
        };
        assert_eq!(s.change(24), Some((100_000, 1, 200_000.0)));
        assert_eq!(s.by_class_change(24), None, "off");
        s.by_class = Some(ServiceByClass {
            here: 90_000,
            target: 100_000,
            choices: vec![
                (6, 80_000, 80_000),
                (12, 100_000, 100_000),
                (24, 140_000, 131_000),
            ],
            paid: Some(110_000),
        });
        let read = |s: &ServiceView, m| s.by_class_change(m).map(|c| (c.men, c.cost, c.later));
        assert_eq!(read(&s, 24), Some((40_000, 80_000.0, 131_000)));
        assert_eq!(read(&s, 6), Some((-20_000, -40_000.0, 80_000)));
        assert_eq!(read(&s, 12), Some((0, 0.0, 100_000)));
        let paid = |m| s.by_class_change(m).expect("a change").paid;
        assert_eq!(paid(24), Some(110_000), "the budget pays fewer than that");
        assert_eq!(paid(6), None, "and all of the smaller army");
        assert_eq!(
            read(&s, 18),
            None,
            "a choice of months the reading did not take"
        );
        s.serving_months = 0;
        assert_eq!(read(&s, 24), None, "no conscription in effect");
    }
}
