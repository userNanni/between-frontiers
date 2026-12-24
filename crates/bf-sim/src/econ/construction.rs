//! The queue of works: every new level, private or public, waits for construction points made
//! by the building trade (`construction_sector`). Points are bought weekly on the national
//! market; a work takes them in queue order, at most a share of its total each week, so even
//! with plenty of builders it takes half a year. A shortage of cement, steel or timber cuts the
//! builders' output and so delays every work.

use laplace_schelling::Fixed;

use super::state::{Market, Project};

/// The fastest a work can be finished, in weeks.
pub const MIN_WEEKS: i64 = 26;

/// Points a work can take this week.
pub fn want(p: &Project) -> Fixed {
    want_over(p, MIN_WEEKS)
}

/// Points a work that takes at least `weeks` can take this week.
pub fn want_over(p: &Project, weeks: i64) -> Fixed {
    p.left
        .min(p.points.mul_ratio(1, weeks).max(Fixed::EPSILON))
        .max(Fixed::ZERO)
}

/// Whether the owner holds `region` (`Switches::occupied_works`): a region the enemy holds is
/// out of the owner's works. The interface reads it for "stopped: occupied territory".
pub fn held(world: &crate::game::GameWorld, region: u32) -> bool {
    let Some(r) = world.econ.regions.get(region as usize) else {
        return true;
    };
    world.war.fighting.controller(region, r.market) == r.market
}

/// By region, true where the owner does not hold it: its works stop, embargoed (nothing paid
/// is lost), and no new one starts there. `None` with nothing occupied.
pub fn stopped(world: &crate::game::GameWorld) -> Option<Vec<bool>> {
    if world.war.fighting.control.is_empty() {
        return None;
    }
    Some(
        (0..world.econ.regions.len())
            .map(|r| !held(world, r as u32))
            .collect(),
    )
}

/// By region, the market that holds it (`Switches::occupier_works`, OC1): a work goes on only
/// while the market whose queue it is in holds its region, its owner at home or the occupier
/// on the land it holds. `None` with nothing occupied.
pub fn holders(world: &crate::game::GameWorld) -> Option<Vec<u16>> {
    if world.war.fighting.control.is_empty() {
        return None;
    }
    Some(
        world
            .econ
            .regions
            .iter()
            .enumerate()
            .map(|(ri, r)| world.war.fighting.controller(ri as u32, r.market))
            .collect(),
    )
}

/// The works slower than the others, the monuments (`monuments::MonumentsSetup::pace`): their
/// building and, by region, the weeks each takes at least.
pub type Slow<'a> = Option<(u16, &'a [(u32, u16)])>;

/// The weeks `p` takes at least.
pub fn least_weeks(p: &Project, slow: Slow<'_>) -> i64 {
    slow.filter(|(kind, _)| *kind == p.kind)
        .and_then(|(_, of)| of.iter().find(|(r, _)| *r == p.region))
        .map_or(MIN_WEEKS, |(_, weeks)| i64::from(*weeks))
}

/// Which works of a queue wait: those on land the owner does not hold (`stopped`), or, with
/// the occupier's works (`holders`), those on land the queue's market (`.1`) does not hold.
#[derive(Clone, Copy, Default)]
pub struct Waiting<'a> {
    pub stopped: Option<&'a [bool]>,
    pub holders: Option<(&'a [u16], u16)>,
    pub slow: Slow<'a>,
}

impl<'a> Waiting<'a> {
    pub fn new(stopped: Option<&'a [bool]>) -> Self {
        Self {
            stopped,
            ..Self::default()
        }
    }

    /// Points `p` can take this week.
    fn want(self, p: &Project) -> Fixed {
        want_over(p, least_weeks(p, self.slow))
    }
}

fn waits(p: &Project, w: Waiting<'_>) -> bool {
    if let Some((h, mi)) = w.holders {
        return h.get(p.region as usize).is_some_and(|&by| by != mi);
    }
    w.stopped
        .is_some_and(|s| s.get(p.region as usize).copied().unwrap_or(false))
}

/// Points the whole queue asks for this week; the stopped works ask for none.
pub fn queue_want(m: &Market, w: Waiting<'_>) -> Fixed {
    m.queue
        .iter()
        .filter(|p| !waits(p, w))
        .map(|p| w.want(p))
        .sum()
}

/// What a week of deliveries did to the queue.
pub struct Delivery {
    /// Works finished this week, in queue order.
    pub done: Vec<Project>,
    /// Money owed for the points, by the pool and by the treasury.
    pub private_cost: Fixed,
    pub public_cost: Fixed,
}

/// Hands out the points bought this week (`share` of what the queue asked for) in queue
/// order, at `price` each, and takes the finished works out of the queue. The stopped works
/// keep their place and what they have.
pub fn deliver(m: &mut Market, share: Fixed, price: Fixed, w: Waiting<'_>) -> Delivery {
    let mut points = queue_want(m, w) * share;
    let mut out = Delivery {
        done: Vec::new(),
        private_cost: Fixed::ZERO,
        public_cost: Fixed::ZERO,
    };
    for p in &mut m.queue {
        if points <= Fixed::ZERO {
            break;
        }
        if waits(p, w) {
            continue;
        }
        let got = w.want(p).min(points);
        points -= got;
        p.left -= got;
        if p.public {
            out.public_cost += got * price;
        } else {
            out.private_cost += got * price;
        }
    }
    let (done, waiting): (Vec<Project>, Vec<Project>) = std::mem::take(&mut m.queue)
        .into_iter()
        .partition(|p| p.left <= Fixed::ZERO);
    m.queue = waiting;
    out.done = done;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(points: i64, public: bool) -> Project {
        Project {
            region: 0,
            kind: 0,
            method: 0,
            public,
            points: Fixed::from_int(points),
            left: Fixed::from_int(points),
        }
    }

    fn market(queue: Vec<Project>) -> Market {
        Market {
            queue,
            ..Market::empty(0)
        }
    }

    #[test]
    fn a_work_takes_at_least_half_a_year() {
        let mut m = market(vec![project(2600, false)]);
        let mut weeks = 0;
        while !m.queue.is_empty() {
            let d = deliver(&mut m, Fixed::ONE, Fixed::ONE, Waiting::default());
            weeks += 1;
            assert!(d.public_cost == Fixed::ZERO);
        }
        assert_eq!(weeks, MIN_WEEKS);
    }

    #[test]
    fn a_shortage_delays_in_queue_order() {
        let mut m = market(vec![project(2600, false), project(2600, true)]);
        // Half the points: the first work gets its full share, the second nothing.
        let d = deliver(&mut m, milli_half(), Fixed::ONE, Waiting::default());
        assert_eq!(m.queue[0].left, Fixed::from_int(2500));
        assert_eq!(m.queue[1].left, Fixed::from_int(2600));
        assert_eq!(d.private_cost, Fixed::from_int(100));
        assert_eq!(d.public_cost, Fixed::ZERO);
    }

    /// A work in a region the owner does not hold waits, keeps what it has, and resumes.
    #[test]
    fn a_work_on_occupied_land_waits() {
        let mut far = project(2600, false);
        far.region = 1;
        let mut m = market(vec![project(2600, false), far]);
        let stopped = [false, true];
        assert_eq!(
            queue_want(&m, Waiting::new(Some(&stopped))),
            Fixed::from_int(100)
        );
        let d = deliver(&mut m, Fixed::ONE, Fixed::ONE, Waiting::new(Some(&stopped)));
        assert_eq!(m.queue[0].left, Fixed::from_int(2500));
        assert_eq!(m.queue[1].left, Fixed::from_int(2600));
        assert_eq!(d.private_cost, Fixed::from_int(100));
        // Retaken: it takes its points again.
        deliver(&mut m, Fixed::ONE, Fixed::ONE, Waiting::default());
        assert_eq!(m.queue[1].left, Fixed::from_int(2500));
    }

    /// With the occupier's works, a work goes on while its queue's market holds the land: the
    /// owner's at home, the occupier's abroad.
    #[test]
    fn a_work_goes_on_where_its_market_holds_the_land() {
        let mut far = project(2600, true);
        far.region = 1;
        let mut m = market(vec![project(2600, false), far]);
        // Region 0 held by market 0, region 1 by market 1: market 0's work abroad waits.
        let holders = [0u16, 1];
        let w = Waiting {
            stopped: None,
            holders: Some((&holders, 0)),
            slow: None,
        };
        assert_eq!(queue_want(&m, w), Fixed::from_int(100));
        // Market 0 now holds region 1: its work there takes points.
        let holders = [0u16, 0];
        let w = Waiting {
            stopped: None,
            holders: Some((&holders, 0)),
            slow: None,
        };
        let d = deliver(&mut m, Fixed::ONE, Fixed::ONE, w);
        assert_eq!(m.queue[1].left, Fixed::from_int(2500));
        assert_eq!(d.public_cost, Fixed::from_int(100));
    }

    fn milli_half() -> Fixed {
        Fixed::from_ratio(1, 2)
    }
}
