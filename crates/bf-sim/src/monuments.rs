//! Monuments built by decision (`Switches::monuments`, off; `docs/monuments.pt-BR.md`). A country
//! that owns the state of a monument of `data/history/monuments.ron` may build it once, when its
//! conditions hold: a public work of the building `monument`, which never takes less than the
//! time history took, opens no level and leaves the monument standing. The historical date never
//! raises one by itself.
//!
//! - The player asks with `GameCommand::BuildMonument`, in any year; the session checks it
//!   ([`MonumentsSetup::check`]) and logs it as `QueueMonument`, with the work.
//! - The AI ([`MonumentsMonth`]) starts one inside its window, at peace, with no other monument in
//!   works, when the treasury above the reserve and the works already promised covers all of it.
//!
//! The state keeps only what was started. What a finished monument gives its country comes with
//! the next step.

use std::sync::Arc;

use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use laplace_schelling::{Date, Fixed};
use serde::{Deserialize, Serialize};

use crate::econ::state::Project;
use crate::game::GameWorld;
use crate::history_entries::Day;
use crate::politics::Politics;
use crate::research::{Stage, TechTree};

/// The building of a monument's work, the last of `data/economy/buildings.ron`.
pub const BUILDING: &str = "monument";

/// The memory of a great war a monument to it asks for, of a whole one of 1000. DESIGN VALUE.
pub const GREAT_WAR: i32 = 250;

/// What a monument to a war remembers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum WarKind {
    /// A war that cost the country [`GREAT_WAR`] of a whole memory.
    Great,
    /// A war against its own rebels.
    Civil,
}

/// `data/history/monuments.ron`: a condition over the country that would build it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub enum Condition {
    /// The law (catalogue key) is in force.
    Law(String),
    /// The law is not in force.
    NotLaw(String),
    /// The country's industry masters the technology.
    Technology(String),
    /// Not before this year: the tribute to a person.
    NotBefore(i32),
    /// The tribute to a war: after one the country lived in the game. Without the switches that
    /// record it (`war_memory`; `civil_war` too for a civil one), from this year on.
    AfterWar(WarKind, i32),
}

/// `data/history/monuments.ron`: where a monument comes from.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub enum Origin {
    /// Stood already in 1925: only drawn.
    Existing,
    Built {
        /// The historical dates, for reference; `None` without a source.
        started: Option<String>,
        finished: Option<String>,
        /// The years the AI may start it in.
        window: (i32, i32),
        /// The cost, in construction points.
        points: u32,
        /// The least time it takes.
        weeks: u16,
        /// A private work the state authorises (MN4); the treasury pays for it all the same.
        authorised: bool,
        /// All must hold.
        when: Vec<Condition>,
    },
}

/// `data/history/monuments.ron`: one monument, without what only the map reads.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MonumentDef {
    pub key: String,
    /// Key of the state in `states.ron`.
    pub state: String,
    pub origin: Origin,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MonumentsFile {
    pub monuments: Vec<MonumentDef>,
}

/// A condition with its catalogue keys resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolved {
    Law(u16),
    NotLaw(u16),
    Technology(u16),
    NotBefore(i32),
    AfterWar(WarKind, i32),
}

/// A monument the game may build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monument {
    pub key: String,
    /// Id of its state.
    pub state: u16,
    pub window: (i32, i32),
    pub points: Fixed,
    pub weeks: u16,
    pub authorised: bool,
    pub when: Vec<Resolved>,
}

impl MonumentsFile {
    /// The monuments to build, checked and resolved against the catalogues and the map.
    pub fn resolve(
        &self,
        p: &Politics,
        tree: &TechTree,
        state: &dyn Fn(&str) -> Option<u16>,
    ) -> Result<Vec<Monument>, String> {
        let mut out: Vec<Monument> = Vec::new();
        for m in &self.monuments {
            let at = |e: &str| format!("history/monuments.ron, {}: {e}", m.key);
            let place = state(&m.state).ok_or_else(|| at(&format!("unknown state {}", m.state)))?;
            let Origin::Built {
                started,
                finished,
                window,
                points,
                weeks,
                authorised,
                when,
            } = &m.origin
            else {
                continue;
            };
            if out.iter().any(|o| o.key == m.key) {
                return Err(at("twice in the file"));
            }
            if window.0 > window.1 || *points == 0 || *weeks == 0 {
                return Err(at("an empty window, no cost or no time"));
            }
            for d in [started, finished].into_iter().flatten() {
                if d.get(..4).is_none_or(|y| y.parse::<i32>().is_err()) {
                    return Err(at(&format!("{d} is not a date")));
                }
            }
            let law = |k: &str| {
                p.law(k)
                    .map(|l| l as u16)
                    .ok_or_else(|| at(&format!("unknown law {k}")))
            };
            let when = when
                .iter()
                .map(|c| {
                    Ok(match c {
                        Condition::Law(k) => Resolved::Law(law(k)?),
                        Condition::NotLaw(k) => Resolved::NotLaw(law(k)?),
                        Condition::Technology(k) => Resolved::Technology(
                            tree.tech(k)
                                .ok_or_else(|| at(&format!("unknown technology {k}")))?
                                as u16,
                        ),
                        Condition::NotBefore(y) => Resolved::NotBefore(*y),
                        Condition::AfterWar(k, y) => Resolved::AfterWar(*k, *y),
                    })
                })
                .collect::<Result<_, String>>()?;
            out.push(Monument {
                key: m.key.clone(),
                state: place,
                window: *window,
                points: Fixed::from_int(i64::from(*points)),
                weeks: *weeks,
                authorised: *authorised,
                when,
            });
        }
        Ok(out)
    }
}

/// Why a country may not build a monument now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Already standing or in works.
    Started,
    /// The state is another country's.
    NotTheirs,
    /// The enemy holds the state.
    Occupied,
    /// Another monument is in works in the state.
    Busy,
    /// The condition at this place of [`Monument::when`] does not hold.
    Condition(usize),
}

/// The rule, built at load.
#[derive(Clone, Debug)]
pub struct MonumentsSetup {
    /// The building of the works ([`BUILDING`]).
    pub kind: u16,
    pub monuments: Arc<Vec<Monument>>,
    /// `Switches::war_memory`.
    pub war_memory: bool,
    /// (country, rebels) by tag, with `Switches::civil_war`.
    pub rebels: Option<Vec<(String, String)>>,
}

impl MonumentsSetup {
    pub fn monument(&self, key: &str) -> Option<&Monument> {
        self.monuments.iter().find(|m| m.key == key)
    }

    /// Whether the country `ci` may build `m` today: the region of its state, or why not.
    pub fn check(
        &self,
        world: &GameWorld,
        year: i32,
        ci: usize,
        m: &Monument,
    ) -> Result<u32, Refusal> {
        if world.monuments.of(&m.key).is_some() {
            return Err(Refusal::Started);
        }
        let region = region_of(world, m.state).ok_or(Refusal::NotTheirs)?;
        if usize::from(world.econ.regions[region as usize].market) != ci {
            return Err(Refusal::NotTheirs);
        }
        if !crate::econ::construction::held(world, region) {
            return Err(Refusal::Occupied);
        }
        if world.monuments.in_works().any(|s| s.region == region) {
            return Err(Refusal::Busy);
        }
        match m.when.iter().position(|c| !self.holds(*c, world, year, ci)) {
            Some(i) => Err(Refusal::Condition(i)),
            None => Ok(region),
        }
    }

    pub fn holds(&self, c: Resolved, world: &GameWorld, year: i32, ci: usize) -> bool {
        let law = |l: u16| world.politics.laws_in_force(ci).contains(&Some(l));
        match c {
            Resolved::Law(l) => law(l),
            Resolved::NotLaw(l) => !law(l),
            Resolved::Technology(t) => world
                .research
                .stage
                .get(ci)
                .and_then(|s| s.get(usize::from(t)))
                .is_some_and(|s| *s >= Stage::Industrial),
            Resolved::NotBefore(y) => year >= y,
            Resolved::AfterWar(WarKind::Great, y) => {
                if !self.war_memory {
                    return year >= y;
                }
                world.war_memory.pairs.iter().any(|m| {
                    usize::from(m.country) == ci
                        && m.term() >= GREAT_WAR
                        && !world.war.conflicts.at_war(m.country, m.against)
                })
            }
            Resolved::AfterWar(WarKind::Civil, y) => {
                let Some(rebels) = self.rebels.as_ref().filter(|_| self.war_memory) else {
                    return year >= y;
                };
                let tag = |i: usize| world.countries.iter().nth(i).map(|(_, c)| c.tag.as_str());
                let Some((_, rebel)) = rebels.iter().find(|(c, _)| tag(ci) == Some(c)) else {
                    return false;
                };
                world.war_memory.pairs.iter().any(|m| {
                    usize::from(m.country) == ci
                        && tag(usize::from(m.against)) == Some(rebel)
                        && !world.war.conflicts.at_war(m.country, m.against)
                })
            }
        }
    }

    /// The work of `m` in `region`.
    pub fn work(&self, m: &Monument, region: u32) -> Project {
        Project {
            region,
            kind: self.kind,
            method: 0,
            public: true,
            points: m.points,
            left: m.points,
        }
    }

    /// (region, weeks) of the monuments in works, for `construction::Waiting::slow`.
    pub fn pace(&self, state: &MonumentsState) -> Vec<(u32, u16)> {
        state
            .in_works()
            .filter_map(|s| Some((s.region, self.monument(&s.key)?.weeks)))
            .collect()
    }
}

/// The region of a map state.
pub fn region_of(world: &GameWorld, state: u16) -> Option<u32> {
    world
        .econ
        .regions
        .iter()
        .position(|r| r.state == state)
        .map(|r| r as u32)
}

/// A monument begun in the game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Started {
    pub key: String,
    /// Where its work is, and as which building.
    pub region: u32,
    pub kind: u16,
    pub begun: Day,
    /// The day it was finished and the country that finished it; `None` in works.
    pub finished: Option<(Day, u16)>,
}

/// The monuments begun in the game, in the order they were; empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonumentsState {
    pub started: Vec<Started>,
}

impl MonumentsState {
    pub fn is_empty(&self) -> bool {
        self.started.is_empty()
    }

    pub fn of(&self, key: &str) -> Option<&Started> {
        self.started.iter().find(|s| s.key == key)
    }

    pub fn in_works(&self) -> impl Iterator<Item = &Started> {
        self.started.iter().filter(|s| s.finished.is_none())
    }

    pub fn begin(&mut self, key: &str, work: &Project, date: Date) {
        self.started.push(Started {
            key: key.to_owned(),
            region: work.region,
            kind: work.kind,
            begun: day(date),
            finished: None,
        });
    }

    /// The work of `kind` in `region` is done, by the country `by`. False when it is no
    /// monument's.
    pub fn finish(&mut self, region: u32, kind: u16, date: Date, by: u16) -> bool {
        let work = self.work_mut(region, kind);
        let is_one = work.is_some();
        if let Some(s) = work {
            s.finished = Some((day(date), by));
        }
        is_one
    }

    /// The work of `kind` in `region` left the queue unfinished: the monument may begin again.
    pub fn cancel(&mut self, region: u32, kind: u16) {
        self.started
            .retain(|s| s.finished.is_some() || (s.region, s.kind) != (region, kind));
    }

    fn work_mut(&mut self, region: u32, kind: u16) -> Option<&mut Started> {
        self.started
            .iter_mut()
            .find(|s| s.finished.is_none() && (s.region, s.kind) == (region, kind))
    }
}

/// What a finished monument adds to the legitimacy of the country that finished it, per mille;
/// it fades in equal parts over [`FADES`] months. DESIGN VALUES.
pub const LEGITIMACY: i32 = 10;
pub const FADES: i32 = 60;
/// The most the monuments of a country add together, per mille. DESIGN VALUE.
pub const MOST: i32 = 20;

/// What the monuments add to the legitimacy of the country `ci` in the month of `date`, per
/// mille: those it finished itself, while their states are still its own.
pub fn legitimacy(world: &GameWorld, ci: usize, date: Date) -> i32 {
    let months: i32 = world
        .monuments
        .started
        .iter()
        .filter_map(|s| {
            let ((y, m, _), by) = s.finished?;
            let owner = world.econ.regions.get(s.region as usize)?.market;
            let since = (date.year - y) * 12 + i32::from(date.month) - i32::from(m);
            (usize::from(by) == ci && owner == by).then(|| (FADES - since).clamp(0, FADES))
        })
        .sum();
    (months * LEGITIMACY / FADES).min(MOST)
}

impl HashState for MonumentsState {
    fn hash_state(&self, h: &mut StateHasher) {
        let day = |h: &mut StateHasher, (y, m, d): Day| {
            h.write_i64(i64::from(y));
            h.write_u8(m);
            h.write_u8(d);
        };
        h.write_len(self.started.len());
        for s in &self.started {
            h.write_str(&s.key);
            h.write_u32(s.region);
            h.write_u16(s.kind);
            day(h, s.begun);
            match s.finished {
                Some((d, by)) => {
                    h.write_u8(1);
                    day(h, d);
                    h.write_u16(by);
                }
                None => h.write_u8(0),
            }
        }
    }
}

fn day(d: Date) -> Day {
    (d.year, d.month, d.day)
}

/// The monuments whose work is in no queue any more: the land went where no work follows.
fn lost(world: &GameWorld) -> Vec<(u32, u16)> {
    world
        .monuments
        .in_works()
        .map(|s| (s.region, s.kind))
        .filter(|&(region, kind)| {
            !world
                .econ
                .markets
                .iter()
                .flat_map(|m| &m.queue)
                .any(|p| (p.region, p.kind) == (region, kind))
        })
        .collect()
}

/// Why the AI begins no work on a monument in its years.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    /// No country has the state, or the player has it.
    NotTheAi,
    /// Another monument is in works in the country.
    Turn,
    AtWar,
    Refused(Refusal),
    /// The money of [`purse`] does not pay for it.
    Money,
}

/// The countries with a monument of the state in works: one it only authorises takes no turn
/// (MN9 = A).
fn busy(setup: &MonumentsSetup, world: &GameWorld) -> Vec<u16> {
    let region = |r: u32| world.econ.regions.get(r as usize);
    let works = world.monuments.in_works();
    works
        .filter(|s| setup.monument(&s.key).is_none_or(|m| !m.authorised))
        .filter_map(|s| Some(region(s.region)?.market))
        .collect()
}

/// Whether the AI begins `m` now, a monument in its years: the country and the region, or why not.
fn ready(
    setup: &MonumentsSetup,
    world: &GameWorld,
    year: i32,
    cg: usize,
    busy: &[u16],
    m: &Monument,
) -> Result<(u16, u32), Wait> {
    let region = region_of(world, m.state).ok_or(Wait::NotTheAi)?;
    let owner = world.econ.regions[region as usize].market;
    let ci = usize::from(owner);
    let id = world.countries.iter().nth(ci).map(|(id, _)| id);
    if world.player.is_some() && world.player == id {
        return Err(Wait::NotTheAi);
    }
    if !m.authorised && busy.contains(&owner) {
        return Err(Wait::Turn);
    }
    if crate::war::budget::at_war(world, ci) {
        return Err(Wait::AtWar);
    }
    let region = setup.check(world, year, ci, m).map_err(Wait::Refused)?;
    let market = &world.econ.markets[ci];
    if purse(market, cg) < m.points * market.price[cg] {
        return Err(Wait::Money);
    }
    Ok((owner, region))
}

/// The monuments the AI begins this month, one a country at most: (place in the setup, region).
pub fn begins(
    setup: &MonumentsSetup,
    world: &GameWorld,
    year: i32,
    cg: usize,
) -> Vec<(usize, u32)> {
    let busy = busy(setup, world);
    // One a month in a country, as the money is counted once.
    let mut begun: Vec<u16> = Vec::new();
    let mut out = Vec::new();
    for (i, m) in setup.monuments.iter().enumerate() {
        if !(m.window.0..=m.window.1).contains(&year) {
            continue;
        }
        if let Ok((owner, region)) = ready(setup, world, year, cg, &busy, m)
            && !begun.contains(&owner)
        {
            begun.push(owner);
            out.push((i, region));
        }
    }
    out
}

/// Why each monument in its years that was not begun waits, for the measurements.
pub fn waits(
    setup: &MonumentsSetup,
    world: &GameWorld,
    year: i32,
    cg: usize,
) -> Vec<(usize, Wait)> {
    let busy = busy(setup, world);
    let in_years = |m: &Monument| (m.window.0..=m.window.1).contains(&year);
    let list = setup.monuments.iter().enumerate();
    list.filter(|(_, m)| in_years(m) && world.monuments.of(&m.key).is_none())
        .filter_map(|(i, m)| Some((i, ready(setup, world, year, cg, &busy, m).err()?)))
        .collect()
}

/// The money the AI counts for a monument (MN8): the treasury above the reserve and the public
/// works already promised, and what it may borrow this month, as for the other public works.
fn purse(m: &crate::econ::state::Market, cg: usize) -> Fixed {
    let promised: Fixed = m.queue.iter().filter(|p| p.public).map(|p| p.left).sum();
    m.treasury - m.budget.revenue_avg * m.levers.reserve_weeks() - promised * m.price[cg]
        + crate::econ::money::borrowing_room(m)
}

/// The AI's rule, before the public works spend the month's money (`econ::monthly::Investment`).
pub struct MonumentsMonth {
    pub setup: Arc<MonumentsSetup>,
    /// The construction's good.
    pub construction: u16,
}

impl System<GameWorld> for MonumentsMonth {
    /// The works no queue holds any more, and the monuments begun.
    type Changes = (Vec<(u32, u16)>, Vec<(usize, u32)>);

    fn name(&self) -> &'static str {
        "monuments"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::polity::POLITY)
            .read(crate::research_system::RESEARCH)
            .read(crate::war::WAR)
            .write(crate::econ::week::ECON)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        (
            lost(world),
            begins(
                &self.setup,
                world,
                ctx.date.year,
                usize::from(self.construction),
            ),
        )
    }

    fn apply(&self, ctx: &TickCtx, (lost, begun): Self::Changes, world: &mut GameWorld) {
        for (region, kind) in lost {
            world.monuments.cancel(region, kind);
        }
        for (i, region) in begun {
            let m = &self.setup.monuments[i];
            queue(world, &m.key, self.setup.work(m, region), ctx.date);
        }
    }
}

/// Puts the work of the monument `key` in the queue of the country that owns its region, unless
/// the monument was begun or another is in works there.
pub fn queue(world: &mut GameWorld, key: &str, work: Project, date: Date) {
    if world.monuments.of(key).is_some()
        || world.monuments.in_works().any(|s| s.region == work.region)
    {
        return;
    }
    let Some(owner) = world
        .econ
        .regions
        .get(work.region as usize)
        .map(|r| usize::from(r.market))
    else {
        return;
    };
    let Some(m) = world.econ.markets.get_mut(owner) else {
        return;
    };
    world.monuments.begin(key, &work, date);
    m.queue.push(work);
}
