//! The monuments the player's country may build (`bf_sim::monuments`, switch `monuments`), for
//! their decision in the Agendas: those of the states it owns, with the cost, the time, what is
//! still missing and how far the works have come. Read once a month and when a monument begins
//! or ends.

use bf_sim::econ::Catalogue;
use bf_sim::game::GameWorld;
use bf_sim::monuments::{MonumentsSetup, Refusal, Resolved, Started, WarKind};
use bf_sim::politics::Politics;
use bf_sim::research::TechTree;
use laplace_schelling::calendar::Date;

/// A condition, in catalogue keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Need {
    Law(String),
    NotLaw(String),
    Technology(String),
    NotBefore(i32),
    AfterWar(WarKind),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Standing {
    /// The country may order it today.
    Open,
    /// A condition is missing: the rows of `needs` say which.
    Needs,
    /// The enemy holds the state.
    Occupied,
    /// Another monument is in works in the state.
    Busy,
    /// In works, this share of the points done.
    Works(f64),
    /// Finished on this day.
    Done(Date),
}

#[derive(Clone, Debug, PartialEq)]
pub struct MonumentRow {
    pub key: String,
    /// Map state id (1-based).
    pub state: u16,
    /// At today's price of construction in the country.
    pub cost: f64,
    /// The least time it takes.
    pub weeks: u16,
    /// A private work the state authorises.
    pub authorised: bool,
    /// Each condition and whether it holds today.
    pub needs: Vec<(Need, bool)>,
    pub standing: Standing,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MonumentsView {
    /// Month read in.
    pub month: (i32, u8),
    pub tag: String,
    /// In the order of the file.
    pub rows: Vec<MonumentRow>,
    /// The monuments begun and those finished, in the whole world.
    pub signature: (usize, usize),
}

impl MonumentsView {
    /// How many the country may order today.
    pub fn open(&self) -> usize {
        let open = |r: &&MonumentRow| r.standing == Standing::Open;
        self.rows.iter().filter(open).count()
    }
}

pub fn signature(world: &GameWorld) -> (usize, usize) {
    let started = &world.monuments.started;
    let done = started.iter().filter(|s| s.finished.is_some()).count();
    (started.len(), done)
}

/// The share done of the work of `s`, 0 to 1.
pub fn progress(world: &GameWorld, s: &Started) -> f64 {
    let mut queues = world.econ.markets.iter().flat_map(|m| &m.queue);
    queues
        .find(|w| (w.region, w.kind) == (s.region, s.kind))
        .map_or(0.0, |w| {
            let left = w.left.to_f64_lossy() / w.points.to_f64_lossy().max(1e-9);
            (1.0 - left).clamp(0.0, 1.0)
        })
}

pub fn read(
    world: &GameWorld,
    tag: &str,
    setup: &MonumentsSetup,
    cat: &Catalogue,
    politics: &Politics,
    tree: &TechTree,
    date: Date,
) -> Option<MonumentsView> {
    let ci = world.countries.iter().position(|(_, c)| c.tag == tag)?;
    let price = cat
        .construction
        .and_then(|g| world.econ.markets.get(ci)?.price.get(usize::from(g)))
        .map_or(0.0, |p| p.to_f64_lossy());
    let law = |l: u16| politics.laws[usize::from(l)].key.clone();
    let need = |c: Resolved| match c {
        Resolved::Law(l) => Need::Law(law(l)),
        Resolved::NotLaw(l) => Need::NotLaw(law(l)),
        Resolved::Technology(t) => Need::Technology(tree.techs[usize::from(t)].key.clone()),
        Resolved::NotBefore(y) => Need::NotBefore(y),
        Resolved::AfterWar(k, _) => Need::AfterWar(k),
    };
    let rows = setup
        .monuments
        .iter()
        .filter_map(|m| {
            let mut regions = world.econ.regions.iter();
            let owned = regions.any(|r| r.state == m.state && usize::from(r.market) == ci);
            if !owned {
                return None;
            }
            let standing = match (
                world.monuments.of(&m.key),
                setup.check(world, date.year, ci, m),
            ) {
                (Some(s), _) => match s.finished {
                    Some(((y, month, d), _)) => Standing::Done(Date::new(y, month, d)),
                    None => Standing::Works(progress(world, s)),
                },
                (None, Ok(_)) => Standing::Open,
                (None, Err(Refusal::Occupied)) => Standing::Occupied,
                (None, Err(Refusal::Busy)) => Standing::Busy,
                (None, Err(_)) => Standing::Needs,
            };
            Some(MonumentRow {
                key: m.key.clone(),
                state: m.state,
                cost: m.points.to_f64_lossy() * price,
                weeks: m.weeks,
                authorised: m.authorised,
                needs: m
                    .when
                    .iter()
                    .map(|c| (need(*c), setup.holds(*c, world, date.year, ci)))
                    .collect(),
                standing,
            })
        })
        .collect();
    Some(MonumentsView {
        month: (date.year, date.month),
        tag: tag.to_owned(),
        rows,
        signature: signature(world),
    })
}
