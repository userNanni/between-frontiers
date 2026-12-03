//! The fleet's fuel (switch `fleet_fuel`, the owner's CF1; `docs/war.pt-BR.md`, "Combustível
//! da esquadra"). The ships' weekly fuel (their `upkeep` in `units.ron`, bought on the country's
//! market with the rest of the forces' needs) becomes:
//!
//! - **coal or oil:** the first generation of the coal-fired types burns `coal_share` of its fuel
//!   as coal, `coal_per_oil` tonnes of coal for each tonne of oil it stands for; later generations
//!   and the other types burn oil;
//! - **more far from the ports:** a navy at its station at war burns `per_1000km` more for each
//!   1,000 km between its zone and the nearest zone of its own ports (colonies included), up to
//!   `far_max` times the fuel; in port and in peace, the fuel of `units.ron`;
//! - **short of it, it fights worse:** the share of the fuel and the coal the market delivered
//!   last week is the navy's supply in the naval combat (`NavalSide::supply`, lifted by
//!   `supply_floor`).
//!
//! Nothing new is saved: the stations are the war at sea's last week (`SeaWar::fleets`).

use std::sync::Arc;

use laplace_schelling::Fixed;
use serde::{Deserialize, Serialize};

use super::catalogue::{Domain, Military};
use crate::game::GameWorld;
use crate::sea::{RouteOptions, SeaGraph};

/// `fleet_fuel` in `data/military/peace.ron`. DESIGN VALUES, per mille.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetFuelRules {
    /// The types whose first generation burns coal.
    pub coal_types: Vec<String>,
    /// Of the first generation's fuel, the share burned as coal.
    pub coal_share: u32,
    /// Tonnes of coal for each tonne of oil.
    pub coal_per_oil: u32,
    /// More fuel for each 1,000 km from the nearest own port.
    pub per_1000km: u32,
    /// The most the distance multiplies the fuel by.
    pub far_max: u32,
}

/// The rule resolved at load (`PeaceRules::fleet_fuel`, with the switch).
#[derive(Clone, Debug)]
pub struct FleetFuel {
    pub rules: FleetFuelRules,
    pub coal: u16,
    pub coal_types: Vec<u16>,
    pub graph: Arc<SeaGraph>,
}

impl PartialEq for FleetFuel {
    fn eq(&self, o: &Self) -> bool {
        self.rules == o.rules && self.coal == o.coal && self.coal_types == o.coal_types
    }
}

fn milli(v: u32) -> Fixed {
    Fixed::from_ratio(i64::from(v), 1000)
}

impl FleetFuel {
    /// The fuel of `q` tonnes of oil of a ship of type `unit`, generation `generation`: (oil,
    /// coal).
    pub fn split(&self, unit: u16, generation: u8, q: Fixed) -> (Fixed, Fixed) {
        if generation != 0 || !self.coal_types.contains(&unit) {
            return (q, Fixed::ZERO);
        }
        let coal = q * milli(self.rules.coal_share.min(1000));
        (q - coal, coal * milli(self.rules.coal_per_oil))
    }

    /// How many times its fuel the navy of `c` burns this week: by the distance of each of its
    /// stations (the war at sea's last week) from its nearest own port, weighted by the ships;
    /// 1 with no station.
    pub fn far(&self, world: &GameWorld, c: u16) -> Fixed {
        let fleets: Vec<(u16, u64)> = world
            .war
            .sea
            .fleets
            .iter()
            .filter(|f| f.country == c && f.ships > 0)
            .map(|f| (f.zone, f.ships))
            .collect();
        if fleets.is_empty() {
            return Fixed::ONE;
        }
        let mut ports: Vec<u16> = world
            .econ
            .regions
            .iter()
            .filter(|r| r.market == c)
            .flat_map(|r| self.graph.ports_of(r.state).iter().map(|(z, _)| *z))
            .collect();
        ports.sort_unstable();
        ports.dedup();
        let max = milli(self.rules.far_max.max(1000));
        if ports.is_empty() {
            return max;
        }
        // Every canal open: the date is not in the world, and a navy at war goes where it can.
        let (dist, _) = self.graph.reach(
            &ports,
            &std::collections::BTreeSet::new(),
            &RouteOptions::open("9999-12-31"),
        );
        let (mut sum, mut ships) = (Fixed::ZERO, 0i64);
        for (z, n) in fleets {
            let km = dist.get(usize::from(z)).copied().unwrap_or(u32::MAX);
            let f = if km == u32::MAX {
                max
            } else {
                (Fixed::ONE + milli(self.rules.per_1000km) * Fixed::from_ratio(i64::from(km), 1000))
                    .min(max)
            };
            let n = n.min(i64::MAX as u64) as i64;
            sum += f * n;
            ships += n;
        }
        sum / Fixed::from_int(ships.max(1))
    }

    /// The share of its navy's fuel and coal the market of `c` delivered last week, weighted by
    /// the oil each stands for; 1 without ships or without a market.
    pub fn fill(&self, mil: &Military, world: &GameWorld, c: u16) -> Fixed {
        let (Some(cw), Some(m)) = (
            world.war.countries.get(usize::from(c)),
            world.econ.markets.get(usize::from(c)),
        ) else {
            return Fixed::ONE;
        };
        let (mut oil, mut coal) = (Fixed::ZERO, Fixed::ZERO);
        for f in cw
            .formations
            .iter()
            .filter(|f| mil.types[f.unit as usize].domain == Domain::Sea)
        {
            for (g, q) in &mil.spec(f.unit, f.generation as usize).upkeep {
                if *g == mil.rules.fuel {
                    // Weighted by the oil each stands for, not by the tonnes.
                    let q = *q * f.elements;
                    let (o, _) = self.split(f.unit, f.generation, q);
                    oil += o;
                    coal += q - o;
                }
            }
        }
        let total = oil + coal;
        if !total.is_positive() {
            return Fixed::ONE;
        }
        let ratio = |g: u16| {
            m.buy_ratio
                .get(usize::from(g))
                .copied()
                .unwrap_or(Fixed::ONE)
                .clamp(Fixed::ZERO, Fixed::ONE)
        };
        (oil * ratio(mil.rules.fuel) + coal * ratio(self.coal)) / total
    }
}
