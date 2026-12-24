//! Who decides each lever of the player's country: the player, the folder of the government it
//! belongs to, or the law (`docs/delegation.pt-BR.md`, `Switches::folder_delegation`).
//!
//! So far the money folder. No rule of the AI writes the values of its levers, only the player's
//! commands do, so a value set there already says the player took the lever: nothing else is
//! kept.

use serde::{Deserialize, Serialize};

use crate::econ::gold::Posture;
use crate::econ::money::CentralBank;
use crate::game::GameWorld;

/// A lever a folder can hold. The save writes it by its index: new ones go at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Lever {
    /// Who the central bank answers to.
    CentralBank,
    /// The central bank's rate.
    PolicyRate,
    /// Where the treasury places its bonds.
    Issuance,
    /// On gold, what the country does with a cover below the floor.
    GoldPosture,
    /// Private capital across the border.
    CapitalControls,
}

impl Lever {
    /// The money folder's levers, in the order its page shows them.
    pub const MONEY: [Self; 5] = [
        Self::CentralBank,
        Self::PolicyRate,
        Self::Issuance,
        Self::GoldPosture,
        Self::CapitalControls,
    ];
}

/// Whether the government of country `ci` took `lever` from its folder.
pub fn taken(world: &GameWorld, ci: usize, lever: Lever) -> bool {
    let market = world.econ.markets.get(ci);
    match lever {
        Lever::CentralBank => market.is_some_and(|m| m.money.bank != CentralBank::Historical),
        Lever::PolicyRate => market.is_some_and(|m| m.money.rate_command.is_some()),
        Lever::Issuance => market.is_some_and(|m| m.levers.issuance.is_some()),
        Lever::GoldPosture => world
            .gold
            .countries
            .get(ci)
            .is_some_and(|s| s.posture != Posture::Rule),
        Lever::CapitalControls => world.capital.chosen.get(ci).copied().flatten().is_some(),
    }
}

/// Country `ci` hands `lever` back to its folder.
pub fn give_back(world: &mut GameWorld, ci: usize, lever: Lever) {
    let market = world.econ.markets.get_mut(ci);
    match lever {
        Lever::CentralBank => {
            if let Some(m) = market {
                m.money.bank = CentralBank::Historical;
            }
        }
        Lever::PolicyRate => {
            if let Some(m) = market {
                m.money.rate_command = None;
            }
        }
        // The levers' own store is what the save keeps; the market has a copy.
        Lever::Issuance => {
            if market.is_some() {
                world
                    .levers
                    .set(&mut world.econ.markets, ci, |l| l.issuance = None);
            }
        }
        Lever::GoldPosture => {
            if let Some(s) = world.gold.countries.get_mut(ci) {
                s.posture = Posture::Rule;
            }
        }
        Lever::CapitalControls => {
            if let Some(c) = world.capital.chosen.get_mut(ci) {
                *c = None;
            }
        }
    }
}
