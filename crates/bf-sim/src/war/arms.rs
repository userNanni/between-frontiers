//! The treaty caps by type of arms in force (switch `arms_by_type`; the owner's AL1–AL4, AL6 and
//! AL7; `docs/war.pt-BR.md`, "Limites de armas por tipo nos tratados").
//!
//! - **AL2:** a cap by type is in the treaty's unit (tanks, aircraft, submarines, guns); the
//!   catalogue's elements are converted by [`ArmsRules::per_element`] (`data/military/arms.ron`).
//! - **AL3:** the breach is the forces in service above the cap. Honouring is the default: an
//!   order of the player that would pass a cap is cut to it ([`cut_orders`]) unless the player
//!   confirmed, in two steps, that the country goes past it (`GameCommand::AllowArmsBreach`).
//! - **AL4:** each month a country above a cap breaks the clause ([`breaches`]): both reputations
//!   by the clause's value, a cause to the other signatories, who may suspend what they gave.
//! - **AL6:** the player may denounce the caps of an agreement (`GameCommand::DenounceArms`): the
//!   caps fall at once, a breach of the whole clause.
//! - **AL7:** the AI honours the caps (`ai_orders`), until the AI phase decides by the account.

use std::sync::Arc;

use laplace_schelling::Fixed;
use laplace_schelling::Weekday;
use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};

use super::ai_orders::{caps, category_at};
use super::catalogue::Military;
use super::state::CountryWar;
use crate::game::GameWorld;
use crate::treaty::{ArmsCategory, BreachCause, ClauseKind};

/// `data/military/arms.ron`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmsRules {
    /// The treaty's units in one element of the catalogue, by category by type (AL2).
    pub per_element: Vec<(ArmsCategory, u32)>,
    /// The value of a month above a cap, per mille of the breaker's GDP of last year: what the
    /// harmed parties lose by it (AL4).
    pub breach_per_mille: u32,
    /// AL5, secret rearmament (`Switches::arms_secret`, the owner's AL8 and AL9); `None` off.
    #[serde(default)]
    pub secret: Option<SecretRules>,
}

/// AL5: a breach kept secret leaves evidence; the evidence is found by an inspection or by the
/// others' intelligence, and above a threshold the signatories suspect (`data/military/arms.ron`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretRules {
    /// Evidence a month, per mille, for each element above the cap (AL8: it grows with the size
    /// of the breach), up to 1,000.
    pub evidence_per_element: u32,
    /// Months over which evidence fades once the breach ends (a share of it each month).
    pub fade_months: u32,
    /// The chance a month, per mille, that a full evidence (1,000) is found (AL8: proportional).
    pub found_per_mille: u32,
    /// Times as likely while a control commission works under the agreement (AL8).
    pub inspection_factor: u32,
    /// (agreement key, last day of its control commission, "YYYY-MM-DD").
    pub inspections: Vec<(String, String)>,
    /// Evidence, per mille, from which the agreement's other parties suspect (AL9).
    pub suspicion: u32,
    /// AL10 (`Switches::arms_abroad`): the breach kept on a partner's territory under a military
    /// cooperation clause; `None` with the switch off.
    #[serde(default)]
    pub abroad: Option<AbroadRules>,
}

/// AL10: a secret breach made on the territory of a partner that gives the country a military
/// cooperation clause (`ClauseKind::MilitaryCooperation`) grows evidence slower
/// (`data/military/arms.ron`, `secret.abroad`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbroadRules {
    /// The evidence a month abroad, per mille of the evidence at home.
    pub evidence_per_mille: u32,
    /// AL11 (`Switches::commission_territory`): the control commission works only on the
    /// country's own territory, so a breach kept abroad is found at the intelligence's rate, never
    /// at `inspection_factor` times it. Not read from the data; set by the switch.
    #[serde(default, skip_serializing)]
    pub commission_blind: bool,
}

/// AL10: where each country keeps its secret breach, (country, host), sorted (`GameWorld::
/// arms_abroad`); empty while nobody moved one abroad.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmsAbroad {
    pub at: Vec<(u16, u16)>,
}

impl ArmsAbroad {
    pub fn is_empty(&self) -> bool {
        self.at.is_empty()
    }

    /// The host of country `c`'s secret breach, if it keeps it abroad.
    pub fn host_of(&self, c: u16) -> Option<u16> {
        self.at
            .binary_search_by_key(&c, |e| e.0)
            .ok()
            .map(|i| self.at[i].1)
    }

    /// Keeps `c`'s breach at `host`, or (`None`) brings it home.
    pub fn set(&mut self, c: u16, host: Option<u16>) {
        match (self.at.binary_search_by_key(&c, |e| e.0), host) {
            (Ok(i), Some(h)) => self.at[i].1 = h,
            (Ok(i), None) => {
                self.at.remove(i);
            }
            (Err(i), Some(h)) => self.at.insert(i, (c, h)),
            (Err(_), None) => {}
        }
    }
}

impl HashState for ArmsAbroad {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.at.len());
        for (c, x) in &self.at {
            h.write_u16(*c);
            h.write_u16(*x);
        }
    }
}

/// AL10: whether `host` gives `guest` a military cooperation clause in an agreement in force.
pub fn cooperates(world: &GameWorld, host: u16, guest: u16) -> bool {
    let tag = |c: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(c))
            .map(|(_, s)| s.tag.clone())
    };
    let (Some(h), Some(g)) = (tag(host), tag(guest)) else {
        return false;
    };
    host != guest
        && world.treaties.agreements.iter().any(|a| {
            matches!(a.status, crate::treaty::AgreementStatus::InForce)
                && a.kept.iter().any(|k| {
                    k.kind == ClauseKind::MilitaryCooperation
                        && a.side(&k.giver).contains(&h.as_str())
                        && a.side(&k.receiver).contains(&g.as_str())
                })
        })
}

impl ArmsRules {
    /// The treaty's units in one element of `cat`; 1 when the data does not say.
    pub fn units(&self, cat: ArmsCategory) -> i64 {
        self.per_element
            .iter()
            .find(|(c, _)| *c == cat)
            .map_or(1, |(_, n)| i64::from((*n).max(1)))
    }

    /// A cap by type in the treaty's unit, as whole elements (rounded down).
    pub fn cap_elements(&self, cat: ArmsCategory, max: u32) -> i64 {
        i64::from(max) / self.units(cat)
    }

    /// The caps of `caps` with those by type in elements, for the orders.
    pub fn in_elements(&self, caps: &[(ArmsCategory, u32)]) -> Vec<(ArmsCategory, u32)> {
        caps.iter()
            .map(|&(c, m)| {
                if c.by_type() {
                    (
                        c,
                        self.cap_elements(c, m).clamp(0, i64::from(u32::MAX)) as u32,
                    )
                } else {
                    (c, m)
                }
            })
            .collect()
    }
}

/// What the players did with the caps: the categories in which their country goes past them
/// (AL3), and the denunciations the week's step still has to price (AL6). Empty while nobody
/// did anything.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmsState {
    /// (country, category), sorted.
    pub allowed: Vec<(u16, ArmsCategory)>,
    /// (agreement, clause, country): caps denounced this week, their breach still to record.
    pub denounced: Vec<(u32, u16, u16)>,
    /// AL5: the categories in which the player chose to break the caps in secret, sorted (a
    /// subset of `allowed`).
    #[serde(default)]
    pub secret: Vec<(u16, ArmsCategory)>,
    /// AL8: (country, category, evidence per mille, months hidden), sorted.
    #[serde(default)]
    pub evidence: Vec<(u16, ArmsCategory, Fixed, u16)>,
    /// AL9: (who suspects, whom), sorted: the agreement's other parties once the evidence passes
    /// the threshold.
    #[serde(default)]
    pub suspected: Vec<(u16, u16)>,
}

/// [`ArmsState`] as version 57 of the world wrote it, before secret rearmament.
#[derive(Default, Deserialize)]
pub(crate) struct ArmsStateBeforeSecret {
    allowed: Vec<(u16, ArmsCategory)>,
    denounced: Vec<(u32, u16, u16)>,
}

impl From<ArmsStateBeforeSecret> for ArmsState {
    fn from(a: ArmsStateBeforeSecret) -> Self {
        Self {
            allowed: a.allowed,
            denounced: a.denounced,
            ..Default::default()
        }
    }
}

impl ArmsState {
    pub fn is_empty(&self) -> bool {
        self.allowed.is_empty() && self.denounced.is_empty()
    }

    /// Whether country `c` breaks the caps of `cat` in secret, not yet found.
    pub fn is_secret(&self, c: u16, cat: ArmsCategory) -> bool {
        self.secret.binary_search(&(c, cat)).is_ok()
    }

    /// The evidence against country `c` in `cat`, per mille, and the months hidden.
    pub fn evidence_of(&self, c: u16, cat: ArmsCategory) -> (Fixed, u16) {
        self.evidence
            .binary_search_by_key(&(c, cat), |e| (e.0, e.1))
            .map_or((Fixed::ZERO, 0), |i| {
                (self.evidence[i].2, self.evidence[i].3)
            })
    }

    pub fn allows(&self, country: u16, cat: ArmsCategory) -> bool {
        self.allowed.binary_search(&(country, cat)).is_ok()
    }

    pub fn allow(&mut self, country: u16, cat: ArmsCategory) {
        if let Err(i) = self.allowed.binary_search(&(country, cat)) {
            self.allowed.insert(i, (country, cat));
        }
    }
}

impl HashState for ArmsState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.allowed.len());
        for (c, k) in &self.allowed {
            h.write_u16(*c);
            h.write_u8(*k as u8);
        }
        h.write_len(self.denounced.len());
        for (a, i, c) in &self.denounced {
            h.write_u32(*a);
            h.write_u16(*i);
            h.write_u16(*c);
        }
        // Worlds without secret rearmament keep their hash.
        if !self.secret.is_empty() || !self.evidence.is_empty() || !self.suspected.is_empty() {
            h.write_len(self.secret.len());
            for (c, k) in &self.secret {
                h.write_u16(*c);
                h.write_u8(*k as u8);
            }
            h.write_len(self.evidence.len());
            for (c, k, e, m) in &self.evidence {
                h.write_u16(*c);
                h.write_u8(*k as u8);
                e.hash_state(h);
                h.write_u16(*m);
            }
            h.write_len(self.suspected.len());
            for (a, b) in &self.suspected {
                h.write_u16(*a);
                h.write_u16(*b);
            }
        }
    }
}

/// What country `c` holds of a category by type, in the treaty's unit.
pub fn held(rules: &ArmsRules, mil: &Military, c: &CountryWar, cat: ArmsCategory) -> i64 {
    super::ai_orders::holdings(mil, c, cat).to_int_floor() * rules.units(cat)
}

/// The player's orders cut to the caps by type its country did not confirm passing (AL3): the
/// elements in service and those still to come of each capped category stay within the cap,
/// the orders served in the order they were placed.
pub fn cut_orders(
    rules: &ArmsRules,
    mil: &Military,
    world: &GameWorld,
    ci: usize,
    tag: &str,
    c: &mut CountryWar,
) {
    for (cat, max) in caps(world, tag).into_iter().filter(|(k, _)| k.by_type()) {
        if world.arms.allows(ci as u16, cat) {
            continue;
        }
        let mut room =
            rules.cap_elements(cat, max) - super::ai_orders::holdings(mil, c, cat).to_int_floor();
        for o in &mut c.queue {
            let Some(ty) = mil.unit(&o.unit) else {
                continue;
            };
            if order_category(mil, world, ci, ty, o.generation) != Some(cat) {
                continue;
            }
            let left = (o.ordered - o.delivered).max(Fixed::ZERO);
            let keep = left.min(Fixed::from_int(room.max(0)));
            o.ordered = o.delivered + keep;
            room -= keep.to_int_floor();
        }
    }
}

/// The capped category an order of type `ty` counts in: that of its generation, or of the newest
/// the country can equip while none is laid down.
pub fn order_category(
    mil: &Military,
    world: &GameWorld,
    ci: usize,
    ty: u16,
    generation: Option<u8>,
) -> Option<ArmsCategory> {
    let generation = match mil.armour_good {
        Some(_) => generation.or_else(|| super::system::newest_generation(mil, world, ci, ty)),
        None => generation,
    };
    category_at(mil, ty, generation)
}

/// What is left, in elements, under each cap by type a country keeps
/// (`Switches::caps_bind_conversions`): the categories its government confirmed passing, in the
/// open or in secret, are not in it. The yearly conversions and the modernization take from it,
/// so no rule passes a cap nobody decided to pass (AL3, AL7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CapRoom(Vec<(ArmsCategory, Fixed)>);

impl CapRoom {
    /// The caps on country `ci` less what it has in service and on order. Empty with the switch
    /// off or without caps by type.
    pub fn of(
        rules: &ArmsRules,
        mil: &Military,
        world: &GameWorld,
        ci: usize,
        tag: &str,
        c: &CountryWar,
    ) -> Self {
        if mil.armour_good.is_none() {
            return Self::default();
        }
        let left = caps(world, tag)
            .into_iter()
            .filter(|(k, _)| k.by_type() && !world.arms.allows(ci as u16, *k))
            .map(|(cat, max)| {
                let ordered: Fixed = c
                    .queue
                    .iter()
                    .filter(|o| {
                        mil.unit(&o.unit).is_some_and(|ty| {
                            order_category(mil, world, ci, ty, o.generation) == Some(cat)
                        })
                    })
                    .map(|o| (o.ordered - o.delivered).max(Fixed::ZERO))
                    .sum();
                let cap = Fixed::from_int(rules.cap_elements(cat, max));
                let held = super::ai_orders::holdings(mil, c, cat);
                (cat, (cap - held - ordered).max(Fixed::ZERO))
            })
            .collect();
        Self(left)
    }

    /// Takes up to `n` elements of `cat` from the room and returns how many fit: all of them for
    /// a category without a cap.
    pub fn take(&mut self, cat: Option<ArmsCategory>, n: Fixed) -> Fixed {
        match self.0.iter_mut().find(|(k, _)| Some(*k) == cat) {
            Some((_, left)) => {
                let fits = n.min(*left).max(Fixed::ZERO);
                *left -= fits;
                fits
            }
            None => n,
        }
    }

    /// The conversions under way keep only what fits: a cap that enters into force stops them.
    /// What they already delivered stays in service.
    pub fn cut_conversions(
        &mut self,
        mil: &Military,
        conversions: &mut [super::composition::Conversion],
    ) {
        if self.0.is_empty() {
            return;
        }
        for x in conversions {
            let Some(ty) = mil.unit(&x.unit) else {
                continue;
            };
            let left = (x.ordered - x.delivered).max(Fixed::ZERO);
            x.ordered = x.delivered + self.take(category_at(mil, ty, x.generation), left);
        }
    }
}

/// The month's breaches of the caps by type (AL4): (agreement, clause, breaker, value) for each
/// clause whose cap a party's forces pass, once a month.
pub fn breaches(
    rules: &ArmsRules,
    mil: &Military,
    world: &GameWorld,
) -> Vec<(u32, usize, String, Fixed)> {
    breaches_by_category(rules, mil, world)
        .into_iter()
        .map(|b| (b.agreement, b.clause, b.tag, b.value))
        .collect()
}

/// One cap passed this month.
#[derive(Clone, Debug)]
pub struct Over {
    pub agreement: u32,
    pub clause: usize,
    pub tag: String,
    pub country: u16,
    pub category: ArmsCategory,
    /// Whole elements above the cap.
    pub elements: i64,
    /// A month's breach, per mille of last year's GDP (`breach_per_mille`).
    pub value: Fixed,
}

/// The month's caps passed, by category: what [`breaches`] gives, with the category and the
/// elements above the cap, for AL5's evidence. A clause broken in several categories is broken
/// once (its first category), as [`breaches`] records it.
pub fn breaches_by_category(rules: &ArmsRules, mil: &Military, world: &GameWorld) -> Vec<Over> {
    let mut out: Vec<Over> = Vec::new();
    for a in &world.treaties.agreements {
        for (i, cl) in a.kept.iter().enumerate() {
            let ClauseKind::ArmsLimit { caps } = &cl.kind else {
                continue;
            };
            for cap in caps.iter().filter(|x| x.category.by_type()) {
                let Some(ci) = world.countries.iter().position(|(_, s)| s.tag == cap.party) else {
                    continue;
                };
                let Some(c) = world.war.countries.get(ci) else {
                    continue;
                };
                let have = held(rules, mil, c, cap.category);
                if have <= i64::from(cap.max)
                    || out
                        .iter()
                        .any(|o| o.agreement == a.id && o.clause == i && o.tag == cap.party)
                {
                    continue;
                }
                let gdp = world
                    .econ
                    .markets
                    .get(ci)
                    .map_or(Fixed::ZERO, |m| m.gdp_last_year);
                out.push(Over {
                    agreement: a.id,
                    clause: i,
                    tag: cap.party.clone(),
                    country: ci as u16,
                    category: cap.category,
                    elements: ((have - i64::from(cap.max)) / rules.units(cap.category)).max(1),
                    value: gdp.mul_ratio(i64::from(rules.breach_per_mille), 1000),
                });
            }
        }
    }
    out
}

/// `tag` denounces the caps it gives in agreement `agreement` (AL6, `GameCommand::DenounceArms`):
/// they fall at once; the week's step prices the breach of each clause ([`ArmsWeek`]).
pub fn denounce(world: &mut GameWorld, tag: &str, agreement: u32) {
    let Some(ci) = world.countries.iter().position(|(_, s)| s.tag == tag) else {
        return;
    };
    let Some(a) = world
        .treaties
        .agreements
        .iter_mut()
        .find(|a| a.id == agreement)
    else {
        return;
    };
    for (i, c) in a.kept.iter_mut().enumerate() {
        if let ClauseKind::ArmsLimit { caps } = &mut c.kind
            && caps.iter().any(|x| x.party == tag && x.category.by_type())
        {
            caps.retain(|x| !(x.party == tag && x.category.by_type()));
            world.arms.denounced.push((agreement, i as u16, ci as u16));
        }
    }
}

/// The caps by type each week (`Switches::arms_by_type`): the denunciations priced, a breach of
/// the whole clause worth a year of months above the cap; and, the first week of each month, the
/// test of the forces against the caps.
pub struct ArmsWeek {
    pub rules: Arc<ArmsRules>,
    pub military: Arc<Military>,
}

/// AL5's month: the evidence after it, the categories found, and the suspicions.
type SecretMonth = (
    Vec<(u16, ArmsCategory, Fixed, u16)>,
    Vec<(u16, ArmsCategory)>,
    Vec<(u16, u16)>,
);

/// What a week of the caps does.
#[derive(Default)]
pub struct ArmsChanges {
    /// (agreement, clause, breaker, value, cause): the breaches to record.
    records: Vec<(u32, usize, String, Fixed, BreachCause)>,
    /// AL5, the month's secret rearmament: the evidence after the month, the categories found
    /// this month, and the suspicions.
    secret: Option<SecretMonth>,
}

/// Whether country `c` is a party to agreement `id`.
fn party_to(world: &GameWorld, id: u32, c: u16) -> bool {
    let Some((_, s)) = world.countries.iter().nth(usize::from(c)) else {
        return false;
    };
    world
        .treaties
        .agreements
        .iter()
        .find(|a| a.id == id)
        .is_some_and(|a| a.side_a.contains(&s.tag) || a.side_b.contains(&s.tag))
}

/// AL5's month: the caps passed in secret grow evidence instead of a breach; the evidence is
/// found by a roll proportional to it, much likelier with a control commission (AL8), and found
/// it is a breach worth the months it was hidden; above the threshold the other parties suspect
/// (AL9); evidence fades once the breach ends.
fn secret_month(
    rules: &SecretRules,
    world: &GameWorld,
    ctx: &TickCtx,
    over: &[Over],
    records: &mut Vec<(u32, usize, String, Fixed, BreachCause)>,
) -> SecretMonth {
    let date = format!(
        "{:04}-{:02}-{:02}",
        ctx.date.year, ctx.date.month, ctx.date.day
    );
    let mut evidence: Vec<(u16, ArmsCategory, Fixed, u16)> = Vec::new();
    let mut found: Vec<(u16, ArmsCategory)> = Vec::new();
    let mut suspected = world.arms.suspected.clone();
    for o in over {
        if !world.arms.is_secret(o.country, o.category) {
            records.push((
                o.agreement,
                o.clause,
                o.tag.clone(),
                o.value,
                BreachCause::TestFailed,
            ));
            continue;
        }
        if evidence
            .iter()
            .any(|e| e.0 == o.country && e.1 == o.category)
        {
            continue;
        }
        let (before, months) = world.arms.evidence_of(o.country, o.category);
        let mut gain =
            Fixed::from_int(o.elements).mul_ratio(i64::from(rules.evidence_per_element), 1);
        // AL10: kept on a partner's territory under a military cooperation clause, out of the
        // sight of the agreement's parties, it grows a third.
        let mut unseen = false;
        if let Some(a) = &rules.abroad
            && let Some(host) = world.arms_abroad.host_of(o.country)
            && cooperates(world, host, o.country)
            && !party_to(world, o.agreement, host)
        {
            gain = gain.mul_ratio(i64::from(a.evidence_per_mille), 1000);
            // AL11: the commission inspects only the country's own territory.
            unseen = a.commission_blind;
        }
        let grown = (before + gain).min(Fixed::from_int(1000));
        let months = months.saturating_add(1);
        let key = world
            .treaties
            .agreements
            .iter()
            .find(|a| a.id == o.agreement)
            .map(|a| a.key.as_str())
            .unwrap_or("");
        let inspected = rules
            .inspections
            .iter()
            .any(|(k, until)| k == key && date.as_str() <= until.as_str());
        let factor = if inspected && !unseen {
            i64::from(rules.inspection_factor.max(1))
        } else {
            1
        };
        // The month's chance, per million: evidence (per mille) times `found_per_mille`.
        let chance = (grown.to_int_floor() * i64::from(rules.found_per_mille) * factor)
            .clamp(0, 1_000_000) as u64;
        let mut rng = laplace_schelling::rng::Rng::stream(
            0x0A15_5EC2,
            ctx.tick,
            o.category as u64,
            u64::from(o.country),
        );
        if rng.below(1_000_000) < chance {
            records.push((
                o.agreement,
                o.clause,
                o.tag.clone(),
                o.value * i64::from(months.max(1)),
                BreachCause::TestFailed,
            ));
            found.push((o.country, o.category));
            continue;
        }
        evidence.push((o.country, o.category, grown, months));
        if grown >= Fixed::from_int(i64::from(rules.suspicion))
            && let Some(a) = world
                .treaties
                .agreements
                .iter()
                .find(|a| a.id == o.agreement)
        {
            for t in a.side_a.iter().chain(&a.side_b).filter(|t| **t != o.tag) {
                if let Some(h) = world.countries.iter().position(|(_, s)| &s.tag == t) {
                    let pair = (h as u16, o.country);
                    if let Err(i) = suspected.binary_search(&pair) {
                        suspected.insert(i, pair);
                    }
                }
            }
        }
    }
    // Evidence of a breach that ended fades.
    for &(c, k, e, m) in &world.arms.evidence {
        if evidence.iter().any(|x| x.0 == c && x.1 == k) || found.contains(&(c, k)) {
            continue;
        }
        let left = e - e.mul_ratio(1, i64::from(rules.fade_months.max(1)));
        if left > Fixed::ONE {
            evidence.push((c, k, left, m));
        }
    }
    evidence.sort_by_key(|e| (e.0, e.1));
    (evidence, found, suspected)
}

impl System<GameWorld> for ArmsWeek {
    type Changes = ArmsChanges;

    fn name(&self) -> &'static str {
        "arms_week"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Weekly(Weekday::Monday)
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(super::state::WAR)
            .write(crate::treaty_system::TREATIES)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        let gdp = |ci: usize| {
            world
                .econ
                .markets
                .get(ci)
                .map_or(Fixed::ZERO, |m| m.gdp_last_year)
        };
        let mut records: Vec<(u32, usize, String, Fixed, BreachCause)> = world
            .arms
            .denounced
            .iter()
            .filter_map(|&(a, i, ci)| {
                let tag = world.countries.iter().nth(usize::from(ci))?.1.tag.clone();
                let value = gdp(usize::from(ci))
                    .mul_ratio(i64::from(self.rules.breach_per_mille) * 12, 1000);
                Some((a, usize::from(i), tag, value, BreachCause::Denounced))
            })
            .collect();
        let mut secret = None;
        if ctx.date.day <= 7 {
            let over = breaches_by_category(&self.rules, &self.military, world);
            match &self.rules.secret {
                Some(r) => secret = Some(secret_month(r, world, ctx, &over, &mut records)),
                None => records.extend(over.into_iter().map(|o| {
                    (
                        o.agreement,
                        o.clause,
                        o.tag,
                        o.value,
                        BreachCause::TestFailed,
                    )
                })),
            }
        }
        ArmsChanges { records, secret }
    }

    fn apply(&self, ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        world.arms.denounced.clear();
        if let Some((evidence, found, suspected)) = changes.secret {
            world.arms.evidence = evidence;
            world.arms.suspected = suspected;
            // Found, the breach is public: the category leaves the secret list.
            world.arms.secret.retain(|x| !found.contains(x));
        }
        for (agreement, clause, by, value, cause) in changes.records {
            world
                .treaties
                .record_breach(agreement, clause, &by, value, ctx.date, cause);
        }
    }
}
