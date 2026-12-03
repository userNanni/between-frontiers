//! What the "Balance of deterrence" panel reads (`bf_sim::war::balance`): the nuclear balance
//! between the player and the other side of a crisis or a war, as the player reads it (its own
//! arsenal whole, the other's untested arsenal at the opacity of N3). Read only.

use bf_sim::game::GameWorld;
use bf_sim::war::{Military, Rung};

/// One side as the panel shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct PanelSide {
    pub tag: String,
    /// Warheads as the player reads them (its own whole; the other's at the opacity).
    pub warheads: u64,
    /// Untested: read at the opacity (N3).
    pub opaque: bool,
    /// The protectors whose arsenals the umbrella adds (N9): the allies a defence clause would
    /// call in if the other attacked, those holding a warhead.
    pub protectors: Vec<String>,
    /// The allies the same clauses would call in that hold no warhead.
    pub unarmed_allies: Vec<String>,
    /// NU1 (switch `umbrella_direction`): the side attacks, and its allies are those that would
    /// join its attack, not its protectors.
    pub joining: bool,
    /// What it still delivers after the other strikes first, and what the other holds as
    /// unacceptable.
    pub delivered: f64,
    pub unacceptable_to_other: f64,
    pub secure: bool,
    pub first_strike_incentive: bool,
    /// The highest rung it can climb against the other.
    pub ceiling: Rung,
    /// FN3 (switch `launcher_range`): its launchers that reach the other's capital, by kind, and
    /// where they launch from; empty with the switch off (every launcher reaches).
    pub reach: Vec<ReachLine>,
    /// The countries whose states its bases abroad stand in (`ClauseKind::Base`).
    pub bases_in: Vec<String>,
}

/// FN3: one kind of launcher of a side against the other's capital.
#[derive(Clone, Debug, PartialEq)]
pub struct ReachLine {
    pub basing: bf_sim::war::nuclear::Basing,
    /// Launchers armed, and of them those that reach.
    pub armed: u64,
    pub reaching: u64,
}

/// N-IA (switch `ai_deterrence`): the chance a war between the two climbs to nuclear use within
/// the rule's weeks, as the player reads the balance, and the mark above which the AI neither
/// declares nor joins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Escalation {
    pub chance: u32,
    pub weeks: u32,
    pub max: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    /// The player's side first.
    pub sides: [PanelSide; 2],
    pub mutual: bool,
    /// Escalation risk per week of direct war, per mille.
    pub risk_per_week: u32,
    /// The opacity of an untested arsenal, per mille (N3).
    pub opaque_weight: u32,
    /// In a war, what a use would do (step 4): `None` in a crisis or without a warhead ready.
    pub strike: Option<StrikeView>,
    /// N-IA: the chance of escalation the AI weighs; `None` with `ai_deterrence` off.
    pub escalation: Option<Escalation>,
}

/// N-IA: fills the panel's chance of escalation with the AI's rule (`shadow.ron`,
/// `escalation`), from the player's side (`sides[0]`).
pub fn add_escalation(
    p: &mut Panel,
    world: &GameWorld,
    mil: &Military,
    rule: bf_sim::shadow::EscalationRules,
) {
    let ix = |t: &str| {
        world
            .countries
            .iter()
            .position(|(_, c)| c.tag == t)
            .map(|i| i as u16)
    };
    if let (Some(a), Some(b)) = (ix(&p.sides[0].tag), ix(&p.sides[1].tag)) {
        p.escalation = Some(Escalation {
            chance: bf_sim::shadow::escalation_chance(mil, world, a, b, rule.weeks),
            weeks: rule.weeks,
            max: rule.max,
        });
    }
}

/// What the player reads before a use (step 4; N5–N7).
#[derive(Clone, Debug, PartialEq)]
pub struct StrikeView {
    pub target: String,
    /// Warheads on launchers, ready to go.
    pub deliverable: u64,
    /// Dead a warhead that arrives makes, on the cities and on the forces.
    pub per_countervalue: u64,
    pub per_counterforce: u64,
    /// Men of the target's land forces a counterforce warhead puts out.
    pub counterforce_men: u64,
    /// The target's people: no strike kills more.
    pub target_people: u64,
    /// The stain on the security reputation, in years of our forces' cost, per mille.
    pub stain: u32,
    /// The taboo, per mille, and the years since the last use in the world (N7).
    pub taboo: u32,
    pub years_since: Option<i64>,
}

/// The use `me` could make on `other`, `days` into the calendar.
pub fn strike_view(
    world: &GameWorld,
    mil: &Military,
    me: u16,
    other: u16,
    days: i64,
) -> Option<StrikeView> {
    let c = world.war.countries.get(usize::from(me))?;
    let deliverable = bf_sim::war::nuclear_use::deliverable(mil, c);
    if deliverable == 0 {
        return None;
    }
    let n = &mil.rules.nuclear;
    let nuc = &world.war.nuclear;
    // U3: the dead of one of our warheads, at their mean equivalent megatons.
    let (sum, count) = bf_sim::war::balance::warhead_emt(mil, c);
    let emt = if count > 0 {
        (sum / count).max(0) as u64
    } else {
        1000
    };
    // The density of the target: the dead of that warhead on the target's largest city.
    let cities = bf_sim::war::target::cities(world, other);
    let area = bf_sim::war::target::area_of(n.lethal_km2_per_emt, emt);
    let per = bf_sim::war::target::plan(&cities, n.core_density, &[area])
        .first()
        .map_or(0, |x| x.1.max(0) as u64);
    Some(StrikeView {
        target: world
            .countries
            .iter()
            .nth(usize::from(other))
            .map_or_else(String::new, |(_, c)| c.tag.clone()),
        deliverable,
        per_countervalue: per,
        per_counterforce: per * u64::from(n.counterforce_civilians) / 1000,
        counterforce_men: u64::from(n.counterforce_men),
        target_people: world
            .econ
            .regions
            .iter()
            .filter(|r| r.market == other)
            .map(|r| r.population().max(0) as u64)
            .sum(),
        stain: n.use_stain,
        taboo: nuc.taboo,
        years_since: nuc.last_use.map(|(y, m, d)| {
            (days - laplace_schelling::calendar::Date::new(y, m, d).to_days()).max(0) / 365
        }),
    })
}

/// The balance between `me` and `other` in the war (or crisis) `attacker` opens; `None` when
/// neither holds a warhead.
pub fn read(
    world: &GameWorld,
    mil: &Military,
    me: u16,
    other: u16,
    attacker: u16,
) -> Option<Panel> {
    let b = bf_sim::war::balance::balance_by(mil, world, me, other, Some(me), Some(attacker))?;
    let directed = mil.rules.nuclear.umbrella_direction;
    let tag = |m: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(m))
            .map_or_else(String::new, |(_, c)| c.tag.clone())
    };
    // FN3: the launchers that reach the other's capital, and the hosts of the bases.
    let reach = |i: usize| -> (Vec<ReachLine>, Vec<String>) {
        let Some(range) = mil.range.as_deref() else {
            return (Vec::new(), Vec::new());
        };
        let s = &b.sides[i];
        let mut lines: Vec<ReachLine> = Vec::new();
        for f in &s.side.forces {
            let reaching = (laplace_schelling::Fixed::from_int(f.launchers as i64) * f.reach)
                .to_int_floor()
                .max(0) as u64;
            match lines.iter_mut().find(|l| l.basing == f.basing) {
                Some(l) => {
                    l.armed += f.launchers;
                    l.reaching += reaching;
                }
                None => lines.push(ReachLine {
                    basing: f.basing,
                    armed: f.launchers,
                    reaching,
                }),
            }
        }
        // The side's own and its protectors' launch states abroad (bases): their hosts.
        let mut hosts: Vec<String> = Vec::new();
        for m in std::iter::once(s.country).chain(s.protectors.iter().copied()) {
            let own: std::collections::BTreeSet<u16> = world
                .econ
                .regions
                .iter()
                .filter(|r| r.market == m)
                .map(|r| r.state)
                .collect();
            hosts.extend(
                range
                    .launch_states(world, m)
                    .into_iter()
                    .filter(|st| !own.contains(st))
                    .filter_map(|st| world.econ.regions.iter().find(|r| r.state == st))
                    .map(|r| tag(r.market)),
            );
        }
        hosts.sort();
        hosts.dedup();
        (lines, hosts)
    };
    // Whether a country holds a whole warhead.
    let warhead = mil.unit("nuclear_warhead");
    let armed = |m: u16| {
        world.war.countries.get(usize::from(m)).is_some_and(|c| {
            c.formations
                .iter()
                .any(|f| Some(f.unit) == warhead && f.elements >= laplace_schelling::Fixed::ONE)
        })
    };
    let side = |i: usize| {
        let s = &b.sides[i];
        let (reach, bases_in) = reach(i);
        PanelSide {
            reach,
            bases_in,
            tag: tag(s.country),
            warheads: s.warheads,
            opaque: s.opaque,
            protectors: s
                .protectors
                .iter()
                .filter(|&&p| armed(p))
                .map(|&p| tag(p))
                .collect(),
            unarmed_allies: s
                .protectors
                .iter()
                .filter(|&&p| !armed(p))
                .map(|&p| tag(p))
                .collect(),
            joining: directed && s.country == attacker,
            delivered: b.deterrence.second_strike[i].delivered.to_f64_lossy(),
            unacceptable_to_other: b.sides[1 - i].unacceptable.to_f64_lossy(),
            secure: b.deterrence.secure[i],
            first_strike_incentive: b.deterrence.first_strike_incentive[i],
            ceiling: b.limits.ceiling[i],
        }
    };
    Some(Panel {
        sides: [side(0), side(1)],
        mutual: b.deterrence.mutual,
        risk_per_week: b.limits.risk_per_week,
        opaque_weight: mil.rules.nuclear.opaque_weight,
        strike: None,
        escalation: None,
    })
}

pub fn rung_key(r: Rung) -> &'static str {
    match r {
        Rung::Tension => "nuclear-rung-tension",
        Rung::Rivalry => "nuclear-rung-rivalry",
        Rung::ArmsRace => "nuclear-rung-arms_race",
        Rung::Crisis => "nuclear-rung-crisis",
        Rung::War => "nuclear-rung-war",
        Rung::NuclearCoercion => "nuclear-rung-coercion",
        Rung::NuclearUse => "nuclear-rung-use",
    }
}
