//! The AI's nuclear ladder (switch `ai_nuclear`, the owner's IA17; `docs/ai.pt-BR.md`, "A escada
//! nuclear pela ameaça"). Each January a country without a player measures its threat (the
//! hostile power that reaches it over its own, `relations::CountryMeasures::threat`) and climbs
//! or steps down a ladder of three rungs:
//!
//! 1. **the programme** (`NuclearProgramme`, N1): from `threat_programme`, at `share` of GDP;
//! 2. **the test** (`NuclearTest`, N3): from `threat_test`, once it holds a warhead;
//! 3. **the arsenal:** from `threat_arsenal`, the programme's money goes to the most a
//!    government may set (`ProgrammeRule::max_share`), and stays there down to `threat_test`.
//!
//! A rival (hostility at least `rival_hostility`) that tested counts as a threat of at least
//! `threat_test`: a rival's bomb calls for one's own. Below `gdp_floor` of the
//! world's GDP no programme starts; under `threat_stop`, with no rival's bomb and no warhead
//! yet, the programme stops. The first use stays the rule of N7 (`nuclear_use::first_uses`).
//! Nothing new is saved: the programmes and the tests are the memory.
//!
//! The owner's EN1 to EN4 (2026-12-24, `docs/ai.pt-BR.md`, "De onde nasce a bomba") widen it, each
//! behind its switch ([`Ladder`]): the programme waits for the country's own science of fission,
//! and opens from a war between great powers or from another power's tested bomb as well as from
//! the threat; a great power builds its own under an ally's umbrella; and who holds a warhead
//! tests it.
//!
//! The player's country keeps out of it. With its folders on (`Switches::folder_delegation`),
//! the programme it would start is an offer of the defence folder, for the player to sign.

use std::sync::Arc;

use laplace_schelling::Fixed;
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};

use crate::delegation::{Motive, RareAct};
use crate::game::GameWorld;

/// `data/military/peace.ron`, `ai_nuclear`. DESIGN VALUES; threats per mille of the own power,
/// shares per mille of GDP a year.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NuclearAiRules {
    pub threat_programme: u32,
    pub threat_test: u32,
    pub threat_arsenal: u32,
    pub threat_stop: u32,
    /// The least share of the world's GDP for a programme, per mille.
    pub gdp_floor: u32,
    /// The programme's share of GDP below the arsenal rung.
    pub share: u16,
    /// The hostility (relations' scale) from which a country's tested bomb counts as a rival's.
    pub rival_hostility: i32,
    /// EN1 (`Switches::nuclear_from_powers`): the same between two great powers without a promise
    /// of defence, lower than `rival_hostility`.
    pub power_hostility: i32,
}

/// The widened ladder (EN1 to EN4), each part its own switch; all off is IA17's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ladder {
    /// `Switches::nuclear_needs_fission`: no programme opens before the country understands
    /// fission (`Stage::Science`).
    pub needs_fission: bool,
    /// `Switches::nuclear_from_war`: a great power at war with another opens a programme.
    pub from_war: bool,
    /// `Switches::nuclear_from_powers`: another great power's tested bomb counts as a rival's from
    /// `power_hostility`, or with a rivalry open between the two, unless one defends the other.
    pub from_powers: bool,
    /// `Switches::nuclear_doubt`: an ally's umbrella does not hold a great power back.
    pub doubt: bool,
    /// `Switches::nuclear_test_when_ready`: who holds a warhead tests it, whatever its threat.
    pub test_when_ready: bool,
}

/// What the system reads.
pub struct NuclearAiSetup {
    pub rules: NuclearAiRules,
    pub max_share: u16,
    pub relations: crate::relations::RelationsSetup,
    pub cat: Arc<crate::econ::Catalogue>,
    pub table: Option<Arc<crate::demography::communities::CommunityTable>>,
    pub mil: Arc<super::Military>,
    /// N-IA (`Switches::ai_deterrence`): a country under an ally's tested bomb starts no
    /// programme and does not test ([`protector`]).
    pub umbrella: bool,
    pub ladder: Ladder,
    /// The first technology of the programme's chain (fission), in the tree.
    pub fission: Option<usize>,
    /// The player's country has its defence folder (`Switches::folder_delegation`).
    pub folders: bool,
}

/// Whether an agreement in force makes one of the two defend the other or guard its borders.
fn defended(world: &GameWorld, a: u16, b: u16) -> bool {
    let tag = |c: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(c))
            .map_or("", |(_, x)| x.tag.as_str())
    };
    let (a, b) = (tag(a), tag(b));
    world.treaties.agreements.iter().any(|g| {
        g.kept.iter().any(|k| {
            let (from, to) = (g.side(&k.giver), g.side(&k.receiver));
            matches!(
                k.kind,
                crate::treaty::ClauseKind::Defence | crate::treaty::ClauseKind::BorderGuarantee
            ) && ((from.contains(&a) && to.contains(&b)) || (from.contains(&b) && to.contains(&a)))
        })
    })
}

/// Why a country wants the bomb this year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Motives {
    /// Its threat is at the programme's rung.
    pub threat: bool,
    /// A hostile country tested.
    pub rival_bomb: bool,
    /// EN1: it is a great power at war with another.
    pub war: bool,
    /// EN1: another great power tested.
    pub power_bomb: bool,
}

/// The motives of `m`'s country, with the parts of the ladder that are on.
pub fn motives(
    setup: &NuclearAiSetup,
    world: &GameWorld,
    rel: &crate::relations::Relations,
    m: &crate::relations::CountryMeasures,
) -> Motives {
    let (r, l, c) = (&setup.rules, setup.ladder, m.country);
    let great = |o: u16| {
        rel.countries
            .iter()
            .any(|x| x.country == o && x.great_power)
    };
    let tested = |hostile: &dyn Fn(&crate::relations::Pair) -> bool, powers: bool| {
        world.war.nuclear.tested.iter().any(|&t| {
            t != c
                && rel.pair(c, t).is_some_and(hostile)
                && (!powers || (great(t) && !defended(world, c, t)))
        })
    };
    Motives {
        threat: m.threat >= r.threat_programme,
        rival_bomb: tested(&|p| p.hostility >= r.rival_hostility, false),
        war: l.from_war
            && m.great_power
            && rel.countries.iter().any(|x| {
                x.great_power && x.country != c && world.war.conflicts.at_war(c, x.country)
            }),
        power_bomb: l.from_powers
            && m.great_power
            && tested(
                &|p| p.hostility >= r.power_hostility || p.terms.rivalry > 0,
                true,
            ),
    }
}

/// N-IA: an ally that shelters `c`: a country that promises it defence or guards its borders in
/// an agreement in force, holds a whole warhead and has tested (its arsenal is known).
pub fn protector(mil: &super::Military, world: &GameWorld, c: u16) -> Option<u16> {
    let tag = world
        .countries
        .iter()
        .nth(usize::from(c))
        .map(|(_, x)| x.tag.as_str())?;
    world.treaties.agreements.iter().find_map(|a| {
        a.kept
            .iter()
            .filter(|k| {
                matches!(
                    k.kind,
                    crate::treaty::ClauseKind::Defence | crate::treaty::ClauseKind::BorderGuarantee
                ) && a.side(&k.receiver).contains(&tag)
            })
            .flat_map(|k| a.side(&k.giver))
            .filter(|g| *g != tag)
            .filter_map(|g| {
                world
                    .countries
                    .iter()
                    .position(|(_, x)| x.tag == g)
                    .map(|i| i as u16)
            })
            .find(|&p| world.war.nuclear.tested(p) && holds_warhead(mil, world, p))
    })
}

/// One country's step this year.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Start, change or (`None`) stop the programme at this share.
    Programme(u16, Option<u16>),
    Test(u16),
    /// The player's defence folder offers a programme at this share, and why.
    Offer(u16, u16, Motive),
}

/// Whether `c` holds a whole warhead.
fn holds_warhead(mil: &super::Military, world: &GameWorld, c: u16) -> bool {
    let Some(ty) = mil.unit("nuclear_warhead") else {
        return false;
    };
    world.war.countries.get(usize::from(c)).is_some_and(|cw| {
        cw.formations
            .iter()
            .any(|f| f.unit == ty && f.elements >= Fixed::ONE)
    })
}

/// This year's steps, from the relations' measures.
pub fn steps(
    setup: &NuclearAiSetup,
    world: &GameWorld,
    rel: &crate::relations::Relations,
) -> Vec<Step> {
    let r = &setup.rules;
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .map(|i| i as u16);
    let world_gdp: Fixed = world.econ.markets.iter().map(|m| m.gdp_last_year).sum();
    let mut out = Vec::new();
    for m in &rel.countries {
        let c = m.country;
        let own = Some(c) == player;
        if own && !setup.folders {
            continue;
        }
        let l = setup.ladder;
        let why = motives(setup, world, rel, m);
        // A hostile country's tested bomb, or another great power's.
        let rival_bomb = why.rival_bomb || why.power_bomb;
        let threat = if rival_bomb {
            m.threat.max(r.threat_test)
        } else {
            m.threat
        };
        let gdp = world
            .econ
            .markets
            .get(usize::from(c))
            .map_or(Fixed::ZERO, |x| x.gdp_last_year);
        let big = world_gdp.is_positive() && gdp * 1000 >= world_gdp * i64::from(r.gdp_floor);
        let now = world.war.nuclear.of(c).map(|p| p.share);
        let held = holds_warhead(&setup.mil, world, c);
        // N-IA: under an ally's tested bomb, no programme starts and none tests; one under way
        // keeps the rules below.
        // EN4: a great power doubts its protector, and builds its own.
        let sheltered = setup.umbrella
            && !(l.doubt && m.great_power)
            && protector(&setup.mil, world, c).is_some();
        // EN2: without its own science of fission no programme opens.
        let knows = !l.needs_fission
            || setup.fission.is_some_and(|t| {
                world
                    .research
                    .stage
                    .get(usize::from(c))
                    .and_then(|s| s.get(t))
                    .is_some_and(|&s| s >= crate::research::Stage::Science)
            });
        // The arsenal's rung holds down to the test's: a budget does not swing year by year.
        let arsenal =
            threat >= r.threat_arsenal || (now == Some(setup.max_share) && threat >= r.threat_test);
        let want = if arsenal && (now.is_some() || big) {
            Some(setup.max_share)
        } else if (threat >= r.threat_programme || why.war) && (now.is_some() || big) {
            Some(r.share)
        } else if now.is_some() && (threat >= r.threat_stop || rival_bomb || held) {
            // Between the stop and the programme's rung, a programme under way keeps its share
            // and one that holds a warhead keeps going.
            now.map(|s| s.min(r.share).max(1))
        } else {
            None
        };
        let want = if (sheltered || !knows) && now.is_none() {
            None
        } else {
            want
        };
        if own {
            if want.is_some() && now.is_none() {
                let motive = if rival_bomb && m.threat < r.threat_programme {
                    Motive::RivalBomb
                } else if why.war && !why.threat {
                    Motive::PowersWar
                } else {
                    Motive::Threat(m.threat.min(u32::from(u16::MAX)) as u16)
                };
                // The programme's share, even where the AI would go to the arsenal's: the player
                // raises it in the forces.
                out.push(Step::Offer(c, r.share, motive));
            }
            continue;
        }
        if want != now {
            out.push(Step::Programme(c, want));
        }
        if (threat >= r.threat_test || l.test_when_ready)
            && held
            && !sheltered
            && !world.war.nuclear.tested(c)
        {
            out.push(Step::Test(c));
        }
    }
    out
}

/// The January step (`Switches::ai_nuclear`).
pub struct AiNuclear {
    pub setup: Arc<NuclearAiSetup>,
}

impl System<GameWorld> for AiNuclear {
    type Changes = Vec<Step>;

    fn name(&self) -> &'static str {
        "ai_nuclear"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 10 }
    }

    fn access(&self) -> Access {
        let a = Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::polity::POLITY)
            .read(crate::demography::DEMOGRAPHY)
            .read(crate::research_system::RESEARCH)
            .read(super::state::WAR)
            .write(super::state::WAR)
            .read(crate::treaty_system::TREATIES);
        // The folders' state goes with the economy's.
        if self.setup.folders {
            a.write(crate::econ::week::ECON)
        } else {
            a
        }
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        if ctx.date.month != 1 || world.war.is_empty() {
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
        steps(s, world, &rel)
    }

    fn apply(&self, ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        let d = ctx.date;
        let mut offers = Vec::new();
        for s in changes {
            match s {
                Step::Programme(c, share) => {
                    world.war.nuclear.set(c, share, (d.year, d.month, d.day));
                }
                Step::Test(c) => {
                    let r = &mut world.war.nuclear.test_requests;
                    if !r.contains(&c) {
                        r.push(c);
                    }
                }
                Step::Offer(_, share, motive) => {
                    offers.push((RareAct::NuclearProgramme { share }, motive));
                }
            }
        }
        if self.setup.folders
            && d.month == 1
            && let Some(ci) = crate::delegation::player(world)
        {
            crate::delegation::programme_january(world, ci, &offers, d);
        }
    }
}
