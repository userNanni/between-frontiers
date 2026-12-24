//! The occupier's works (owner's decision OC1, `Switches::occupier_works`): in the foreign
//! regions it holds, an occupier builds railways and roads, and nothing else. The works join
//! the occupier's own queue, take its construction points and are paid by its treasury; a work
//! there goes on while the occupier holds the land (`construction::holders`). A finished level
//! is the land's: it joins the region's plant like any other and stays with whoever keeps the
//! region at the peace. A work still unfinished when the peace leaves the land to another
//! leaves the queue, and what was paid is lost. Design in `docs/war.pt-BR.md`, "Obras do
//! ocupante (OC1)".

use laplace_schelling::Fixed;

use super::Unlocks;
use super::catalogue::Catalogue;
use super::public::{MAX_PUBLIC_BUILDS, SCARCE_PRICE, level_points};
use super::state::Project;
use crate::game::GameWorld;

/// The buildings an occupier builds: railways and roads.
pub const KINDS: [&str; 2] = ["railway", "road_transport"];

/// Most works an occupier starts in a month on the land it holds (a quarter of the public
/// works a country may start, `MAX_PUBLIC_BUILDS`): a design value.
pub const MAX_BUILDS: usize = MAX_PUBLIC_BUILDS / 4;

/// Whether `kind` is one an occupier builds.
pub fn is_kind(cat: &Catalogue, kind: usize) -> bool {
    KINDS.iter().any(|k| cat.building(k) == Some(kind))
}

/// Whether market `mi` holds `region` and is not its owner.
pub fn occupies(world: &GameWorld, mi: usize, region: u32) -> bool {
    world.econ.regions.get(region as usize).is_some_and(|r| {
        usize::from(r.market) != mi
            && usize::from(world.war.fighting.controller(region, r.market)) == mi
    })
}

/// The work occupier `mi` would queue for a level of `kind` in `region` it holds: the newest
/// method `mi` knows, and the region's points. `None` when `mi` does not hold the region, the
/// kind is not one an occupier builds, or it knows no method of it.
pub fn work(
    cat: &Catalogue,
    world: &GameWorld,
    unlocks: &Unlocks<'_>,
    mi: usize,
    region: u32,
    kind: usize,
) -> Option<Project> {
    if !occupies(world, mi, region) || !is_kind(cat, kind) {
        return None;
    }
    let cg = cat.construction?;
    let b = &cat.buildings[kind];
    let method = (0..b.methods.len())
        .rev()
        .find(|&me| unlocks.method(cat, mi, kind, me))?;
    let r = &world.econ.regions[region as usize];
    let m = world.econ.markets.get(usize::from(r.market))?;
    let points = level_points(cat, kind, cg, super::plant_tfp(r, m, b));
    (points > Fixed::ZERO).then_some(Project {
        region,
        kind: kind as u16,
        method: method as u8,
        public: true,
        points,
        left: points,
    })
}

/// The works occupier `mi` may ask for on the land it holds and does not own, by region: each kind
/// [`work`] accepts there, with the cost of one level at `mi`'s price of construction points. A
/// request (`AddWork`) is checked by the same function (`monthly::accept_one`).
pub fn buildable(
    cat: &Catalogue,
    world: &GameWorld,
    tree: Option<&crate::research::TechTree>,
    year: i32,
    mi: usize,
) -> Vec<(u32, Vec<(u16, Fixed)>)> {
    let (Some(cg), Some(m)) = (cat.construction, world.econ.markets.get(mi)) else {
        return Vec::new();
    };
    let price = m.price[cg as usize];
    let unlocks = Unlocks::new(cat, year, tree, &world.research);
    let control = &world.war.fighting.control;
    control
        .iter()
        .filter(|(_, by)| usize::from(*by) == mi)
        .map(|&(region, _)| {
            let kinds = KINDS
                .iter()
                .filter_map(|k| cat.building(k))
                .filter_map(|k| work(cat, world, &unlocks, mi, region, k))
                .map(|p| (p.kind, p.points * price))
                .collect();
            (region, kinds)
        })
        .collect()
}

/// The works each occupier starts this month on the land it holds, as (occupier, work): where
/// transport is short (the region's own when it clears state by state, else the owner's market
/// above `SCARCE_PRICE` of its base), where people are and the building is scarce, as the
/// state's infrastructure rule at home (`public::public_works`). Out of the treasury above its
/// reserve, after the works it queued at home this month (`home`), at most `MAX_BUILDS`.
pub fn works(
    cat: &Catalogue,
    world: &GameWorld,
    unlocks: &Unlocks<'_>,
    home: &[Project],
) -> Vec<(u16, Project)> {
    let control = &world.war.fighting.control;
    if control.is_empty() {
        return Vec::new();
    }
    let Some(cg) = cat.construction else {
        return Vec::new();
    };
    let econ = &world.econ;
    let kinds: Vec<usize> = KINDS.iter().filter_map(|k| cat.building(k)).collect();
    // The regions each occupier holds, in region order.
    let mut held: Vec<Vec<u32>> = vec![Vec::new(); econ.markets.len()];
    for &(r, by) in control {
        let Some(reg) = econ.regions.get(r as usize) else {
            continue;
        };
        if by != reg.market && usize::from(by) < held.len() {
            held[usize::from(by)].push(r);
        }
    }
    let national = unlocks.tech.map(|(tree, research)| {
        super::local::national(cat, Some(tree), research, econ.markets.len())
    });
    let mut out = Vec::new();
    for (mi, regions) in held.iter().enumerate() {
        if regions.is_empty() {
            continue;
        }
        let m = &econ.markets[mi];
        let price = m.price[cg as usize];
        let committed: Fixed = m
            .queue
            .iter()
            .filter(|p| p.public)
            .map(|p| p.left * price)
            .sum::<Fixed>()
            + home
                .iter()
                .filter(|p| usize::from(econ.regions[p.region as usize].market) == mi)
                .map(|p| p.left * price)
                .sum::<Fixed>();
        let reserve = m.budget.revenue_avg * m.levers.reserve_weeks();
        let mut money = m.treasury - reserve - committed + super::money::borrowing_room(m);
        if money <= Fixed::ZERO {
            continue;
        }
        let queued = |ri: u32, kind: usize| -> i64 {
            m.queue
                .iter()
                .filter(|p| p.region == ri && usize::from(p.kind) == kind)
                .count() as i64
        };
        // (score, region, kind)
        let mut cands: Vec<(Fixed, u32, usize)> = Vec::new();
        for &kind in &kinds {
            let Some((good, _)) = cat.buildings[kind].methods[0].outputs.first() else {
                continue;
            };
            let g = *good as usize;
            for &ri in regions {
                let r = &econ.regions[ri as usize];
                let owner = usize::from(r.market);
                let local = super::local::local_output(cat, kind).filter(|&li| {
                    !national
                        .as_ref()
                        .is_some_and(|n| n.get(owner).is_some_and(|n| n[li]))
                });
                let score = match local {
                    Some(li) => {
                        let Some(l) = r.local.get(li) else { continue };
                        let unmet = l.demand * (Fixed::ONE - l.buy);
                        if unmet <= Fixed::ZERO {
                            continue;
                        }
                        unmet * cat.goods[g].base_price / (queued(ri, kind) + 1)
                    }
                    None => {
                        if econ.markets[owner].price[g] < cat.goods[g].base_price * SCARCE_PRICE {
                            continue;
                        }
                        let levels: i64 = r
                            .plants
                            .iter()
                            .filter(|p| usize::from(p.kind) == kind)
                            .map(|p| p.levels)
                            .sum::<i64>()
                            + queued(ri, kind);
                        Fixed::from_int(r.population() / 1000) / (levels + 1)
                    }
                };
                if score > Fixed::ZERO {
                    cands.push((score, ri, kind));
                }
            }
        }
        // Highest score first, ties by region then kind: thread-independent.
        cands.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        let mut started = 0;
        for (_, ri, kind) in cands {
            if started >= MAX_BUILDS {
                break;
            }
            let Some(p) = work(cat, world, unlocks, mi, ri, kind) else {
                continue;
            };
            let cost = p.points * price;
            if cost > money {
                continue;
            }
            money -= cost;
            out.push((mi as u16, p));
            started += 1;
        }
    }
    out
}

/// The works in a queue on land its market neither owns nor holds, outside a war between the
/// two (the peace left the land to another): they leave the queue, and what was paid is lost.
pub fn drop_after_peace(world: &mut GameWorld) {
    let pairs = crate::war::fight::war_pairs(world);
    let regions = &world.econ.regions;
    let fighting = &world.war.fighting;
    for (mi, m) in world.econ.markets.iter_mut().enumerate() {
        let mi = mi as u16;
        m.queue.retain(|p| {
            let Some(r) = regions.get(p.region as usize) else {
                return false;
            };
            let owner = r.market;
            if owner == mi || fighting.controller(p.region, owner) == mi {
                return true;
            }
            pairs.binary_search(&(mi.min(owner), mi.max(owner))).is_ok()
        });
    }
}
