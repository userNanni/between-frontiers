//! The forces in peace, every week (phase 5, slice A): equipment wears and is made good by what
//! the state bought, the reserve reports when mobilized, the size in peace follows the men of
//! service age once a year, and the soldiers each region holds are set every month.

use std::collections::BTreeMap;
use std::sync::Arc;

use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use laplace_schelling::{Date, Fixed, Weekday};

use super::calc::{AgeBand, apportion, mobilizable};
use super::catalogue::{Domain, Military, Mobility};
use super::state::{CountryWar, Formation, PeaceRules, PeaceSize, WAR, men};
use crate::game::GameWorld;
use crate::politics::Politics;
use crate::politics::Scope;
use crate::records::{EndedWar, TransferKind, WarEnd};

pub struct Forces {
    pub cat: Arc<crate::econ::Catalogue>,
    pub military: Arc<Military>,
    pub peace: Arc<PeaceRules>,
    pub politics: Option<Arc<Politics>>,
    /// The military goods of the state's basket and their weights over 1,000, resolved at load.
    pub basket: Vec<(u16, i64)>,
    /// The type the reservists report to.
    pub infantry: Option<u16>,
    /// Crises (slice B); `None` without `crisis.ron`.
    pub crisis: Option<Arc<super::crisis::CrisisSetup>>,
    /// The war on land (slice C); `None` with `Switches::war` off.
    pub fight: Option<Arc<super::fight::FightSetup>>,
    /// The treaty caps by type in force (`Switches::arms_by_type`, `war::arms`); `None` off.
    pub arms: Option<Arc<super::arms::ArmsRules>>,
    /// The player's country has its defence folder (`Switches::folder_delegation`).
    pub folders: bool,
    /// The great powers, by the relations' measures, and the communities they read (for
    /// `Switches::mobilization_levels`); `None`: no country is one.
    pub relations: Option<Arc<super::budget::BudgetSetup>>,
    pub communities: Option<Arc<crate::demography::communities::CommunityTable>>,
}

/// What the player's defence folder ordered this January: elements by type of unit, and the
/// share of the year's room they take, per mille.
#[derive(Debug, Default)]
struct FolderOrders {
    units: Vec<(u16, i32)>,
    share: u16,
}

/// The nuclear programmes after a week, and the plants they ask for (market, region, kind).
type ProgrammesWeek = (Vec<super::programme::Programme>, Vec<(u16, u32, u16)>);

pub struct ForcesChanges {
    countries: Vec<CountryWar>,
    soldiers: Option<Vec<i64>>,
    crises: Option<super::crisis::CrisisWeek>,
    fight: Option<super::fight::FightWeek>,
    /// The conversions under way, every country's, while the war is switched on.
    conversions: Option<Vec<super::composition::Conversion>>,
    /// The week at sea (slice C2), while a war is under way.
    sea: Option<super::sea::SeaWeek>,
    /// The nuclear programmes' week, and the plants they ask for (market, region, kind).
    programmes: Option<ProgrammesWeek>,
    /// The reserves by cohort (`war::reserve`), with the switch `reserve_cohorts` on.
    reserve: Option<super::reserve::ReserveState>,
    /// FN4: the ships' and aircraft's cohorts after January, with the switch `force_aging` on.
    ages: Option<super::aging::ForceAges>,
    /// D1: the installments of the countries demobilizing, with `demob_follows_war` on.
    demob: Option<super::demob::DemobState>,
    /// The levels of mobilization, with `mobilization_levels` on (or to clear them, off).
    levels: Option<super::levels::LevelState>,
    /// GV3: the training standards of the armies, with `training_by_class` on.
    training: Option<super::training::Standards>,
    /// The orders of the player's defence folder, with the player's country.
    folder: Option<(usize, FolderOrders)>,
}

/// [`join`], for the conversions of the composition.
pub(crate) fn join_formation(
    c: &mut CountryWar,
    key: (u16, u8, bool, bool),
    elements: Fixed,
    training: Fixed,
    equipment: Vec<(u16, Fixed)>,
) {
    join(c, key, elements, training, equipment)
}

/// Merges a list of (good, quantity) into a sorted list.
pub fn add_goods(list: &mut Vec<(u16, Fixed)>, g: u16, q: Fixed) {
    add(list, g, q)
}

fn add(list: &mut Vec<(u16, Fixed)>, g: u16, q: Fixed) {
    match list.binary_search_by_key(&g, |(k, _)| *k) {
        Ok(i) => list[i].1 += q,
        Err(i) => list.insert(i, (g, q)),
    }
}

fn held(list: &[(u16, Fixed)], g: u16) -> Fixed {
    list.iter()
        .find(|(k, _)| *k == g)
        .map_or(Fixed::ZERO, |e| e.1)
}

/// Puts `elements` of a type into the formation of the same kind, or a new one, diluting its
/// training by the newcomers' and adding their equipment.
fn join(
    c: &mut CountryWar,
    (unit, generation, colonial, raised): (u16, u8, bool, bool),
    elements: Fixed,
    training: Fixed,
    equipment: Vec<(u16, Fixed)>,
) {
    let i = match c.formations.iter().position(|f| {
        f.unit == unit
            && f.generation == generation
            && f.colonial == colonial
            && f.raised == raised
            && !f.called_up
    }) {
        Some(i) => i,
        None => {
            c.formations.push(Formation {
                unit,
                generation,
                elements: Fixed::ZERO,
                colonial,
                called_up: false,
                equipment: Vec::new(),
                training,
                raised,
            });
            c.formations.len() - 1
        }
    };
    let f = &mut c.formations[i];
    let total = f.elements + elements;
    if total.is_positive() {
        f.training = (f.training * f.elements + training * elements) / total;
    }
    f.elements = total;
    for (g, q) in equipment {
        add(&mut f.equipment, g, q);
    }
}

/// A week of training: toward the army's `standard` on land, complete elsewhere. A formation
/// better than the standard holds what it has, but never more than complete: the averages of a
/// conversion round a little above it, and the excess goes the same week.
pub(crate) fn train(mil: &Military, c: &mut CountryWar, standard: Fixed) {
    for f in &mut c.formations {
        let top = if mil.types[f.unit as usize].domain == Domain::Land {
            standard.max(f.training).min(Fixed::ONE)
        } else {
            Fixed::ONE
        };
        let weeks = mil
            .spec(f.unit, f.generation as usize)
            .training_weeks
            .max(1);
        f.training = (f.training + Fixed::from_ratio(1, i64::from(weeks))).min(top);
    }
}

/// Whether `country` can equip generation `generation` of type `ty`: every technology it needs
/// made at home (Industrial stage or past it), or diffused somewhere, so it can be bought.
pub fn can_equip(
    mil: &Military,
    world: &GameWorld,
    country: usize,
    ty: u16,
    generation: usize,
) -> bool {
    let spec = mil.spec(ty, generation);
    let r = &world.research;
    if r.is_empty() {
        return false;
    }
    // Bought abroad (switch `equip_abroad`): from a country it trades with that makes it.
    if mil.equip_abroad && !makers_abroad(mil, world, country, ty, generation).is_empty() {
        return true;
    }
    spec.requires.iter().all(|&t| {
        let t = t as usize;
        let home = r.stage.get(country).is_some_and(|s| {
            s.get(t)
                .is_some_and(|&st| st >= crate::research::Stage::Industrial)
        });
        let abroad = r
            .firsts
            .get(t)
            .is_some_and(|f| f[crate::research::Stage::Diffused as usize] > 0);
        home || abroad
    })
}

/// The countries `country` can buy generation `generation` of type `ty` from (switch
/// `equip_abroad`): those that make it (every technology it needs industrial there) and that it
/// trades with: no embargo either way, no war between them. Empty when it makes it at home.
pub fn makers_abroad(
    mil: &Military,
    world: &GameWorld,
    country: usize,
    ty: u16,
    generation: usize,
) -> Vec<u16> {
    let spec = mil.spec(ty, generation);
    let r = &world.research;
    let industrial = |c: usize| {
        spec.requires.iter().all(|&t| {
            r.stage.get(c).is_some_and(|s| {
                s.get(t as usize)
                    .is_some_and(|&st| st >= crate::research::Stage::Industrial)
            })
        })
    };
    if industrial(country) {
        return Vec::new();
    }
    let me = country as u16;
    let closed = |c: u16| {
        let (a, b) = (me.min(c), me.max(c));
        world
            .tariffs
            .embargoes
            .iter()
            .any(|&(x, y)| (x, y) == (me, c) || (x, y) == (c, me) || (x, y) == (a, b))
            || world.war.conflicts.at_war(me, c)
    };
    (0..r.stage.len())
        .filter(|&c| c != country && industrial(c))
        .map(|c| c as u16)
        .filter(|&c| !closed(c))
        .collect()
}

/// The newest generation of type `ty` that `country` can equip, if any.
pub fn newest_generation(mil: &Military, world: &GameWorld, country: usize, ty: u16) -> Option<u8> {
    let n = mil.types[ty as usize].generations.len();
    (0..n)
        .rev()
        .find(|&g| can_equip(mil, world, country, ty, g))
        .map(|g| g as u8)
}

/// A list of (good, quantity), sorted by good.
pub type Goods = Vec<(u16, Fixed)>;

/// What the forces of `c` need this week: what they consume, and the replacement of what they
/// lack over `replace_weeks`; the second list is the replacement alone. With the standard of 1925
/// (`PeaceRules::standard`, IA10) and `at` (the world and the country's index), a land formation
/// makes good only its standard's share of the full equipment.
pub fn needs_of(
    mil: &Military,
    peace: &PeaceRules,
    c: &CountryWar,
    combat: bool,
    at: Option<(&GameWorld, usize)>,
) -> (Goods, Goods) {
    let weeks = i64::from(peace.replace_weeks.max(1));
    let mut orders: Vec<(u16, Fixed)> = Vec::new();
    let mut repair: Vec<(u16, Fixed)> = Vec::new();
    // CF1: the fleet's coal and oil, more far from the ports.
    let fleet = peace.fleet_fuel.as_deref().map(|x| {
        let far = at.map_or(Fixed::ONE, |(world, ci)| x.far(world, ci as u16));
        (x, far)
    });
    for f in &c.formations {
        let spec = mil.spec(f.unit, f.generation as usize);
        // At war on land, the land forces fire `combat_ammunition` times their training rounds.
        let in_combat =
            combat && mil.types[f.unit as usize].domain == super::catalogue::Domain::Land;
        for (g, q) in &spec.upkeep {
            let q = if in_combat && *g == mil.rules.ammunition {
                *q * mil.rules.combat_ammunition
            } else {
                *q
            };
            let q = q * f.elements * peace.upkeep_scale;
            match fleet {
                Some((x, far))
                    if *g == mil.rules.fuel
                        && mil.types[f.unit as usize].domain == super::catalogue::Domain::Sea =>
                {
                    let (oil, coal) = x.split(f.unit, f.generation, q * far);
                    add(&mut orders, *g, oil);
                    if coal.is_positive() {
                        add(&mut orders, x.coal, coal);
                    }
                }
                _ => add(&mut orders, *g, q),
            }
        }
        let keep = match (&peace.standard, at) {
            (Some(s), Some((world, ci)))
                if mil.types[f.unit as usize].domain == super::catalogue::Domain::Land =>
            {
                s.of(world, ci, f.unit, f.generation)
            }
            _ => Fixed::ONE,
        };
        for (g, per) in &spec.equipment {
            let have = f
                .equipment
                .iter()
                .find(|(k, _)| k == g)
                .map_or(Fixed::ZERO, |e| e.1);
            let lack = (*per * f.elements * keep - have).max(Fixed::ZERO);
            if lack.is_positive() {
                add(&mut repair, *g, lack / weeks);
            }
        }
    }
    for (g, q) in &repair {
        add(&mut orders, *g, *q);
    }
    (orders, repair)
}

/// Years of age of each group of the demography's pyramid (5-year groups, the last open).
pub(crate) fn bands(ages: &[i64]) -> Vec<AgeBand> {
    ages.iter()
        .enumerate()
        .map(|(k, people)| AgeBand {
            from: 5 * k as u32,
            to: 5 * k as u32 + 5,
            // Men: half the people of the group.
            men: (*people).max(0) as u64 / 2,
        })
        .collect()
}

/// One country's week in [`Forces`]: its forces, the conversions between types, the reserve, the
/// step of the demobilization, the fill of the reserve, and what its defence folder ordered.
type CountryWeek = (
    CountryWar,
    Vec<super::composition::Conversion>,
    Option<super::reserve::CountryReserve>,
    Option<u64>,
    Option<Fixed>,
    Option<FolderOrders>,
);

impl Forces {
    pub fn new(
        cat: Arc<crate::econ::Catalogue>,
        military: Arc<Military>,
        peace: Arc<PeaceRules>,
        politics: Option<Arc<Politics>>,
        crisis: Option<Arc<super::crisis::CrisisSetup>>,
        fight: Option<Arc<super::fight::FightSetup>>,
    ) -> Self {
        let basket: Vec<(u16, i64)> = cat
            .state_basket
            .iter()
            .filter(|(g, _)| cat.military.get(*g as usize).copied().unwrap_or(false))
            .copied()
            .collect();
        let infantry = military.unit("infantry");
        Self {
            cat,
            military,
            peace,
            politics,
            basket,
            infantry,
            crisis,
            fight,
            arms: None,
            folders: false,
            relations: None,
            communities: None,
        }
    }

    fn conscription(&self, world: &GameWorld, country: usize) -> i32 {
        let (Some(p), Some(e)) = (
            &self.politics,
            crate::politics::effect_index("conscription"),
        ) else {
            return 0;
        };
        if world.politics.laws.is_empty() {
            return 0;
        }
        crate::polity::effects_in_force(p, &world.politics, country, Scope::Metropole)[e]
    }

    /// The warhead type key a country's programme orders, while it has one.
    /// The warhead the nuclear programme orders: only the programme buys it.
    fn programme_unit(&self) -> Option<&str> {
        let rule = self.peace.nuclear_programme.as_ref()?;
        self.fight.is_some().then_some(rule.warhead.as_str())
    }

    /// A week of every nuclear programme (`war::programme`): last week's deliveries credited,
    /// this week's money spent on the laboratory's goods and, once the bomb can be built, on the
    /// warhead order; a plant asked for when the fissile material runs short.
    fn programmes_week(
        &self,
        world: &GameWorld,
        countries: &mut [CountryWar],
        year: i32,
    ) -> ProgrammesWeek {
        use super::programme::{basket_buy, weekly_money};
        let Some(rule) = self.peace.nuclear_programme.as_ref() else {
            return (Vec::new(), Vec::new());
        };
        let mil = &self.military;
        let basket: Vec<(u16, u32)> = rule
            .basket
            .iter()
            .filter_map(|(k, w)| self.cat.good(k).map(|g| (g, *w)))
            .collect();
        let warhead = mil.unit(&rule.warhead);
        let plant = self.cat.building(&rule.plant);
        // U1: the mine and its resource, and the ore the plant's methods take.
        let mine_kind = rule.mine.as_deref().and_then(|k| self.cat.building(k));
        // The assembly plant and the assembly it makes (its first output).
        let assembly_kind = rule.assembly.as_deref().and_then(|k| self.cat.building(k));
        let assembly_good = assembly_kind.and_then(|k| {
            self.cat.buildings[k]
                .methods
                .first()
                .and_then(|m| m.outputs.first())
                .map(|(g, _)| *g)
        });
        let mine_resource = mine_kind.and_then(|k| self.cat.buildings[k].resource);
        let ore = mine_kind.and_then(|k| {
            self.cat.buildings[k]
                .methods
                .first()
                .and_then(|m| m.outputs.first())
                .map(|(g, _)| *g)
        });
        // The fissile the plant makes (its first output): the good whose shortage asks for
        // another plant.
        let fuel = plant.and_then(|k| {
            self.cat.buildings[k]
                .methods
                .first()
                .and_then(|m| m.outputs.first())
                .map(|(g, _)| *g)
        });
        // The enrichment: the second technology of the chain, resolved at load.
        let enrichment = self
            .fight
            .as_ref()
            .and_then(|f| f.programme.as_ref())
            .and_then(|p| p.chain.get(1).copied());
        let mut out = Vec::new();
        let mut requests = Vec::new();
        for p in &world.war.nuclear.programmes {
            let ci = usize::from(p.country);
            let (Some(m), Some(c)) = (world.econ.markets.get(ci), countries.get_mut(ci)) else {
                continue;
            };
            let mut q = p.clone();
            q.share = q.share.min(rule.max_share as u16);
            // Last week's purchases, as the market delivered them.
            let delivered = |list: &[(u16, Fixed)]| -> Fixed {
                list.iter()
                    .map(|(g, x)| {
                        *x * m.price[*g as usize]
                            * m.buy_ratio.get(*g as usize).copied().unwrap_or(Fixed::ZERO)
                    })
                    .sum()
            };
            let research = delivered(&p.research);
            let all = delivered(&p.buying);
            q.month = q.month * 3 / 4 + research;
            q.spent += all;
            // This week's money.
            let money = weekly_money(m.gdp_last_year, q.share);
            let ready = warhead.is_some_and(|ty| can_equip(mil, world, ci, ty, 0));
            // FN5: the warheads the cap still allows (`None`: no cap); at the cap the money
            // for the stock is not spent.
            let allowed = self
                .peace
                .warhead_cap
                .then(|| {
                    world
                        .warhead_caps
                        .binary_search_by_key(&p.country, |(k, _)| *k)
                        .ok()
                        .map(|i| world.warhead_caps[i].1)
                })
                .flatten()
                .map(|cap| {
                    let held: Fixed = c
                        .formations
                        .iter()
                        .filter(|f| Some(f.unit) == warhead)
                        .map(|f| f.elements)
                        .sum();
                    (Fixed::from_int(i64::from(cap)) - held).max(Fixed::ZERO)
                });
            let for_stock = if ready {
                money.mul_ratio(i64::from(rule.stock_share), 1000)
            } else {
                Fixed::ZERO
            };
            q.research = basket_buy(&basket, money - for_stock, &m.price);
            q.buying = q.research.clone();
            if let Some(a) = allowed
                && !a.is_positive()
            {
                // At the cap: the open order stops where it is.
                for o in c
                    .queue
                    .iter_mut()
                    .filter(|o| o.unit == rule.warhead && o.ordered > o.delivered)
                {
                    o.ordered = o.delivered;
                    o.buying.clear();
                }
            } else if let (true, Some(ty)) = (ready, warhead) {
                let k = match c
                    .queue
                    .iter()
                    .position(|o| o.unit == rule.warhead && o.ordered > o.delivered)
                {
                    Some(k) => k,
                    None => {
                        c.queue.push(super::state::ForceOrder {
                            unit: rule.warhead.clone(),
                            generation: None,
                            colonial: false,
                            ordered: Fixed::ONE,
                            delivered: Fixed::ZERO,
                            built: Vec::new(),
                            buying: Vec::new(),
                            stalled: 0,
                        });
                        c.queue.len() - 1
                    }
                };
                let o = &mut c.queue[k];
                if o.generation.is_none() {
                    o.generation = self.newest(world, ci, ty);
                }
                if let Some(generation) = o.generation {
                    let per = &mil.spec(ty, generation as usize).equipment;
                    // The order is what the money buys: it grows, by whole warheads, until
                    // what it still lacks is worth at least this week's money for the stock.
                    // The money and what the market delivers (the plants) are the only
                    // ceilings; the order never waits for itself.
                    let lacking = |o: &super::state::ForceOrder| -> Fixed {
                        let left = o.ordered - o.delivered;
                        per.iter()
                            .map(|(g, x)| {
                                (*x * left - held(&o.built, *g)).max(Fixed::ZERO)
                                    * m.price[*g as usize]
                            })
                            .sum()
                    };
                    let unit_value: Fixed =
                        per.iter().map(|(g, x)| *x * m.price[*g as usize]).sum();
                    let short = for_stock - lacking(o);
                    if short.is_positive() && unit_value.is_positive() {
                        o.ordered += Fixed::from_int((short / unit_value).to_int_floor() + 1);
                    }
                    // FN5: never past the cap.
                    if let Some(a) = allowed {
                        o.ordered = o.ordered.min(o.delivered + a);
                    }
                    let left = o.ordered - o.delivered;
                    // What the order still lacks, by good, and its value.
                    let lacks: Vec<(u16, Fixed)> = per
                        .iter()
                        .map(|(g, x)| (*g, (*x * left - held(&o.built, *g)).max(Fixed::ZERO)))
                        .filter(|(_, x)| x.is_positive())
                        .collect();
                    let value: Fixed = lacks.iter().map(|(g, x)| *x * m.price[*g as usize]).sum();
                    o.buying.clear();
                    if value.is_positive() {
                        let scale = (for_stock / value).min(Fixed::ONE);
                        for (g, x) in lacks {
                            let buy = x * scale;
                            if buy.is_positive() {
                                o.buying.push((g, buy));
                                add(&mut q.buying, g, buy);
                            }
                        }
                    }
                }
            }
            // Plants: once enrichment is industrial, a level when there is none, and another
            // when the fissile material runs short; one at a time.
            q.plant_wait = q.plant_wait.saturating_sub(1);
            let industrial = enrichment.is_some_and(|t| {
                world
                    .research
                    .stage
                    .get(ci)
                    .and_then(|s| s.get(t))
                    .is_some_and(|&st| st >= crate::research::Stage::Industrial)
            });
            if let (true, 0, Some(kind)) = (industrial, q.plant_wait, plant) {
                let mine: Vec<usize> = (0..world.econ.regions.len())
                    .filter(|&i| usize::from(world.econ.regions[i].market) == ci)
                    .collect();
                let levels: u32 = mine
                    .iter()
                    .flat_map(|&i| world.econ.regions[i].plants.iter())
                    .filter(|p| usize::from(p.kind) == kind)
                    .map(|p| u32::try_from(p.levels).unwrap_or(0))
                    .sum();
                let queued = m.queue.iter().any(|w| usize::from(w.kind) == kind);
                let short = fuel.is_some_and(|g| {
                    m.buy_ratio.get(g as usize).copied().unwrap_or(Fixed::ONE)
                        < Fixed::from_ratio(i64::from(rule.plant_shortage), 1000)
                });
                if !queued && (levels == 0 || (short && ready)) {
                    let at = mine
                        .iter()
                        .copied()
                        .filter(|&i| !world.econ.regions[i].colony)
                        .max_by_key(|&i| {
                            (world.econ.regions[i].population(), std::cmp::Reverse(i))
                        });
                    if let Some(r) = at {
                        requests.push((p.country, r as u32, kind as u16));
                        q.plant_wait = rule.plant_weeks;
                    }
                } else if let (Some(mk), Some(res), Some(g)) = (mine_kind, mine_resource, ore)
                    && levels > 0
                    && q.plant_wait == 0
                    && !m.queue.iter().any(|w| usize::from(w.kind) == mk)
                    && m.buy_ratio.get(g as usize).copied().unwrap_or(Fixed::ONE)
                        < Fixed::from_ratio(i64::from(rule.mine_shortage), 1000)
                {
                    // U1: a mine in a deposit already found and not yet full, at home first,
                    // then in a colony; the largest room left.
                    let room = |i: usize| -> i64 {
                        let r = &world.econ.regions[i];
                        let ceiling: i64 = r
                            .deposits
                            .iter()
                            .filter(|(x, found, _)| *x == res && *found <= year)
                            .map(|(_, _, c)| *c)
                            .sum();
                        let built: i64 = r
                            .plants
                            .iter()
                            .filter(|p| usize::from(p.kind) == mk)
                            .map(|p| p.levels)
                            .sum();
                        ceiling - built
                    };
                    let at = mine
                        .iter()
                        .copied()
                        .filter(|&i| room(i) > 0)
                        .max_by_key(|&i| {
                            (!world.econ.regions[i].colony, room(i), std::cmp::Reverse(i))
                        });
                    if let Some(r) = at {
                        requests.push((p.country, r as u32, mk as u16));
                        q.plant_wait = rule.plant_weeks;
                    }
                } else if let (Some(ak), Some(g)) = (assembly_kind, assembly_good)
                    && levels > 0
                    && ready
                    && q.plant_wait == 0
                    && !m.queue.iter().any(|w| usize::from(w.kind) == ak)
                {
                    // The assembly: a plant once the cores run and the bomb can be built, and
                    // another when the market delivers too few assemblies.
                    let assembly_levels: i64 = mine
                        .iter()
                        .flat_map(|&i| world.econ.regions[i].plants.iter())
                        .filter(|p| usize::from(p.kind) == ak)
                        .map(|p| p.levels)
                        .sum();
                    let short = m.buy_ratio.get(g as usize).copied().unwrap_or(Fixed::ONE)
                        < Fixed::from_ratio(i64::from(rule.assembly_shortage), 1000);
                    if assembly_levels == 0 || short {
                        let at = mine
                            .iter()
                            .copied()
                            .filter(|&i| !world.econ.regions[i].colony)
                            .max_by_key(|&i| {
                                (world.econ.regions[i].population(), std::cmp::Reverse(i))
                            });
                        if let Some(r) = at {
                            requests.push((p.country, r as u32, ak as u16));
                            q.plant_wait = rule.plant_weeks;
                        }
                    }
                }
            }
            out.push(q);
        }
        (out, requests)
    }

    /// Men a mobilization can still take (`Switches::call_up_from_all`), [`call_up_room`].
    fn men_to_call(&self, world: &GameWorld, ci: usize, formations: &[Formation]) -> u64 {
        men_left(&self.military, &self.peace, world, ci, formations)
    }

    /// AE1a: the share under arms in peace of each country with an army and not born during the
    /// campaign (its share is one of these medians already), by its military law.
    fn shares_under_arms(
        &self,
        world: &GameWorld,
        rule: &super::founding::FoundingRule,
    ) -> super::founding::Shares {
        let mil = &self.military;
        let armies = world
            .war
            .countries
            .iter()
            .enumerate()
            .filter_map(|(ci, c)| {
                let mine = c
                    .formations
                    .iter()
                    .filter(|f| super::founding::standing(mil, f));
                let under_arms: i64 = mine.map(|f| men(mil, f)).sum();
                if under_arms <= 0 || super::founding::born(world, ci) {
                    return None;
                }
                let of_age = self.men_of_service_age(world, ci);
                (of_age > 0).then(|| {
                    let share = Fixed::from_ratio(under_arms, of_age as i64);
                    (self.conscription(world, ci), share)
                })
            });
        super::founding::Shares::of(rule, armies)
    }

    /// Men of service age in the metropole: the army in peace is drawn from them.
    fn men_of_service_age(&self, world: &GameWorld, country: usize) -> u64 {
        men_of_service_age(&self.military.rules, world, country)
    }

    fn can_equip(&self, world: &GameWorld, country: usize, ty: u16, generation: usize) -> bool {
        can_equip(&self.military, world, country, ty, generation)
    }

    /// Moves a share of each formation to the next generation it can equip, as far as `money`
    /// (the room left over the replacement weeks) pays for the equipment the newer generation
    /// needs beyond what the men bring. The moved elements keep their equipment and training;
    /// what they lack is bought as replacement, over the following weeks. A generation that
    /// enters a capped category (the infantry from lorries to armoured carriers) moves only as
    /// far as `cap_room` has room.
    #[allow(clippy::too_many_arguments)]
    fn modernize(
        &self,
        world: &GameWorld,
        ci: usize,
        c: &mut CountryWar,
        mut money: Fixed,
        prices: &[Fixed],
        mut class_room: Option<(Fixed, Fixed)>,
        cap_room: &mut super::arms::CapRoom,
    ) {
        let mil = &self.military;
        let per_week = Fixed::from_ratio(1, 52 * i64::from(self.peace.modernize_years.max(1)));
        let n = c.formations.len();
        for i in 0..n {
            if !money.is_positive() {
                break;
            }
            let f = &c.formations[i];
            if f.called_up || !f.elements.is_positive() {
                continue;
            }
            // FN4: a ship or an aircraft stays in the generation it was built in; it is replaced.
            if self
                .peace
                .aging
                .as_ref()
                .is_some_and(|a| a.life(mil.types[f.unit as usize].domain).is_some())
            {
                continue;
            }
            let next = f.generation as usize + 1;
            if next >= mil.types[f.unit as usize].generations.len()
                || !self.can_equip(world, ci, f.unit, next)
            {
                continue;
            }
            let old = &mil.spec(f.unit, f.generation as usize).equipment;
            let new = &mil.spec(f.unit, next).equipment;
            let extra: Vec<(u16, Fixed)> = new
                .iter()
                .map(|(g, q)| {
                    let had = old
                        .iter()
                        .find(|(k, _)| k == g)
                        .map_or(Fixed::ZERO, |e| e.1);
                    (*g, (*q - had).max(Fixed::ZERO))
                })
                .collect();
            let unit_cost: Fixed = extra.iter().map(|(g, q)| *q * prices[*g as usize]).sum();
            let mut moved = f.elements * per_week;
            if unit_cost.is_positive() {
                moved = moved.min(money / unit_cost);
            }
            let (was, will) = (
                super::ai_orders::category_at(mil, f.unit, Some(f.generation)),
                super::ai_orders::category_at(mil, f.unit, Some(next as u8)),
            );
            if was != will {
                moved = cap_room.take(will, moved);
            }
            // A newer generation on another class of mobility (the mechanized infantry from
            // lorries to tracks) moves only as far as the composition's target of that class
            // has room: the modernization does not overfill a bucket the conversions keep.
            let (from_class, to_class) = (
                mil.spec(f.unit, f.generation as usize).mobility,
                mil.spec(f.unit, next).mobility,
            );
            if let Some((rw, rt)) = class_room.as_mut()
                && from_class != to_class
            {
                let room = match to_class {
                    Mobility::Wheeled => Some(rw),
                    Mobility::Tracked => Some(rt),
                    _ => None,
                };
                if let Some(room) = room {
                    moved = moved.min(*room);
                    *room -= moved.max(Fixed::ZERO);
                }
            }
            if !moved.is_positive() {
                continue;
            }
            money -= moved * unit_cost;
            let share = moved / f.elements;
            let f = &mut c.formations[i];
            let carried: Vec<(u16, Fixed)> =
                f.equipment.iter().map(|(g, q)| (*g, *q * share)).collect();
            for (e, (_, q)) in f.equipment.iter_mut().zip(&carried) {
                e.1 -= *q;
            }
            f.elements -= moved;
            let (unit, colonial, training, raised) = (f.unit, f.colonial, f.training, f.raised);
            let to = match c.formations.iter().position(|g| {
                g.unit == unit
                    && g.generation as usize == next
                    && g.colonial == colonial
                    && !g.called_up
                    && g.raised == raised
            }) {
                Some(j) => j,
                None => {
                    c.formations.push(Formation {
                        unit,
                        generation: next as u8,
                        elements: Fixed::ZERO,
                        colonial,
                        called_up: false,
                        equipment: Vec::new(),
                        training,
                        raised,
                    });
                    c.formations.len() - 1
                }
            };
            let t = &mut c.formations[to];
            let total = t.elements + moved;
            t.training = (t.training * t.elements + training * moved) / total;
            t.elements = total;
            for (g, q) in carried {
                add(&mut t.equipment, g, q);
            }
        }
        c.formations
            .retain(|f| f.elements.is_positive() || f.called_up);
    }

    fn newest(&self, world: &GameWorld, country: usize, ty: u16) -> Option<u8> {
        newest_generation(&self.military, world, country, ty)
    }

    /// Ships, aircraft and strategic forces whose equipment is complete join the forces, with
    /// their crews untrained: aircraft one by one, ships and strategic forces the whole order at
    /// once; orders fully delivered leave the queue.
    fn deliver(&self, c: &mut CountryWar) {
        let mil = &self.military;
        let mut done = Vec::new();
        for k in 0..c.queue.len() {
            let o = &c.queue[k];
            let (Some(ty), Some(generation)) = (mil.unit(&o.unit), o.generation) else {
                continue;
            };
            if mil.types[ty as usize].domain == Domain::Land {
                continue;
            }
            let per = &mil.spec(ty, generation as usize).equipment;
            // Whole elements still to deliver, the last one perhaps a part.
            let left = (o.ordered - o.delivered + Fixed::from_raw(Fixed::SCALE - 1)).to_int_floor();
            let ready = per
                .iter()
                .filter(|(_, q)| q.is_positive())
                .map(|(g, q)| (held(&o.built, *g) / *q).to_int_floor())
                .min()
                .unwrap_or(left)
                .min(left);
            // Ships and strategic forces are built side by side and join together at the end
            // of their build weeks; aircraft leave the line one by one, and so do the
            // programme's warheads (a core with its assembly is a warhead).
            let one_by_one = mil.types[ty as usize].domain == Domain::Air
                || self.programme_unit() == Some(o.unit.as_str());
            let ready = if one_by_one || ready >= left {
                ready
            } else {
                0
            };
            if ready <= 0 {
                continue;
            }
            let n = Fixed::from_int(ready).min(o.ordered - o.delivered);
            let equipment: Vec<(u16, Fixed)> = per.iter().map(|(g, q)| (*g, *q * n)).collect();
            let o = &mut c.queue[k];
            for (g, q) in &equipment {
                if let Ok(i) = o.built.binary_search_by_key(g, |(k, _)| *k) {
                    o.built[i].1 = (o.built[i].1 - *q).max(Fixed::ZERO);
                }
            }
            o.delivered += n;
            let colonial = o.colonial;
            if o.delivered >= o.ordered {
                done.push(k);
            }
            join(
                c,
                (ty, generation, colonial, false),
                n,
                Fixed::ZERO,
                equipment,
            );
        }
        for k in done.into_iter().rev() {
            let o = c.queue.remove(k);
            // What was built beyond the last element goes to the depot.
            for (g, q) in o.built {
                if q.is_positive() {
                    add(&mut c.depot, g, q);
                }
            }
        }
    }

    /// Pays the orders from `money`, the military budget left this week once the needs are
    /// paid, in the order they were placed. Land orders raise a class of men this week, as far
    /// as the money pays the replacement of their equipment over `replace_weeks`; the others
    /// draw on the depot and buy this week's part of their equipment. Returns what is left.
    fn place_orders(
        &self,
        world: &GameWorld,
        ci: usize,
        c: &mut CountryWar,
        mut money: Fixed,
        prices: &[Fixed],
    ) -> Fixed {
        let mil = &self.military;
        let weeks = i64::from(self.peace.replace_weeks.max(1));
        let mut raised = Vec::new();
        let CountryWar { queue, depot, .. } = c;
        let programme_unit = self.programme_unit();
        for o in queue.iter_mut() {
            // The nuclear programme pays its warhead order itself, outside the budget. When the
            // programme ends (or its share is nothing), the order waits with what it holds: the
            // budget does not buy it, and nothing is lost.
            if programme_unit == Some(o.unit.as_str()) {
                continue;
            }
            o.buying.clear();
            let Some(ty) = mil.unit(&o.unit) else {
                continue;
            };
            if o.generation.is_none() {
                o.generation = self.newest(world, ci, ty);
            }
            let Some(generation) = o.generation else {
                continue;
            };
            if !money.is_positive() {
                continue;
            }
            let per = &mil.spec(ty, generation as usize).equipment;
            let unit_cost: Fixed = per.iter().map(|(g, q)| *q * prices[*g as usize]).sum();
            let left = o.ordered - o.delivered;
            if mil.types[ty as usize].domain == Domain::Land {
                let pace = o.ordered / i64::from(self.peace.raise_weeks.max(1));
                let mut n = pace.min(left);
                if unit_cost.is_positive() {
                    n = n.min(money * weeks / unit_cost);
                }
                if !n.is_positive() {
                    continue;
                }
                money -= n * unit_cost / weeks;
                o.delivered += n;
                raised.push(((ty, generation, o.colonial, true), n));
            } else {
                // This week's part of the whole order, short of what is built: from the depot
                // first, the rest bought. The depot does not shorten the build, it pays for it.
                let build = i64::from(self.peace.build_weeks(&mil.types[ty as usize].key));
                for (g, q) in per {
                    let want = (*q * left - held(&o.built, *g)).max(Fixed::ZERO);
                    let mut pace = (*q * o.ordered / build).min(want);
                    if let Ok(i) = depot.binary_search_by_key(g, |(k, _)| *k) {
                        let take = pace.min(depot[i].1);
                        if take.is_positive() {
                            depot[i].1 -= take;
                            add(&mut o.built, *g, take);
                            pace -= take;
                        }
                    }
                    let p = prices[*g as usize];
                    if !pace.is_positive() || !p.is_positive() {
                        continue;
                    }
                    let q = pace.min(money / p);
                    if q.is_positive() {
                        money -= q * p;
                        add(&mut o.buying, *g, q);
                    }
                }
            }
        }
        for (key, n) in raised {
            // Recruits report untrained and without equipment: the depot and the replacement
            // purchases equip them.
            join(c, key, n, Fixed::ZERO, Vec::new());
        }
        c.queue
            .retain(|o| o.delivered < o.ordered || o.built.iter().any(|(_, q)| q.is_positive()));
        money
    }

    #[allow(clippy::too_many_arguments)]
    fn country_week(
        &self,
        ctx: &TickCtx,
        world: &GameWorld,
        ci: usize,
        cw: &CountryWar,
        shares: Option<&super::founding::Shares>,
        standards: Option<&super::training::Standards>,
        level: Option<u8>,
    ) -> CountryWeek {
        let mil = &self.military;
        let rules = &mil.rules;
        let mut c = cw.clone();
        // The level of mobilization, with the switch on; `mobilized` is then a level above 0.
        let levels = self.peace.mobilization.as_ref().zip(level);
        if let Some((_, l)) = levels {
            c.mobilized = l > 0;
        }
        // The ministry of peace stops for a mobilization; with the levels, from one of them up.
        let suspended = levels.map_or(c.mobilized, |(r, l)| l >= r.suspends_from);
        // D1: the installment of a country still bringing its reservists home.
        let mut demob_step: Option<u64> = None;
        // MU1: the week's ammunition over what the front asked for, with the depot's.
        let mut fill: Option<Fixed> = None;
        let mut ordered: Option<FolderOrders> = None;
        let mut conversions: Vec<super::composition::Conversion> =
            world.war.composition.of(ci as u16).cloned().collect();
        let Some(m) = world.econ.markets.get(ci) else {
            return (c, conversions, None, None, None, None);
        };
        let newest = |ty: u16| self.newest(world, ci, ty);
        // The player's orders stay within the caps by type it did not confirm passing (AL3).
        if let Some(arms) = &self.arms
            && world
                .countries
                .iter()
                .position(|(id, _)| Some(id) == world.player)
                == Some(ci)
            && let Some((_, s)) = world.countries.iter().nth(ci)
        {
            super::arms::cut_orders(arms, mil, world, ci, &s.tag, &mut c);
        }
        // What the caps by type leave for the conversions and the modernization of any country
        // (`Switches::caps_bind_conversions`); those under way stop at a cap that came into force.
        let mut cap_room = match (&self.arms, world.countries.iter().nth(ci)) {
            (Some(arms), Some((_, s))) => {
                super::arms::CapRoom::of(arms, mil, world, ci, &s.tag, &c)
            }
            _ => super::arms::CapRoom::default(),
        };
        cap_room.cut_conversions(mil, &mut conversions);
        // The reserve by cohort (item 9), with the switch on: the country's, or made the first
        // week from its reserve of 1925, the same men in all.
        let tag = world
            .countries
            .iter()
            .nth(ci)
            .map(|(_, s)| s.tag.clone())
            .unwrap_or_default();
        // Made this week: its youngest cohort is already last year's class.
        let fresh = world.war.reserve.of(ci as u16).is_none();
        let mut res = self.peace.reserve_cohorts.as_ref().map(|r| {
            let mut x = world.war.reserve.of(ci as u16).cloned().unwrap_or_else(|| {
                let months = r.months_1925(&tag, self.conscription(world, ci));
                super::reserve::CountryReserve {
                    country: ci as u16,
                    service_months: months,
                    serving_months: months,
                    cohorts: super::reserve::initial(
                        c.reserve,
                        r.years(&tag),
                        ctx.date.year,
                        // GV3: the reservists were trained as the army they left.
                        standards.and_then(|s| s.of(ci)).unwrap_or(Fixed::ONE),
                        r.training_loss,
                    ),
                }
            });
            if x.service_months > 0 {
                x.service_months = x.service_months.clamp(r.min_months, r.max_months);
            }
            x
        });
        if let Some(r) = &res {
            c.reserve = r.men();
        }
        // January: a longer service reaches the army a year at a time; the months it grew keep
        // that share of the class on.
        let mut kept = 0u16;
        if ctx.date.month == 1
            && ctx.date.day <= 7
            && !suspended
            && !fresh
            && let Some(r) = res.as_mut()
        {
            kept = super::reserve::serving_moves(r);
        }
        // The standard of 1925 (IA10): the share of the full land equipment each formation is
        // made good to, from the purchases and from the depot.
        let keep = |f: &super::state::Formation| -> Fixed {
            match &self.peace.standard {
                Some(st) if mil.types[f.unit as usize].domain == Domain::Land => {
                    st.of(world, ci, f.unit, f.generation)
                }
                _ => Fixed::ONE,
            }
        };
        // 1. Last week's purchases make good the equipment, to each formation by what it lacks.
        for (g, q) in &cw.repair {
            let got = *q * m.buy_ratio.get(*g as usize).copied().unwrap_or(Fixed::ZERO);
            let lacks: Vec<Fixed> = c
                .formations
                .iter()
                .map(|f| {
                    let spec = mil.spec(f.unit, f.generation as usize);
                    let want = spec
                        .equipment
                        .iter()
                        .find(|(k, _)| k == g)
                        .map_or(Fixed::ZERO, |(_, per)| *per * f.elements * keep(f));
                    let have = f
                        .equipment
                        .iter()
                        .find(|(k, _)| k == g)
                        .map_or(Fixed::ZERO, |e| e.1);
                    (want - have).max(Fixed::ZERO)
                })
                .collect();
            let total: Fixed = lacks.iter().copied().sum();
            if !total.is_positive() {
                continue;
            }
            for (f, lack) in c.formations.iter_mut().zip(&lacks) {
                if lack.is_positive() {
                    add(&mut f.equipment, *g, got.mul_div(*lack, total).min(*lack));
                }
            }
        }
        // Equipment bought above the needs goes to the depot (the war reserve); formations that
        // lack equipment draw on it before anything is bought for them: reservists called up,
        // a force moving to a newer generation, and the week's wear.
        for (g, q) in &cw.upgrade {
            let got = *q * m.buy_ratio.get(*g as usize).copied().unwrap_or(Fixed::ZERO);
            add(&mut c.depot, *g, got);
        }
        // MU1: at war on land, the depot makes up the ammunition the market did not deliver; the
        // purchases for the depot itself are not the front's order.
        let ammo = rules.ammunition;
        if self.peace.depot_ammunition && self.fight.is_some() && in_a_war(world, ci) {
            // `c.depot` already holds the week's purchases for it.
            let stock = held(&c.depot, ammo);
            if let Some(r) = front_ammunition(cw, &m.buy_ratio, ammo, stock) {
                if let Some(e) = c.depot.iter_mut().find(|e| e.0 == ammo) {
                    e.1 -= r.drawn;
                }
                fill = Some(r.share());
            }
        }
        if !c.depot.is_empty() {
            for f in &mut c.formations {
                let k = keep(f);
                for (g, per) in &mil.spec(f.unit, f.generation as usize).equipment {
                    let have = f
                        .equipment
                        .iter()
                        .find(|(k, _)| k == g)
                        .map_or(Fixed::ZERO, |e| e.1);
                    let lack = *per * f.elements * k - have;
                    if !lack.is_positive() {
                        continue;
                    }
                    if let Ok(i) = c.depot.binary_search_by_key(g, |(k, _)| *k) {
                        let take = lack.min(c.depot[i].1);
                        if take.is_positive() {
                            c.depot[i].1 -= take;
                            add(&mut f.equipment, *g, take);
                        }
                    }
                }
            }
        }
        // Orders (slice A2): last week's purchases go to what is being built, and whatever is
        // complete joins the forces.
        for o in &mut c.queue {
            for (g, q) in std::mem::take(&mut o.buying) {
                let got = q * m.buy_ratio.get(g as usize).copied().unwrap_or(Fixed::ZERO);
                add(&mut o.built, g, got);
            }
        }
        self.deliver(&mut c);
        // 2. Training rises a week at a time toward complete, over the type's training weeks; on
        // land toward the army's standard with GV3.
        let standard = standards.and_then(|s| s.of(ci)).unwrap_or(Fixed::ONE);
        train(mil, &mut c, standard);
        // Wear: the catalogue's maintenance share a week, about a tenth of the value a year, in
        // the formations and in the depot alike.
        for f in &mut c.formations {
            for e in &mut f.equipment {
                e.1 -= e.1 * rules.maintenance;
            }
        }
        for e in &mut c.depot {
            e.1 -= e.1 * rules.maintenance;
        }
        // 3. The reserve reports when mobilized, a share each week; goes back when demobilized.
        // With the levels, up to the level's share; past it by a tenth, the excess goes home.
        let called_now = super::levels::called_men(mil, &c);
        let goal = levels
            .filter(|(r, l)| (1..r.top()).contains(l))
            .map(|(r, l)| r.target(l, called_now, c.reserve));
        let excess = goal.is_some_and(|g| called_now > g + g / 10);
        if c.mobilized && !excess && c.reserve > 0 {
            if let Some(inf) = self
                .infantry
                .filter(|_| goal.is_none_or(|g| g > called_now))
            {
                let weeks = u64::from(rules.reserve.call_up_weeks.max(1));
                let mut n = (c.reserve / weeks).max(1000).min(c.reserve);
                if let Some(g) = goal {
                    n = n.min(g - called_now);
                }
                // OB1 B: no more men than the depot equips; their kit goes with them.
                let spec = mil.spec(inf, 0);
                if self.peace.call_up_by_kit {
                    n = n.min(kit_men(&spec.equipment, &c.depot, spec.men));
                }
                // No more than the men of the metropole not yet in uniform.
                if self.peace.call_up_from_all {
                    n = n.min(self.men_to_call(world, ci, &c.formations));
                }
                // By cohort, the youngest first, each with its training; else the 1925 rule.
                let mut training = Fixed::from_ratio(i64::from(rules.reserve.training), 1000);
                if let Some(r) = res.as_mut() {
                    let (got, t) = super::reserve::call(r, n);
                    n = got;
                    training = t;
                }
                c.reserve -= n;
                let add_elements = Fixed::from_ratio(n as i64, 1000);
                let mut kit: Vec<(u16, Fixed)> = Vec::new();
                if self.peace.call_up_by_kit && n > 0 {
                    let elements = Fixed::from_ratio(n as i64, i64::from(spec.men.max(1)));
                    for &(g, q) in &spec.equipment {
                        if let Ok(i) = c.depot.binary_search_by_key(&g, |(k, _)| *k) {
                            let take = (q * elements).min(c.depot[i].1);
                            c.depot[i].1 -= take;
                            kit.push((g, take));
                        }
                    }
                }
                match c.formations.iter_mut().find(|f| f.called_up) {
                    Some(f) => {
                        let all = f.elements + add_elements;
                        if all.is_positive() {
                            f.training = (f.training * f.elements + training * add_elements) / all;
                        }
                        f.elements = all;
                        for (g, q) in &kit {
                            add(&mut f.equipment, *g, *q);
                        }
                    }
                    None => c.formations.push(Formation {
                        unit: inf,
                        generation: 0,
                        elements: add_elements,
                        colonial: false,
                        called_up: true,
                        equipment: kit,
                        training,
                        raised: false,
                    }),
                }
            }
        } else if !c.mobilized || excess {
            let called: i64 = c
                .formations
                .iter()
                .filter(|f| f.called_up)
                .map(|f| men(mil, f))
                .sum();
            // What goes home: all of them, or down to the level.
            let leaving = called - goal.filter(|_| excess).unwrap_or(0) as i64;
            // D1: in equal installments a month, the first in the first week of the month after
            // the war; off, all in this week.
            let back = match self.peace.demob.as_ref().filter(|_| called > 0) {
                Some(rule) => {
                    let step = world
                        .war_demob
                        .of(ci as u16)
                        .unwrap_or_else(|| super::demob::installment(leaving as u64, rule.months));
                    demob_step = Some(step);
                    if ctx.date.day <= 7 && world.war_demob.of(ci as u16).is_some() {
                        leaving.min(step as i64)
                    } else {
                        0
                    }
                }
                None => leaving,
            };
            c.reserve += back.max(0) as u64;
            if let Some(r) = res.as_mut() {
                let called: Vec<&Formation> = c.formations.iter().filter(|f| f.called_up).collect();
                let elements: Fixed = called.iter().map(|f| f.elements).sum();
                let training = if elements.is_positive() {
                    called
                        .iter()
                        .map(|f| f.training * f.elements)
                        .sum::<Fixed>()
                        / elements
                } else {
                    Fixed::ZERO
                };
                if back > 0 || self.peace.demob.is_none() {
                    super::reserve::back(r, back.max(0) as u64, ctx.date.year, training);
                }
            }
            if back >= called {
                c.formations.retain(|f| !f.called_up);
                demob_step = None;
            } else if back > 0 {
                // The installment leaves every called-up formation in proportion.
                for f in c.formations.iter_mut().filter(|f| f.called_up) {
                    f.elements -= f.elements.mul_ratio(back, called);
                }
            }
        }
        // 4. Once a year, the size in peace follows the men of service age and the law.
        let new_year = ctx.date.month == 1 && ctx.date.day <= 7;
        // The composition of the forces, once a year, while the war is switched on.
        if new_year
            && self.fight.is_some()
            && let Some(rule) = &self.peace.composition
        {
            super::composition::compose(
                mil,
                rule,
                ci as u16,
                &c,
                world.war.composition.fixed_of(ci as u16),
                &newest,
                &mut cap_room,
                &mut conversions,
            );
        }
        if new_year && self.peace.peace_size == PeaceSize::ShareOfServiceAge && !suspended {
            let of_age = self.men_of_service_age(world, ci);
            // AE1a: a country born during the campaign raises its army.
            let founding = (self.peace.founding.as_ref())
                .zip(shares)
                .filter(|_| super::founding::born(world, ci));
            // Forces raised by an order stay outside the size in peace, and so do the colonial
            // ones: a colonial army was set by the metropole's budget and policy, not by its
            // men of service age (scaled by them, the colonies lost hands as the metropole
            // grew: docs/war.pt-BR.md, "Forças em paz").
            let land = |f: &Formation| super::founding::standing(mil, f);
            let land_men: i64 = c
                .formations
                .iter()
                .filter(|f| land(f))
                .map(|f| men(mil, f))
                .sum();
            let law = self.conscription(world, ci);
            let measure = of_age > 0 && c.peace_share == Fixed::ZERO;
            if measure {
                let goal = founding.and_then(|(rule, shares)| shares.goal(rule, law));
                c.peace_share = match self.peace.share_override.iter().find(|(t, _)| *t == tag) {
                    _ if goal.is_some() => goal.map_or(Fixed::ZERO, |g| g.0),
                    Some((_, pm)) => Fixed::from_ratio(i64::from(*pm), 1000),
                    None => Fixed::from_ratio(land_men, of_age as i64),
                };
                c.law_then = law;
            }
            if of_age > 0 && (founding.is_some() || (!measure && land_men > 0)) {
                let mut target = c.peace_share * of_age as i64;
                if let Some(bc) = self.peace.by_class.as_ref() {
                    target = by_class(
                        bc,
                        self.peace.reserve_cohorts.as_ref(),
                        res.as_ref().map(|r| r.serving_months),
                        &tag,
                        (law, c.law_then),
                        (of_age, mil.rules.service_age),
                        target,
                        land_men,
                    );
                } else {
                    if self.peace.law_scaling && c.law_then > 0 && law > 0 {
                        target = target.mul_ratio(i64::from(law), i64::from(c.law_then));
                    }
                    // A longer service keeps more classes under arms at once: the peace army
                    // grows by the months over those of 1925 (item 9, `SetServiceMonths`).
                    if let (Some(rule), Some(r)) =
                        (self.peace.reserve_cohorts.as_ref(), res.as_ref())
                    {
                        let then = rule.months_1925(&tag, c.law_then);
                        if then > 0 && r.serving_months > 0 {
                            target = target.mul_ratio(i64::from(r.serving_months), i64::from(then));
                        }
                    }
                }
                // AE1a: below its goal, a new army takes a class each January: the one the law
                // calls, or a year's volunteers.
                let first = founding.filter(|_| land_men == 0).and(self.infantry);
                if let Some((rule, _)) = founding {
                    let here = Fixed::from_int(land_men);
                    let goal = match self.peace.by_class.as_ref() {
                        Some(bc) => {
                            by_class_parts(
                                bc,
                                self.peace.reserve_cohorts.as_ref(),
                                res.as_ref().map(|r| r.serving_months),
                                &tag,
                                (law, c.law_then),
                                (of_age, mil.rules.service_age),
                                c.peace_share * of_age as i64,
                                land_men,
                            )
                            .target
                        }
                        None => target,
                    };
                    let joined = here + super::founding::volunteers(rule, goal);
                    if goal > here {
                        target = match self.peace.by_class {
                            Some(_) => target.max(goal.min(joined)),
                            None => goal.min(joined),
                        };
                    }
                }
                // The first class forms infantry, if the country can equip it.
                let recruits = first
                    .filter(|&inf| self.can_equip(world, ci, inf, 0))
                    .map(|inf| Formation {
                        unit: inf,
                        generation: 0,
                        elements: target / i64::from(mil.spec(inf, 0).men.max(1)),
                        colonial: false,
                        called_up: false,
                        equipment: Vec::new(),
                        training: Fixed::ZERO,
                        raised: false,
                    });
                // What the budget weighs: the army there is, or the first class.
                let weighed = recruits.as_ref().map_or(land_men, |f| men(mil, f));
                // OB1 A: no more men than the budget pays; those who serve complete their term.
                if let Some(cap) = self.peace.budget.as_ref() {
                    let upkeep = land_upkeep(
                        mil,
                        self.peace.upkeep_scale,
                        c.formations.iter().filter(|f| land(f)).chain(&recruits),
                        &m.price,
                    );
                    let (young, old) = mil.rules.service_age;
                    let class = of_age as i64 / i64::from(old.saturating_sub(young).max(1));
                    let months = res.as_ref().map_or(0, |r| r.serving_months);
                    // OB1b: the men and the pay the treasury's payroll counts.
                    let politics = self.politics.as_deref();
                    let paid = super::conscript::cap_reads(
                        cap,
                        mil,
                        &self.peace,
                        politics,
                        world,
                        ci,
                        ctx.date,
                    );
                    let (cap, workers, drafted) = paid.unwrap_or_else(|| {
                        let drafted = class * i64::from(law.max(0)) / 1000;
                        (cap.clone(), m.gov_workers, drafted)
                    });
                    let pay = self.peace.conscript_pay.as_ref();
                    let mut ranks = ranks(&cap, pay, weighed, drafted, months);
                    if recruits.is_some() {
                        // Nobody serves yet: no term to complete.
                        ranks.step = weighed;
                    }
                    target = budget_target(
                        &cap,
                        target,
                        &ranks,
                        upkeep,
                        (m.budget.payroll, workers),
                        m.gdp_last_year,
                    );
                }
                if land_men > 0 {
                    let factor = target / land_men;
                    for f in c.formations.iter_mut().filter(|f| land(f)) {
                        f.elements *= factor;
                        // Recruits join untrained: the average falls by the share they are.
                        if factor > Fixed::ONE {
                            f.training /= factor;
                        }
                    }
                } else if let Some(mut f) = recruits {
                    f.elements = target / i64::from(mil.spec(f.unit, 0).men.max(1));
                    if men(mil, &f) > 0 {
                        c.formations.push(f);
                    }
                }
            }
        }
        // Item 16: an occupier without a player orders garrison formations to cover a garrison
        // that has been short for some weeks (`occupation::garrison_order`).
        if let Some(k) = self.fight.as_ref().and_then(|f| f.conduct.as_ref())
            && world
                .countries
                .iter()
                .position(|(id, _)| Some(id) == world.player)
                != Some(ci)
            && let Some(o) =
                super::occupation::garrison_order(&k.rules.occupation, mil, world, ci, &c)
        {
            c.queue.push(o);
        }
        // The class that ends its service joins the reserve each January with the training it
        // had: the men under arms in peace over the months of service, a year's worth.
        if new_year
            && !suspended
            && !fresh
            && let (Some(rule), Some(r)) = (self.peace.reserve_cohorts.as_ref(), res.as_mut())
        {
            let serving: Vec<&Formation> = c
                .formations
                .iter()
                .filter(|f| {
                    mil.types[f.unit as usize].domain == Domain::Land
                        && !f.called_up
                        && !f.raised
                        && !f.colonial
                })
                .collect();
            let under_arms: i64 = serving.iter().map(|f| men(mil, f)).sum();
            let elements: Fixed = serving.iter().map(|f| f.elements).sum();
            let training = if elements.is_positive() {
                serving
                    .iter()
                    .map(|f| f.training * f.elements)
                    .sum::<Fixed>()
                    / elements
            } else {
                Fixed::ZERO
            };
            let class = if r.serving_months > 0 {
                (under_arms.max(0) as u64) * u64::from(12u16.saturating_sub(kept))
                    / u64::from(r.serving_months)
            } else {
                0
            };
            // The class that leaves is at most the men the law took of it: the rest of the army
            // is its cadre, which stays.
            let law = self.conscription(world, ci);
            let class = if self.peace.call_up_from_all && law > 0 {
                let taken = drafted_class(
                    self.men_of_service_age(world, ci),
                    mil.rules.service_age,
                    law,
                );
                class.min(taken)
            } else {
                class
            };
            super::reserve::year_passes(r, rule, rule.years(&tag), ctx.date.year, class, training);
        }
        // 5. This week's orders. The military budget is the part of the goods budget that is not
        // the civilian basket's, as before the forces. It pays first what the forces consume and
        // what makes good their equipment; with room left, part of the force moves to a newer
        // generation, and what is still left buys equipment above the needs.
        // The ceiling of lever D3: the military share the government fixed, or the basket's.
        let room = crate::econ::public::military_room(m, &self.cat);
        // FN6 (`Switches::officer_school`): the staff school the government funds takes its
        // share of the room first, bought in services; the forces have the rest.
        let school = mil
            .rules
            .command
            .school
            .as_ref()
            .zip(world.war_levers.officer_school_of(ci as u16))
            .and_then(|(rule, share)| {
                let g = self.cat.good(&rule.good)?;
                let money = room.max(Fixed::ZERO).mul_ratio(i64::from(share), 1000);
                let price = m.price[usize::from(g)];
                (money.is_positive() && price.is_positive()).then_some((g, money, money / price))
            });
        let room = room - school.map_or(Fixed::ZERO, |(_, money, _)| money);
        let weeks = i64::from(self.peace.replace_weeks.max(1));
        let price = |list: &[(u16, Fixed)]| -> Fixed {
            list.iter().map(|(g, q)| *q * m.price[*g as usize]).sum()
        };
        // At war on land (`Switches::war`), the forces order the ammunition of combat.
        let combat = self.fight.is_some() && in_a_war(world, ci);
        let needs = |c: &CountryWar| needs_of(mil, &self.peace, c, combat, Some((world, ci)));
        let (first, _) = needs(&c);
        let mut spare = room - price(&first);
        // The room over the needs: what goes to the depot when nothing else takes it.
        let surplus = spare;
        let before: Vec<(Fixed, Fixed)> = c
            .queue
            .iter()
            .map(|o| (o.delivered, o.built.iter().map(|(_, q)| *q).sum()))
            .collect();
        // Whether the orders were paid at all this week: without room even their generation is
        // not laid down, and the week still counts as stalled.
        let paid = spare.is_positive();
        if paid && !c.queue.is_empty() {
            spare = self.place_orders(world, ci, &mut c, spare, &m.price);
        }
        // The conversions of the composition, from what the orders left; without it they wait,
        // and count the week as stalled.
        if !conversions.is_empty() {
            spare = super::composition::convert_week(
                mil,
                &mut c,
                &mut conversions,
                spare,
                &m.price,
                self.peace.raise_weeks,
                self.peace.replace_weeks,
                self.peace.conversion_keeps_men,
                &newest,
            );
        }
        // Weeks in a row an order got nothing for want of room in the budget, also before its
        // generation is laid down (a war whose combat needs take all the room).
        for (o, (delivered, built)) in c.queue.iter_mut().zip(before) {
            let got = o.delivered != delivered
                || !o.buying.is_empty()
                || o.built.iter().map(|(_, q)| *q).sum::<Fixed>() != built;
            o.stalled = if got || (o.generation.is_none() && paid) {
                0
            } else {
                o.stalled + 1
            };
        }
        if spare.is_positive() && !suspended {
            // The room left in each class of the composition's target, while it runs.
            let class_room = self
                .fight
                .as_ref()
                .and(self.peace.composition.as_ref())
                .and_then(|rule| {
                    let from = mil.unit(&rule.from_unit)?;
                    let (tw, tt) = super::composition::target(
                        rule,
                        world.war.composition.fixed_of(ci as u16),
                        newest(from),
                    )?;
                    let (w, t, all) = super::composition::now(mil, &c, &conversions);
                    Some((
                        (all.mul_ratio(i64::from(tw), 1000) - w).max(Fixed::ZERO),
                        (all.mul_ratio(i64::from(tt), 1000) - t).max(Fixed::ZERO),
                    ))
                });
            self.modernize(
                world,
                ci,
                &mut c,
                spare * weeks,
                &m.price,
                class_room,
                &mut cap_room,
            );
        }
        let (mut orders, mut repair) = needs(&c);
        for o in &c.queue {
            for (g, q) in &o.buying {
                add(&mut orders, *g, *q);
            }
        }
        let cost = price(&orders);
        let mut upgrade: Vec<(u16, Fixed)> = Vec::new();
        if cost > room && cost.is_positive() {
            // Short of the budget, everything is cut alike, so what is ordered is what is bought.
            let cut = room / cost;
            for (_, q) in orders.iter_mut().chain(repair.iter_mut()) {
                *q *= cut;
            }
            for o in &mut c.queue {
                for (_, q) in o.buying.iter_mut() {
                    *q *= cut;
                }
            }
        } else {
            // The rest buys the military goods in the proportions of the state's military basket
            // of before the forces: the arms industry of 1925 is the size of that demand, and
            // spending it on what the formations hold (mostly ships) would ask the yards for
            // twice what they make, leaving the money unspent. What a formation uses goes to its
            // equipment; ammunition bought this way is used up in training.
            let left = room - cost;
            // Each January a country without a player turns a share of the room over its needs
            // (what would go to the depot over the year) into new ships and aircraft
            // (`war::ai_orders`), with the war switched on; the player too when its government
            // orders by the threat (IU2, `GameCommand::SetThreatOrders`, with FN17 on), or, with
            // its folders on, while the lever is the defence folder's.
            if new_year
                && surplus.is_positive()
                && !suspended
                && let (Some(fight), Some(rule)) = (self.fight.as_ref(), &self.peace.ai_orders)
            {
                let by_threat = !self.folders
                    && rule.by_threat.is_some()
                    && world.war_levers.orders_by_threat(ci as u16);
                let lever = crate::delegation::Lever::ArmsOrders;
                if by_threat || crate::delegation::ai_moves(world, self.folders, ci, lever) {
                    let tag = world
                        .countries
                        .iter()
                        .nth(ci)
                        .map(|(_, s)| s.tag.clone())
                        .unwrap_or_default();
                    let coastal = fight.colonial.as_ref().map(|k| &k.coastal);
                    let w = super::ai_orders::weights(rule, world, ci, coastal);
                    // FN17: with `threat_orders` the share follows the threat ratio.
                    let year = surplus.max(Fixed::ZERO) * 52;
                    let share = rule.share_of(year, m.gdp_last_year);
                    let budget = year.mul_ratio(i64::from(share), 1000);
                    let caps = super::ai_orders::caps(world, &tag);
                    // By type, the caps are in the treaty's unit (AL2): the orders count elements.
                    let caps = match &self.arms {
                        Some(a) => a.in_elements(&caps),
                        None => caps,
                    };
                    let new =
                        super::ai_orders::orders(mil, &c, budget, w, &caps, &m.price, &newest);
                    if self.folders && crate::delegation::player(world) == Some(ci) {
                        ordered = Some(FolderOrders {
                            units: new
                                .iter()
                                .filter_map(|o| {
                                    Some((mil.unit(&o.unit)?, o.ordered.to_int_floor() as i32))
                                })
                                .collect(),
                            share: share.min(1000) as u16,
                        });
                    }
                    c.queue.extend(new);
                }
            }
            // AE1 A and C: in peace, without a formation or an order, there is nobody to arm: the
            // money stays in the treasury.
            let nobody = (self.peace.no_army_no_orders || self.peace.no_army_no_purchases)
                && c.without_forces()
                && !in_a_war(world, ci);
            if left.is_positive() && !nobody {
                let priced = || {
                    self.basket
                        .iter()
                        .copied()
                        .filter(|(g, _)| m.price[*g as usize].is_positive())
                };
                let total: i64 = priced().map(|(_, w)| w).sum();
                // D2: each good up to the depot's ceiling; its share of the money beyond it is
                // not spent.
                let tops = self.peace.depot_cap.as_ref().map(|cap| {
                    let reserve = res.as_ref().map_or(c.reserve, |r| r.men());
                    let callable = callable_men(mil, &self.peace, cap, world, ci, &c, reserve);
                    depot_tops(mil, &self.peace, cap, &c.formations, callable)
                });
                for (g, w) in priced() {
                    let mut q = left.mul_ratio(w, total.max(1)) / m.price[g as usize];
                    if let Some(tops) = &tops {
                        q = q.min(depot_room(tops, &c.depot, g));
                    }
                    if q.is_positive() {
                        add(&mut upgrade, g, q);
                        add(&mut orders, g, q);
                    }
                }
            }
        }
        if let Some((g, _, q)) = school {
            add(&mut orders, g, q);
        }
        c.upgrade = upgrade;
        c.orders = orders;
        c.repair = repair;
        if let Some(r) = &res {
            c.reserve = r.men();
        }
        (c, conversions, res, demob_step, fill, ordered)
    }
}

/// Soldiers (workers) per region: each country's men, the colonial formations in its colonies
/// and the rest in the metropole, spread by population.
pub fn place_soldiers(
    mil: &Military,
    countries: &[CountryWar],
    econ: &crate::econ::Economy,
) -> Vec<i64> {
    let regions = &econ.regions;
    let mut out = vec![0i64; regions.len()];
    for (ci, c) in countries.iter().enumerate() {
        let (mut metro, mut colony) = (0i64, 0i64);
        for f in &c.formations {
            if f.colonial {
                colony += men(mil, f);
            } else {
                metro += men(mil, f);
            }
        }
        let mine: Vec<usize> = (0..regions.len())
            .filter(|&i| regions[i].market as usize == ci)
            .collect();
        if !mine.iter().any(|&i| regions[i].colony) {
            metro += colony;
            colony = 0;
        }
        for (colonial, total) in [(false, metro), (true, colony)] {
            let place: Vec<usize> = mine
                .iter()
                .copied()
                .filter(|&i| regions[i].colony == colonial)
                .collect();
            let weights: Vec<Fixed> = place
                .iter()
                .map(|&i| Fixed::from_int(regions[i].population()))
                .collect();
            for (&i, n) in place.iter().zip(apportion(total.max(0) as u64, &weights)) {
                out[i] = n as i64;
            }
        }
    }
    out
}

/// Puts the soldiers of the forces in the pops on the start date: each region's soldier pop
/// becomes the one whose workers are the region's soldiers, the difference taken from or given
/// to its peasants (labourers when the peasants run out). People are conserved.
pub fn station_soldiers(mil: &Military, world: &mut GameWorld) {
    use crate::econ::prof;
    let soldiers = place_soldiers(mil, &world.war.countries, &world.econ);
    for (r, &want) in world.econ.regions.iter_mut().zip(&soldiers) {
        let size = (Fixed::from_int(want) / crate::econ::WORKER_SHARE).to_int_round();
        let mut gap = size - r.pops[prof::SOLDIER].size;
        for from in [prof::PEASANT, prof::LABORER] {
            let n = if gap > 0 {
                gap.min(r.pops[from].size)
            } else {
                gap
            };
            r.pops[from].size -= n;
            r.pops[prof::SOLDIER].size += n;
            gap -= n;
            if gap == 0 {
                break;
            }
        }
    }
    world.war.soldiers = soldiers;
}

impl System<GameWorld> for Forces {
    type Changes = ForcesChanges;

    fn name(&self) -> &'static str {
        "forces"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Weekly(Weekday::Monday)
    }

    fn access(&self) -> Access {
        let a = Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::demography::DEMOGRAPHY)
            .read(crate::polity::POLITY)
            .read(crate::research_system::RESEARCH)
            .read(crate::borders::op::BORDERS)
            .read(crate::borders::independence::INDEPENDENCE)
            .write(WAR);
        // The folders' state goes with the economy's.
        if self.folders {
            a.write(crate::econ::week::ECON)
        } else {
            a
        }
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> ForcesChanges {
        if world.war.is_empty() {
            return ForcesChanges {
                countries: Vec::new(),
                soldiers: None,
                crises: None,
                fight: None,
                conversions: None,
                sea: None,
                programmes: None,
                reserve: None,
                ages: None,
                demob: None,
                levels: None,
                training: None,
                folder: None,
            };
        }
        let mut folder = None;
        // A country born since (a separation, a liberation, a revolt) gets its forces' entry,
        // empty: without it, it had no forces, no military budget and no war support.
        let empty = CountryWar::default();
        let mut countries: Vec<CountryWar> = Vec::new();
        let mut conversions: Vec<Vec<super::composition::Conversion>> = Vec::new();
        let mut reserves: Vec<super::reserve::CountryReserve> = Vec::new();
        let mut demob = super::demob::DemobState::default();
        // MU1: the ammunition each country at war has this week over what it asked for.
        let mut ammunition = BTreeMap::new();
        // AE1a: in January, the shares under arms the new countries' armies move toward.
        let shares = (self.peace.founding.as_ref())
            .filter(|_| ctx.date.month == 1 && ctx.date.day <= 7)
            .map(|rule| self.shares_under_arms(world, rule));
        // GV3: the training each army reaches and holds.
        let training = (self.peace.training.as_ref())
            .zip(self.infantry)
            .map(|(rule, infantry)| {
                let setup = super::training::Setup {
                    rule,
                    mil: &self.military,
                    cat: &self.cat,
                    infantry,
                    law: &|ci| self.conscription(world, ci),
                };
                let new_year = ctx.date.month == 1 && ctx.date.day <= 7;
                super::training::week(&setup, world, new_year)
            });
        let levels = match &self.peace.mobilization {
            Some(rule) => {
                let setup = super::levels::LevelSetup {
                    rule,
                    mil: &self.military,
                    peace: &self.peace,
                    cat: &self.cat,
                    infantry: self.infantry,
                    colonial: self.fight.as_ref().and_then(|f| f.colonial.as_deref()),
                    relations: self.relations.as_deref(),
                    communities: self.communities.as_deref(),
                };
                let month = ctx.date.day <= 7;
                Some(super::levels::week(&setup, world, ctx.date.year, month))
            }
            // Left by a command, or by a save played with the switch on.
            None => (!world.mobilization.is_empty()).then(Default::default),
        };
        for ci in 0..world.countries.len().max(world.war.countries.len()) {
            let level = levels.as_ref().and_then(|l| l.of(ci as u16));
            // With the levels, a country without one stands at peace.
            let level = level.or(self.peace.mobilization.as_ref().map(|_| 0));
            let cw = world.war.countries.get(ci).unwrap_or(&empty);
            let (c, k, r, d, fill, orders) = self.country_week(
                ctx,
                world,
                ci,
                cw,
                shares.as_ref(),
                training.as_ref(),
                level,
            );
            if let Some(x) = fill {
                ammunition.insert(ci as u16, x);
            }
            countries.push(c);
            conversions.push(k);
            folder = folder.or(orders.map(|o| (ci, o)));
            reserves.extend(r);
            if let Some(n) = d {
                demob.countries.push((ci as u16, n));
            }
        }
        // AE1a: the colonies that left by agreement since last week take their troops.
        if self.peace.founding.is_some() {
            super::founding::inherit(&self.military, world, ctx.date, &mut countries);
        }
        let demob = self.peace.demob.as_ref().map(|_| demob);
        let reserve = self
            .peace
            .reserve_cohorts
            .as_ref()
            .map(|_| super::reserve::ReserveState {
                countries: reserves,
            });
        let conversions = self
            .fight
            .is_some()
            .then(|| conversions.into_iter().flatten().collect::<Vec<_>>());
        // D1: also every week a country has men called up, before or after this week's step, so
        // that the economy's soldiers follow the call-up and each installment home.
        let called =
            |cs: &[CountryWar]| cs.iter().any(|c| c.formations.iter().any(|f| f.called_up));
        let month_start = ctx.date.day <= 7
            || world.war.soldiers.is_empty()
            || (self.peace.demob.is_some() && (called(&world.war.countries) || called(&countries)));
        let soldiers = month_start.then(|| place_soldiers(&self.military, &countries, &world.econ));
        // Crises run only when there are any: a world in peace pays nothing for them.
        let crises = self
            .crisis
            .as_ref()
            .filter(|_| {
                !world.war.conflicts.crises.is_empty() || !world.war.conflicts.calls.is_empty()
            })
            .map(|setup| super::crisis::crisis_week(setup, &self.military, world));
        // The war on land while a war is under way, and the first week of each month the
        // generation of the armies (step 4), in peace too while the war is switched on.
        let fight = self
            .fight
            .as_ref()
            .filter(|_| !world.war.conflicts.wars.is_empty() || ctx.date.day <= 7)
            .map(|setup| {
                super::fight::fight_week(setup, &self.military, world, ctx.date, &ammunition)
            });
        // The war at sea, only while a war is under way.
        let date = ctx.date.to_string();
        let sea = self
            .fight
            .as_ref()
            .and_then(|f| f.sea.as_ref())
            .filter(|_| !world.war.conflicts.wars.is_empty())
            .map(|s| super::sea::sea_week(s, &self.military, world, &date));
        // The nuclear programmes (N1), with the war switched on.
        let programmes = (self.fight.is_some() && !world.war.nuclear.is_empty())
            .then(|| self.programmes_week(world, &mut countries, ctx.date.year));
        // FN4: each January the ships and aircraft that reached their life retire, and the AI
        // orders their replacement (paid by the military budget after the needs, as every order).
        let ages = self
            .peace
            .aging
            .as_ref()
            .filter(|_| ctx.date.month == 1 && ctx.date.day <= 7)
            .map(|rules| {
                let player = world
                    .countries
                    .iter()
                    .position(|(id, _)| Some(id) == world.player);
                super::aging::year(
                    rules,
                    &self.military,
                    &world.force_ages,
                    &mut countries,
                    ctx.date.year,
                    player,
                    &|ci, ty| self.newest(world, ci, ty),
                )
            });
        ForcesChanges {
            countries,
            soldiers,
            crises,
            fight,
            conversions,
            sea,
            programmes,
            reserve,
            ages,
            demob,
            levels,
            training,
            folder,
        }
    }

    fn apply(&self, ctx: &TickCtx, changes: ForcesChanges, world: &mut GameWorld) {
        // The declaration reads whether the AI answers its calls by the account (IA4).
        world.war.ai_calls = self
            .crisis
            .as_ref()
            .is_some_and(|c| c.rules.ai_honour.is_some());
        if changes.countries.is_empty() {
            return;
        }
        world.war.countries = changes.countries;
        if let Some((ci, o)) = changes.folder {
            let why = crate::delegation::Motive::Spare(o.share);
            crate::delegation::arms_ordered(world, ci, &o.units, why, ctx.date);
        }
        if let Some(r) = changes.reserve {
            world.war.reserve = r;
        }
        if let Some(a) = changes.ages {
            world.force_ages = a;
        }
        if let Some(d) = changes.demob {
            world.war_demob = d;
        }
        if let Some(l) = changes.levels {
            world.mobilization = l;
        }
        if let Some(t) = changes.training {
            world.training = t;
        }
        // The week at sea: ships sunk, and the fleets, control and blockades for the trade and
        // the screen; in peace, nothing.
        match changes.sea {
            Some(week) => {
                super::sea::sink(world, &week.sunk);
                world.war.sea = week.sea;
                world.war.bombard = week.bombard;
                if let Some(forces) = week.forces {
                    world.war.fleet_missions = forces;
                }
            }
            None if world.war.conflicts.wars.is_empty() => {
                world.war.sea = Default::default();
                world.war.bombard.clear();
            }
            None => {}
        }
        let colonial = self.fight.as_ref().and_then(|f| f.colonial.clone());
        // A week after a peace, the colonies the union took back (G6, GC5).
        if let Some(k) = &colonial
            && !world.war.colonial.is_empty()
        {
            super::colonial::reconquered(k, world);
        }
        if let Some((progs, requests)) = changes.programmes {
            // A command may have changed a programme this tick: keep its share, or its end.
            for p in progs {
                if let Some(q) = world
                    .war
                    .nuclear
                    .programmes
                    .iter_mut()
                    .find(|q| q.country == p.country)
                {
                    let share = q.share;
                    *q = super::programme::Programme { share, ..p };
                }
            }
            for (market, region, kind) in requests {
                world
                    .levers
                    .requests
                    .push(crate::econ::levers::WorkRequest {
                        market,
                        region,
                        kind,
                    });
            }
        }
        if let Some(c) = changes.conversions {
            world.war.composition.conversions = c;
        }
        if let Some(mut week) = changes.fight {
            // FN1b: the army's transport orders, for the next week of the economy.
            if self
                .fight
                .as_ref()
                .and_then(|f| f.supply_path.as_ref())
                .is_some_and(|sp| sp.buys)
            {
                world.army_transport.orders = std::mem::take(&mut week.transport);
            }
            // Aircraft lost over the fronts (slice C2).
            super::sea::sink(world, &week.air_lost);
            // The player's fronts (switch `fronts`): its losses come off the divisions on each
            // front; everyone else loses a share of its whole land army, as before.
            let with_fronts = week.fronts.as_ref().map(|cf| cf.country);
            let exact = self.fight.as_ref().is_some_and(|f| f.exact_front_fire);
            let men_of = |c: u16| {
                let of = week.lost_men.iter().find(|(k, _)| *k == c);
                of.map_or(0, |(_, m)| *m)
            };
            for (c, share) in &week.lost_share {
                let mut share = *share;
                let mut lost = men_of(*c);
                if Some(*c) == with_fronts {
                    // What it lost off its fronts (a colonial theatre) comes off the whole army.
                    let all = lost;
                    let on_fronts: u64 = week.front_losses.values().map(|(l, _)| *l).sum();
                    let off = all.saturating_sub(on_fronts);
                    if off == 0 || all == 0 {
                        continue;
                    }
                    share *= Fixed::from_ratio(off as i64, all as i64);
                    lost = off;
                }
                if let Some(cw) = world.war.countries.get_mut(*c as usize) {
                    if exact {
                        super::fight::take_men(&self.military, cw, lost);
                    } else {
                        super::fight::take_losses(&self.military, cw, share);
                    }
                }
            }
            if let Some(mut cf) = week.fronts.clone() {
                if let Some(cw) = world.war.countries.get_mut(cf.country as usize) {
                    super::fronts::take_front_losses(
                        &self.military,
                        cw,
                        &mut cf,
                        &week.front_losses,
                        exact,
                    );
                }
                world.war.fronts.countries = vec![cf];
            } else if !world.war.fronts.is_empty() {
                // A country left by the player goes back to the AI's rule (FR6); the player's own
                // fronts stay while it is at war, even in a week with no line (all its land lost).
                let player = world
                    .countries
                    .iter()
                    .position(|(id, _)| Some(id) == world.player)
                    .map(|i| i as u16);
                world
                    .war
                    .fronts
                    .countries
                    .retain(|x| Some(x.country) == player);
            }
            for (c, men) in &week.lost_men {
                let killed = (*men as i64 * super::fight::KILLED_PER_MILLE / 1000).max(0) as u64;
                super::fight::bury(world, *c, killed);
            }
            // FN7: the occupiers' casualties to the resistance's ambushes, off the whole land
            // army.
            if let Some(rw) = week.resistance.take() {
                for (c, men, share) in &rw.ambushed {
                    if let Some(cw) = world.war.countries.get_mut(*c as usize) {
                        if exact {
                            super::fight::take_men(&self.military, cw, *men);
                        } else {
                            super::fight::take_losses(&self.military, cw, *share);
                        }
                    }
                    let killed =
                        (*men as i64 * super::fight::KILLED_PER_MILLE / 1000).max(0) as u64;
                    super::fight::bury(world, *c, killed);
                }
                world.occupation_resistance = rw.state;
            }
            // Occupation money, from the owner's treasury to the occupier's (G3).
            for (owner, by, amount) in &week.transfers {
                if let Some(m) = world.econ.markets.get_mut(*owner as usize) {
                    m.treasury -= *amount;
                }
                if let Some(m) = world.econ.markets.get_mut(*by as usize) {
                    m.treasury += *amount;
                }
                let (o, b) = (*owner as usize, *by as usize);
                if o.max(b) < world.econ.markets.len() {
                    world.payments.transfer(o, b, ctx.date.year, *amount);
                    world.records.transfer(
                        *owner,
                        *by,
                        ctx.date.year,
                        TransferKind::Occupation,
                        *amount,
                    );
                }
            }
            for (r, levels) in &week.devastation.levels {
                super::occupation::wreck(world, *r, *levels);
            }
            // What the war screen reads: the week's inputs of the support (none in peace), and
            // the wrecked regions not yet rebuilt.
            let mut inputs = std::mem::take(&mut week.support.inputs);
            inputs.sort_by_key(|x| x.0);
            world.war.record.inputs = inputs;
            let mut record = std::mem::take(&mut world.war.record);
            record.prune(|r, k| super::record::levels(world, r, k));
            world.war.record = record;
            for (r, n) in &week.devastation.civilians {
                super::occupation::kill_civilians(world, *r, *n);
            }
            // Scorched earth: what the side that lost a region burned as it left.
            if let Some(rules) = self
                .fight
                .as_ref()
                .and_then(|f| f.conduct.as_ref())
                .and_then(|k| k.rules.occupation.scorched.as_ref())
            {
                for (r, levels) in &week.devastation.scorched {
                    super::scorch::burn(rules, world, *r, *levels);
                }
            }
            if let Some(s) = week.scorch.take() {
                world.war.scorch = s;
            }
            if let Some(a) = week.antiwar.take() {
                world.war.antiwar = a;
            }
            // A government fallen at the end of a collapse (G4): a new form of government is a
            // change of regime, which the treaties read (owner's decision P3).
            if let Some(k) = self.fight.as_ref().and_then(|f| f.conduct.as_ref()) {
                for (c, fall) in &week.support.falls {
                    if let (super::support::Fall::Regime { from, to }, Some(g)) =
                        (fall, k.government)
                        && let Some(slot) = world
                            .politics
                            .laws
                            .get_mut(*c as usize)
                            .and_then(|v| v.get_mut(g))
                    {
                        *slot = Some(*to);
                        world.politics.changes.push(crate::polity::LawChangeRecord {
                            date: ctx.date,
                            country: *c,
                            from: *from,
                            to: *to,
                            by: crate::polity::Enactor::Movement(k.regime_change.unwrap_or(0)),
                        });
                    }
                }
            }
            let tag = |m: u16| {
                world
                    .countries
                    .iter()
                    .nth(m as usize)
                    .map(|(_, c)| c.tag.clone())
            };
            let asks: Vec<_> = week
                .support
                .proposals
                .iter()
                .filter_map(|(from, to, p)| Some((tag(*from)?, tag(*to)?, p.clone())))
                .collect();
            for (from, to, p) in asks {
                world.treaties.table.propose(&from, &to, p, ctx.date);
            }
            record_ended(world, &week.ended, &week.support, ctx.date);
            world.war.fighting = week.fighting;
            // A peace signed at the table ends its war: the sides go home from mobilization.
            let ended = &week.ended;
            let gone: Vec<u16> = world
                .war
                .conflicts
                .wars
                .iter()
                .filter(|w| ended.contains(&w.id))
                .flat_map(|w| w.side_a.iter().chain(&w.side_b).copied())
                .collect();
            if let Some(k) = &colonial {
                // The colony that lost: the union, by the treaty's bridge.
                let cat = self.crisis.as_ref().and_then(|c| c.clauses.as_ref());
                for w in world
                    .war
                    .conflicts
                    .wars
                    .clone()
                    .iter()
                    .filter(|w| week.support.surrendered.contains(&w.id))
                {
                    if let Some(cat) = cat
                        && let Ok(s) = crate::treaty_exec::settle(
                            cat,
                            &w.demand,
                            &format!("colonial-{}", w.id),
                        )
                    {
                        crate::treaty_exec::queue(world, &s, ctx.date.year);
                    }
                }
                super::colonial::end(k, world, ended, &week.support.withdrawn, ctx.date);
            }
            world.war.conflicts.wars.retain(|w| !ended.contains(&w.id));
            // Out of the war, out of the support; in peace, no front.
            let wars = &world.war.conflicts.wars;
            if wars.is_empty() {
                world.war.fighting.last_week.clear();
            }
            world.war.fighting.support.retain(|x| {
                wars.iter()
                    .any(|w| w.side_a.contains(&x.country) || w.side_b.contains(&x.country))
            });
            // Out of the war, out of the fronts: the next war lays them down anew.
            world.war.fronts.countries.retain(|x| {
                wars.iter()
                    .any(|w| w.side_a.contains(&x.country) || w.side_b.contains(&x.country))
            });
            for c in gone {
                if !world
                    .war
                    .conflicts
                    .wars
                    .iter()
                    .any(|w| w.side_a.contains(&c) || w.side_b.contains(&c))
                    && let Some(cw) = world.war.countries.get_mut(c as usize)
                {
                    cw.mobilized = false;
                }
            }
        }
        if let Some(s) = changes.soldiers {
            world.war.soldiers = s;
        }
        if let Some(week) = changes.crises {
            world.war.conflicts = week.conflicts;
            for s in &week.settled {
                crate::treaty_exec::queue(world, s, ctx.date.year);
            }
            for (call, honour) in &week.lapsed {
                if *honour {
                    super::third::join(world, call.war, call.party, call.side);
                } else {
                    super::third::betray(world, call, ctx.date);
                }
            }
        }
        // The nuclear tests asked for, and the crises the nuclear ceiling blocks (N3, war on).
        if let Some(f) = &self.fight {
            nuclear_week(&self.military, world, ctx.date, &f.neighbours);
        }
        // The colonial wars (G6): a revolt of the last seven days opens one; under way, the
        // metropole lands men and the new country recruits.
        if let Some(k) = &colonial {
            // FN2: the civil wars' proclamations, and their wars a week later.
            if let Some(c) = &k.civil {
                super::civil::week(k, c, &self.military, world, ctx.date);
            }
            super::colonial::open(k, &self.military, world, ctx.date);
            if !world.war.colonial.is_empty() {
                super::colonial::week(k, &self.military, world, &ctx.date.to_string());
            }
        }
    }
}

/// Records the wars that end this week, with the land each side still held from the other: before
/// the week's fighting replaces it.
fn record_ended(
    world: &mut GameWorld,
    ended: &[u32],
    support: &super::support::SupportOut,
    date: laplace_schelling::Date,
) {
    let mut out = Vec::new();
    for w in &world.war.conflicts.wars {
        if !ended.contains(&w.id) {
            continue;
        }
        let end = if support.withdrawn.contains(&w.id) {
            WarEnd::Withdrawn
        } else if support.surrendered.contains(&w.id) {
            WarEnd::Surrendered
        } else {
            WarEnd::Peace
        };
        let across = |owner: u16, by: u16| {
            (w.side_a.contains(&owner) && w.side_b.contains(&by))
                || (w.side_b.contains(&owner) && w.side_a.contains(&by))
        };
        let held = world
            .war
            .fighting
            .control
            .iter()
            .filter(|&&(r, by)| {
                let region = world.econ.regions.get(r as usize);
                region.is_some_and(|x| across(x.market, by))
            })
            .copied()
            .collect();
        let (y, m, d) = w.since;
        out.push(EndedWar {
            id: w.id,
            side_a: w.side_a.clone(),
            side_b: w.side_b.clone(),
            demand: w.demand.clone(),
            since: laplace_schelling::Date::new(y, m, d),
            until: date,
            end,
            agreement: (end == WarEnd::Peace)
                .then(|| {
                    let signed = |own| super::fight::signed_peace(world, w, date, own);
                    signed(true).or_else(|| signed(false))
                })
                .flatten(),
            held,
        });
    }
    world.records.wars.extend(out);
}

/// A week of the nuclear rung: the tests asked for go through for a country holding a warhead
/// (N3: its arsenal is known to all from then on), and every crisis whose demander's ceiling
/// against its target is below war, as the demander reads the balance, is marked blocked.
fn nuclear_week(
    mil: &Military,
    world: &mut GameWorld,
    date: laplace_schelling::Date,
    neighbours: &std::collections::BTreeMap<u16, Vec<u16>>,
) {
    use super::nuclear_use as nu;
    // N7: the taboo of the year that ended, in the first week of January.
    if date.month == 1 && date.day <= 7 {
        nu::taboo_year(mil, world, date.year);
        // N8: the fallout of the years before decays, and the productivity comes back.
        nu::fallout_year(mil, world);
    }
    // The uses: last week's commands and answers, then the AI's first uses (N7); each strike
    // the AI receives is answered the next week (N5).
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .map(|i| i as u16);
    let mut uses = std::mem::take(&mut world.war.nuclear.uses);
    uses.extend(nu::first_uses(mil, world, player));
    let mut answers = Vec::new();
    for u in &uses {
        if let Some(s) = nu::strike(mil, world, u, date) {
            nu::fallout(mil, world, neighbours, &s.hit, u.mode);
            if let Some(a) = nu::answer(mil, world, u, &s, player) {
                answers.push(a);
            }
        }
    }
    world.war.nuclear.uses = answers;
    let warhead = mil.unit("nuclear_warhead");
    for c in std::mem::take(&mut world.war.nuclear.test_requests) {
        let held = warhead.is_some_and(|ty| {
            world.war.countries.get(usize::from(c)).is_some_and(|cw| {
                cw.formations
                    .iter()
                    .any(|f| f.unit == ty && f.elements >= Fixed::ONE)
            })
        });
        let t = &mut world.war.nuclear.tested;
        if held && let Err(i) = t.binary_search(&c) {
            t.insert(i, c);
        }
    }
    let mut blocked: Vec<(u16, u16)> = world
        .war
        .conflicts
        .crises
        .iter()
        .filter(|k| {
            super::balance::balance(mil, world, k.by, k.target, Some(k.by))
                .is_some_and(|b| b.limits.ceiling[0] < super::nuclear::Rung::War)
        })
        .map(|k| (k.by, k.target))
        .collect();
    blocked.sort_unstable();
    blocked.dedup();
    world.war.nuclear.blocked = blocked;
}

/// [`state_purchases`] with the military share the government fixed (D3): the civilian goods buy
/// with their weights per million (`econ::public::fixed_basket`), and the forces' orders fit in
/// `room` (`econ::public::military_room`). With the list, the position its forces' orders start at.
pub fn state_purchases_fixed(
    cat: &crate::econ::Catalogue,
    basket: impl Iterator<Item = (u16, i64)>,
    military: &[(u16, Fixed)],
    budget: Fixed,
    room: Fixed,
    price: &[Fixed],
) -> (Vec<(u16, Fixed)>, usize) {
    let budget = budget.max(Fixed::ZERO);
    let mut out: Vec<(u16, Fixed)> = basket
        .filter(|(g, _)| !cat.military.get(*g as usize).copied().unwrap_or(false))
        .map(|(g, w)| (g, budget.mul_ratio(w, 1_000_000) / price[g as usize]))
        .collect();
    let cost: Fixed = military.iter().map(|(g, q)| *q * price[*g as usize]).sum();
    let scale = if cost > room && cost.is_positive() {
        room / cost
    } else {
        Fixed::ONE
    };
    let forces = out.len();
    out.extend(
        military
            .iter()
            .filter(|(g, q)| q.is_positive() && price[*g as usize].is_positive())
            .map(|(g, q)| (*g, *q * scale)),
    );
    (out, forces)
}

/// What the state buys in a week when it has forces. The civilian part of the state's basket
/// (goods not of the `military` category) keeps the money it had before the forces, its weights
/// over 1,000 of the goods budget; the forces' orders take at most the rest, scaled down together
/// when they cost more. What they leave stays in the treasury, where the budget rules turn it
/// into public works and less debt.
///
/// The forces' orders are the tail of the list; its start comes with it, as in
/// [`state_purchases_fixed`].
pub fn state_purchases<'a>(
    cat: &crate::econ::Catalogue,
    basket: impl Iterator<Item = &'a (u16, i64)>,
    military: &[(u16, Fixed)],
    budget: Fixed,
    price: &[Fixed],
) -> (Vec<(u16, Fixed)>, usize) {
    let budget = budget.max(Fixed::ZERO);
    let mut out: Vec<(u16, Fixed)> = Vec::new();
    let mut civil_money = Fixed::ZERO;
    for &(g, w) in basket {
        if cat.military.get(g as usize).copied().unwrap_or(false) {
            continue;
        }
        let money = budget.mul_ratio(w, 1000);
        civil_money += money;
        out.push((g, money / price[g as usize]));
    }
    let room = (budget - civil_money).max(Fixed::ZERO);
    let cost: Fixed = military.iter().map(|(g, q)| *q * price[*g as usize]).sum();
    let scale = if cost > room && cost.is_positive() {
        room / cost
    } else {
        Fixed::ONE
    };
    let forces = out.len();
    out.extend(
        military
            .iter()
            .filter(|(g, q)| q.is_positive() && price[*g as usize].is_positive())
            .map(|(g, q)| (*g, *q * scale)),
    );
    (out, forces)
}

/// Whether `ci` is a side of a war under way.
fn in_a_war(world: &GameWorld, ci: usize) -> bool {
    let me = ci as u16;
    let mut wars = world.war.conflicts.wars.iter();
    wars.any(|w| w.side_a.contains(&me) || w.side_b.contains(&me))
}

/// The land army in peace by how its men joined (OB1 A).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ranks {
    land_men: i64,
    /// The men the law took, still in their term; the others are volunteers and the cadre.
    conscripts: i64,
    /// The most a January cuts: of the men whose term ends in the year, `BudgetCap::cut_mille`.
    step: i64,
}

/// Of `land_men`, those in their term: `drafted` men of each year's class serve `months` (12 when
/// nothing sets them).
pub(crate) fn conscripts_of(land_men: i64, drafted: i64, months: u16) -> i64 {
    let months = if months > 0 { i64::from(months) } else { 12 };
    (drafted.max(0) * months / 12).min(land_men.max(0))
}

/// OB1 A: `drafted` men of each year's class serve `months` (12 when nothing sets them), the rest
/// of `land_men` serve `cap.volunteer_months`. With the conscripts' own pay (`pay`, OB1b), the
/// conscripts are the ones the payroll counts, the career cadre of QP1 left out.
fn ranks(
    cap: &super::state::BudgetCap,
    pay: Option<&super::conscript::ConscriptPayRule>,
    land_men: i64,
    drafted: i64,
    months: u16,
) -> Ranks {
    let conscripts = match pay {
        Some(rule) => rule.conscripts(land_men, drafted, months),
        None => conscripts_of(land_men, drafted, months),
    };
    let months = if months > 0 { i64::from(months) } else { 12 };
    let volunteers = land_men.max(0) - conscripts;
    // Of a term shorter than a year, everyone leaves within it.
    let leaving = conscripts * 12 / months.max(12)
        + volunteers * 12 / i64::from(cap.volunteer_months.max(12));
    Ranks {
        land_men,
        conscripts,
        step: leaving * i64::from(cap.cut_mille.min(1000)) / 1000,
    }
}

/// OB1 A (`Switches::peace_army_budget`): the January target capped by the men whose pay and
/// upkeep fit in `cap.land_mille` of last year's GDP a week. `upkeep`: the land formations' this
/// week, at this week's prices; `payroll`: the state's payroll last week and its workers. A cut
/// below the army less `ranks.step` waits for the next January: those who serve complete their
/// term and the class that joins is smaller. A target already lower stays.
pub(crate) fn budget_target(
    cap: &super::state::BudgetCap,
    target: Fixed,
    ranks: &Ranks,
    upkeep: Fixed,
    payroll: (Fixed, i64),
    gdp_last_year: Fixed,
) -> Fixed {
    match budget_afford(cap, ranks, upkeep, payroll, gdp_last_year) {
        Some((_, _, afford)) => {
            target.min(Fixed::from_int(afford.max(ranks.land_men - ranks.step)))
        }
        None => target,
    }
}

/// OB1 A: a man's week, the average of the army as it is (upkeep over the land army's men, plus
/// the state's pay per worker, of which a conscript gets `cap.conscript_pay_mille`), the week's
/// money (`cap.land_mille` of last year's GDP over 52) and the men it pays; `None` without men,
/// workers or a positive cost.
fn budget_afford(
    cap: &super::state::BudgetCap,
    ranks: &Ranks,
    upkeep: Fixed,
    (payroll, workers): (Fixed, i64),
    gdp_last_year: Fixed,
) -> Option<(Fixed, Fixed, i64)> {
    let land_men = ranks.land_men;
    if land_men <= 0 || workers <= 0 {
        return None;
    }
    let paid = (land_men - ranks.conscripts) * 1000
        + ranks.conscripts * i64::from(cap.conscript_pay_mille);
    let per_man = upkeep / land_men + (payroll / workers).mul_ratio(paid, land_men * 1000);
    if !per_man.is_positive() {
        return None;
    }
    let money = (gdp_last_year / 52).mul_ratio(i64::from(cap.land_mille), 1000);
    Some((per_man, money, (money / per_man).to_int_floor().max(0)))
}

/// The week's upkeep of `formations` at `price`, scaled by `scale` (OB1 A).
fn land_upkeep<'a>(
    mil: &Military,
    scale: Fixed,
    formations: impl Iterator<Item = &'a Formation>,
    price: &[Fixed],
) -> Fixed {
    formations
        .map(|f| {
            mil.spec(f.unit, f.generation as usize)
                .upkeep
                .iter()
                .map(|(g, q)| *q * f.elements * scale * price[*g as usize])
                .sum::<Fixed>()
        })
        .sum()
}

/// OB1 B (`Switches::call_up_by_kit`): the reservists the depot equips, by the infantry's
/// equipment per element of `men` men; without equipment in the catalogue, no limit.
pub(crate) fn kit_men(equipment: &[(u16, Fixed)], depot: &[(u16, Fixed)], men: u32) -> u64 {
    let mut elements = i64::MAX;
    for (g, q) in equipment.iter().filter(|(_, q)| q.is_positive()) {
        let have = depot
            .binary_search_by_key(g, |(k, _)| *k)
            .map_or(Fixed::ZERO, |i| depot[i].1);
        elements = elements.min((have / *q).to_int_floor());
    }
    if elements == i64::MAX {
        return u64::MAX;
    }
    (elements.max(0) as u64).saturating_mul(u64::from(men))
}

/// MU1 (`Switches::depot_ammunition`): the ammunition the depot gives this week of the `asked`,
/// of which the market delivered `delivered`: what is missing, as far as the `stock` goes. Under a
/// week of combat in stock it is rationed by how much of that week is left (DESIGN VALUE), so the
/// front weakens over weeks and not at once.
fn draw_ammunition(asked: Fixed, delivered: Fixed, stock: Fixed) -> Fixed {
    let missing = (asked - delivered).max(Fixed::ZERO);
    let drawn = if stock >= asked {
        missing
    } else {
        missing * stock.max(Fixed::ZERO) / asked
    };
    drawn.min(stock).max(Fixed::ZERO)
}

/// MU1: the ammunition of a country's front in a week.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmmunitionReading {
    /// The front's order, above zero, and what the market delivers of it.
    pub asked: Fixed,
    pub delivered: Fixed,
    /// The ammunition in the depot, and what it gives.
    pub stock: Fixed,
    pub drawn: Fixed,
}

impl AmmunitionReading {
    /// What the front gets of its order, at most 1.
    pub fn share(&self) -> Fixed {
        ((self.delivered + self.drawn) / self.asked).min(Fixed::ONE)
    }

    /// The weeks of combat in the depot, were the front to live on it alone.
    pub fn weeks_alone(&self) -> Fixed {
        self.stock / self.asked
    }

    /// The weeks the depot makes up what the market leaves missing, at this week's pace; `None`
    /// when nothing is missing.
    pub fn weeks_left(&self) -> Option<Fixed> {
        let missing = self.asked - self.delivered;
        missing.is_positive().then(|| self.stock / missing)
    }

    /// Something is missing and under a week of combat is in stock: the depot rations.
    pub fn rationed(&self) -> bool {
        self.delivered < self.asked && self.stock < self.asked
    }
}

/// The week of the front of `cw`: last week's order, less what was bought for the depot itself,
/// with the share the market delivered (`buy_ratio`) and `stock` in the depot. `None` when the
/// front asked for none.
fn front_ammunition(
    cw: &CountryWar,
    buy_ratio: &[Fixed],
    ammo: u16,
    stock: Fixed,
) -> Option<AmmunitionReading> {
    let of = |list: &[(u16, Fixed)]| -> Fixed {
        let mine = list.iter().filter(|(g, _)| *g == ammo);
        mine.map(|(_, q)| *q).sum()
    };
    let asked = of(&cw.orders) - of(&cw.upgrade);
    if !asked.is_positive() {
        return None;
    }
    let ratio = buy_ratio.get(usize::from(ammo)).copied();
    let delivered = asked * ratio.unwrap_or(Fixed::ONE);
    Some(AmmunitionReading {
        asked,
        delivered,
        stock,
        drawn: draw_ammunition(asked, delivered, stock),
    })
}

/// MU1 (`Switches::depot_ammunition`) for country `ci`: the front's coming week, if the market
/// delivers what it delivered in the last one. `None` with the switch off, in peace, or with no
/// ammunition on order. For the screen; the tick does not call it.
pub fn ammunition_reading(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    ci: usize,
) -> Option<AmmunitionReading> {
    if !peace.depot_ammunition || !in_a_war(world, ci) {
        return None;
    }
    let c = world.war.countries.get(ci)?;
    let m = world.econ.markets.get(ci)?;
    let ammo = mil.rules.ammunition;
    let bought = m.buy_ratio.get(usize::from(ammo)).copied();
    let stock = held(&c.depot, ammo) + held(&c.upgrade, ammo) * bought.unwrap_or(Fixed::ZERO);
    front_ammunition(c, &m.buy_ratio, ammo, stock)
}

/// D2 (`Switches::depot_cap`): the depot's ceiling by good, from the standing formations (all but
/// the called-up men): `cap.stock_mille` per mille of their equipment when complete, and
/// `cap.ammo_weeks` weeks of the ammunition they fire at war (the land forces at the rate of
/// combat, the others at their training rate, as [`needs_of`] orders it). With `cap.ammo_called`
/// the ammunition also counts the called-up men and the `callable` ones ([`callable_men`]).
fn depot_tops(
    mil: &Military,
    peace: &PeaceRules,
    cap: &super::state::DepotCap,
    formations: &[Formation],
    callable: u64,
) -> Goods {
    let ammo = mil.rules.ammunition;
    let mut tops = Goods::new();
    let fire = |tops: &mut Goods, unit: u16, spec: &super::catalogue::Spec, elements: Fixed| {
        for (_, q) in spec.upkeep.iter().filter(|(g, _)| *g == ammo) {
            let q = if mil.types[unit as usize].domain == Domain::Land {
                *q * mil.rules.combat_ammunition
            } else {
                *q
            };
            let week = q * elements * peace.upkeep_scale;
            add(tops, ammo, week * i64::from(cap.ammo_weeks));
        }
    };
    for f in formations {
        let spec = mil.spec(f.unit, f.generation as usize);
        if !f.called_up {
            for (g, per) in &spec.equipment {
                let kit = *per * f.elements;
                add(
                    &mut tops,
                    *g,
                    kit.mul_ratio(i64::from(cap.stock_mille), 1000),
                );
            }
        }
        if !f.called_up || cap.ammo_called {
            fire(&mut tops, f.unit, spec, f.elements);
        }
    }
    if let Some(inf) = mil.unit("infantry").filter(|_| callable > 0) {
        let spec = mil.spec(inf, 0);
        let elements = Fixed::from_ratio(callable as i64, i64::from(spec.men.max(1)));
        fire(&mut tops, inf, spec, elements);
    }
    tops
}

/// D2 with `ammo_called`: the men of the `reserve` a mobilization of `ci` would put in uniform
/// today, by the limits of the call-up: the equipment in the depot (`Switches::call_up_by_kit`)
/// and the men of the metropole not yet in uniform (`Switches::call_up_from_all`).
fn callable_men(
    mil: &Military,
    peace: &PeaceRules,
    cap: &super::state::DepotCap,
    world: &GameWorld,
    ci: usize,
    c: &CountryWar,
    reserve: u64,
) -> u64 {
    let Some(inf) = mil.unit("infantry").filter(|_| cap.ammo_called) else {
        return 0;
    };
    let mut n = reserve;
    if n > 0 && peace.call_up_by_kit {
        let spec = mil.spec(inf, 0);
        n = n.min(kit_men(&spec.equipment, &c.depot, spec.men));
    }
    if n > 0 && peace.call_up_from_all {
        n = n.min(call_up_room(mil, peace, world, ci, &c.formations).left());
    }
    n
}

/// A military good in the depot against its ceiling (D2, `Switches::depot_cap`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DepotLine {
    pub good: u16,
    pub held: Fixed,
    /// The purchases above the needs stop here; zero for a good no standing formation uses.
    pub top: Fixed,
    /// The weeks of combat the ceiling stands for, of the ammunition; `None` for equipment.
    pub weeks: Option<u32>,
    /// What the depot gains (or loses) of it in the coming week ([`depot_week`]).
    pub week: Fixed,
}

/// The depot of country `ci` against its ceilings, in the order of the goods, with what it holds of goods
/// no standing formation uses. `None` with the switch off. For the screen; the tick does not
/// call it.
pub fn depot_reading(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    ci: usize,
) -> Option<Vec<DepotLine>> {
    let cap = peace.depot_cap.as_ref()?;
    let c = world.war.countries.get(ci)?;
    let callable = callable_men(mil, peace, cap, world, ci, c, c.reserve);
    let tops = depot_tops(mil, peace, cap, &c.formations, callable);
    let week = |g| depot_week(world, mil, peace, ci, c, g);
    let mut goods: Vec<u16> = tops.iter().chain(&c.depot).map(|(g, _)| *g).collect();
    goods.sort_unstable();
    goods.dedup();
    Some(
        goods
            .into_iter()
            .map(|good| DepotLine {
                good,
                held: held(&c.depot, good),
                top: held(&tops, good),
                weeks: (good == mil.rules.ammunition).then_some(cap.ammo_weeks),
                week: week(good),
            })
            .filter(|l| l.held.is_positive() || l.top.is_positive())
            .collect(),
    )
}

/// What the forces have for the depot in a week, and the part its ceilings keep unspent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DepotUnspent {
    /// The military room over what the forces use and order.
    pub left: Fixed,
    /// Of it, what stays in the Treasury because a good is at its ceiling (D2).
    pub unspent: Fixed,
}

/// The rule of the purchases above the needs (`Forces`, step 5), on today's room, prices and
/// depot, with the needs, the orders in progress and the staff school of the last week. `None`
/// with the switch off, before the first week, or when the state buys nothing for the depot (AE1).
/// For the screen; the tick does not call it.
pub fn depot_unspent(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    cat: &crate::econ::Catalogue,
    ci: usize,
) -> Option<DepotUnspent> {
    let cap = peace.depot_cap.as_ref()?;
    let c = world.war.countries.get(ci)?;
    let m = world.econ.markets.get(ci)?;
    let nobody = (peace.no_army_no_orders || peace.no_army_no_purchases)
        && c.without_forces()
        && !in_a_war(world, ci);
    if c.orders.is_empty() || nobody {
        return None;
    }
    let price = |list: &[(u16, Fixed)]| -> Fixed {
        list.iter()
            .map(|(g, q)| *q * m.price[usize::from(*g)])
            .sum()
    };
    let used = price(&c.orders) - price(&c.upgrade);
    let left = (crate::econ::public::military_room(m, cat) - used).max(Fixed::ZERO);
    let callable = callable_men(mil, peace, cap, world, ci, c, c.reserve);
    let tops = depot_tops(mil, peace, cap, &c.formations, callable);
    let priced = || {
        cat.state_basket.iter().copied().filter(|(g, _)| {
            cat.military.get(usize::from(*g)).copied().unwrap_or(false)
                && m.price[usize::from(*g)].is_positive()
        })
    };
    let total: i64 = priced().map(|(_, w)| w).sum();
    let unspent = priced()
        .map(|(g, w)| {
            let takes = depot_room(&tops, &c.depot, g) * m.price[usize::from(g)];
            (left.mul_ratio(w, total.max(1)) - takes).max(Fixed::ZERO)
        })
        .sum();
    Some(DepotUnspent { left, unspent })
}

/// How much of good `g` the depot still takes under `tops` ([`depot_tops`]). Nothing when it
/// holds more: the excess stays, and leaves by the wear and by use.
pub(crate) fn depot_room(tops: &[(u16, Fixed)], depot: &[(u16, Fixed)], g: u16) -> Fixed {
    (held(tops, g) - held(depot, g)).max(Fixed::ZERO)
}

/// The army in peace by the class (`Switches::peace_army_by_class`, [`super::ByClassRule`]):
/// `base` (the 1925 share of the men of service age) plus the conscripts the law in force takes
/// beyond those of the law of 1925, `class × (law × months − law_then × months_then) / 12 000`,
/// with the class the men of service age over the years of service age. The army moves toward it
/// by at most a class's intake a year (the class the stronger law takes), never below zero.
#[allow(clippy::too_many_arguments)]
pub(crate) fn by_class(
    rule: &super::ByClassRule,
    reserve: Option<&super::reserve::ReserveRule>,
    serving: Option<u16>,
    tag: &str,
    laws: (i32, i32),
    ages: (u64, (u32, u32)),
    base: Fixed,
    land_men: i64,
) -> Fixed {
    let p = by_class_parts(rule, reserve, serving, tag, laws, ages, base, land_men);
    let here = Fixed::from_int(land_men);
    let mut up = here + p.step;
    if let Some(room) = p.room {
        up = up.min(here + Fixed::from_int(room));
    }
    p.target.max(here - p.step).min(up).max(Fixed::ZERO)
}

/// The parts of [`by_class`]: the target, the most a January moves the army either way, and
/// with 3b the most it brings in beyond the class that leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByClassParts {
    /// The men of service age over the years of service age.
    pub class: i64,
    /// The months of service the law in force reads.
    pub months: u16,
    pub target: Fixed,
    pub step: Fixed,
    /// 3b (`ByClassRule::refill`): the share of the class the law takes, less the class that
    /// ends its service; `None` off, or without conscription.
    pub room: Option<i64>,
}

#[allow(clippy::too_many_arguments)]
fn by_class_parts(
    rule: &super::ByClassRule,
    reserve: Option<&super::reserve::ReserveRule>,
    serving: Option<u16>,
    tag: &str,
    (law, law_then): (i32, i32),
    (of_age, (young, old)): (u64, (u32, u32)),
    base: Fixed,
    land_men: i64,
) -> ByClassParts {
    let class =
        i64::try_from(of_age).unwrap_or(i64::MAX) / i64::from(old.saturating_sub(young).max(1));
    let then = reserve.map_or_else(|| rule.months(law_then), |r| r.months_1925(tag, law_then));
    let now = match serving {
        Some(m) if m > 0 && reserve.is_some() => m,
        _ => rule.months(law),
    };
    let conscripts = |l: i32, m: u16| i128::from(class) * i128::from(l.max(0)) * i128::from(m);
    let extra = (conscripts(law, now) - conscripts(law_then, then)) / 12_000;
    let target = base + Fixed::from_int(i64::try_from(extra).unwrap_or(0));
    let step = Fixed::from_int(class.saturating_mul(i64::from(law.max(law_then).max(0))) / 1000);
    // 3b: the men a January brings in are at most the share of the class the law takes, and the
    // class that ends its service is replaced first. The conscripts are the army's share the law
    // keeps (`class × law × months / 12 000` over the target, at most all of it), and they leave
    // a class each `months / 12` years; what is left of the intake fills the gap.
    let room = if rule.refill && now > 0 && law > 0 && target.is_positive() {
        let intake = i128::from(class) * i128::from(law) / 1000;
        let kept = (conscripts(law, now) / 12_000).min(i128::from(target.to_int_floor()));
        let leaving = i128::from(land_men.max(0)) * kept * 12
            / (i128::from(target.to_int_floor().max(1)) * i128::from(now));
        Some(i64::try_from((intake - leaving).max(0)).unwrap_or(i64::MAX))
    } else {
        None
    };
    ByClassParts {
        class,
        months: now,
        target,
        step,
        room,
    }
}

/// What the army in peace by the class reads for country `ci` today, as next January would
/// take it (`Switches::peace_army_by_class`): the men under arms in the army in peace, and the
/// parts of the rule at `months` of service (the reserve's, or the law's without it; `None`, the
/// months in effect). `None` with the switch off, while mobilized, or before the first January
/// fixed the 1925 share. For the screen; the tick does not call it.
pub fn by_class_reading(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    politics: Option<&crate::politics::Politics>,
    ci: usize,
    months: Option<u16>,
) -> Option<(i64, ByClassParts)> {
    let law = law_in_force(world, politics, ci);
    let r = ClassArmy::of(world, mil, peace, ci, law, months)?;
    Some((r.land_men, r.parts(r.land_men)))
}

/// The army in peace by the class of country `ci` were `law` its `conscription` effect, for the
/// screen of the laws: the men under arms today, the law's target and the size each of the next
/// `januaries` gives, with today's men of service age and without the budget's cap, at `months`
/// of service (`None`, the months in effect). `None` as in [`by_class_reading`]. The tick does
/// not call it.
pub fn by_class_ahead(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    ci: usize,
    law: i32,
    months: Option<u16>,
    januaries: usize,
) -> Option<ByClassAhead> {
    let r = ClassArmy::of(world, mil, peace, ci, law, months)?;
    let sizes = std::iter::successors(Some(r.land_men), |&men| Some(r.january(men)))
        .skip(1)
        .take(januaries)
        .collect();
    Some(ByClassAhead {
        here: r.land_men,
        target: r.parts(r.land_men).target.max(Fixed::ZERO).to_int_floor(),
        sizes,
    })
}

/// What [`by_class_ahead`] reads of a law.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByClassAhead {
    pub here: i64,
    pub target: i64,
    /// The size each January gives, the next one first.
    pub sizes: Vec<i64>,
}

/// What [`by_class`] takes for one country, read from the world for the screens.
struct ClassArmy<'a> {
    rule: &'a super::ByClassRule,
    reserve: Option<&'a super::reserve::ReserveRule>,
    serving: Option<u16>,
    tag: &'a str,
    laws: (i32, i32),
    ages: (u64, (u32, u32)),
    base: Fixed,
    land_men: i64,
}

impl<'a> ClassArmy<'a> {
    fn of(
        world: &'a GameWorld,
        mil: &Military,
        peace: &'a PeaceRules,
        ci: usize,
        law: i32,
        months: Option<u16>,
    ) -> Option<Self> {
        let rule = peace.by_class.as_ref()?;
        if peace.peace_size != PeaceSize::ShareOfServiceAge {
            return None;
        }
        let c = world.war.countries.get(ci)?;
        if c.mobilized || c.peace_share == Fixed::ZERO {
            return None;
        }
        let of_age = men_of_service_age(&mil.rules, world, ci);
        let land_men: i64 = c
            .formations
            .iter()
            .filter(|f| {
                mil.types[f.unit as usize].domain == Domain::Land
                    && !f.called_up
                    && !f.raised
                    && !f.colonial
            })
            .map(|f| men(mil, f))
            .sum();
        if of_age == 0 || land_men <= 0 {
            return None;
        }
        Some(Self {
            rule,
            reserve: peace.reserve_cohorts.as_ref(),
            serving: months.or_else(|| world.war.reserve.of(ci as u16).map(|r| r.serving_months)),
            tag: &world.countries.iter().nth(ci)?.1.tag,
            laws: (law, c.law_then),
            ages: (of_age, mil.rules.service_age),
            base: c.peace_share * of_age as i64,
            land_men,
        })
    }

    /// The parts of the rule with `men` under arms.
    fn parts(&self, men: i64) -> ByClassParts {
        by_class_parts(
            self.rule,
            self.reserve,
            self.serving,
            self.tag,
            self.laws,
            self.ages,
            self.base,
            men,
        )
    }

    /// The size a January gives an army of `men`.
    fn january(&self, men: i64) -> i64 {
        by_class(
            self.rule,
            self.reserve,
            self.serving,
            self.tag,
            self.laws,
            self.ages,
            self.base,
            men,
        )
        .to_int_floor()
    }
}

/// What the budget cap (`Switches::peace_army_budget`) reads for country `ci` this week.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BudgetReading {
    /// The land army in peace now (the formations the January rule sizes).
    pub land_men: i64,
    /// The men the budget pays, a man's week and the week's money for the land army.
    pub afford: i64,
    pub per_man: Fixed,
    pub money: Fixed,
    /// The most a January cuts: a share of the men whose term ends in the year.
    pub step: i64,
}

/// The budget cap of the army in peace (`Switches::peace_army_budget`) for country `ci`, with
/// this week's prices and payroll, as next January would weigh them. `None` with the switch off,
/// while mobilized, before the first January fixed the 1925 share, or without a cost. For the
/// screen; the tick does not call it.
pub fn budget_reading(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    politics: Option<&crate::politics::Politics>,
    ci: usize,
    date: Date,
) -> Option<BudgetReading> {
    let cap = peace.budget.as_ref()?;
    if peace.peace_size != PeaceSize::ShareOfServiceAge {
        return None;
    }
    let c = world.war.countries.get(ci)?;
    let m = world.econ.markets.get(ci)?;
    if c.mobilized || c.peace_share == Fixed::ZERO {
        return None;
    }
    let land = |f: &&Formation| {
        mil.types[f.unit as usize].domain == Domain::Land
            && !f.called_up
            && !f.raised
            && !f.colonial
    };
    let land_men: i64 = c.formations.iter().filter(land).map(|f| men(mil, f)).sum();
    let upkeep = land_upkeep(
        mil,
        peace.upkeep_scale,
        c.formations.iter().filter(land),
        &m.price,
    );
    let of_age = men_of_service_age(&mil.rules, world, ci);
    let (young, old) = mil.rules.service_age;
    let class = of_age as i64 / i64::from(old.saturating_sub(young).max(1));
    let law = law_in_force(world, politics, ci);
    let months = world.war.reserve.of(ci as u16);
    let months = months.map_or(0, |r| r.serving_months);
    let paid = super::conscript::cap_reads(cap, mil, peace, politics, world, ci, date);
    let (cap, workers, drafted) = paid.unwrap_or_else(|| {
        let drafted = class * i64::from(law.max(0)) / 1000;
        (cap.clone(), m.gov_workers, drafted)
    });
    let pay = peace.conscript_pay.as_ref();
    let ranks = ranks(&cap, pay, land_men, drafted, months);
    let (per_man, money, afford) = budget_afford(
        &cap,
        &ranks,
        upkeep,
        (m.budget.payroll, workers),
        m.gdp_last_year,
    )?;
    Some(BudgetReading {
        land_men,
        afford,
        per_man,
        money,
        step: ranks.step,
    })
}

/// How far a mobilization goes (`Switches::call_up_from_all`), in men of the metropole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallUpRoom {
    /// Those in uniform: every formation but the colonial ones (all, without colonies).
    pub uniform: u64,
    pub of_age: u64,
    /// The most in uniform at once.
    pub top: u64,
}

impl CallUpRoom {
    /// The men the mobilization can still take.
    pub fn left(&self) -> u64 {
        self.top.saturating_sub(self.uniform)
    }

    /// The men of service age the call-up leaves at work.
    pub fn at_work(&self) -> u64 {
        self.of_age.saturating_sub(self.top)
    }

    /// The call-up is at its ceiling, or within a hundredth of it: from there it only replaces
    /// the men who leave.
    pub fn full(&self) -> bool {
        self.left() <= self.top / 100
    }
}

/// The room of a mobilization of country `ci` with `formations`: the men of service age in the
/// metropole, and no more than its workers; with CV1 (`Switches::essential_men`), of those of
/// service age `Rules::reserved_share` stay at work. The men in uniform who come from the
/// metropole count (all of them for a country without colonies, as [`place_soldiers`] puts them).
fn call_up_room(
    mil: &Military,
    peace: &PeaceRules,
    world: &GameWorld,
    ci: usize,
    formations: &[Formation],
) -> CallUpRoom {
    let mine = || {
        let regions = world.econ.regions.iter();
        regions.filter(|r| usize::from(r.market) == ci)
    };
    let colonies = mine().any(|r| r.colony);
    let workers: i64 = mine()
        .filter(|r| !r.colony)
        .map(|r| crate::econ::workers(r.population()))
        .sum();
    let uniform: i64 = formations
        .iter()
        .filter(|f| !(f.colonial && colonies))
        .map(|f| men(mil, f))
        .sum();
    let of_age = men_of_service_age(&mil.rules, world, ci);
    let mut may = of_age;
    if peace.essential_men {
        may -= (Fixed::from_int(of_age as i64) * mil.rules.reserved_share).to_int_round() as u64;
    }
    CallUpRoom {
        uniform: uniform.max(0) as u64,
        of_age,
        top: (workers.max(0) as u64).min(may),
    }
}

/// The men a mobilization of `ci` can still take ([`call_up_room`]).
pub(crate) fn men_left(
    mil: &Military,
    peace: &PeaceRules,
    world: &GameWorld,
    ci: usize,
    formations: &[Formation],
) -> u64 {
    call_up_room(mil, peace, world, ci, formations).left()
}

/// CV1 (`Switches::essential_men`) for country `ci`: the men in uniform against the ceiling of
/// the call-up. `None` with the switch off. For the screen; the tick does not call it.
pub fn call_up_reading(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    ci: usize,
) -> Option<CallUpRoom> {
    if !peace.essential_men {
        return None;
    }
    let c = world.war.countries.get(ci)?;
    Some(call_up_room(mil, peace, world, ci, &c.formations))
}

/// The call-up by the kit (`Switches::call_up_by_kit`) for country `ci`: the reservists the
/// depot equips as infantry now, and the reserve. `None` with the switch off or without an
/// infantry type; the equipped count is `u64::MAX` when the infantry needs no equipment. For the
/// screen; the tick does not call it.
pub fn kit_reading(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    ci: usize,
) -> Option<(u64, u64)> {
    if !peace.call_up_by_kit {
        return None;
    }
    let inf = mil.unit("infantry")?;
    let c = world.war.countries.get(ci)?;
    let spec = mil.spec(inf, 0);
    Some((kit_men(&spec.equipment, &c.depot, spec.men), c.reserve))
}

/// OB1 B: a good of the infantry's equipment the depot does not hold for the whole reserve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitShort {
    pub good: u16,
    /// The reservists the depot's stock of it alone would equip.
    pub men: u64,
    /// The men it equips more (or fewer) after the coming week ([`depot_week`]).
    pub week: i64,
}

/// The goods of the infantry's equipment that do not reach the whole reserve, the shortest
/// first: the first is [`kit_reading`]'s count. Empty with the switch off. For the screen; the
/// tick does not call it.
pub fn kit_short(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    ci: usize,
) -> Vec<KitShort> {
    let inf = mil.unit("infantry").filter(|_| peace.call_up_by_kit);
    let (Some(inf), Some(c)) = (inf, world.war.countries.get(ci)) else {
        return Vec::new();
    };
    let spec = mil.spec(inf, 0);
    let week = |g: u16, per: Fixed| {
        let gain = depot_week(world, mil, peace, ci, c, g);
        (gain / per * Fixed::from_int(i64::from(spec.men))).to_int_floor()
    };
    short_goods(&spec.equipment, &c.depot, spec.men, c.reserve)
        .into_iter()
        .map(|(good, men)| {
            let per = spec.equipment.iter().find(|(g, _)| *g == good);
            KitShort {
                good,
                men,
                week: per.map_or(0, |(g, per)| week(*g, *per)),
            }
        })
        .collect()
}

/// What the depot of country `ci` gains of good `g` in the coming week, if the market delivers
/// what it delivered in the last one: the purchases for the depot, less what the formations that
/// lack equipment draw on it ([`formations_draw`]) and the wear. Without the men a mobilization
/// calls and the front's ammunition. For the screen.
fn depot_week(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    ci: usize,
    c: &CountryWar,
    g: u16,
) -> Fixed {
    let ratio = world.econ.markets.get(ci).map(|m| &m.buy_ratio);
    let ratio = ratio.and_then(|r| r.get(usize::from(g)).copied());
    let ratio = ratio.unwrap_or(Fixed::ZERO);
    let bought = held(&c.upgrade, g) * ratio;
    let stock = held(&c.depot, g);
    let lack = formations_draw(world, mil, peace, ci, c, g, held(&c.repair, g) * ratio);
    let drawn = lack.min(stock + bought);
    week_gain(stock, bought - drawn, mil.rules.maintenance)
}

/// What the formations of `c` still lack of good `g` once `repaired` of it, the week's purchases
/// to make good their equipment, is shared among them: what they ask of the depot (`Forces`,
/// step 1).
fn formations_draw(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    ci: usize,
    c: &CountryWar,
    g: u16,
    repaired: Fixed,
) -> Fixed {
    let lacks: Fixed = c
        .formations
        .iter()
        .map(|f| {
            let keep = match &peace.standard {
                Some(st) if mil.types[f.unit as usize].domain == Domain::Land => {
                    st.of(world, ci, f.unit, f.generation)
                }
                _ => Fixed::ONE,
            };
            let spec = mil.spec(f.unit, f.generation as usize);
            let want = held(&spec.equipment, g) * f.elements * keep;
            (want - held(&f.equipment, g)).max(Fixed::ZERO)
        })
        .sum();
    (lacks - repaired).max(Fixed::ZERO)
}

/// What a stock of the depot gains in a week with `bought` delivered, less what was drawn: the
/// wear takes its share of what is left.
fn week_gain(stock: Fixed, bought: Fixed, wear: Fixed) -> Fixed {
    bought - (stock + bought) * wear
}

fn short_goods(
    equipment: &[(u16, Fixed)],
    depot: &[(u16, Fixed)],
    men: u32,
    reserve: u64,
) -> Vec<(u16, u64)> {
    let mut short: Vec<(u16, u64)> = equipment
        .iter()
        .map(|x| (x.0, kit_men(std::slice::from_ref(x), depot, men)))
        .filter(|(_, n)| *n < reserve)
        .collect();
    short.sort_by_key(|&(g, n)| (n, g));
    short
}

/// The `conscription` effect in force in the metropole of `ci`, per mille (0 without laws).
fn law_in_force(world: &GameWorld, politics: Option<&crate::politics::Politics>, ci: usize) -> i32 {
    match (politics, crate::politics::effect_index("conscription")) {
        (Some(p), Some(e)) if !world.politics.laws.is_empty() => {
            crate::polity::effects_in_force(p, &world.politics, ci, Scope::Metropole)[e]
        }
        _ => 0,
    }
}

/// The men of a year's class the law takes (`law` per mille of it), of `of_age` men between the
/// ages of service (`Switches::call_up_from_all`).
fn drafted_class(of_age: u64, (young, old): (u32, u32), law: i32) -> u64 {
    let class = of_age / u64::from(old.saturating_sub(young).max(1));
    class * u64::from(law.clamp(0, 1000).unsigned_abs()) / 1000
}

/// The men of service age in the metropole of `country`.
pub(crate) fn men_of_service_age(
    rules: &super::catalogue::Rules,
    world: &GameWorld,
    country: usize,
) -> u64 {
    world
        .econ
        .regions
        .iter()
        .enumerate()
        .filter(|(_, r)| r.market as usize == country && !r.colony)
        .filter_map(|(i, _)| world.demography.ages.get(i))
        .map(|a| mobilizable(rules, &bands(a), 1000, 0).of_age)
        .sum()
}

#[cfg(test)]
mod by_class_tests {
    use super::*;

    fn rule() -> crate::war::ByClassRule {
        crate::war::ByClassRule {
            law_months: vec![(0, 0), (300, 12), (800, 24)],
            refill: false,
        }
    }

    fn refill() -> crate::war::ByClassRule {
        crate::war::ByClassRule {
            refill: true,
            ..rule()
        }
    }

    /// 3b: an army at its target in peace stays at the 1a target with the refill on.
    #[test]
    fn the_refill_keeps_the_army_at_peace() {
        let of_age = 10_000_000_u64;
        let base = Fixed::from_int(50_000);
        let args = |r: &crate::war::ByClassRule, here| {
            by_class(
                r,
                None,
                None,
                "X",
                (300, 20),
                (of_age, (18, 45)),
                base,
                here,
            )
        };
        let class = 10_000_000 / 27;
        let target = 50_000 + class * 300 * 12 / 12_000;
        assert_eq!(args(&rule(), target), Fixed::from_int(target));
        assert_eq!(args(&refill(), target), Fixed::from_int(target));
    }

    /// 3b: China of January 1998 (diag3b.log, 2026-12-05): 281 813 299 men of service age, an
    /// army of 4 974 929 after the CSR war (8 972 068 a year before), the law at 400 over 1925's
    /// 120, 17 months of service, the 1925 share 5 072 639. 1a took it back to 9 149 940 in one
    /// January; with the refill, the men brought in (the growth plus the conscripts that leave)
    /// are at most the class × 400 / 1000.
    #[test]
    fn the_refill_takes_at_most_the_class_s_share() {
        let of_age = 281_813_299_u64;
        let class = 281_813_299 / 27;
        let base = Fixed::from_int(5_072_639);
        let reserve = crate::war::reserve::ReserveRule {
            training_loss: 50,
            reserve_years: 15,
            law_months: vec![(0, 0), (300, 12), (800, 24)],
            min_months: 6,
            max_months: 36,
            countries: Vec::new(),
        };
        let at = |r: &crate::war::ByClassRule| {
            by_class(
                r,
                Some(&reserve),
                Some(17),
                "CHN",
                (400, 120),
                (of_age, (18, 45)),
                base,
                4_974_929,
            )
        };
        let old = at(&rule()).to_int_floor();
        let new = at(&refill()).to_int_floor();
        assert_eq!(old, 4_974_929 + class * 400 / 1000);
        assert!(new < old, "{new} < {old}");
        // The men brought in: the growth plus the conscripts that leave, at most the intake.
        let kept = i64::try_from(i128::from(class) * 400 * 17 / 12_000).unwrap();
        let target = 5_072_639 + kept;
        let leaving = 4_974_929_i64 * kept.min(target) * 12 / (target * 17);
        assert!(new - 4_974_929 + leaving <= class * 400 / 1000 + 1);
    }

    /// Ireland of 1927 in the run of 2026-12-05: 610 222 men of service age, 17 000 volunteers,
    /// the selective service of 1926 (300 over the volunteer army's 20). The old rule made it
    /// 256 293 at once (15 times); by the class it takes 30 % of a class for 12 months.
    #[test]
    fn a_volunteer_army_grows_by_the_class_a_year_at_a_time() {
        let of_age = 610_222_u64;
        let class = 610_222 / 27;
        let base = Fixed::from_int(17_000);
        let one = by_class(
            &rule(),
            None,
            None,
            "IRL",
            (300, 20),
            (of_age, (18, 45)),
            base,
            17_000,
        );
        assert_eq!(one, Fixed::from_int(17_000 + class * 300 * 12 / 12_000));
        // The universal service then: 80 % of a class for 24 months, a class's intake a year.
        let here = 17_000 + class * 300 / 1000;
        let two = by_class(
            &rule(),
            None,
            None,
            "IRL",
            (800, 20),
            (of_age, (18, 45)),
            base,
            here,
        );
        assert_eq!(two, Fixed::from_int(here + class * 800 / 1000));
        let full = 17_000 + class * 800 * 24 / 12_000;
        let three = by_class(
            &rule(),
            None,
            None,
            "IRL",
            (800, 20),
            (of_age, (18, 45)),
            base,
            two.to_int_floor(),
        );
        assert_eq!(three, Fixed::from_int(full));
        assert!(
            full * 100 / i64::try_from(of_age).unwrap() < 10,
            "under a tenth of the men"
        );
    }

    /// The law of 1925 in force: the army is the 1925 share, as before.
    #[test]
    fn the_law_of_1925_keeps_the_share() {
        let base = Fixed::from_int(400_000);
        let t = by_class(
            &rule(),
            None,
            None,
            "FRA",
            (800, 800),
            (9_000_000, (18, 45)),
            base,
            399_000,
        );
        assert_eq!(t, base);
    }

    fn cap() -> crate::war::state::BudgetCap {
        crate::war::state::BudgetCap {
            land_mille: 20,
            conscript_pay_mille: 24,
            volunteer_months: 84,
            cut_mille: 250,
        }
    }

    #[test]
    fn the_budget_caps_the_peace_army_and_the_cut_is_gradual() {
        // 1 000 000 a week of GDP × 20 ‰ = 20 000 a week; a volunteer costs 1 (upkeep) + 1 (pay)
        // = 2: the budget pays 10 000 of them.
        let gdp = Fixed::from_int(1_000_000 * 52);
        let pay = (Fixed::from_int(100), 100);
        let target = |want: i64, men: i64| {
            let r = ranks(&cap(), None, men, 0, 0);
            let (want, upkeep) = (Fixed::from_int(want), Fixed::from_int(men));
            budget_target(&cap(), want, &r, upkeep, pay, gdp).to_int_round()
        };
        // Under the cap: the target stands.
        assert_eq!(target(9_000, 8_000), 9_000);
        // Over it, and the army near it: down to what the budget pays.
        assert_eq!(target(12_000, 10_200), 10_000);
        // Far over it: a seventh of the volunteers leaves in the year, a quarter of them without
        // a successor.
        assert_eq!(target(30_000, 30_000), 30_000 - 30_000 / 7 / 4);
        // A target already lower (the law cut it) stays.
        assert_eq!(target(20_000, 30_000), 20_000);
    }

    #[test]
    fn those_who_serve_complete_their_term() {
        // 4 000 drafted a year for two years, and a cadre of 2 000.
        let r = ranks(&cap(), None, 10_000, 4_000, 24);
        assert_eq!(r.conscripts, 8_000);
        assert_eq!(r.step, (4_000 + 2_000 / 7) / 4);
        // A class larger than the army: no more conscripts than men, and never all of them out.
        let r = ranks(&cap(), None, 10_000, 50_000, 18);
        assert_eq!((r.conscripts, r.step), (10_000, 10_000 * 12 / 18 / 4));
        // Six months: the whole army leaves in the year, a quarter of it without a successor.
        assert_eq!(ranks(&cap(), None, 10_000, 50_000, 6).step, 2_500);
        assert_eq!(ranks(&cap(), None, 0, 500, 12).step, 0);
    }

    #[test]
    fn a_conscript_costs_his_keep_and_a_small_pay() {
        let gdp = Fixed::from_int(1_000_000 * 52);
        let pay = (Fixed::from_int(100), 100);
        let men = |drafted| {
            let r = ranks(&cap(), None, 10_000, drafted, 12);
            budget_afford(&cap(), &r, Fixed::from_int(10_000), pay, gdp).unwrap()
        };
        assert_eq!(men(0).2, 10_000);
        // 1 of upkeep and 24 thousandths of pay.
        assert_eq!(men(10_000).0, Fixed::from_ratio(1024, 1000));
        assert_eq!(men(10_000).2, 19_531);
        // Half and half.
        assert_eq!(men(5_000).0, Fixed::from_ratio(1512, 1000));
    }

    #[test]
    fn the_call_up_takes_the_men_the_depot_equips() {
        // Two goods a 1000-man element: 10 rifles' worth and 2 guns' worth.
        let kit = [(3u16, Fixed::from_int(10)), (7u16, Fixed::from_int(2))];
        let depot = [(3u16, Fixed::from_int(55)), (7u16, Fixed::from_int(7))];
        // 5 elements by the rifles, 3 by the guns: 3 000 men.
        assert_eq!(kit_men(&kit, &depot, 1000), 3_000);
        // A good the depot lacks: nobody.
        assert_eq!(kit_men(&kit, &depot[..1], 1000), 0);
        // No equipment in the catalogue: no limit.
        assert_eq!(kit_men(&[], &depot, 1000), u64::MAX);
        // The goods that hold a reserve of 6 000, of 5 000 and of 3 000 back, the shortest first.
        let short = |reserve| short_goods(&kit, &depot, 1000, reserve);
        assert_eq!(short(6_000), [(7, 3_000), (3, 5_000)]);
        assert_eq!(short(5_000), [(7, 3_000)]);
        assert_eq!(short(3_000), []);
        // The wear takes a tenth of the stock and of what arrives.
        let gain = |bought| {
            week_gain(
                Fixed::from_int(100),
                Fixed::from_int(bought),
                Fixed::from_ratio(1, 10),
            )
            .to_f64_lossy()
        };
        assert!((gain(50) - 35.0).abs() < 1e-3);
        assert!((gain(0) + 10.0).abs() < 1e-3);
    }

    #[test]
    fn the_depot_gives_the_front_what_the_market_lacks() {
        let f = Fixed::from_int;
        // The market delivers 60 of 100: 40 out of a full depot, and nothing when it delivers all.
        assert_eq!(draw_ammunition(f(100), f(60), f(400)), f(40));
        assert_eq!(draw_ammunition(f(100), f(100), f(400)), Fixed::ZERO);
        // Half a week in stock: half of what is missing.
        assert_eq!(draw_ammunition(f(100), f(60), f(50)), f(20));
        assert_eq!(draw_ammunition(f(100), f(60), Fixed::ZERO), Fixed::ZERO);
        // Under a week of stock, what it gives falls week by week and never runs to a stop.
        let mut stock = f(100);
        let mut last = f(41);
        for _ in 0..6 {
            let d = draw_ammunition(f(100), f(60), stock);
            assert!(d.is_positive() && d < last, "{d:?} after {last:?}");
            (stock, last) = (stock - d, d);
        }
    }

    /// The screen's weeks: at the week's pace, and on the depot alone; what was bought for the
    /// depot is not the front's.
    #[test]
    fn the_weeks_the_depot_lasts() {
        let f = Fixed::from_int;
        let cw = CountryWar {
            orders: vec![(2, f(130))],
            upgrade: vec![(2, f(30))],
            ..CountryWar::default()
        };
        let at = |mille: i64, stock: i64| {
            let ratio = [f(1), f(1), Fixed::from_ratio(mille, 1000)];
            front_ammunition(&cw, &ratio, 2, f(stock)).expect("an order")
        };
        let r = at(500, 200);
        assert_eq!((r.asked, r.delivered, r.drawn), (f(100), f(50), f(50)));
        assert_eq!((r.weeks_alone(), r.weeks_left()), (f(2), Some(f(4))));
        assert!(!r.rationed() && r.share() == Fixed::ONE);
        // Half a week in stock: half of what is missing, rationed.
        let r = at(500, 50);
        assert!(r.rationed() && r.share() == Fixed::from_ratio(3, 4));
        // The market delivers it all: nothing is rationed, however little is in stock.
        let r = at(1000, 50);
        assert!(!r.rationed() && r.weeks_left().is_none());
        assert_eq!(
            front_ammunition(&CountryWar::default(), &[], 2, f(50)),
            None
        );
    }

    #[test]
    fn the_depot_takes_up_to_its_ceiling() {
        let tops = [(3u16, Fixed::from_int(100)), (7u16, Fixed::from_int(20))];
        let depot = [(3u16, Fixed::from_int(60)), (7u16, Fixed::from_int(90))];
        assert_eq!(depot_room(&tops, &depot, 3), Fixed::from_int(40));
        // Over the ceiling: nothing bought, and nothing taken away either.
        assert_eq!(depot_room(&tops, &depot, 7), Fixed::ZERO);
        // A good no formation holds, and an empty depot.
        assert_eq!(depot_room(&tops, &depot, 9), Fixed::ZERO);
        assert_eq!(depot_room(&tops, &[], 7), Fixed::from_int(20));
    }
}
