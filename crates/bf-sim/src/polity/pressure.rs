//! The pressure of a movement as a list of named terms (phase 7, slice H1 of
//! `docs/history-rails.pt-BR.md`, HR3): the margin of the weakest condition of its cause, what a
//! leader adds and what the historical pressure adds. The system sums the terms; the interface
//! reads them by name.
//!
//! Only the first term is measured today: the leader (H7) and the historical pressure (H3) are
//! empty places, zero, so the pressure is the margin of the weakest condition as before.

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
    /// or less when the cause fails, or when nobody can be drawn to it).
    pub fn new(weakest: u8, margin: i32, movement: &MovementState) -> Self {
        let holds = margin > 0;
        Self {
            terms: [
                (PressureTerm::Weakest(weakest), margin),
                (
                    PressureTerm::Leader,
                    if holds { leader_push(movement) } else { 0 },
                ),
                (
                    PressureTerm::History,
                    if holds {
                        history_push(movement, margin)
                    } else {
                        0
                    },
                ),
            ],
        }
    }

    /// The terms behind a movement's kept pressure, as the interface reads them. Exact while the
    /// added terms are zero; once they are not, the leader's and history's terms come from the
    /// same functions and the margin is what remains.
    pub fn of(movement: &MovementState) -> Self {
        let total = i32::from(movement.pressure);
        let holds = total > 0;
        let leader = if holds { leader_push(movement) } else { 0 };
        let history = if holds {
            history_push(movement, total)
        } else {
            0
        };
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

/// What a movement's leader adds to the margin of a cause that holds (phase 7: characters).
/// Zero while there are no characters; a leader never creates a cause.
fn leader_push(_movement: &MovementState) -> i32 {
    0
}

/// What the historical pressure adds to a margin that exists (H3: up to as much again, HR4).
/// Zero until the historical entries come in; zero margin stays zero.
fn history_push(_movement: &MovementState, _margin: i32) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pressure_is_the_margin_of_the_weakest_condition() {
        let st = MovementState::default();
        assert_eq!(Pressure::new(2, 340, &st).total(), 340);
        assert_eq!(Pressure::new(2, 340, &st).weakest(), (2, 340));
        assert_eq!(Pressure::new(1, 0, &st).total(), 0);
        assert_eq!(Pressure::new(1, -50, &st).total(), 0);
        // A cause with no condition holds fully.
        assert_eq!(Pressure::new(0, i32::MAX, &st).total(), 1000);
    }

    #[test]
    fn the_kept_pressure_reads_back_term_by_term() {
        let st = MovementState {
            support: 120,
            pressure: 340,
            weakest: 2,
            leader: None,
        };
        let p = Pressure::of(&st);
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
}
