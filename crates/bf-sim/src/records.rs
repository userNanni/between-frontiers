//! What the world remembers only to show it: the wars that ended, who gave notice of an
//! agreement, the terms a debt had before each revision, why capital left or stayed, the
//! confidence month by month. A record only (`docs/saves.pt-BR.md`, "Registros para a tela"):
//! no rule reads it and the world's hash leaves it out, so a world runs the same with it.
//!
//! Each system writes its part in its `apply`; [`RecordsMonth`] writes the two that no system
//! owns, the size of the armies and the day each agenda came into force. A save from before
//! version 110 opens with everything empty: what happened before is not made up.

use std::sync::Arc;

use laplace_schelling::{Access, Cadence, Date, Fixed, System, TickCtx};
use serde::{Deserialize, Serialize};

use crate::agendas::AgendasSetup;
use crate::econ::confidence::ContagionSource;
use crate::game::GameWorld;
use crate::treaty::Proposal;
use crate::war::Military;

/// Months of the confidence kept month by month; before them, only the Januaries.
pub const LEVEL_MONTHS: usize = 240;

/// Sources of the contagion kept for each market, the strongest first.
pub const SOURCES: usize = 3;

/// How a war ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WarEnd {
    /// The two sides signed an agreement.
    Peace,
    /// The side that declared it gave up: nothing changed hands.
    Withdrawn,
    /// A colonial war the new country lost.
    Surrendered,
}

/// A war that ended. Countries are market indices, as in `war::crisis::War`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndedWar {
    pub id: u32,
    pub side_a: Vec<u16>,
    pub side_b: Vec<u16>,
    pub demand: Proposal,
    pub since: Date,
    pub until: Date,
    pub end: WarEnd,
    /// The agreement that ended it, with [`WarEnd::Peace`].
    pub agreement: Option<u32>,
    /// (region, occupier) held by one side from the other in the war's last week.
    pub held: Vec<(u32, u16)>,
}

/// A notice given of an agreement (`treaty_table::denounce_valued`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub agreement: u32,
    /// The tag of the country that wants out.
    pub by: String,
    pub date: Date,
    /// The year the agreement ends.
    pub ends: i32,
}

/// The terms of a debt between governments just before a revision (`treaty_exec::queue`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    /// `InterstateDebt::id`.
    pub debt: u32,
    pub year: i32,
    pub principal: Fixed,
    pub rate: Fixed,
    pub annuity: Fixed,
    pub years_left: u16,
    /// What the revision took off the principal.
    pub forgiven: Fixed,
}

/// What a fund did with its money abroad in the last month, by market of the fund.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outflow {
    /// What it was ready to send.
    pub offered: Fixed,
    /// What left the country, and the works paid with earnings kept abroad.
    pub sent: Fixed,
    pub from_kept: Fixed,
    /// The return it asks at home, and that of the best site abroad (zero with none).
    pub home_return: Fixed,
    pub best_return: Fixed,
    /// Sites that beat the return at home.
    pub sites: u32,
    /// Money the split put in sites it filled: by their idle hands, by the host's room.
    pub full_hands: Fixed,
    pub full_room: Fixed,
    /// Money the split placed and that built nothing, for want of hands and of room.
    pub unbuilt_hands: Fixed,
    pub unbuilt_room: Fixed,
}

/// The foreign works a host can take in a month (`foreign_capital::MAX_INFLOW`), and took.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostRoom {
    pub ceiling: Fixed,
    pub used: Fixed,
}

/// The part of the foreign owners' profit that stayed with the host's own owners in a year
/// (`Switches::capital_local_payout`), by host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalPayout {
    pub year: i32,
    pub by_host: Vec<Fixed>,
}

/// The confidence of every market in one month: investors, banks, households.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Levels {
    pub year: i32,
    pub month: u8,
    pub levels: Vec<[i16; 3]>,
}

/// The men in the forces of every country on a 1 January.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Armies {
    pub year: i32,
    pub men: Vec<i64>,
}

/// An agenda in force and the month it came into force; `None` when it already was at the
/// first reading.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgendaSince {
    pub key: String,
    pub since: Option<Date>,
}

/// What a payment between two treasuries was for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransferKind {
    /// A payment on signing (`treaty_exec::queue`).
    Settlement,
    /// A tribute, month by month (`treaty_system::apply_month`).
    Tribute,
    /// What an occupier takes (`war::system`).
    Occupation,
}

/// What one treasury paid another in a year, by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transfer {
    pub year: i32,
    pub from: u16,
    pub to: u16,
    pub kind: TransferKind,
    pub amount: Fixed,
}

/// The records (`GameWorld::records`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Records {
    /// Oldest first.
    pub wars: Vec<EndedWar>,
    pub notices: Vec<Notice>,
    /// Oldest first.
    pub revisions: Vec<Revision>,
    /// By region: who came from another state last month only because of the empty places
    /// (`Switches::migration_to_vacancy`; empty while it is off).
    pub by_vacancy: Vec<i64>,
    /// By market, last month; empty while no fund looks abroad.
    pub outflows: Vec<Outflow>,
    pub rooms: Vec<HostRoom>,
    /// The current year last, at most two.
    pub local_payout: Vec<LocalPayout>,
    /// By market, last month: whose panic took how much from its investors, in thousandths of
    /// a point (`confidence::contagion_from`).
    pub contagion: Vec<Vec<(ContagionSource, i64)>>,
    /// Oldest first: every month of the last [`LEVEL_MONTHS`], the Januaries before them.
    pub levels: Vec<Levels>,
    /// Oldest first.
    pub armies: Vec<Armies>,
    /// The agendas in force, in the file's order.
    pub agendas: Vec<AgendaSince>,
    /// The agendas were read once: from then on, a new one has a date.
    pub read_agendas: bool,
    /// Oldest first.
    pub transfers: Vec<Transfer>,
}

impl Records {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// A payment between treasuries, added to the year's line of the pair and kind.
    pub fn transfer(&mut self, from: u16, to: u16, year: i32, kind: TransferKind, amount: Fixed) {
        if from == to || amount == Fixed::ZERO {
            return;
        }
        let line = self
            .transfers
            .iter_mut()
            .rev()
            .take_while(|t| t.year == year)
            .find(|t| (t.from, t.to, t.kind) == (from, to, kind));
        match line {
            Some(t) => t.amount += amount,
            None => self.transfers.push(Transfer {
                year,
                from,
                to,
                kind,
                amount,
            }),
        }
    }

    /// `amount` of a foreign plant's profit stayed with the owners of `host`, of `markets`.
    pub fn stayed(&mut self, year: i32, host: usize, markets: usize, amount: Fixed) {
        if self.local_payout.last().is_none_or(|p| p.year != year) {
            self.local_payout.push(LocalPayout {
                year,
                by_host: Vec::new(),
            });
            let extra = self.local_payout.len().saturating_sub(2);
            self.local_payout.drain(..extra);
        }
        if let Some(p) = self.local_payout.last_mut() {
            if p.by_host.len() < markets {
                p.by_host.resize(markets, Fixed::ZERO);
            }
            if let Some(v) = p.by_host.get_mut(host) {
                *v += amount;
            }
        }
    }

    /// The month's levels; the month that leaves the window stays only if it is a January.
    pub fn level(&mut self, year: i32, month: u8, levels: Vec<[i16; 3]>) {
        self.levels.push(Levels {
            year,
            month,
            levels,
        });
        if let Some(i) = self.levels.len().checked_sub(LEVEL_MONTHS + 1)
            && self.levels[i].month != 1
        {
            self.levels.remove(i);
        }
    }

    /// The agendas in force on `date`, by key: those that already were keep their date.
    pub fn agendas(&mut self, on: Vec<String>, date: Option<Date>) {
        let before = std::mem::take(&mut self.agendas);
        self.agendas = on
            .into_iter()
            .map(|key| {
                let since = match before.iter().find(|a| a.key == key) {
                    Some(a) => a.since,
                    None => date,
                };
                AgendaSince { key, since }
            })
            .collect();
    }
}

/// The records no other system writes: the armies each January and the agendas each month.
pub struct RecordsMonth {
    pub military: Option<Arc<Military>>,
    pub agendas: Option<Arc<AgendasSetup>>,
}

pub struct Month {
    armies: Option<Vec<i64>>,
    agendas: Option<Vec<String>>,
}

impl System<GameWorld> for RecordsMonth {
    type Changes = Month;

    fn name(&self) -> &'static str {
        "records"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::polity::POLITY)
            .read(crate::war::state::WAR)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Month {
        let armies = self
            .military
            .as_ref()
            .filter(|_| ctx.date.month == 1)
            .map(|mil| {
                let men = |c: &crate::war::state::CountryWar| -> i64 {
                    c.formations
                        .iter()
                        .map(|f| crate::war::state::men(mil, f))
                        .sum()
                };
                world.war.countries.iter().map(men).collect()
            });
        let agendas = self.agendas.as_ref().map(|s| {
            s.agendas
                .iter()
                .zip(s.active(world))
                .filter(|(_, on)| *on)
                .map(|(a, _)| a.key.clone())
                .collect()
        });
        Month { armies, agendas }
    }

    fn apply(&self, ctx: &TickCtx, m: Month, world: &mut GameWorld) {
        if let Some(men) = m.armies {
            world.records.armies.push(Armies {
                year: ctx.date.year,
                men,
            });
        }
        if let Some(on) = m.agendas {
            // At the first reading of all, nobody knows since when they hold.
            let first = !world.records.read_agendas;
            world.records.read_agendas = true;
            world.records.agendas(on, (!first).then_some(ctx.date));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pair_has_one_line_a_year_and_kind() {
        let mut r = Records::default();
        let one = Fixed::ONE;
        r.transfer(0, 1, 1925, TransferKind::Tribute, one);
        r.transfer(1, 0, 1925, TransferKind::Tribute, one);
        r.transfer(0, 1, 1925, TransferKind::Occupation, one);
        r.transfer(0, 1, 1925, TransferKind::Tribute, one);
        r.transfer(0, 1, 1926, TransferKind::Tribute, one);
        r.transfer(1, 1, 1926, TransferKind::Tribute, one);
        let lines: Vec<_> = r
            .transfers
            .iter()
            .map(|t| (t.year, t.from, t.amount))
            .collect();
        let two = Fixed::from_int(2);
        assert_eq!(
            lines,
            [
                (1925, 0, two),
                (1925, 1, one),
                (1925, 0, one),
                (1926, 0, one)
            ]
        );
    }

    #[test]
    fn the_payout_keeps_this_year_and_the_last() {
        let mut r = Records::default();
        for year in 1925..=1927 {
            r.stayed(year, 1, 3, Fixed::ONE);
            r.stayed(year, 1, 3, Fixed::ONE);
        }
        let two = Fixed::from_int(2);
        let years: Vec<_> = r.local_payout.iter().map(|p| p.year).collect();
        assert_eq!(years, [1926, 1927]);
        assert_eq!(r.local_payout[1].by_host, [Fixed::ZERO, two, Fixed::ZERO]);
    }

    #[test]
    fn old_months_leave_their_januaries() {
        let mut r = Records::default();
        let years = 1925..1925 + LEVEL_MONTHS as i32 / 12 + 5;
        for year in years.clone() {
            for month in 1..=12 {
                r.level(year, month, vec![[0; 3]]);
            }
        }
        assert_eq!(r.levels.len(), LEVEL_MONTHS + 5);
        let old: Vec<_> = r.levels[..5].iter().map(|l| (l.year, l.month)).collect();
        assert_eq!(old, [1925, 1926, 1927, 1928, 1929].map(|y| (y, 1)));
        assert_eq!((r.levels[5].year, r.levels[5].month), (1930, 1));
        assert_eq!(r.levels.last().map(|l| l.year), Some(years.end - 1));
    }

    #[test]
    fn an_agenda_keeps_its_date_until_it_lapses() {
        let mut r = Records::default();
        let on = |k: &[&str]| k.iter().map(|k| (*k).to_owned()).collect::<Vec<_>>();
        let (may, june, july) = (
            Date::new(1925, 5, 1),
            Date::new(1925, 6, 1),
            Date::new(1925, 7, 1),
        );
        let seen = |r: &Records| -> Vec<(String, Option<Date>)> {
            r.agendas.iter().map(|a| (a.key.clone(), a.since)).collect()
        };
        r.agendas(on(&["a"]), None);
        r.agendas(on(&["a", "b"]), Some(may));
        assert_eq!(seen(&r), [("a".into(), None), ("b".into(), Some(may))]);
        r.agendas(on(&["b"]), Some(june));
        r.agendas(on(&["a", "b"]), Some(july));
        assert_eq!(
            seen(&r),
            [("a".into(), Some(july)), ("b".into(), Some(may))]
        );
    }
}
