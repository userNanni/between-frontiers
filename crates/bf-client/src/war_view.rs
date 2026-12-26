//! The player's wars on land (phase 5, slice C; `docs/war.pt-BR.md`, "A guerra no tick"), for
//! the war window: each war's sides and the demand at stake, and one front per enemy country
//! with the player's posture, the forces of both sides, the losses and the advance of the last
//! week on each segment (`war::fight::Fighting::last_week`, read as the tick left it, never
//! worked out again), how far each segment has gone into its state, and the losses since the
//! first war. Read in the simulation's thread when the week changes.

use std::collections::BTreeMap;

use bf_sim::game::GameWorld;
use bf_sim::treaty::Proposal;
use bf_sim::war::fight::FightSetup;
use laplace_schelling::Fixed;

/// One segment of a front, from the player's side.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    /// The player's side's state and the enemy's (map state ids).
    pub ours: u16,
    pub theirs: u16,
    /// Fought this week (someone attacked).
    pub engaged: bool,
    /// Men (thousands × 1,000) and power of each side: ours first.
    pub men: [f64; 2],
    pub power: [f64; 2],
    /// The six terms of each side's power (`calc::LandTerms::named`): ours first.
    pub terms: [[(&'static str, f64); 6]; 2],
    /// Casualties this week: ours first.
    pub losses: [u64; 2],
    /// Kilometres the front moved this week; positive when the player's side advanced.
    pub advance_km: f64,
    /// How far the player's side has gone into the enemy's state, and the enemy into ours, over
    /// the state's depth (the state changes hands at 1).
    pub into_theirs: f64,
    pub into_ours: f64,
    /// Width of the segment, km (the border between its two states); zero when unknown, and the
    /// density then does not count.
    pub width_km: f64,
    /// Weeks the segment has held still, and how dug in its defenders are, 0 to 1 (full at
    /// `front.dig_weeks`).
    pub still_weeks: u16,
    pub dug: f64,
    /// The mobility each side moved at here and the share of its men here in its mobile class,
    /// 0–1, ours first; `None` until a week is fought after a load (`SegmentWeek::mobility`).
    pub pace: Option<[(bf_sim::war::Mobility, f64); 2]>,
    /// FN1 (switch `supply_path`): what the route to each side's state here carried this week,
    /// ours first; `None` with the switch off, or until a week is fought after a load.
    pub route: [Option<RouteLine>; 2],
}

/// What a front's route carried this week (FN1, `war::supply_path::RouteFill`).
#[derive(Clone, Debug, PartialEq)]
pub struct RouteLine {
    /// Share of the need that arrived, 0–1.
    pub fill: f64,
    /// No route reached the front: it lives on what the troops carry and take from the land.
    pub cut: bool,
    pub sea_km: Option<i64>,
    /// States entered from the base, and the km by land.
    pub states: usize,
    pub land_km: i64,
    /// The state whose leg carries least.
    pub bottleneck: Option<u16>,
    /// Tonnes a week the front needs.
    pub need_t: f64,
    /// MU1 (switch `depot_ammunition`): the supply counts the depot's ammunition.
    pub depot: bool,
}

impl RouteLine {
    fn of(r: &bf_sim::war::supply_path::RouteFill, depot: bool) -> Self {
        RouteLine {
            fill: r.fill.to_f64_lossy().clamp(0.0, 1.0),
            cut: r.cut,
            sea_km: r.sea_km,
            states: r.legs.len(),
            land_km: r.legs.iter().map(|l| l.1).sum(),
            bottleneck: r.bottleneck,
            need_t: r.need_t.to_f64_lossy(),
            depot,
        }
    }
}

/// FN1b (switch `army_transport`): the transport the army ordered this week in the states the
/// country holds, which their other buyers then lack, and what the treasury pays for it.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmyTransportLine {
    /// Lots a week in all, and by state (map state id, lots, share of the state's transport
    /// demand met last week), the largest first.
    pub lots: f64,
    pub states: Vec<(u16, f64, f64)>,
    /// What it costs a week at last week's price and share met.
    pub cost: f64,
    /// The share of its need the army takes at most from a state's other buyers, 0–1 (the
    /// government's, IU1, or the rule's).
    pub requisition: f64,
    /// IU1: the lots the army got this week, the freight the factories and the other buyers
    /// of those states lack.
    pub taken: f64,
}

/// IU1: the share of each state's transport the army may take for its fronts: the rule's and
/// the government's, 0–1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Requisition {
    pub rule: f64,
    pub fixed: Option<f64>,
}

impl Requisition {
    /// The share in force.
    pub fn share(&self) -> f64 {
        self.fixed.unwrap_or(self.rule)
    }
}

impl Segment {
    /// Men per km of front of each side, ours first; `None` when the width is unknown.
    pub fn density(&self) -> Option<[f64; 2]> {
        (self.width_km > 0.0).then(|| [self.men[0] / self.width_km, self.men[1] / self.width_km])
    }
}

/// The front against one enemy country.
#[derive(Clone, Debug, PartialEq)]
pub struct Front {
    pub enemy: String,
    /// The player's posture: attack, or hold (the default).
    pub attack: bool,
    pub segments: Vec<Segment>,
    /// Land casualties of the enemy since its first war.
    pub enemy_losses: u64,
    /// Scorched earth against this enemy (switch `scorched_earth`); `None` with it off.
    pub scorch: Option<Scorch>,
    /// With the fronts drawn (switch `fronts`): of the player's fronts against this enemy, those
    /// attacking and all of them. The order in force is what they say: the war tab's order sets
    /// them all, and each may be set after in the "Frentes" tab. `None` with the switch off or
    /// no front against this enemy.
    pub drawn: Option<(usize, usize)>,
}

impl Front {
    /// The order in force against this enemy: `Some(attack)` when every front agrees (or without
    /// the drawn fronts, the war tab's posture); `None` when mixed.
    pub fn order(&self) -> Option<bool> {
        match self.drawn {
            Some((n, m)) if n == m => Some(true),
            Some((0, _)) => Some(false),
            Some(_) => None,
            None => Some(self.attack),
        }
    }
}

/// Scorched earth against one enemy: whether the order is given, the player's regions fought
/// over against it with what would burn if each fell this week, and what has burned.
#[derive(Clone, Debug, PartialEq)]
pub struct Scorch {
    pub ordered: bool,
    pub regions: Vec<ScorchRegion>,
    pub burned: Vec<Burned>,
    /// The rule, per mille: what a region burns after one week of fighting, and the cap it
    /// reaches after `full_weeks`.
    pub first_week: i32,
    pub cap: i32,
    pub full_weeks: u16,
}

/// A region of the player's side fought over against the enemy.
#[derive(Clone, Debug, PartialEq)]
pub struct ScorchRegion {
    pub state: u16,
    /// Plant levels, and their share of the country's output (value added at this week's
    /// prices), 0–1.
    pub levels: i64,
    pub output: f64,
    /// Weeks fought over, and the share of its levels that would burn if it fell this week, per
    /// mille (`ScorchRules::share` of one week more).
    pub weeks: u16,
    pub would_burn: i32,
}

/// What a scorched region lost.
#[derive(Clone, Debug, PartialEq)]
pub struct Burned {
    pub state: u16,
    /// The country that burned it and the one it fell to (tags).
    pub by: String,
    pub to: String,
    pub levels: i64,
    pub share: i32,
    pub day: i64,
}

impl Front {
    pub fn men(&self, side: usize) -> f64 {
        self.segments.iter().map(|s| s.men[side]).sum()
    }
    pub fn power(&self, side: usize) -> f64 {
        self.segments.iter().map(|s| s.power[side]).sum()
    }
    pub fn week_losses(&self, side: usize) -> u64 {
        self.segments.iter().map(|s| s.losses[side]).sum()
    }
    /// Net kilometres the player's side gained this week over the front.
    pub fn advance_km(&self) -> f64 {
        self.segments.iter().map(|s| s.advance_km).sum()
    }

    /// The front's advance this week as a front moves: the mean over its segments, and the
    /// segment that moved the most (with its sign).
    pub fn advance_mean(&self) -> f64 {
        if self.segments.is_empty() {
            0.0
        } else {
            self.advance_km() / self.segments.len() as f64
        }
    }

    pub fn advance_most(&self) -> f64 {
        self.segments
            .iter()
            .map(|s| s.advance_km)
            .max_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(0.0)
    }
}

/// How near the player's government is to falling by occupation (`support::support_week`): the
/// metropolitan people under the enemy, per mille, against the share that brings it down, lower
/// with the capital taken; and what keeps it standing (a colony still held, an ally fighting).
#[derive(Clone, Debug, PartialEq)]
pub struct Overrun {
    pub share: i64,
    pub capital_taken: bool,
    /// The share that brings it down now (`overrun`, or `capital_overrun` with the capital taken),
    /// and the other one.
    pub threshold: i32,
    pub capital_threshold: i32,
    pub plain_threshold: i32,
    pub colony_held: bool,
    pub ally_fights: bool,
}

/// One side's support for the war (G4), per mille, as the tick wrote it.
#[derive(Clone, Debug, PartialEq)]
pub struct SupportLine {
    pub country: String,
    pub value: i32,
    /// What moved it this week: (term key, per mille), in the order the screen shows them.
    pub terms: Vec<(&'static str, i32)>,
    /// Where the terms pull it.
    pub target: i32,
    /// (interest group key, support per mille, clout per mille), the weightiest first.
    pub groups: Vec<(String, i32, u16)>,
    pub weeks: u32,
    /// Weeks before the government falls, below the collapse.
    pub countdown: Option<u16>,
    pub fallen: Option<Fallen>,
    /// The franchise and the censorship of the laws in force, per mille, and the share of the
    /// gap to the target the support closes in a week (`support::speed`: a free vote hastens
    /// it, censorship slows it).
    pub franchise: i32,
    pub censorship: i32,
    pub speed: i64,
    /// The front's course behind the "result" term: km a week forward (negative: back),
    /// smoothed (`Support::momentum`).
    pub momentum_km: f64,
    /// Weeks since this country last proposed peace, and the weeks between two proposals
    /// (`Support::asked`, `SupportRules::ask_weeks`).
    pub asked: u16,
    pub ask_weeks: u16,
    /// The day it may next propose (`support::may_propose_on`); `None` when it need not wait.
    pub again: Option<laplace_schelling::calendar::Date>,
    /// 2a (`peace_ask_wait`): the switch on and no proposal yet in this war; the count started
    /// at zero with the war, as the weeks did, so `asked` is the weeks of war, not the weeks since
    /// a proposal. Off, always false.
    pub first_wait: bool,
    /// Its side is the declared one, which proposes peace by itself (`support::support_week`);
    /// the side that declared gives up instead.
    pub proposes: bool,
    /// The measures behind the terms, as the support read them last week (`WarRecord::inputs_of`):
    /// the killed of this war per thousand people, and per mille the basic needs lost and the
    /// people under the enemy.
    pub killed_per_thousand: Option<f64>,
    pub deprivation: i32,
    pub occupied: i32,
    /// How its government would fall now (the form a war revolution brings in, or only the
    /// cabinet), from `revolution` and the form in force; `None` without the data.
    pub next_fall: Option<Fallen>,
    /// The movement against the war in this country (switch `anti_war`); `None` with it off.
    pub anti_war: Option<AntiWarLine>,
}

/// The movement against the war in one country (`war::antiwar`), per mille.
#[derive(Clone, Debug, PartialEq)]
pub struct AntiWarLine {
    /// Of its recruits; their war weariness.
    pub movement: u16,
    pub weariness: u16,
    /// Mobilized, of the people; the war industry's jobs on strike; the land fire lost to
    /// mutiny; what was left of it when the war began.
    pub mobilized: u16,
    pub strike: u16,
    pub mutiny: u16,
    pub memory: u16,
    /// Mobilized at `collapse_mobilized` or more: the government's fall counts down below the
    /// peace threshold, not only below the collapse.
    pub falls_below_peace: bool,
    /// What the censorship and the repression in force take off its weekly growth, per mille
    /// (AW6, `antiwar::brake`).
    pub brake: u16,
}

/// How a government fell in the war.
#[derive(Clone, Debug, PartialEq)]
pub enum Fallen {
    /// A new form of government (law keys): the security reputation is halved.
    Regime { from: String, to: String },
    /// A republic's cabinet.
    Cabinet,
}

/// An occupied region between the war's sides.
#[derive(Clone, Debug, PartialEq)]
pub struct Occupied {
    pub state: u16,
    pub by: String,
    /// The player's side holds it.
    pub ours: bool,
    pub weeks: u32,
    /// Per mille.
    pub resistance: i32,
    /// Per mille of the garrison needed that is kept.
    pub garrison: i32,
    /// What the occupier took this week, real dollars.
    pub taken: f64,
    /// Per mille of the region's output the occupier takes: the extraction of its weeks
    /// (`occupation::extraction`, rising to the cap) cut by the garrison kept; and the cap.
    pub extraction: i32,
    pub extraction_cap: i32,
}

/// The garrison of one occupier over the regions it holds in this war (item 16): the men they
/// need, the men kept there last week, how many of those its garrison formations give (the
/// rest comes out of its field army, at most half of it), and its open garrison order.
#[derive(Clone, Debug, PartialEq)]
pub struct Garrison {
    pub by: String,
    /// The player's side holds the regions.
    pub ours: bool,
    pub need: u64,
    pub kept: u64,
    pub posts: u64,
    /// Garrison elements ordered and not yet delivered (a thousand men each); zero without an
    /// open order.
    pub ordered: f64,
}

/// The reconstruction of one building on one side's wrecked land (`WarRecord::rebuild_of`): the
/// levels the war destroyed and how many have come back.
#[derive(Clone, Debug, PartialEq)]
pub struct RebuildRow {
    pub building: String,
    pub destroyed: u32,
    pub back: u32,
}

/// A region the war wrecked.
#[derive(Clone, Debug, PartialEq)]
pub struct Wreck {
    pub state: u16,
    /// The player's side's land.
    pub ours: bool,
    /// Per mille of the building levels destroyed.
    pub share: i32,
    pub owed: f64,
    pub civilians: u64,
}

/// N8: a region's productivity lost to a nuclear strike's fallout, a stock that decays.
#[derive(Clone, Debug, PartialEq)]
pub struct Fallout {
    pub state: u16,
    /// The player's side's land.
    pub ours: bool,
    /// Per mille of the productivity lost.
    pub per_mille: u32,
    /// Years for the loss to halve, at the rule's yearly decay.
    pub half_years: u32,
    /// The January in which the loss falls under 1 % (10 per mille), as the simulation decays it.
    pub under_1pc: i32,
    /// N11 (`fallout_deaths`): the people of the state committed to a death by cancer that has
    /// not come yet; `None` with the rule off.
    pub committed: Option<u64>,
}

/// N11: the late deaths of the fallout, each side's (its countries'), apart from the strikes'
/// dead: the committed stock on its land and the late dead so far.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LateLine {
    pub committed: [u64; 2],
    pub dead: [u64; 2],
}

/// One war of the player's.
#[derive(Clone, Debug, PartialEq)]
pub struct WarLine {
    pub id: u32,
    /// The player's side and the other, leaders first.
    pub ours: Vec<String>,
    pub theirs: Vec<String>,
    /// The side that declared is the player's.
    pub declared: bool,
    pub since: (i32, u8, u8),
    pub weeks: i64,
    pub demand: Proposal,
    pub fronts: Vec<Front>,
    /// States of the player's side held by the enemy, and of the enemy's held by the player's
    /// side (map state ids).
    pub lost: Vec<u16>,
    pub taken: Vec<u16>,
    /// The support of the player's country and of the enemy's leader; `None` before the tick
    /// wrote it (or without the war's conduct data).
    pub support: [Option<SupportLine>; 2],
    pub occupied: Vec<Occupied>,
    /// Each occupier's garrison, the player's side first.
    pub garrisons: Vec<Garrison>,
    pub wrecks: Vec<Wreck>,
    /// The reconstruction of the wrecked land, the player's side first, by building, the most
    /// destroyed first.
    pub rebuild: [Vec<RebuildRow>; 2],
    /// N8: the fallout on either side's land, the worst first.
    pub fallout: Vec<Fallout>,
    /// N11: the late deaths, the player's side first; `None` with `fallout_deaths` off or none
    /// committed nor dead.
    pub late: Option<LateLine>,
    /// The nuclear balance with the other side's leader, as the player reads it; `None` when
    /// neither holds a warhead.
    pub nuclear: Option<crate::nuclear_view::Panel>,
    /// The expedition, when this is a colonial war of the player's metropole (G6).
    pub expedition: Option<Expedition>,
    /// The resettlement the player may order in this colonial war (GC7, switch
    /// `resettlement`); `None` with it off or when this is not the player's colonial war.
    pub resettle: Option<Resettle>,
}

/// GC7: the resettlement of a colonial war's unit (`war::resettle`), for the Agendas' decision:
/// the rule, the states the player may still order with their human costs foreseen, and the
/// orders under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Resettle {
    /// The colony in revolt (tag).
    pub colony: String,
    /// The rule: share of the rural people moved, weeks to move them, the recruits cut among
    /// them, the deaths a year among them and the resentment at the whole unit moved, per mille.
    pub share: u32,
    pub weeks: u32,
    pub recruit_cut: u32,
    pub deaths_per_mille: u32,
    pub resentment: u32,
    /// The unit's people, and of them the share moved and alive now, per mille
    /// (`resettle::moved_share`).
    pub unit_people: i64,
    pub moved_share: u32,
    pub candidates: Vec<ResettleCandidate>,
    pub orders: Vec<ResettleOrder>,
}

/// A state of the unit the player owns and holds, not yet ordered: what its resettlement would
/// cost, at the rule and this week's numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct ResettleCandidate {
    pub region: u32,
    pub state: u16,
    /// The people to move: its rural people times the rule's share.
    pub people: u64,
    /// Of them, those who would die in a year at the rule's rate, once all are moved.
    pub deaths_year: u64,
    /// The money from the treasury over the whole move, real dollars.
    pub cost: f64,
    /// The rise of the movement's mobilization in the rest of the unit, per mille.
    pub rise: f64,
}

/// A resettlement under way or done.
#[derive(Clone, Debug, PartialEq)]
pub struct ResettleOrder {
    pub region: u32,
    pub state: u16,
    /// The people to move (the foreseen number until the weekly step fixes it), those moved,
    /// those dead among them, and the money spent.
    pub target: u64,
    pub moved: u64,
    pub dead: u64,
    pub spent: f64,
    /// The weekly step has not yet started it.
    pub waiting: bool,
    /// Weeks left at the rule's pace.
    pub weeks_left: u32,
}

/// The player's expedition to a colony in revolt: what it landed, toward what, and what it ties.
#[derive(Clone, Debug, PartialEq)]
pub struct Expedition {
    pub colony: String,
    pub landed: u64,
    /// This week's goal and the cap (`expedition_cap` of the land men).
    pub goal: u64,
    pub cap: u64,
    /// The player's order; `None`: the AI's rule (the cover of O3).
    pub wanted: Option<u64>,
    /// The garrison and the landed men in the unit, and that share of the land army (‰).
    pub tied: u64,
    pub share: u16,
    /// The enemy's irregulars under arms.
    pub armed: u64,
    /// No cap: the colony is reached by land.
    pub by_land: bool,
    /// The sea route is cut (slice C2): the metropole's port state, the kept port state and the
    /// key of the zone the enemy holds; no man lands while it is.
    pub cut: Option<(u16, u16, String)>,
    /// FN20 (switch `colonial_cost`): the metropole's account of the war, in money a year; `None`
    /// without the rule or in a civil war.
    pub account: Option<ColonyAccount>,
}

/// FN20 and FN20b: what the colony is worth to the metropole a year against what the war costs
/// it (`war::colonial::cost_account`): an AI metropole gives up when the cost passes the value.
#[derive(Clone, Debug, PartialEq)]
pub struct ColonyAccount {
    pub value: f64,
    pub cost: f64,
    /// FN20b (switch `colonial_value`): the value term by term: tribute, trade, capital,
    /// settlers.
    pub terms: Option<[f64; 4]>,
}

/// FN14: an enemy navy against the player this week: whose, where (`sea-zone-<key>`), how many
/// ships, and whether it stands at the player's gateway (a blockade) or elsewhere (submarines
/// raiding the trade that passes the zone, MF5).
#[derive(Clone, Debug, PartialEq)]
pub struct Raider {
    pub country: String,
    pub zone: String,
    pub ships: u64,
    pub at_gate: bool,
}

/// The player's navy this week (slice C2): where it is, why, and what it blockades. The mission
/// is fixed ("control"); the player's command (S1) comes with the next slice.
#[derive(Clone, Debug, PartialEq)]
pub struct FleetLine {
    /// The zone's key (`sea-zone-<key>`).
    pub zone: String,
    pub ships: u64,
    /// The enemy whose gateway it holds (stronger on the surface); `None`: at home (weaker).
    pub against: Option<String>,
    /// The enemy it measured itself against when it stays home.
    pub stronger: Option<String>,
    /// It holds the zone at the end of the week.
    pub holds: bool,
    /// The countries it blockades, and the trade pairs cut.
    pub blockades: Vec<String>,
    pub cut: usize,
    /// The pairs it cuts, with what they traded in a year before (both ways), the largest first.
    pub pairs: Vec<(String, String, f64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WarView {
    pub me: String,
    pub wars: Vec<WarLine>,
    /// Land casualties of the player's country since its first war.
    pub losses: u64,
    /// The support's thresholds, per mille: peace and collapse.
    pub thresholds: Option<(i32, i32)>,
    /// Weeks from the collapse to the government's fall.
    pub revolution_weeks: u16,
    /// The pace of the fronts (`front` of the military rules): men per km of a full line, and
    /// the weeks a still segment takes to dig in fully.
    pub full_line_men_km: f64,
    pub dig_weeks: u16,
    /// What the fighting looked like when read: a change reads it again.
    pub signature: Signature,
    /// The player's trade cut at sea by an enemy's blockade: (partner, what they traded in a
    /// year, both ways), the largest first.
    pub cut_ours: Vec<(String, f64)>,
    /// FN14 (switch `ai_fleet`): the enemy navies against the player this week; `None` with the
    /// switch off.
    pub against_us: Option<Vec<Raider>>,
    /// The player's nearness to falling by occupation, at war.
    pub overrun: Option<Overrun>,
    /// The player's navy, while at war and with ships.
    pub fleet: Option<FleetLine>,
    /// FN1b: the army's transport orders in the player's states; `None` with the switch off or
    /// nothing ordered.
    pub army_transport: Option<ArmyTransportLine>,
    /// IU1 (switch `supply_path`): the share of the transport the army may take.
    pub requisition: Option<Requisition>,
    /// The player's wars that ended while the game ran, as the window last read them, the
    /// latest last; the screen says they ended in place of an empty war.
    pub ended: Vec<EndedWar>,
    /// MU1 (switch `depot_ammunition`): the front's ammunition in the coming week, as the forces
    /// tab reads it; filled by the caller.
    pub ammunition: Option<crate::forces_view::AmmunitionLine>,
}

/// A war of the player's that ended: what the window last read of it and the peace signed at
/// the table that ended it.
#[derive(Clone, Debug, PartialEq)]
pub struct EndedWar {
    pub id: u32,
    pub theirs: Vec<String>,
    pub declared: bool,
    pub since: (i32, u8, u8),
    pub weeks: i64,
    /// The peace signed at the table between the two leaders: its date and its terms;
    /// `None` when none is found (the war ended otherwise).
    pub peace: Option<EndedPeace>,
    /// When the window saw it gone, for a war without a signed peace.
    pub gone: (i32, u8, u8),
    /// States of ours the enemy held, and of the enemy's we held, at the last reading.
    pub lost: usize,
    pub taken: usize,
}

/// The peace that ended a war: its date and what was signed, with who gives each clause to whom.
#[derive(Clone, Debug, PartialEq)]
pub struct EndedPeace {
    pub date: (i32, u8, u8),
    pub terms: Proposal,
}

/// How many ended wars the window keeps.
const ENDED_KEPT: usize = 3;

/// The wars of `last` gone from `now`, added to those `last` kept: the peace each ended by, from
/// the table's closed proposals.
pub fn ended_since(
    world: &GameWorld,
    last: &WarView,
    now: &WarView,
    date: (i32, u8, u8),
) -> Vec<EndedWar> {
    let mut out = last.ended.clone();
    for w in last
        .wars
        .iter()
        .filter(|w| !now.wars.iter().any(|x| x.id == w.id))
    {
        let leaders = (w.ours.first(), w.theirs.first());
        let since =
            laplace_schelling::calendar::Date::new(w.since.0, w.since.1, w.since.2).to_days();
        let peace = world
            .treaties
            .table
            .closed
            .iter()
            .filter(|c| {
                matches!(c.outcome, bf_sim::treaty_table::Outcome::Signed(_))
                    && c.date.to_days() >= since
                    && match leaders {
                        (Some(a), Some(b)) => {
                            (c.from == *a && c.to == *b) || (c.from == *b && c.to == *a)
                        }
                        _ => false,
                    }
            })
            .max_by_key(|c| c.date.to_days())
            .map(|c| EndedPeace {
                date: (c.date.year, c.date.month, c.date.day),
                terms: c.proposal.clone(),
            });
        out.push(EndedWar {
            id: w.id,
            theirs: w.theirs.clone(),
            declared: w.declared,
            since: w.since,
            weeks: w.weeks,
            peace,
            gone: date,
            lost: w.lost.len(),
            taken: w.taken.len(),
        });
    }
    let drop = out.len().saturating_sub(ENDED_KEPT);
    out.drain(..drop);
    out
}

pub type Signature = (usize, usize, usize, usize, i64, usize, usize);

pub fn signature(world: &GameWorld, days: i64) -> Signature {
    let f = &world.war.fighting;
    (
        world.war.conflicts.wars.len(),
        f.last_week.len(),
        f.control.len(),
        f.postures.len(),
        days / 7,
        world.war.scorch.orders.len(),
        world.war.resettled.len(),
    )
}

fn f(x: Fixed) -> f64 {
    x.to_f64_lossy()
}

fn support_line(
    world: &GameWorld,
    politics: Option<&bf_sim::politics::Politics>,
    conduct: Option<&bf_sim::war::support::Conduct>,
    country: u16,
    tag: String,
    today: laplace_schelling::calendar::Date,
) -> Option<SupportLine> {
    let rules = conduct.map(|c| &c.rules.support);
    let s = world.war.fighting.support_of(country)?;
    let (franchise, censorship) = politics.map_or((0, 0), |p| {
        let e = bf_sim::polity::effects_in_force(
            p,
            &world.politics,
            usize::from(country),
            bf_sim::politics::Scope::Metropole,
        );
        let at = |k: &str| {
            bf_sim::politics::effect_index(k)
                .and_then(|i| e.get(i))
                .copied()
                .unwrap_or(0)
        };
        (at("franchise"), at("censorship"))
    });
    let speed = rules.map_or(0, |r| bf_sim::war::support::speed(r, franchise, censorship));
    let t = &s.terms;
    let clout = world.politics.clout.get(usize::from(country));
    let mut groups: Vec<(String, i32, u16)> = s
        .groups
        .iter()
        .enumerate()
        .filter_map(|(g, v)| {
            let key = politics?.interest_groups.get(g)?.key.clone();
            let c = clout.and_then(|c| c.get(g)).copied().unwrap_or(0);
            Some((key, *v, c))
        })
        .collect();
    groups.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    let law = |i: u16| {
        politics
            .and_then(|p| p.laws.get(usize::from(i)))
            .map_or_else(|| i.to_string(), |l| l.key.clone())
    };
    // The fall the war revolution would bring now: the same reading as `Conduct::fall_of`.
    let next_fall = conduct.and_then(|c| {
        let g = c.government?;
        let form = world.politics.law_in_force(usize::from(country), g);
        Some(
            match form.and_then(|f| c.revolution.iter().find(|(from, _)| *from == f)) {
                Some(&(from, to)) if from != to => Fallen::Regime {
                    from: law(from),
                    to: law(to),
                },
                _ => Fallen::Cabinet,
            },
        )
    });
    Some(SupportLine {
        country: tag,
        value: s.value,
        terms: vec![
            ("start", t.start),
            ("casualties", t.casualties),
            ("duration", t.duration),
            ("deprivation", t.deprivation),
            ("territory", t.territory),
            ("result", t.result),
        ],
        target: t.target,
        groups,
        weeks: s.weeks,
        countdown: s.countdown,
        fallen: s.fallen.map(|f| match f {
            bf_sim::war::support::Fall::Regime { from, to } => Fallen::Regime {
                from: law(from),
                to: law(to),
            },
            bf_sim::war::support::Fall::Cabinet => Fallen::Cabinet,
        }),
        franchise,
        censorship,
        speed,
        momentum_km: s.momentum.to_f64_lossy(),
        killed_per_thousand: world
            .war
            .record
            .inputs_of(country)
            .map(|i| i.killed_per_million as f64 / 1000.0),
        deprivation: world
            .war
            .record
            .inputs_of(country)
            .map_or(0, |i| i.deprivation),
        occupied: world
            .war
            .record
            .inputs_of(country)
            .map_or(0, |i| i.occupied),
        asked: s.asked,
        ask_weeks: rules.map_or(0, |r| r.ask_weeks),
        again: rules
            .and_then(|r| bf_sim::war::support::may_propose_on(today, s.asked, r.ask_weeks)),
        first_wait: rules.is_some_and(|r| r.first_ask_wait)
            && s.fallen.is_none()
            && u32::from(s.asked) == s.weeks,
        proposes: false,
        next_fall,
        anti_war: None,
    })
}

/// GC7: the resettlement of the colonial war `k` of the player's (`me`), with the same sums as
/// `resettle::week` and the recruitment (`colonial::week`), at this week's numbers.
fn resettle(
    world: &GameWorld,
    r: &bf_sim::war::resettle::ResettleRules,
    k: &bf_sim::war::colonial::Colonial,
    me: u16,
    colony: &str,
) -> Resettle {
    let regions = &world.econ.regions;
    let state_of = |ri: u32| regions.get(ri as usize).map_or(0, |x| x.state);
    let unit_people: i64 = k
        .regions
        .iter()
        .filter_map(|&ri| regions.get(ri as usize))
        .map(|x| x.population().max(0))
        .sum();
    // The money for each person moved: the owner's GDP per head times `cost_years`.
    let owner_people: i64 = regions
        .iter()
        .filter(|g| g.market == me)
        .map(|g| g.population())
        .sum();
    let per_head = world
        .econ
        .markets
        .get(usize::from(me))
        .filter(|_| owner_people > 0)
        .map_or(0.0, |m| {
            f(m.gdp_last_year) / owner_people as f64 * f64::from(r.cost_years) / 1000.0
        });
    let foreseen = |ri: u32| bf_sim::war::resettle::rural(world, ri) * u64::from(r.share) / 1000;
    let ordered = |ri: u32| world.war.resettled.iter().any(|x| x.region == ri);
    let fighting = &world.war.fighting;
    let mut candidates: Vec<ResettleCandidate> = k
        .regions
        .iter()
        .copied()
        .filter(|&ri| {
            regions
                .get(ri as usize)
                .is_some_and(|x| x.market == me && fighting.controller(ri, x.market) == me)
                && !ordered(ri)
        })
        .map(|ri| {
            let people = foreseen(ri);
            ResettleCandidate {
                region: ri,
                state: state_of(ri),
                people,
                deaths_year: people * u64::from(r.deaths_per_mille) / 1000,
                cost: per_head * people as f64,
                rise: if unit_people > 0 {
                    (f64::from(r.resentment) * people as f64 / unit_people as f64).min(1000.0)
                } else {
                    0.0
                },
            }
        })
        .filter(|c| c.people > 0)
        .collect();
    candidates.sort_by(|a, b| b.people.cmp(&a.people).then(a.state.cmp(&b.state)));
    let weeks = u64::from(r.weeks.max(1));
    let orders = world
        .war
        .resettled
        .iter()
        .filter(|x| x.war == k.war)
        .map(|x| {
            let waiting = x.target == 0 && x.moved == 0;
            let target = if waiting {
                foreseen(x.region)
            } else {
                x.target
            };
            let step = target.div_ceil(weeks).max(1);
            ResettleOrder {
                region: x.region,
                state: state_of(x.region),
                target,
                moved: x.moved,
                dead: x.dead,
                spent: f(x.spent),
                waiting,
                weeks_left: target.saturating_sub(x.moved).div_ceil(step) as u32,
            }
        })
        .collect();
    Resettle {
        colony: colony.to_owned(),
        share: r.share,
        weeks: r.weeks,
        recruit_cut: r.recruit_cut,
        deaths_per_mille: r.deaths_per_mille,
        resentment: r.resentment,
        unit_people,
        moved_share: bf_sim::war::resettle::moved_share(world, k.war, &k.regions),
        candidates,
        orders,
    }
}

/// The player's wars; `None` without a player or without the war rule.
#[allow(clippy::too_many_arguments)]
pub fn read(
    world: &GameWorld,
    tag: &str,
    setup: &FightSetup,
    politics: Option<&bf_sim::politics::Politics>,
    front: Option<&bf_sim::war::FrontRule>,
    mil: Option<&bf_sim::war::Military>,
    cat: Option<&bf_sim::econ::Catalogue>,
    days: i64,
    depot_ammunition: bool,
) -> Option<WarView> {
    let scorch_rules = setup
        .conduct
        .as_ref()
        .and_then(|c| c.rules.occupation.scorched.as_ref());
    let scorch = &world.war.scorch;
    let resettle_rules = setup
        .colonial
        .as_ref()
        .and_then(|c| c.rules.resettle.as_ref());
    // The value added of a region's plants at its market's prices this week.
    let output = |r: usize| -> f64 {
        let (Some(cat), Some(x)) = (cat, world.econ.regions.get(r)) else {
            return 0.0;
        };
        let Some(m) = world.econ.markets.get(usize::from(x.market)) else {
            return 0.0;
        };
        x.plants
            .iter()
            .filter_map(|p| {
                let b = cat.buildings.get(usize::from(p.kind))?;
                let method = b.methods.get(usize::from(p.method))?;
                let va = method.value_added(|g| m.price.get(g).copied().unwrap_or(Fixed::ZERO));
                Some(f(va
                    * Fixed::from_int(p.levels)
                    * p.staffing
                    * p.utilization))
            })
            .sum()
    };
    let dig_weeks = front.map_or(0, |r| r.dig_weeks);
    let me = world.countries.iter().position(|(_, c)| c.tag == tag)? as u16;
    let tag_of = |i: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(i))
            .map_or_else(String::new, |(_, c)| c.tag.clone())
    };
    let fighting = &world.war.fighting;
    let regions = &world.econ.regions;
    // A sea zone's key, from the war at sea's graph; its number without it.
    let zone_key = |z: u16| {
        setup
            .sea
            .as_ref()
            .and_then(|s| s.graph.file.zones.get(usize::from(z).wrapping_sub(1)))
            .map_or_else(|| z.to_string(), |x| x.key.clone())
    };
    let lost_of = |c: u16| {
        fighting
            .losses
            .iter()
            .find(|(k, _)| *k == c)
            .map_or(0, |(_, l)| *l)
    };
    let advance = |from: u32, into: u32| {
        fighting
            .advance
            .iter()
            .find(|(a, b, _)| *a == from && *b == into)
            .map_or(0.0, |(_, _, k)| f(*k))
    };
    let depth = |r: u32| {
        regions
            .get(r as usize)
            .and_then(|x| setup.depth_km.get(&x.state))
            .map_or(0.0, |d| f(*d))
    };
    let share = |from: u32, into: u32| {
        let d = depth(into);
        if d > 0.0 {
            (advance(from, into) / d).clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    let wars: Vec<WarLine> = world
        .war
        .conflicts
        .wars
        .iter()
        .filter_map(|w| {
            let (ours, theirs, declared) = if w.side_a.contains(&me) {
                (&w.side_a, &w.side_b, true)
            } else if w.side_b.contains(&me) {
                (&w.side_b, &w.side_a, false)
            } else {
                return None;
            };
            // One front per enemy country the player's country touches this week; the enemies
            // it does not touch get a front without segments (posture still set).
            let fronts = theirs
                .iter()
                .map(|&enemy| {
                    let segments = fighting
                        .last_week
                        .iter()
                        .filter_map(|g| {
                            let (us, them, from_ours) = if g.a == me && g.b == enemy {
                                (0usize, 1usize, true)
                            } else if g.b == me && g.a == enemy {
                                (1, 0, false)
                            } else {
                                return None;
                            };
                            let o = &g.outcome;
                            let (r_ours, r_theirs) = if from_ours {
                                (g.from, g.into)
                            } else {
                                (g.into, g.from)
                            };
                            let terms = |side: usize| o.terms[side].named().map(|(k, v)| (k, f(v)));
                            let state = |r: u32| regions.get(r as usize).map_or(0, |x| x.state);
                            Some(Segment {
                                ours: state(r_ours),
                                theirs: state(r_theirs),
                                engaged: o.engaged,
                                men: [
                                    f(o.terms[us].number) * 1000.0,
                                    f(o.terms[them].number) * 1000.0,
                                ],
                                power: [f(o.power[us]), f(o.power[them])],
                                terms: [terms(us), terms(them)],
                                losses: [o.losses[us], o.losses[them]],
                                advance_km: if us == 0 {
                                    f(o.advance_km)
                                } else {
                                    -f(o.advance_km)
                                },
                                into_theirs: share(r_ours, r_theirs),
                                into_ours: share(r_theirs, r_ours),
                                width_km: {
                                    let (x, y) = (state(g.from), state(g.into));
                                    setup
                                        .width_km
                                        .get(&(x.min(y), x.max(y)))
                                        .map_or(0.0, |w| f(*w))
                                },
                                still_weeks: fighting.still_weeks(g.from, g.into),
                                dug: if dig_weeks > 0 {
                                    (f64::from(fighting.still_weeks(g.from, g.into))
                                        / f64::from(dig_weeks))
                                    .min(1.0)
                                } else {
                                    0.0
                                },
                                route: [g.route[us].as_ref(), g.route[them].as_ref()]
                                    .map(|r| r.map(|r| RouteLine::of(r, depot_ammunition))),
                                pace: g.mobility.map(|m| {
                                    let at = |side: usize| {
                                        (m[side], f64::from(g.mobile_share[side]) / 1000.0)
                                    };
                                    [at(us), at(them)]
                                }),
                            })
                        })
                        .collect();
                    // Scorched earth: the regions the player holds on this front, what would
                    // burn there, and what the order burned against this enemy's side.
                    let scorch = scorch_rules.map(|r| {
                        let mut held: Vec<u32> = Vec::new();
                        for g in &fighting.last_week {
                            let at = if g.a == me && g.b == enemy {
                                g.from
                            } else if g.b == me && g.a == enemy {
                                g.into
                            } else {
                                continue;
                            };
                            if !held.contains(&at) {
                                held.push(at);
                            }
                        }
                        let total: f64 = regions
                            .iter()
                            .enumerate()
                            .filter(|(_, x)| x.market == me)
                            .map(|(i, _)| output(i))
                            .sum();
                        let mut list: Vec<ScorchRegion> = held
                            .into_iter()
                            .filter_map(|at| {
                                let x = regions.get(at as usize)?;
                                let weeks = scorch.weeks(at);
                                Some(ScorchRegion {
                                    state: x.state,
                                    levels: x.plants.iter().map(|p| p.levels).sum(),
                                    output: if total > 0.0 {
                                        output(at as usize) / total
                                    } else {
                                        0.0
                                    },
                                    weeks,
                                    would_burn: r.share(weeks.saturating_add(1)),
                                })
                            })
                            .collect();
                        list.sort_by(|a, b| b.output.total_cmp(&a.output));
                        Scorch {
                            first_week: r.share(1),
                            cap: r.cap,
                            full_weeks: r.full_weeks,
                            ordered: scorch.ordered(me, enemy),
                            regions: list,
                            burned: scorch
                                .burned
                                .iter()
                                .filter(|b| b.by == me && theirs.contains(&b.to))
                                .filter_map(|b| {
                                    Some(Burned {
                                        state: regions.get(b.region as usize)?.state,
                                        by: tag_of(b.by),
                                        to: tag_of(b.to),
                                        levels: b.levels,
                                        share: b.share,
                                        day: b.day,
                                    })
                                })
                                .collect(),
                        }
                    });
                    let drawn = world.war.fronts.of(me).and_then(|cf| {
                        let on: Vec<bool> = cf
                            .fronts
                            .iter()
                            .filter(|f| f.enemy == enemy)
                            .map(|f| f.attack)
                            .collect();
                        (!on.is_empty()).then(|| (on.iter().filter(|a| **a).count(), on.len()))
                    });
                    Front {
                        enemy: tag_of(enemy),
                        attack: fighting.posture(me, enemy).unwrap_or(false),
                        segments,
                        enemy_losses: lost_of(enemy),
                        scorch,
                        drawn,
                    }
                })
                .collect();
            // Occupied states between the two sides.
            let mut lost = Vec::new();
            let mut taken = Vec::new();
            for &(r, by) in &fighting.control {
                let Some(region) = regions.get(r as usize) else {
                    continue;
                };
                if ours.contains(&region.market) && theirs.contains(&by) {
                    lost.push(region.state);
                } else if theirs.contains(&region.market) && ours.contains(&by) {
                    taken.push(region.state);
                }
            }
            let state = |r: u32| regions.get(r as usize).map(|x| (x.state, x.market));
            let occupation = setup.conduct.as_ref().map(|c| &c.rules.occupation);
            let occupied = fighting
                .occupied
                .iter()
                .filter_map(|o| {
                    let (st, owner) = state(o.region)?;
                    let mine = ours.contains(&o.by) && theirs.contains(&owner);
                    let theirs_ = theirs.contains(&o.by) && ours.contains(&owner);
                    (mine || theirs_).then(|| Occupied {
                        state: st,
                        by: tag_of(o.by),
                        ours: mine,
                        weeks: o.weeks,
                        resistance: o.resistance,
                        garrison: o.garrison,
                        taken: f(o.taken),
                        extraction: occupation.map_or(0, |r| {
                            (i64::from(bf_sim::war::occupation::extraction(r, o.weeks))
                                * i64::from(o.garrison)
                                / 1000) as i32
                        }),
                        extraction_cap: occupation.map_or(0, |r| r.extraction_cap),
                    })
                })
                .collect();
            // Each occupier's garrison: the need over its regions here, the share kept, its
            // garrison formations and its open order of them.
            let mut garrisons: Vec<Garrison> = Vec::new();
            if let Some(r) = occupation {
                let unit_key = r.garrison_unit.as_deref();
                let unit = unit_key.and_then(|k| mil.and_then(|m| m.unit(k)));
                let mut by: Vec<u16> = Vec::new();
                for o in &fighting.occupied {
                    let Some((_, owner)) = state(o.region) else {
                        continue;
                    };
                    let side = (ours.contains(&o.by) && theirs.contains(&owner))
                        || (theirs.contains(&o.by) && ours.contains(&owner));
                    if side && !by.contains(&o.by) {
                        by.push(o.by);
                    }
                }
                for c in by {
                    let (mut need, mut kept) = (0u64, 0u64);
                    for o in fighting.occupied.iter().filter(|o| o.by == c) {
                        let people = regions.get(o.region as usize).map_or(0, |x| x.population());
                        let n = bf_sim::war::occupation::garrison_need(r, people, o.resistance);
                        need += n;
                        kept += n * o.garrison.clamp(0, 1000) as u64 / 1000;
                    }
                    let country = world.war.countries.get(usize::from(c));
                    let posts = match (mil, country) {
                        (Some(m), Some(cw)) => bf_sim::war::fight::posts(m, cw, unit).0,
                        _ => 0,
                    };
                    let ordered = match (unit_key, country) {
                        (Some(k), Some(cw)) => cw
                            .queue
                            .iter()
                            .filter(|q| q.unit == k)
                            .map(|q| f(q.ordered - q.delivered))
                            .sum(),
                        _ => 0.0,
                    };
                    garrisons.push(Garrison {
                        by: tag_of(c),
                        ours: ours.contains(&c),
                        need,
                        kept,
                        posts,
                        ordered,
                    });
                }
                garrisons.sort_by_key(|g| !g.ours);
            }
            let wrecks = fighting
                .wrecks
                .iter()
                .filter_map(|k| {
                    let (st, owner) = state(k.region)?;
                    let side = if ours.contains(&owner) {
                        true
                    } else if theirs.contains(&owner) {
                        false
                    } else {
                        return None;
                    };
                    Some(Wreck {
                        state: st,
                        ours: side,
                        share: k.share,
                        owed: f(k.owed),
                        civilians: k.civilians,
                    })
                })
                .collect();
            // The reconstruction of the wrecked land, by side and building.
            let mut rebuild: [std::collections::BTreeMap<u16, (u32, u32)>; 2] = Default::default();
            for reg in &world.war.record.rebuild {
                let Some((_, owner)) = state(reg.region) else {
                    continue;
                };
                let side = if ours.contains(&owner) {
                    0
                } else if theirs.contains(&owner) {
                    1
                } else {
                    continue;
                };
                for x in &reg.lost {
                    let e = rebuild[side].entry(x.kind).or_default();
                    e.0 += x.destroyed;
                    e.1 += bf_sim::war::record::back(world, reg.region, x);
                }
            }
            let rebuild = rebuild.map(|m| {
                let mut rows: Vec<RebuildRow> = m
                    .into_iter()
                    .map(|(k, (destroyed, back))| RebuildRow {
                        building: cat
                            .and_then(|c| c.buildings.get(usize::from(k)))
                            .map_or_else(|| k.to_string(), |b| b.key.clone()),
                        destroyed,
                        back,
                    })
                    .collect();
                rows.sort_by(|a, b| {
                    b.destroyed
                        .cmp(&a.destroyed)
                        .then(a.building.cmp(&b.building))
                });
                rows
            });
            let keep = mil.map_or(977, |m| m.rules.nuclear.fallout_keep).min(999);
            let year = laplace_schelling::calendar::Date::from_days(days).year;
            // As `nuclear_use::fallout_year` decays it: each January, `keep` per mille is left.
            let half_years = {
                let (mut l, mut n) = (1_000_000u64, 0u32);
                while l > 500_000 && n < 1000 {
                    l = l * u64::from(keep) / 1000;
                    n += 1;
                }
                n
            };
            let under_1pc = |per_mille: u32| {
                let (mut l, mut n) = (per_mille, 0i32);
                while l >= 10 && n < 1000 {
                    l = l * keep / 1000;
                    n += 1;
                }
                year + n
            };
            // N11: the late deaths' rule on.
            let late_on = mil.is_some_and(|m| m.rules.nuclear.late.is_some());
            let mut fallout: Vec<Fallout> = world
                .war
                .nuclear
                .fallout
                .iter()
                .filter_map(|&(r, per_mille)| {
                    let (st, owner) = state(r)?;
                    let side = if ours.contains(&owner) {
                        true
                    } else if theirs.contains(&owner) {
                        false
                    } else {
                        return None;
                    };
                    Some(Fallout {
                        state: st,
                        ours: side,
                        per_mille,
                        half_years,
                        under_1pc: under_1pc(per_mille),
                        committed: late_on.then(|| world.war.late.committed_of(r)),
                    })
                })
                .collect();
            fallout.sort_by(|a, b| b.per_mille.cmp(&a.per_mille).then(a.state.cmp(&b.state)));
            let late = late_on
                .then(|| {
                    let mut l = LateLine::default();
                    for &(r, n) in &world.war.late.committed {
                        if let Some((_, owner)) = state(r) {
                            if ours.contains(&owner) {
                                l.committed[0] += n;
                            } else if theirs.contains(&owner) {
                                l.committed[1] += n;
                            }
                        }
                    }
                    for &(c, n) in &world.war.late.dead {
                        if ours.contains(&c) {
                            l.dead[0] += n;
                        } else if theirs.contains(&c) {
                            l.dead[1] += n;
                        }
                    }
                    l
                })
                .filter(|l| l.committed.iter().chain(&l.dead).any(|n| *n > 0));
            let conduct = setup.conduct.as_deref();
            let anti = setup
                .conduct
                .as_ref()
                .and_then(|c| c.rules.anti_war.as_ref());
            let with_movement = |line: Option<SupportLine>, c: u16| {
                line.map(|mut l| {
                    l.anti_war = anti.and_then(|r| {
                        let a = world.war.antiwar.of(c)?;
                        let (repression, censorship) = politics.map_or((0, 0), |p| {
                            let e = bf_sim::polity::effects_in_force(
                                p,
                                &world.politics,
                                usize::from(c),
                                bf_sim::politics::Scope::Metropole,
                            );
                            let at = |k: &str| {
                                bf_sim::politics::effect_index(k)
                                    .and_then(|i| e.get(i))
                                    .copied()
                                    .unwrap_or(0)
                            };
                            (at("repression"), at("censorship"))
                        });
                        Some(AntiWarLine {
                            movement: a.per_mille(),
                            weariness: a.weariness,
                            mobilized: a.mobilized,
                            strike: a.strike,
                            mutiny: a.mutiny,
                            memory: a.memory,
                            falls_below_peace: u32::from(a.mobilized) >= r.collapse_mobilized,
                            brake: bf_sim::war::antiwar::brake(
                                repression,
                                censorship,
                                r.censorship_weight,
                            )
                            .clamp(0, 1000) as u16,
                        })
                    });
                    l
                })
            };
            // The declared side proposes peace by itself: the enemy when the player declared.
            let proposes =
                |l: Option<SupportLine>, p: bool| l.map(|l| SupportLine { proposes: p, ..l });
            let today = laplace_schelling::calendar::Date::from_days(days);
            let support = [
                proposes(
                    with_movement(
                        support_line(world, politics, conduct, me, tag.to_owned(), today),
                        me,
                    ),
                    !declared,
                ),
                proposes(
                    theirs.first().and_then(|e| {
                        with_movement(
                            support_line(world, politics, conduct, *e, tag_of(*e), today),
                            *e,
                        )
                    }),
                    declared,
                ),
            ];
            let since = laplace_schelling::calendar::Date::new(w.since.0, w.since.1, w.since.2);
            Some(WarLine {
                id: w.id,
                ours: ours.iter().map(|i| tag_of(*i)).collect(),
                theirs: theirs.iter().map(|i| tag_of(*i)).collect(),
                declared,
                since: w.since,
                weeks: (days - since.to_days()).max(0) / 7,
                demand: w.demand.clone(),
                fronts,
                lost,
                taken,
                support,
                occupied,
                garrisons,
                wrecks,
                rebuild,
                fallout,
                late,
                nuclear: mil.and_then(|m| {
                    theirs.first().and_then(|&e| {
                        let attacker = if declared { me } else { e };
                        let mut p = crate::nuclear_view::read(world, m, me, e, attacker)?;
                        p.strike = crate::nuclear_view::strike_view(world, m, me, e, days);
                        Some(p)
                    })
                }),
                expedition: world
                    .war
                    .colonial
                    .iter()
                    .find(|k| k.war == w.id && k.owner == me && !k.peace)
                    .map(|k| Expedition {
                        colony: tag_of(k.colony),
                        landed: k.landed,
                        goal: k.goal,
                        cap: k.cap,
                        wanted: k.wanted,
                        tied: k.tied,
                        share: k.commitment,
                        armed: k.armed,
                        by_land: k.by_land,
                        cut: k.cut.map(|(a, b, z)| (a, b, zone_key(z))),
                        account: setup
                            .colonial
                            .as_deref()
                            .filter(|cs| cs.civil_of(k).is_none())
                            .and_then(|cs| {
                                let (value, cost) =
                                    bf_sim::war::colonial::cost_account(cs, world, k)?;
                                Some(ColonyAccount {
                                    value: value.to_f64_lossy(),
                                    cost: cost.to_f64_lossy(),
                                    terms: bf_sim::war::colonial::value_terms(cs, world, k).map(
                                        |t| {
                                            [t.tribute, t.trade, t.capital, t.settlers]
                                                .map(|x| x.to_f64_lossy())
                                        },
                                    ),
                                })
                            }),
                    }),
                resettle: resettle_rules.and_then(|r| {
                    let k = world
                        .war
                        .colonial
                        .iter()
                        .find(|k| k.war == w.id && k.owner == me && !k.peace)?;
                    Some(resettle(world, r, k, me, &tag_of(k.colony)))
                }),
            })
        })
        .collect();
    // How near the player's government is to falling by occupation.
    let overrun = (!wars.is_empty())
        .then(|| {
            let rules = &setup.conduct.as_ref()?.rules.support;
            let capital = setup.capitals.get(tag).copied();
            let (mut all, mut taken) = (0i64, 0i64);
            let (mut capital_taken, mut colony_held) = (false, false);
            for (ri, r) in world.econ.regions.iter().enumerate() {
                if r.market != me {
                    continue;
                }
                let lost = fighting.controller(ri as u32, me) != me;
                if r.colony {
                    colony_held |= !lost;
                    continue;
                }
                all += r.population();
                // G9: the people under the enemy as the support reads them, in proportion to
                // the advance before the state changes hands.
                taken += bf_sim::war::support::under_enemy(
                    rules,
                    fighting,
                    &setup.depth_km,
                    r,
                    ri as u32,
                    lost,
                );
                if lost {
                    capital_taken |= Some(r.state) == capital;
                }
            }
            let share = if all > 0 { taken * 1000 / all } else { 0 };
            let ally_fights = world.war.conflicts.wars.iter().any(|w| {
                let side = if w.side_a.contains(&me) {
                    &w.side_a
                } else if w.side_b.contains(&me) {
                    &w.side_b
                } else {
                    return false;
                };
                side.iter().any(|&x| x != me)
            });
            Some(Overrun {
                share,
                capital_taken,
                threshold: if capital_taken {
                    rules.capital_overrun
                } else {
                    rules.overrun
                },
                capital_threshold: rules.capital_overrun,
                plain_threshold: rules.overrun,
                colony_held,
                ally_fights,
            })
        })
        .flatten();
    // What two countries traded in the last full year (or the year so far), both ways.
    let traded = |a: u16, b: u16| {
        let t = &world.econ.trade;
        let n = usize::from(t.n);
        let any = t.last_year.iter().any(|x| x.is_positive());
        let flows = if any { &t.last_year } else { &t.year };
        let at = |s: usize, d: usize| flows.get(s * n + d).map_or(0.0, |x| f(*x));
        let (a, b) = (usize::from(a), usize::from(b));
        if a < n && b < n {
            at(a, b) + at(b, a)
        } else {
            0.0
        }
    };
    let requisition = setup.supply_path.as_deref().map(|sp| Requisition {
        rule: f64::from(sp.rules.requisition) / 1000.0,
        fixed: world
            .war_levers
            .requisition_of(me)
            .map(|x| f64::from(x) / 1000.0),
    });
    let army_transport = setup
        .supply_path
        .as_deref()
        .filter(|sp| sp.buys)
        .and_then(|sp| {
            // By state: lots, and lots met (for the share met, weighted by the lots).
            let mut by: BTreeMap<u16, (f64, f64)> = BTreeMap::new();
            let mut cost = 0.0;
            for &(r, q) in &world.army_transport.orders {
                let Some(reg) = world.econ.regions.get(r as usize) else {
                    continue;
                };
                if world.war.fighting.controller(r, reg.market) != me {
                    continue;
                }
                let (buy, price) = reg
                    .local
                    .get(sp.transport)
                    .map_or((1.0, 0.0), |l| (f(l.buy), f(l.price)));
                let q = f(q);
                cost += q * buy * price;
                let e = by.entry(reg.state).or_insert((0.0, 0.0));
                e.0 += q;
                e.1 += q * buy;
            }
            let mut states: Vec<(u16, f64, f64)> = by
                .into_iter()
                .map(|(s, (q, met))| (s, q, if q > 0.0 { met / q } else { 1.0 }))
                .collect();
            states.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            (!states.is_empty()).then(|| ArmyTransportLine {
                lots: states.iter().map(|x| x.1).sum(),
                taken: states.iter().map(|x| x.1 * x.2).sum(),
                states,
                cost,
                requisition: requisition.map_or(0.0, |r| r.share()),
            })
        });
    Some(WarView {
        army_transport,
        requisition,
        ended: Vec::new(),
        ammunition: None,
        me: tag.to_owned(),
        wars,
        losses: lost_of(me),
        thresholds: setup
            .conduct
            .as_ref()
            .map(|c| (c.rules.support.peace, c.rules.support.collapse)),
        revolution_weeks: setup
            .conduct
            .as_ref()
            .map_or(0, |c| c.rules.support.revolution_weeks),
        full_line_men_km: front.map_or(0.0, |r| f(r.full_line_men_km)),
        dig_weeks,
        signature: signature(world, days),
        overrun,
        cut_ours: {
            let mut v: Vec<(String, f64)> = world
                .war
                .sea
                .cut
                .iter()
                .filter_map(|&(x, y)| {
                    let other = if x == me {
                        y
                    } else if y == me {
                        x
                    } else {
                        return None;
                    };
                    Some((tag_of(other), traded(me, other)))
                })
                .collect();
            v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            v
        },
        against_us: setup.sea.as_ref().filter(|s| s.ai_fleet).map(|sea| {
            let mine: Vec<&bf_sim::war::sea::Fleet> = world
                .war
                .sea
                .fleets
                .iter()
                .filter(|f| f.against == Some(me))
                .collect();
            if mine.is_empty() {
                return Vec::new();
            }
            let d = laplace_schelling::calendar::Date::from_days(days);
            let date = format!("{:04}-{:02}-{:02}", d.year, d.month, d.day);
            let gate = bf_sim::war::sea::fleet_view(sea, world, me, &date).own_gateway;
            let mut v: Vec<Raider> = mine
                .into_iter()
                .map(|f| Raider {
                    country: tag_of(f.country),
                    zone: zone_key(f.zone),
                    ships: f.ships,
                    at_gate: gate == Some(f.zone),
                })
                .collect();
            v.sort_by(|a, b| b.ships.cmp(&a.ships).then(a.country.cmp(&b.country)));
            v
        }),
        fleet: {
            let sea = &world.war.sea;
            sea.fleets.iter().find(|f| f.country == me).map(|f| {
                let blockades: Vec<u16> = sea
                    .blockades
                    .iter()
                    .filter(|(a, _)| *a == me)
                    .map(|(_, b)| *b)
                    .collect();
                // The strongest enemy at sea, for the reason of staying home.
                let stronger = (f.against.is_none())
                    .then(|| {
                        sea.fleets
                            .iter()
                            .filter(|x| world.war.conflicts.at_war(me, x.country))
                            .max_by_key(|x| (x.ships, std::cmp::Reverse(x.country)))
                            .map(|x| tag_of(x.country))
                    })
                    .flatten();
                FleetLine {
                    zone: zone_key(f.zone),
                    ships: f.ships,
                    against: f.against.map(tag_of),
                    stronger,
                    holds: sea.holder(f.zone) == Some(me),
                    cut: sea
                        .cut
                        .iter()
                        .filter(|(x, y)| blockades.contains(x) || blockades.contains(y))
                        .count(),
                    pairs: {
                        let mut v: Vec<(String, String, f64)> = sea
                            .cut
                            .iter()
                            .filter(|(x, y)| blockades.contains(x) || blockades.contains(y))
                            .map(|&(x, y)| {
                                // The blockaded side first.
                                let (a, b) = if blockades.contains(&x) {
                                    (x, y)
                                } else {
                                    (y, x)
                                };
                                (tag_of(a), tag_of(b), traded(a, b))
                            })
                            .collect();
                        v.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.1.cmp(&b.1)));
                        v
                    },
                    blockades: blockades.into_iter().map(tag_of).collect(),
                }
            })
        },
    })
}

/// Who holds what in every war, for the map's war lens: the countries at war and the states
/// held by another than their owner (`fighting.control`).
#[derive(Clone, Debug, PartialEq)]
pub struct ControlView {
    pub at_war: Vec<String>,
    /// (map state id, occupier's tag), by state.
    pub occupied: Vec<(u16, String)>,
}

impl ControlView {
    pub fn occupier(&self, state_id: u16) -> Option<&str> {
        self.occupied
            .binary_search_by_key(&state_id, |(s, _)| *s)
            .ok()
            .map(|i| self.occupied[i].1.as_str())
    }
}

/// The control of every war; `None` with no war.
pub fn read_control(world: &GameWorld) -> Option<ControlView> {
    let wars = &world.war.conflicts.wars;
    if wars.is_empty() {
        return None;
    }
    let tag_of = |i: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(i))
            .map(|(_, c)| c.tag.clone())
    };
    let mut at_war: Vec<String> = wars
        .iter()
        .flat_map(|w| w.side_a.iter().chain(&w.side_b))
        .filter_map(|i| tag_of(*i))
        .collect();
    at_war.sort();
    at_war.dedup();
    let mut occupied: Vec<(u16, String)> = world
        .war
        .fighting
        .control
        .iter()
        .filter_map(|(r, by)| {
            let state = world.econ.regions.get(*r as usize)?.state;
            Some((state, tag_of(*by)?))
        })
        .collect();
    occupied.sort();
    occupied.dedup_by_key(|(s, _)| *s);
    Some(ControlView { at_war, occupied })
}
