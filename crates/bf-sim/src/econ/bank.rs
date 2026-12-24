//! What makes a central bank autonomous, and what puts it back under the treasury (DT1,
//! `Switches::central_bank_by_cause`; docs/state.pt-BR.md, "O banco central por causa").
//!
//! Every January 1st, for each bank neither the player nor the AI fixed, one of three doors may
//! be open. None of them reads the calendar:
//!
//! - **gold**: the country is on the gold standard (`gold::Regime::Gold`);
//! - **inflation**: a year of inflation above [`INFLATION`] was followed by a lower one. Once
//!   open it stays: the reform is made;
//! - **region**: more than half of the neighbours have been autonomous for [`REGION_YEARS`]
//!   Januaries in a row. It stays too.
//!
//! A country that leaves gold with no other door open answers to the treasury again, and so does
//! one at war.

use laplace_schelling::{Fixed, HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::gold::Regime;
use super::money::{CentralBank, pct};
use crate::game::GameWorld;

/// Inflation (a year) that leaves a memory: the 20 % of Romelli (2022), who finds it raises the
/// independence of the central bank over the next two years, in developing countries only.
const INFLATION: Fixed = pct(200);
/// Januaries in a row with most neighbours autonomous before a country follows them: about
/// 1 / 0.08, from Romelli's (2022) yearly pull towards the region's average in developing
/// countries (0.080). A derivation of ours, not a figure of the paper.
pub const REGION_YEARS: u8 = 12;

/// Which door holds the bank's autonomy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Door {
    /// None: the bank answers to the treasury.
    #[default]
    Closed,
    Gold,
    Inflation,
    Region,
}

/// What the rule keeps of a bank ([`CentralBank::ByCause`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "BankCause")] // the saved schema already has the `Cause` of a treaty
pub struct Cause {
    pub door: Door,
    /// Januaries in a row most of the neighbours were autonomous, up to [`REGION_YEARS`].
    pub region: u8,
}

impl HashState for Cause {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u8(self.door as u8);
        h.write_u8(self.region);
    }
}

/// What a country shows the rule on January 1st.
#[derive(Clone, Copy, Debug, Default)]
pub struct Signs {
    pub on_gold: bool,
    pub at_war: bool,
    /// Inflation of the year before last and of last year.
    pub before: Fixed,
    pub last: Fixed,
    /// More than half of the neighbours have an autonomous bank.
    pub region: bool,
}

/// The cause a year later.
pub fn step(was: Cause, s: Signs) -> Cause {
    let region = if s.region {
        was.region.saturating_add(1).min(REGION_YEARS)
    } else {
        0
    };
    let door = if s.at_war {
        Door::Closed
    } else if matches!(was.door, Door::Inflation | Door::Region) {
        was.door
    } else if s.before > INFLATION && s.last < s.before {
        Door::Inflation
    } else if region >= REGION_YEARS {
        Door::Region
    } else if s.on_gold {
        Door::Gold
    } else {
        Door::Closed
    };
    Cause { door, region }
}

/// January 1st, after `money::yearly` closed the year's prices. `before` is each market's
/// inflation of the year before last; `borders` the pairs of neighbouring states.
pub fn january(world: &mut GameWorld, borders: &[(u16, u16)], before: &[Fixed], year: i32) {
    let autonomous: Vec<bool> = world
        .econ
        .markets
        .iter()
        .map(|m| !m.money.subordinate(year))
        .collect();
    // (neighbours, autonomous neighbours) of each country.
    let mut around = vec![(0u32, 0u32); autonomous.len()];
    for (a, b) in crate::relations::neighbours(borders, world) {
        for (x, y) in [(a as usize, b as usize), (b as usize, a as usize)] {
            around[x].0 += 1;
            around[x].1 += u32::from(autonomous[y]);
        }
    }
    let banks: Vec<Option<Cause>> = world
        .econ
        .markets
        .iter()
        .enumerate()
        .map(|(ci, m)| {
            let was = match m.money.bank {
                CentralBank::Historical => Cause::default(),
                CentralBank::ByCause(c) => c,
                CentralBank::Autonomous | CentralBank::Subordinate => return None,
            };
            Some(step(
                was,
                Signs {
                    on_gold: world
                        .gold
                        .countries
                        .get(ci)
                        .is_some_and(|s| s.regime == Regime::Gold),
                    at_war: crate::war::budget::at_war(world, ci),
                    before: before.get(ci).copied().unwrap_or(Fixed::ZERO),
                    last: m.money.inflation_last_year,
                    region: around[ci].1 * 2 > around[ci].0,
                },
            ))
        })
        .collect();
    for (m, cause) in world.econ.markets.iter_mut().zip(banks) {
        let Some(cause) = cause else { continue };
        let money = &mut m.money;
        if cause.door == Door::Closed {
            money.autonomous_since = 0;
        } else if money.autonomous_since == 0 {
            money.autonomous_since = year;
        }
        money.bank = CentralBank::ByCause(cause);
    }
}

/// The bank of a country left to the rule in the middle of a year (a new country, a player who
/// gives the choice back): under this rule it answers to the treasury until January, else it is
/// the historical one.
pub fn unfixed(world: &GameWorld) -> CentralBank {
    let ruled = world
        .econ
        .markets
        .iter()
        .any(|m| matches!(m.money.bank, CentralBank::ByCause(_)));
    if ruled {
        CentralBank::ByCause(Cause::default())
    } else {
        CentralBank::Historical
    }
}

/// Country `ci` leaves its bank to the rule in force. A bank already under it stays as it is;
/// under the rule by cause every other door is shut until the next January.
pub fn leave_to_rule(world: &mut GameWorld, ci: usize) {
    let rule = unfixed(world);
    if let Some(m) = world
        .econ
        .markets
        .get_mut(ci)
        .filter(|m| m.money.bank.fixed())
    {
        m.money.bank = rule;
        if matches!(rule, CentralBank::ByCause(_)) {
            m.money.autonomous_since = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn door(door: Door) -> Cause {
        Cause { door, region: 0 }
    }

    #[test]
    fn gold_opens_and_leaving_it_closes() {
        let gold = Signs {
            on_gold: true,
            ..Signs::default()
        };
        assert_eq!(step(Cause::default(), gold).door, Door::Gold);
        assert_eq!(
            step(door(Door::Gold), Signs::default()).door,
            Door::Closed,
            "off gold, back to the treasury"
        );
    }

    #[test]
    fn inflation_opens_when_it_falls_and_stays() {
        let rising = Signs {
            before: pct(250),
            last: pct(400),
            ..Signs::default()
        };
        assert_eq!(step(Cause::default(), rising).door, Door::Closed);
        let falling = Signs {
            before: pct(400),
            last: pct(100),
            ..Signs::default()
        };
        let made = step(Cause::default(), falling);
        assert_eq!(made.door, Door::Inflation);
        assert_eq!(step(made, Signs::default()).door, Door::Inflation);
        // Below the limit nobody remembers.
        let mild = Signs {
            before: pct(180),
            last: pct(50),
            ..Signs::default()
        };
        assert_eq!(step(Cause::default(), mild).door, Door::Closed);
    }

    #[test]
    fn the_region_takes_its_years_in_a_row() {
        let most = Signs {
            region: true,
            ..Signs::default()
        };
        let mut c = Cause::default();
        for _ in 1..REGION_YEARS {
            c = step(c, most);
            assert_eq!(c.door, Door::Closed);
        }
        assert_eq!(step(c, most).door, Door::Region);
        // A year without the majority starts the count again.
        assert_eq!(step(c, Signs::default()), Cause::default());
    }

    #[test]
    fn war_closes_every_door() {
        for d in [Door::Gold, Door::Inflation, Door::Region] {
            let war = Signs {
                on_gold: true,
                at_war: true,
                ..Signs::default()
            };
            assert_eq!(step(door(d), war).door, Door::Closed);
        }
    }
}
