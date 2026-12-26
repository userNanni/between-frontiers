//! Historical characters, the part without effect (`Switches::characters`; fatia H7 of
//! `docs/history-rails.pt-BR.md`, "Personagens"). A character is read from
//! `data/history/characters.ron`, with its Wikidata item as the source of every line (HR9):
//!
//! - one already in office before the scenario starts (`office.start` before 1925) sits in the
//!   head-of-government slot from the first month;
//! - any other appears with a chance of 1/24 each month of its window in which its condition
//!   holds (HR10); with no condition, no appearance;
//! - every one, appeared or not, dies with the mortality of its country at its age (not on the
//!   historical date): a head of government who dies leaves the slot empty. With
//!   `Switches::historical_lives`, nobody dies before the day of their death in history, and the
//!   country's mortality counts from that day on.
//!
//! Both draws come from a stream of their own, a hash of (seed, character, month): no other
//! system's generator is consumed and adding a character does not change the others' draws.
//!
//! H7b, the effects (same switch): an agitator who appeared and lives leads its movement
//! (`MovementState::leader`), and `leader_push` adds up to [`crate::polity::AGITATOR_SHARE`] of
//! the margin of a cause that holds, never a cause; a law its movement wins is enacted by
//! `Enactor::Led`. A group leader leads its interest group (`PoliticsState::leaders`) and moves
//! the group's backing of the laws it pushes by [`GROUP_LEADER_STANCE`]. A head of government
//! seated adds [`HEAD_LEGITIMACY`] to the legitimacy.

use std::sync::Arc;

use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::rng::Rng;
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use laplace_schelling::{Date, Fixed};
use serde::{Deserialize, Serialize};

use crate::demography::{AGE_GROUPS, life_expectancy, mortality};
use crate::game::GameWorld;
use crate::history_entries::{Condition, Day, EntriesFile, parse_date};
use crate::politics::Politics;

/// One in this many: the chance of appearing in a month of the window with the condition
/// (HR10; a design value of 2026-11-16, two years on average).
pub const APPEAR_ONE_IN: u64 = 24;
/// The streams of the two draws.
const APPEAR_STREAM: u64 = 0xC4A2_0001;
const DEATH_STREAM: u64 = 0xC4A2_0002;

/// What the character is.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub enum Role {
    /// Leads the movement (catalogue key) of its country.
    Agitator(String),
    /// Heads the government of its country.
    HeadOfGovernment,
    /// Leads the interest group (catalogue key) of its country (H7b).
    GroupLeader(String),
}

/// H7b: the group leader's push on its group's backing of each law it pushes, per mille of a
/// full stance unit (`docs/history-rails.pt-BR.md`, "Tipos": up to ±150). DESIGN VALUE.
pub const GROUP_LEADER_STANCE: i64 = 150;
/// H7b: the legitimacy a seated head of government adds, per mille. DESIGN VALUE.
pub const HEAD_LEGITIMACY: i32 = 50;

/// A post held, from the item's "position held" (P39) with its start time (P580).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Office {
    /// The Wikidata item of the position.
    pub position: String,
    /// `YYYY-MM-DD`.
    pub start: String,
}

/// `data/history/characters.ron`: one character.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterDef {
    pub key: String,
    pub name: String,
    /// The Wikidata item, the source of the line (HR9).
    pub wikidata: String,
    /// Date of birth (P569) and of death (P570), `YYYY-MM-DD`: the birth gives the age; the
    /// death is the reference, and the first day of the draw with `Switches::historical_lives`.
    pub born: String,
    pub died: String,
    /// Tag of 1925.
    pub country: String,
    pub role: Role,
    /// The keys of the entries of `data/history/entries.ron` it moves (HR9: only those who
    /// move one).
    pub moves: Vec<String>,
    /// First and last year it may appear.
    pub window: (i32, i32),
    /// All must hold for the draw. Empty: always.
    pub when: Vec<Condition>,
    /// The head of government's office: before 1925, seated from the start; after, the
    /// reference date of the scorecard.
    #[serde(default)]
    pub office: Option<Office>,
    /// H7b: the laws (catalogue keys) a group leader pushes its group to back.
    #[serde(default)]
    pub laws: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharactersFile {
    pub characters: Vec<CharacterDef>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Character {
    country: usize,
    /// H7b: the movement it leads (agitator) or the interest group (group leader).
    movement: Option<usize>,
    group: Option<usize>,
    laws: Vec<u16>,
    born: i32,
    /// The day of the death in history.
    died: Day,
    head: bool,
    seated: bool,
    window: (i32, i32),
    when: Vec<crate::history_entries::Resolved>,
    /// Hash of the key: the entity of both draws.
    entity: u64,
}

/// The characters resolved against the catalogue, the entries and the countries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharactersSetup {
    characters: Vec<Character>,
    countries: usize,
    /// `Switches::historical_lives`: no death before the day of the death in history.
    historical_lives: bool,
}

/// FNV-1a of the key: stable across the file's order.
fn key_hash(key: &str) -> u64 {
    key.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

impl CharactersFile {
    /// Checks every key, date and source, and resolves them. `start` is the scenario's first
    /// day: an office begun before it is held from the first month.
    pub fn resolve(
        &self,
        p: &Politics,
        entries: Option<&EntriesFile>,
        tags: &[&str],
        start: Date,
    ) -> Result<CharactersSetup, String> {
        let mut characters = Vec::new();
        let mut keys = std::collections::BTreeSet::new();
        for c in &self.characters {
            let at = |m: &str| format!("history/characters.ron, {}: {m}", c.key);
            if !keys.insert(c.key.as_str()) {
                return Err(at("repeated key"));
            }
            let country = tags
                .iter()
                .position(|t| *t == c.country)
                .ok_or_else(|| at(&format!("unknown country {}", c.country)))?;
            let item = |q: &str| {
                q.len() > 1 && q.starts_with('Q') && q[1..].bytes().all(|b| b.is_ascii_digit())
            };
            if !item(&c.wikidata) {
                return Err(at("no Wikidata item"));
            }
            let born = parse_date(&c.born).ok_or_else(|| at("no date of birth"))?;
            let died = parse_date(&c.died).ok_or_else(|| at("no date of death"))?;
            if c.window.0 > c.window.1 {
                return Err(at("an empty window"));
            }
            if c.moves.is_empty() {
                return Err(at("moves no entry (HR9)"));
            }
            if let Some(file) = entries {
                for m in &c.moves {
                    file.entries
                        .iter()
                        .find(|e| &e.key == m && e.country == c.country)
                        .ok_or_else(|| at(&format!("no entry {m} of {}", c.country)))?;
                }
            }
            let head = matches!(c.role, Role::HeadOfGovernment);
            let movement = match &c.role {
                Role::Agitator(k) => Some(
                    p.movement(k)
                        .ok_or_else(|| at(&format!("unknown movement {k}")))?,
                ),
                _ => None,
            };
            let group = match &c.role {
                Role::GroupLeader(k) => Some(
                    p.interest_groups
                        .iter()
                        .position(|g| &g.key == k)
                        .ok_or_else(|| at(&format!("unknown interest group {k}")))?,
                ),
                _ => None,
            };
            let laws = c
                .laws
                .iter()
                .map(|k| {
                    p.law(k)
                        .map(|l| l as u16)
                        .ok_or_else(|| at(&format!("unknown law {k}")))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let seated = match &c.office {
                Some(o) => {
                    if !head || !item(&o.position) {
                        return Err(at("an office without a position or not a head"));
                    }
                    parse_date(&o.start).ok_or_else(|| at("no office start"))? < start
                }
                None => false,
            };
            characters.push(Character {
                country,
                movement,
                group,
                laws,
                born: born.year,
                died: day(died),
                head,
                seated,
                window: c.window,
                when: c
                    .when
                    .iter()
                    .map(|w| crate::history_entries::resolve_condition(p, w).map_err(|m| at(&m)))
                    .collect::<Result<_, _>>()?,
                entity: key_hash(&c.key),
            });
        }
        Ok(CharactersSetup {
            characters,
            countries: tags.len(),
            historical_lives: false,
        })
    }
}

fn day(d: Date) -> Day {
    (d.year, d.month, d.day)
}

/// One character in the run.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterState {
    pub appeared: Option<Day>,
    pub died: Option<Day>,
}

/// Every character of `data/history/characters.ron`, in its order, and the head of government of
/// each country (an index into `characters`); empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharactersState {
    pub characters: Vec<CharacterState>,
    pub heads: Vec<Option<u16>>,
}

impl CharactersState {
    pub fn is_empty(&self) -> bool {
        self.characters.is_empty() && self.heads.is_empty()
    }

    /// The character heading `country`'s government.
    pub fn head(&self, country: usize) -> Option<usize> {
        self.heads.get(country).copied().flatten().map(usize::from)
    }
}

impl HashState for CharactersState {
    fn hash_state(&self, h: &mut StateHasher) {
        let opt = |h: &mut StateHasher, d: &Option<Day>| match d {
            Some((y, m, dd)) => {
                h.write_u8(1);
                h.write_i64(i64::from(*y));
                h.write_u8(*m);
                h.write_u8(*dd);
            }
            None => h.write_u8(0),
        };
        for c in &self.characters {
            opt(h, &c.appeared);
            opt(h, &c.died);
        }
        for s in &self.heads {
            h.write_u32(s.map_or(u32::MAX, u32::from));
        }
    }
}

/// Life expectancy of each country: its regions' last month weighted by their people. `None`
/// before the first month of the demography.
fn life_by_country(world: &GameWorld, n: usize) -> Vec<Option<Fixed>> {
    let mut sum = vec![(0i128, 0i128); n];
    for (ri, r) in world.econ.regions.iter().enumerate() {
        let (Some(v), Some(ages)) = (
            world.demography.vital.get(ri),
            world.demography.ages.get(ri),
        ) else {
            continue;
        };
        let people: i64 = ages.iter().sum();
        if let Some(s) = sum.get_mut(usize::from(r.market)) {
            s.0 += i128::from(v.life.raw()) * i128::from(people);
            s.1 += i128::from(people);
        }
    }
    sum.into_iter()
        .map(|(l, p)| (p > 0).then(|| Fixed::from_raw((l / p) as i64)))
        .collect()
}

/// The health level whose life expectancy is `life` (the schedule is increasing in health).
fn health_of(life: Fixed) -> Fixed {
    let (mut lo, mut hi) = (0i64, Fixed::SCALE);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if life_expectancy(Fixed::from_raw(mid)) < life {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Fixed::from_raw(lo)
}

/// The month's number since year 0: the draws' tick.
fn month_index(d: Date) -> u64 {
    (i64::from(d.year) * 12 + i64::from(d.month) - 1) as u64
}

/// One month of every character: who dies, who appears, who heads each government.
pub fn month(setup: &CharactersSetup, world: &GameWorld, date: Date, seed: u64) -> CharactersState {
    let mut next = world.characters.clone();
    next.characters
        .resize(setup.characters.len(), CharacterState::default());
    next.heads.resize(setup.countries, None);
    let idle = crate::econ::gold::unemployment(&world.econ.regions, world.econ.markets.len());
    let life = life_by_country(world, setup.countries);
    let tick = month_index(date);
    for (i, (c, st)) in setup
        .characters
        .iter()
        .zip(&mut next.characters)
        .enumerate()
    {
        if st.died.is_some() {
            continue;
        }
        // Death, at the country's mortality for the age; not before its day in history, with
        // `historical_lives`.
        let spared = setup.historical_lives && day(date) < c.died;
        if let Some(l) = life.get(c.country).copied().flatten().filter(|_| !spared) {
            let age = (date.year - c.born).max(0) as usize;
            let rate = mortality(health_of(l))[(age / 5).min(AGE_GROUPS - 1)];
            let mut rng = Rng::stream(seed, tick, DEATH_STREAM, c.entity);
            // Deaths per 100,000 a year: per 1,200,000 a month.
            if (rng.below(1_200_000) as i64) < rate {
                st.died = Some(day(date));
                if next.heads.get(c.country) == Some(&Some(i as u16)) {
                    next.heads[c.country] = None;
                }
                continue;
            }
        }
        if st.appeared.is_some() {
            continue;
        }
        let appears = if c.seated {
            true
        } else {
            let u = idle.get(c.country).copied().unwrap_or(Fixed::ZERO);
            (c.window.0..=c.window.1).contains(&date.year)
                && c.when
                    .iter()
                    .all(|w| crate::history_entries::holds(*w, world, c.country, u))
                && Rng::stream(seed, tick, APPEAR_STREAM, c.entity).below(APPEAR_ONE_IN) == 0
        };
        if appears {
            st.appeared = Some(day(date));
            if c.head {
                next.heads[c.country] = Some(i as u16);
            }
        }
    }
    next
}

impl CharactersSetup {
    /// The same characters with `Switches::historical_lives` as given.
    pub fn with_historical_lives(&self, on: bool) -> Self {
        Self {
            historical_lives: on,
            ..self.clone()
        }
    }

    /// H7b: how the leader `ch` (an index into the characters) moves its group's backing of
    /// `law`, per mille of a full stance unit: [`GROUP_LEADER_STANCE`] for a law it pushes.
    pub fn group_push(&self, ch: u32, law: u16) -> i64 {
        self.characters
            .get(ch as usize)
            .filter(|c| c.group.is_some() && c.laws.contains(&law))
            .map_or(0, |_| GROUP_LEADER_STANCE)
    }

    /// H7b: puts every living character who appeared at the head of its movement or group, and
    /// takes the dead away.
    pub fn lead(&self, world: &mut GameWorld) {
        let groups = world.politics.clout.first().map_or(0, Vec::len);
        let n = world.politics.movements.len();
        if world.politics.leaders.len() < n {
            world.politics.leaders.resize(n, vec![None; groups]);
        }
        for (i, c) in self.characters.iter().enumerate() {
            let Some(st) = world.characters.characters.get(i) else {
                continue;
            };
            let on = st.appeared.is_some() && st.died.is_none();
            let id = i as u32;
            let put = |slot: &mut Option<u32>| {
                if on {
                    *slot = Some(id);
                } else if *slot == Some(id) {
                    *slot = None;
                }
            };
            if let Some(k) = c.movement
                && let Some(m) = world
                    .politics
                    .movements
                    .get_mut(c.country)
                    .and_then(|v| v.get_mut(k))
            {
                put(&mut m.leader);
            }
            if let Some(g) = c.group
                && let Some(slot) = world.politics.leaders.get_mut(c.country).and_then(|v| {
                    if v.len() <= g {
                        v.resize(g + 1, None);
                    }
                    v.get_mut(g)
                })
            {
                put(slot);
            }
        }
    }
}

/// The monthly system.
pub struct CharactersMonth {
    pub setup: Arc<CharactersSetup>,
}

impl System<GameWorld> for CharactersMonth {
    type Changes = Option<CharactersState>;

    fn name(&self) -> &'static str {
        "characters"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 8 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::demography::DEMOGRAPHY)
            .read(crate::polity::POLITY)
            .write(crate::polity::POLITY)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        let next = month(&self.setup, world, ctx.date, ctx.seed);
        (next != world.characters).then_some(next)
    }

    fn apply(&self, _ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        if let Some(n) = changes {
            world.characters = n;
            // H7b: the leaders follow who lives.
            self.setup.lead(world);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_inverts_the_life_expectancy() {
        for raw in [0, 250, 400, 600, 1000] {
            let h = Fixed::from_raw(raw);
            let life = life_expectancy(h);
            assert_eq!(life_expectancy(health_of(life)), life);
        }
    }

    #[test]
    fn the_key_hash_is_stable() {
        assert_eq!(key_hash(""), 0xcbf2_9ce4_8422_2325);
        assert_ne!(key_hash("hitler"), key_hash("stalin"));
    }
}
