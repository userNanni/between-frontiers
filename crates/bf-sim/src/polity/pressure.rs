//! The pressure of a movement as a list of named terms (phase 7, slice H1 of
//! `docs/history-rails.pt-BR.md`, HR3): the margin of the weakest condition of its cause, what a
//! leader adds and what the historical pressure adds. The system sums the terms; the interface
//! reads them by name.
//!
//! The leader (H7) is still an empty place, zero. The historical pressure (H3,
//! `history_pressure`) multiplies the margin by its factor; without the switch the factor is
//! zero and the pressure is the margin of the weakest condition as before.

use super::MovementState;

/// The name of one term of a movement's pressure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressureTerm {
    /// The margin of the cause's condition closest to failing (index in the kind's `cause`).
    Weakest(u8),
    /// What the movement's leader adds to a cause that holds (characters, H7).
    Leader,
    /// What history adds: a multiple of the margin that exists, never a cause (H3, HR4).
    History,
}

/// A movement's pressure term by term, per mille.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pressure {
    pub terms: [(PressureTerm, i32); 3],
}

impl Pressure {
    /// The terms of a movement whose weakest condition is `weakest` with margin `margin` (zero
    /// or less when the cause fails, or when nobody can be drawn to it); `history` is the
    /// historical pressure's factor, per mille (`history_pressure::PressureState::factor`).
    pub fn new(weakest: u8, margin: i32, movement: &MovementState, history: i32) -> Self {
        let holds = margin > 0;
        Self {
            terms: [
                (PressureTerm::Weakest(weakest), margin),
                (
                    PressureTerm::Leader,
                    if holds {
                        leader_push(margin, movement)
                    } else {
                        0
                    },
                ),
                (
                    PressureTerm::History,
                    if holds {
                        history_push(margin, history)
                    } else {
                        0
                    },
                ),
            ],
        }
    }

    /// The terms behind a movement's kept pressure, as the interface reads them, with the
    /// historical factor `history` of the same month. The kept pressure is the margin times
    /// `1 + factor` (capped at 1000): the margin is read back from it and history is the rest.
    pub fn of(movement: &MovementState, history: i32) -> Self {
        let total = i32::from(movement.pressure);
        let holds = total > 0;
        // The kept pressure is the margin times (1 + leader share + factor): read the margin
        // back, then each term from it.
        let share = if movement.leader.is_some() {
            AGITATOR_SHARE
        } else {
            0
        };
        let margin = if holds {
            (i64::from(total) * 1000 / i64::from(1000 + share + history.clamp(0, 1000))) as i32
        } else {
            0
        };
        let leader = if holds {
            leader_push(margin, movement).min(total)
        } else {
            0
        };
        let history = if holds { total - margin - leader } else { 0 };
        Self {
            terms: [
                (
                    PressureTerm::Weakest(movement.weakest),
                    total - leader - history,
                ),
                (PressureTerm::Leader, leader),
                (PressureTerm::History, history),
            ],
        }
    }

    /// The pressure, per mille: the sum of the terms while the cause holds, zero otherwise.
    pub fn total(&self) -> i32 {
        let margin = self.terms[0].1;
        if margin <= 0 {
            return 0;
        }
        self.terms
            .iter()
            .fold(0i32, |s, t| s.saturating_add(t.1))
            .clamp(0, 1000)
    }

    /// The margin of the weakest condition and its index in the cause.
    pub fn weakest(&self) -> (u8, i32) {
        match self.terms[0] {
            (PressureTerm::Weakest(i), m) => (i, m),
            _ => (0, 0),
        }
    }
}

/// What an agitator adds to the margin of a cause that holds, per mille of the margin (H7b,
/// "até +30 %"). DESIGN VALUE.
pub const AGITATOR_SHARE: i32 = 300;

/// What a movement's leader adds to the margin of a cause that holds (H7b): the margin times
/// [`AGITATOR_SHARE`]; zero without a leader. A leader never creates a cause.
fn leader_push(margin: i32, movement: &MovementState) -> i32 {
    if movement.leader.is_none() {
        return 0;
    }
    (i64::from(margin.max(0)) * i64::from(AGITATOR_SHARE) / 1000).min(1000) as i32
}

/// What the historical pressure adds to a margin that exists: the margin times the factor, up
/// to as much again (H3, HR4); zero margin stays zero.
fn history_push(margin: i32, factor: i32) -> i32 {
    (i64::from(margin.max(0)) * i64::from(factor.clamp(0, 1000)) / 1000).min(1000) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pressure_is_the_margin_of_the_weakest_condition() {
        let st = MovementState::default();
        assert_eq!(Pressure::new(2, 340, &st, 0).total(), 340);
        assert_eq!(Pressure::new(2, 340, &st, 0).weakest(), (2, 340));
        assert_eq!(Pressure::new(1, 0, &st, 0).total(), 0);
        assert_eq!(Pressure::new(1, -50, &st, 0).total(), 0);
        // A cause with no condition holds fully.
        assert_eq!(Pressure::new(0, i32::MAX, &st, 0).total(), 1000);
    }

    #[test]
    fn the_kept_pressure_reads_back_term_by_term() {
        let st = MovementState {
            support: 120,
            pressure: 340,
            weakest: 2,
            leader: None,
        };
        let p = Pressure::of(&st, 0);
        assert_eq!(
            p.terms,
            [
                (PressureTerm::Weakest(2), 340),
                (PressureTerm::Leader, 0),
                (PressureTerm::History, 0),
            ]
        );
        assert_eq!(p.total(), 340);
    }

    /// H3: the factor multiplies a margin that exists, up to as much again; a zero margin stays
    /// zero; the kept pressure reads back as the margin and history's part.
    #[test]
    fn history_multiplies_the_margin_and_never_creates_it() {
        let st = MovementState::default();
        assert_eq!(Pressure::new(2, 300, &st, 500).total(), 450);
        assert_eq!(
            Pressure::new(2, 300, &st, 2000).total(),
            600,
            "capped at twice"
        );
        assert_eq!(Pressure::new(2, 0, &st, 1000).total(), 0);
        assert_eq!(Pressure::new(2, -40, &st, 1000).total(), 0);
        assert_eq!(Pressure::new(0, i32::MAX, &st, 1000).total(), 1000);
        let kept = MovementState {
            pressure: 450,
            weakest: 2,
            ..Default::default()
        };
        assert_eq!(
            Pressure::of(&kept, 500).terms,
            [
                (PressureTerm::Weakest(2), 300),
                (PressureTerm::Leader, 0),
                (PressureTerm::History, 150),
            ]
        );
    }
}
