//! The historical characters (H7, `characters`, `docs/history-rails.pt-BR.md`, "Personagens"),
//! for the Agendas' historical track: who each one is, the day they appeared and died in the run,
//! the head of government now, and the reference of the item (Wikidata). Read from
//! `GameWorld::characters` and `data/history/characters.ron`; empty with the switch off. Without
//! effect on the run yet: the screen only shows.

use std::sync::OnceLock;

use bf_sim::characters::{CharactersFile, Role};
use bf_sim::game::GameWorld;
use bf_sim::history_entries::{Day, parse_date};
use bf_sim::polity::{MovementState, Pressure, PressureTerm};
use laplace_schelling::calendar::Date;

/// What the character is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CharacterRole {
    /// Leads the movement (`movement-<key>`).
    Agitator(String),
    HeadOfGovernment,
    /// Leads the interest group (`ig-<key>`), H7b.
    GroupLeader(String),
}

/// One character.
#[derive(Clone, Debug, PartialEq)]
pub struct CharacterLine {
    pub name: String,
    /// The Wikidata item, the source of every line.
    pub wikidata: String,
    pub tag: String,
    pub role: CharacterRole,
    pub born: Option<Date>,
    /// The day it died in history (the reference only: the run draws its own).
    pub died_ref: Option<Date>,
    pub window: (i32, i32),
    /// The day the office began in history, for a head of government.
    pub office: Option<Date>,
    pub appeared: Option<Day>,
    pub died: Option<Day>,
    /// Heads its country's government now.
    pub head: bool,
    /// H7b: the laws (catalogue keys) a group leader pushes its group to back.
    pub laws: Vec<String>,
    /// The movement the agitator leads now, as it stands.
    pub push: Option<LeaderPush>,
}

/// What an agitator adds to its movement now, per mille.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeaderPush {
    /// The leader's own points; zero while the cause does not hold.
    pub leader: i32,
    /// The movement's whole pressure, the leader's points in it.
    pub pressure: i32,
}

impl LeaderPush {
    /// The movement of country `c` that character `i` leads; `None` if it leads none.
    fn read(world: &GameWorld, c: usize, i: usize) -> Option<Self> {
        let led = |m: &MovementState| m.leader.is_some_and(|l| l as usize == i);
        let movements = world.politics.movements.get(c)?;
        let k = movements.iter().position(led)?;
        let history = world.history_pressure.factor(c, k);
        let terms = Pressure::of(&movements[k], history).terms;
        let leader = terms.iter().find(|t| t.0 == PressureTerm::Leader);
        Some(Self {
            leader: leader.map_or(0, |t| t.1),
            pressure: i32::from(movements[k].pressure),
        })
    }
}

impl CharacterLine {
    /// H7b: it appeared and lives, so its effect is on.
    pub fn alive(&self) -> bool {
        self.appeared.is_some() && self.died.is_none()
    }

    /// The day it appeared in the run, or died after appearing (`true`), when it is news in
    /// `month`: in the last [`ALERT_MONTHS`](crate::history_view::ALERT_MONTHS). A head who
    /// already governed when the campaign began did not appear, and who died before appearing
    /// moved nothing.
    pub fn news(&self, month: (i32, u8)) -> Option<(Day, bool)> {
        let appeared = self.appeared?;
        let seated = self.office.is_some_and(|o| o.year < self.window.0);
        let (day, died) = match self.died {
            Some(d) => (d, true),
            None if seated => return None,
            None => (appeared, false),
        };
        let months = (month.0 - day.0) * 12 + i32::from(month.1) - i32::from(day.1);
        (0..crate::history_view::ALERT_MONTHS)
            .contains(&months)
            .then_some((day, died))
    }
}

/// H7b: the name of character `i` (an index into the file), for a law its movement won.
pub fn name_of(i: u32) -> Option<String> {
    shared()?.characters.get(i as usize).map(|c| c.name.clone())
}

/// The characters of the game's `data/` folder, read on first use; `None` when the file is
/// missing or does not parse.
fn shared() -> Option<&'static CharactersFile> {
    static FILE: OnceLock<Option<CharactersFile>> = OnceLock::new();
    FILE.get_or_init(|| {
        let path = crate::paths::Paths::discover()
            .data
            .join("history/characters.ron");
        let text = std::fs::read_to_string(path).ok()?;
        ron::from_str(&text).ok()
    })
    .as_ref()
}

/// Every character, those of `tag` first; empty with the switch off or without the file.
pub fn read(world: &GameWorld, tag: &str) -> Vec<CharacterLine> {
    shared().map_or_else(Vec::new, |f| read_with(f, world, tag))
}

/// [`read`] with the characters given.
pub fn read_with(file: &CharactersFile, world: &GameWorld, tag: &str) -> Vec<CharacterLine> {
    let state = &world.characters;
    if state.characters.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<CharacterLine> = file
        .characters
        .iter()
        .zip(&state.characters)
        .enumerate()
        .map(|(i, (d, s))| {
            let country = world.countries.iter().position(|(_, c)| c.tag == d.country);
            CharacterLine {
                name: d.name.clone(),
                wikidata: d.wikidata.clone(),
                tag: d.country.clone(),
                role: match &d.role {
                    Role::Agitator(m) => CharacterRole::Agitator(m.clone()),
                    Role::HeadOfGovernment => CharacterRole::HeadOfGovernment,
                    Role::GroupLeader(g) => CharacterRole::GroupLeader(g.clone()),
                },
                born: parse_date(&d.born),
                died_ref: parse_date(&d.died),
                window: d.window,
                office: d.office.as_ref().and_then(|o| parse_date(&o.start)),
                appeared: s.appeared,
                died: s.died,
                head: country.is_some_and(|c| state.head(c) == Some(i)),
                laws: d.laws.clone(),
                push: country.and_then(|c| LeaderPush::read(world, c, i)),
            }
        })
        .collect();
    out.sort_by_key(|c| c.tag != tag);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(office: i32, window: i32, appeared: Option<Day>, died: Option<Day>) -> CharacterLine {
        CharacterLine {
            name: "A".into(),
            wikidata: "Q1".into(),
            tag: "AAA".into(),
            role: CharacterRole::HeadOfGovernment,
            born: None,
            died_ref: None,
            window: (window, window),
            office: Some(Date::new(office, 3, 4)),
            appeared,
            died,
            head: died.is_none(),
            laws: Vec::new(),
            push: None,
        }
    }

    #[test]
    fn who_came_or_died_is_news_for_a_year() {
        let came = Some((1932, 5, 8));
        let c = head(1933, 1932, came, None);
        assert_eq!(c.news((1932, 5)), Some(((1932, 5, 8), false)));
        assert_eq!(c.news((1933, 4)), Some(((1932, 5, 8), false)));
        assert_eq!(c.news((1933, 5)), None);
        // The death takes the place of the arrival.
        let c = head(1933, 1932, came, Some((1932, 9, 8)));
        assert_eq!(c.news((1932, 10)), Some(((1932, 9, 8), true)));
        // In office before the campaign: only the death is news.
        let first = Some((1925, 1, 8));
        assert_eq!(head(1922, 1925, first, None).news((1925, 2)), None);
        let c = head(1922, 1925, first, Some((1926, 1, 8)));
        assert_eq!(c.news((1926, 2)), Some(((1926, 1, 8), true)));
        // Not come, or dead before coming.
        assert_eq!(head(1933, 1932, None, None).news((1932, 5)), None);
        let c = head(1933, 1932, None, Some((1930, 1, 8)));
        assert_eq!(c.news((1930, 2)), None);
    }
}
