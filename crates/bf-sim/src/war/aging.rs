//! The forces age (switch `force_aging`, the owner's FN4; `docs/war.pt-BR.md`, "As forças
//! envelhecem (FN4)"). A ship or an aircraft is built in one generation and stays in it: it does
//! not become a newer one in place, it is replaced. Without the rule the 1925 fleets and air
//! forces never left and moved from generation to generation (`Forces::modernize`).
//!
//! - The ships' and aircraft's elements are kept by cohort, the year they joined, by country and
//!   type (`ForceAges`). The land army is outside: its equipment wears and is made good every
//!   week, and men do not age as hulls do. The strategic types are outside in this slice.
//! - In 1925 (the first January with the rule) each type's elements are spread evenly over the
//!   `life` years up to it. DESIGN VALUE: no table of the fleets' ages by country was found.
//! - Each January the cohorts follow the formations: what was lost comes off every cohort in
//!   proportion, what grew joins as last year's cohort. A cohort that reached its `life` retires:
//!   its elements leave the type's formations, the oldest generation first, and their equipment
//!   is scrapped.
//! - A country without a player orders what retired, type by type, in the newest generation it
//!   can equip (the A2 queue, paid by the military budget after the needs, as every order is).
//!   The forces grow only by the threat (`ai_orders`, FN17).

use std::collections::BTreeMap;

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::catalogue::{Domain, Military};
use super::state::{CountryWar, ForceOrder};

/// `aging` in `data/military/peace.ron`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgingRules {
    /// Years a ship serves. The Washington treaty lets capital ships and aircraft carriers be
    /// replaced twenty years after their completion (chapter II, part 3, section I (a); FRUS
    /// 1922, vol. I, p. 257); the other ships alike, a DESIGN VALUE.
    pub ship_years: u16,
    /// Years an aircraft serves. DESIGN VALUE, without a source.
    pub aircraft_years: u16,
}

impl AgingRules {
    /// The life of a type of `domain`; `None` for the types that do not age.
    pub fn life(&self, domain: Domain) -> Option<u16> {
        match domain {
            Domain::Sea => Some(self.ship_years.max(1)),
            Domain::Air => Some(self.aircraft_years.max(1)),
            _ => None,
        }
    }
}

/// The cohorts of one type of one country: (year it joined, elements), oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeAges {
    pub country: u16,
    pub unit: u16,
    pub cohorts: Vec<(i32, Fixed)>,
    /// Elements retired last January.
    pub retired: Fixed,
    /// Retired elements not yet ordered again: the fraction of a whole element, carried to the
    /// next January (whole elements are ordered, never more than retired over the years).
    #[serde(default)]
    pub owed: Fixed,
}

/// Every country's cohorts, sorted by (country, unit); empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForceAges {
    pub types: Vec<TypeAges>,
}

impl ForceAges {
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }

    pub fn of(&self, country: u16, unit: u16) -> Option<&TypeAges> {
        self.types
            .binary_search_by_key(&(country, unit), |t| (t.country, t.unit))
            .ok()
            .map(|i| &self.types[i])
    }

    /// The elements of `country`'s type `unit` that joined in `year` or before.
    pub fn built_by(&self, country: u16, unit: u16, year: i32) -> Fixed {
        self.of(country, unit).map_or(Fixed::ZERO, |t| {
            t.cohorts
                .iter()
                .filter(|(y, _)| *y <= year)
                .map(|(_, e)| *e)
                .sum()
        })
    }
}

impl HashState for ForceAges {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.types.len());
        for t in &self.types {
            h.write_u16(t.country);
            h.write_u16(t.unit);
            h.write_len(t.cohorts.len());
            for (y, e) in &t.cohorts {
                h.write_i64(i64::from(*y));
                e.hash_state(h);
            }
            t.retired.hash_state(h);
            t.owed.hash_state(h);
        }
    }
}

/// Each aging type's elements in `c`'s formations.
fn held(rules: &AgingRules, mil: &Military, c: &CountryWar) -> BTreeMap<u16, Fixed> {
    let mut out: BTreeMap<u16, Fixed> = BTreeMap::new();
    for f in &c.formations {
        if rules.life(mil.types[f.unit as usize].domain).is_some() && f.elements.is_positive() {
            *out.entry(f.unit).or_default() += f.elements;
        }
    }
    out
}

/// Takes `n` elements of type `unit` out of `c`'s formations, the oldest generation first; their
/// equipment is scrapped.
fn retire(c: &mut CountryWar, unit: u16, mut n: Fixed) {
    let mut order: Vec<usize> = (0..c.formations.len())
        .filter(|&i| c.formations[i].unit == unit)
        .collect();
    order.sort_by_key(|&i| (c.formations[i].generation, i));
    for i in order {
        if !n.is_positive() {
            break;
        }
        let f = &mut c.formations[i];
        let take = n.min(f.elements);
        if !take.is_positive() {
            continue;
        }
        let keep = (f.elements - take) / f.elements;
        for e in &mut f.equipment {
            e.1 *= keep;
        }
        f.elements -= take;
        n -= take;
    }
    c.formations.retain(|f| f.elements.is_positive());
}

/// January of `year`: the cohorts of every country follow its formations, those that reached
/// their life retire, and the countries other than `player` order what retired. `newest(ci, ty)`
/// gives the newest generation country `ci` can equip of type `ty`. The replacement is one for
/// one, which the treaties allowed (Washington, chapter II, part 3, section I (a)): the caps are
/// not read, the force does not grow by it.
pub fn year(
    rules: &AgingRules,
    mil: &Military,
    before: &ForceAges,
    countries: &mut [CountryWar],
    year: i32,
    player: Option<usize>,
    newest: &dyn Fn(usize, u16) -> Option<u8>,
) -> ForceAges {
    let first = before.is_empty();
    let mut out = ForceAges::default();
    for (ci, c) in countries.iter_mut().enumerate() {
        let now = held(rules, mil, c);
        for (&unit, &elements) in &now {
            let Some(life) = rules.life(mil.types[unit as usize].domain) else {
                continue;
            };
            let life = i32::from(life);
            let mut owed = before.of(ci as u16, unit).map_or(Fixed::ZERO, |t| t.owed);
            let mut cohorts: Vec<(i32, Fixed)> = match before.of(ci as u16, unit) {
                Some(t) => t.cohorts.clone(),
                // The first January: spread evenly over the life up to this year.
                None if first => {
                    let each = elements / i64::from(life);
                    let mut v: Vec<(i32, Fixed)> =
                        (0..life).map(|k| (year - life + 1 + k, each)).collect();
                    let rest = elements - each * i64::from(life);
                    if let Some(last) = v.last_mut() {
                        last.1 += rest;
                    }
                    v
                }
                None => Vec::new(),
            };
            // The cohorts follow the formations.
            let sum: Fixed = cohorts.iter().map(|(_, e)| *e).sum();
            if elements < sum && sum.is_positive() {
                let keep = elements / sum;
                for (_, e) in &mut cohorts {
                    *e *= keep;
                }
            } else if elements > sum {
                cohorts.push((year - 1, elements - sum));
            }
            cohorts.retain(|(_, e)| e.is_positive());
            // Those that reached their life retire.
            let retired: Fixed = cohorts
                .iter()
                .filter(|(y, _)| year - *y >= life)
                .map(|(_, e)| *e)
                .sum();
            cohorts.retain(|(y, _)| year - *y < life);
            if retired.is_positive() {
                retire(c, unit, retired);
                // The AI replaces them, in the newest generation it can equip: whole elements,
                // the fraction carried to the next year.
                if player != Some(ci)
                    && let Some(generation) = newest(ci, unit)
                {
                    owed += retired;
                    let n = owed.to_int_floor().max(0);
                    if n > 0 {
                        owed -= Fixed::from_int(n);
                        c.queue.push(ForceOrder {
                            unit: mil.types[unit as usize].key.clone(),
                            generation: Some(generation),
                            colonial: false,
                            ordered: Fixed::from_int(n),
                            delivered: Fixed::ZERO,
                            built: Vec::new(),
                            buying: Vec::new(),
                            stalled: 0,
                        });
                    }
                }
            }
            if !cohorts.is_empty() || retired.is_positive() || owed.is_positive() {
                out.types.push(TypeAges {
                    country: ci as u16,
                    unit,
                    cohorts,
                    retired,
                    owed,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_by_counts_the_cohorts_up_to_a_year() {
        let a = ForceAges {
            types: vec![TypeAges {
                country: 1,
                unit: 2,
                cohorts: vec![(1910, Fixed::from_int(3)), (1920, Fixed::from_int(4))],
                retired: Fixed::ZERO,
                owed: Fixed::ZERO,
            }],
        };
        assert_eq!(a.built_by(1, 2, 1915), Fixed::from_int(3));
        assert_eq!(a.built_by(1, 2, 1925), Fixed::from_int(7));
        assert_eq!(a.built_by(1, 3, 1925), Fixed::ZERO);
    }
}
