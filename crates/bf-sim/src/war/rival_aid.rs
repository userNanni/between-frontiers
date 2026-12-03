//! The metropole's rival helps the new country of a colonial war, without entering it (switch
//! `rival_aid`, the owner's TG1; `docs/war.pt-BR.md`, "O rival da metrópole na guerra
//! colonial"). Each month, for each colonial war under way, the country without a player most
//! hostile to the metropole (at least `hostility_min` on the relations' scale), with a GDP of at
//! least `gdp_min` of the metropole's, and not fighting in that war, is its rival:
//!
//! - **Equipment:** it sends the new country's irregulars the arms they lack, from its own
//!   stocks (its depot first, then its formations): at most `stock_share` of what it holds of
//!   each good, and `lack_share` of what the irregulars lack, a month. The rival's forces buy
//!   back what they gave on its own market, so the aid costs it what the arms cost.
//! - **Diplomatic pressure:** the metropole's war support falls `pressure` points a month (the
//!   interest groups' and the national value alike); the weekly move toward its target pulls it
//!   back, so the pressure holds the support lower while it lasts.
//!
//! The rival never joins the war. Nothing new is saved: the rival is measured each month from the
//! relations.

use std::sync::Arc;

use laplace_schelling::Fixed;
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};

use super::catalogue::Military;
use super::state::CountryWar;
use crate::game::GameWorld;

/// `rival_aid` in the `colonial` block of `data/military/war.ron`. DESIGN VALUES, per mille.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RivalAidRules {
    /// The least hostility to the metropole (the relations' scale) of a rival.
    pub hostility_min: i32,
    /// The rival's least GDP of last year, per mille of the metropole's: a country that cannot
    /// spare arms is no one's patron.
    pub gdp_min: u32,
    /// Of what the rival holds of each good, the most it gives a month.
    pub stock_share: u32,
    /// Of what the irregulars lack of each good, the most that arrives a month.
    pub lack_share: u32,
    /// Points of the metropole's war support lost a month.
    pub pressure: i32,
}

/// What the system reads.
pub struct RivalAidSetup {
    pub rules: RivalAidRules,
    pub relations: crate::relations::RelationsSetup,
    pub cat: Arc<crate::econ::Catalogue>,
    pub table: Option<Arc<crate::demography::communities::CommunityTable>>,
    pub mil: Arc<Military>,
    /// The irregulars' unit type.
    pub irregular: u16,
}

/// One colonial war's aid this month.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aid {
    pub owner: u16,
    pub colony: u16,
    pub rival: u16,
    /// The goods sent, by good.
    pub goods: Vec<(u16, Fixed)>,
}

/// What `c` holds of good `g`: its depot and its formations.
fn holding(c: &CountryWar, g: u16) -> Fixed {
    let depot = c
        .depot
        .iter()
        .find(|(k, _)| *k == g)
        .map_or(Fixed::ZERO, |e| e.1);
    depot
        + c.formations
            .iter()
            .flat_map(|f| f.equipment.iter())
            .filter(|(k, _)| *k == g)
            .map(|e| e.1)
            .sum::<Fixed>()
}

/// What the irregulars of `c` lack, by good.
fn lack(mil: &Military, ty: u16, c: &CountryWar) -> Vec<(u16, Fixed)> {
    let mut out: Vec<(u16, Fixed)> = Vec::new();
    for f in c.formations.iter().filter(|f| f.unit == ty) {
        for (g, per) in &mil.spec(f.unit, f.generation as usize).equipment {
            let have = f
                .equipment
                .iter()
                .find(|(k, _)| k == g)
                .map_or(Fixed::ZERO, |e| e.1);
            let l = (*per * f.elements - have).max(Fixed::ZERO);
            if l.is_positive() {
                super::system::add_goods(&mut out, *g, l);
            }
        }
    }
    out
}

/// This month's aid, from the relations' measures.
pub fn aid(
    setup: &RivalAidSetup,
    world: &GameWorld,
    rel: &crate::relations::Relations,
) -> Vec<Aid> {
    let r = &setup.rules;
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .map(|i| i as u16);
    let per_mille = |v: u32| Fixed::from_ratio(i64::from(v.min(1000)), 1000);
    let mut out = Vec::new();
    for k in world.war.colonial.iter().filter(|k| !k.peace) {
        let Some(war) = world.war.conflicts.wars.iter().find(|w| w.id == k.war) else {
            continue;
        };
        let fighting = |m: u16| war.side_a.contains(&m) || war.side_b.contains(&m);
        let gdp = |m: u16| {
            world
                .econ
                .markets
                .get(usize::from(m))
                .map_or(Fixed::ZERO, |x| x.gdp_last_year)
        };
        let floor = gdp(k.owner) * Fixed::from_ratio(i64::from(r.gdp_min), 1000);
        // The rival: the most hostile to the metropole, the lowest index on a tie.
        let Some(rival) = rel
            .countries
            .iter()
            .map(|m| m.country)
            .filter(|&m| m != k.owner && m != k.colony && Some(m) != player && !fighting(m))
            .filter(|&m| gdp(m) >= floor && gdp(m).is_positive())
            .filter_map(|m| {
                let h = rel.pair(m, k.owner)?.hostility;
                (h >= r.hostility_min).then_some((h, m))
            })
            .max_by_key(|&(h, m)| (h, std::cmp::Reverse(m)))
            .map(|(_, m)| m)
        else {
            continue;
        };
        let (Some(from), Some(to)) = (
            world.war.countries.get(usize::from(rival)),
            world.war.countries.get(usize::from(k.colony)),
        ) else {
            continue;
        };
        let goods: Vec<(u16, Fixed)> = lack(&setup.mil, setup.irregular, to)
            .into_iter()
            .map(|(g, l)| {
                let q =
                    (l * per_mille(r.lack_share)).min(holding(from, g) * per_mille(r.stock_share));
                (g, q)
            })
            .filter(|(_, q)| q.is_positive())
            .collect();
        out.push(Aid {
            owner: k.owner,
            colony: k.colony,
            rival,
            goods,
        });
    }
    out
}

/// Takes `q` of good `g` from `c`: the depot first, then its formations in proportion.
fn take(c: &mut CountryWar, g: u16, q: Fixed) -> Fixed {
    let mut left = q;
    if let Some(e) = c.depot.iter_mut().find(|(k, _)| *k == g) {
        let t = left.min(e.1);
        e.1 -= t;
        left -= t;
    }
    if left.is_positive() {
        let held: Fixed = c
            .formations
            .iter()
            .flat_map(|f| f.equipment.iter())
            .filter(|(k, _)| *k == g)
            .map(|e| e.1)
            .sum();
        if held.is_positive() {
            let t = left.min(held);
            for e in c
                .formations
                .iter_mut()
                .flat_map(|f| f.equipment.iter_mut())
                .filter(|(k, _)| *k == g)
            {
                e.1 -= t.mul_div(e.1, held).min(e.1);
            }
            left -= t;
        }
    }
    q - left
}

/// Gives `q` of good `g` to the irregulars of `c` by what each lacks; the rest to the depot.
fn give(mil: &Military, ty: u16, c: &mut CountryWar, g: u16, q: Fixed) {
    let lacks: Vec<Fixed> = c
        .formations
        .iter()
        .map(|f| {
            if f.unit != ty {
                return Fixed::ZERO;
            }
            let want = mil
                .spec(f.unit, f.generation as usize)
                .equipment
                .iter()
                .find(|(k, _)| *k == g)
                .map_or(Fixed::ZERO, |(_, per)| *per * f.elements);
            let have = f
                .equipment
                .iter()
                .find(|(k, _)| *k == g)
                .map_or(Fixed::ZERO, |e| e.1);
            (want - have).max(Fixed::ZERO)
        })
        .collect();
    let total: Fixed = lacks.iter().copied().sum();
    let mut left = q;
    if total.is_positive() {
        for (f, l) in c.formations.iter_mut().zip(&lacks) {
            if l.is_positive() {
                let x = q.mul_div(*l, total).min(*l).min(left);
                super::system::add_goods(&mut f.equipment, g, x);
                left -= x;
            }
        }
    }
    if left.is_positive() {
        super::system::add_goods(&mut c.depot, g, left);
    }
}

/// The monthly step (`Switches::rival_aid`).
pub struct RivalAid {
    pub setup: Arc<RivalAidSetup>,
}

impl System<GameWorld> for RivalAid {
    type Changes = Vec<Aid>;

    fn name(&self) -> &'static str {
        "rival_aid"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 12 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::polity::POLITY)
            .read(crate::demography::DEMOGRAPHY)
            .read(super::state::WAR)
            .write(super::state::WAR)
            .read(crate::treaty_system::TREATIES)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        if !world.war.colonial.iter().any(|k| !k.peace) {
            return Vec::new();
        }
        let s = &*self.setup;
        let rel = crate::relations::measure(
            &s.relations,
            &s.cat,
            world,
            s.table.as_deref(),
            ctx.date.year,
        );
        aid(s, world, &rel)
    }

    fn apply(&self, _ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        let s = &*self.setup;
        for a in changes {
            for (g, q) in &a.goods {
                let got = world
                    .war
                    .countries
                    .get_mut(usize::from(a.rival))
                    .map_or(Fixed::ZERO, |c| take(c, *g, *q));
                if got.is_positive()
                    && let Some(c) = world.war.countries.get_mut(usize::from(a.colony))
                {
                    give(&s.mil, s.irregular, c, *g, got);
                }
            }
            let p = s.rules.pressure;
            if p != 0
                && let Ok(i) = world
                    .war
                    .fighting
                    .support
                    .binary_search_by_key(&a.owner, |x| x.country)
            {
                let x = &mut world.war.fighting.support[i];
                for v in &mut x.groups {
                    *v = (*v - p).clamp(0, 1000);
                }
                x.value = (x.value - p).clamp(0, 1000);
            }
        }
    }
}
