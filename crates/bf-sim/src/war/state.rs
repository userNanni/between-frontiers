//! Armed forces in the world (phase 5, slice A): the formations of every country, saved and
//! hashed, in peace. They hold men taken from the pops (`econ::monthly::Labour` hires toward
//! [`WarState::soldiers`]) and equipment bought by the state (`econ::week` buys
//! [`CountryWar::orders`] before the rest of the state's basket). Reasoning in
//! `docs/war.pt-BR.md`, "Forças em paz".

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::ResourceId;
use serde::{Deserialize, Serialize};

use super::catalogue::{Domain, Military};
use super::forces::{ForcesFile, Station};
use crate::scenario::CountryDef;

/// The forces of every country (`GameWorld::war`).
pub const WAR: ResourceId = ResourceId(16);

/// How the forces sit in peace (`data/military/peace.ron`).
/// The army in peace by the class (`Switches::peace_army_by_class`, docs/war.pt-BR.md, "Forças
/// em paz"): the conscripts under arms are the yearly class (the men of service age over its
/// years) times the share the law takes (its `conscription` effect, per mille) times the months
/// of service over twelve. The 1925 army holds those of the law of 1925; a new law adds or takes
/// away the difference, one class a year.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByClassRule {
    /// (least `conscription` effect, months of service): the months of the strongest law
    /// reached, where the reserve by cohort gives none.
    pub law_months: Vec<(i32, u16)>,
    /// 3b (`Switches::peace_refill_by_class`): the men a January brings in, the class that
    /// leaves (the army's conscripts over their months) and the growth together, are at most the
    /// share of the class the law takes. Set at load, never read from the file.
    #[serde(skip)]
    pub refill: bool,
}

impl ByClassRule {
    pub fn months(&self, conscription: i32) -> u16 {
        self.law_months
            .iter()
            .filter(|(least, _)| conscription >= *least)
            .map(|(_, m)| *m)
            .max()
            .unwrap_or(0)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PeaceRules {
    /// The standard of 1925 (`Switches::forces_1925_standard`, the owner's IA10): filled at load,
    /// never read from the file.
    #[serde(skip)]
    pub standard: Option<std::sync::Arc<super::forces::Standard>>,
    /// CF1, the fleet's fuel (`Switches::fleet_fuel`): resolved at load from `fleet_fuel_rule`
    /// with the switch and the sea graph, never read from the file.
    #[serde(skip)]
    pub fleet_fuel: Option<std::sync::Arc<super::fleet_fuel::FleetFuel>>,
    pub soldiers: SoldierRule,
    pub peace_size: PeaceSize,
    /// Scale the size in peace by the `conscription` effect in force over the one of 1925.
    pub law_scaling: bool,
    /// Weeks to make good the equipment a formation lacks.
    pub replace_weeks: u32,
    /// Years in which the whole of a force moves to a newer generation of equipment when the
    /// country can make it and the budget has room: a share of the elements each week.
    pub modernize_years: u32,
    /// Multiplies what the forces consume in peace (training ammunition, fuel, spares, depots);
    /// 1 keeps the catalogue (`docs/war.pt-BR.md`, "Forças em paz").
    pub upkeep_scale: Fixed,
    /// (country, men under arms per mille of the men of service age), in place of 1925's.
    #[serde(default)]
    pub share_override: Vec<(String, u32)>,
    /// Weeks over which the men of a land order report, a class at a time (slice A2).
    #[serde(default = "default_raise_weeks")]
    pub raise_weeks: u32,
    /// Weeks from laying down to delivery of the ships, aircraft and strategic forces of an
    /// order, by unit type key; the types not listed take [`DEFAULT_BUILD_WEEKS`].
    #[serde(default)]
    pub build_weeks: Vec<(String, u32)>,
    /// The historical rule of the forces' composition; `None`: no conversion.
    #[serde(default)]
    pub composition: Option<super::composition::CompositionRule>,
    /// The AI's orders of new ships and aircraft (`war::ai_orders`); `None`: no order.
    #[serde(default)]
    pub ai_orders: Option<super::ai_orders::AiOrderRule>,
    /// The reserve by cohort (`war::reserve`); `None` with the switch `reserve_cohorts` off.
    #[serde(default)]
    pub reserve_cohorts: Option<super::reserve::ReserveRule>,
    /// The army in peace by the class (`Switches::peace_army_by_class`); `None` with the switch
    /// off: the size scales by the law's `conscription` effect over 1925's (`law_scaling`).
    #[serde(default)]
    pub by_class: Option<ByClassRule>,
    /// The demobilization in installments (`Switches::demob_follows_war`, `war::demob`); `None`
    /// with the switch off: the called-up men go back all in the first week out of the war.
    #[serde(default)]
    pub demob: Option<super::demob::DemobRule>,
    /// The levels of mobilization (`Switches::mobilization_levels`, `war::levels`); `None` with the
    /// switch off: a mobilization calls up the whole reserve.
    #[serde(default)]
    pub mobilization: Option<super::levels::LevelRule>,
    /// OB1 A, the peace army within the budget (`Switches::peace_army_budget`); `None` with the
    /// switch off: nothing caps the January size but the law and the men of service age.
    #[serde(default)]
    pub budget: Option<BudgetCap>,
    /// OB1b, the conscripts' pay (`Switches::conscript_payroll`, `war::conscript`); `None` with
    /// the switch off: every soldier earns the same wage.
    #[serde(default)]
    pub conscript_pay: Option<super::conscript::ConscriptPayRule>,
    /// OB1 B, the call-up by the kit (`Switches::call_up_by_kit`): the reserve reports only as
    /// far as the depot equips the infantry, and the equipment goes with the men. Off: the
    /// reserve reports a share each week whatever the depot holds.
    #[serde(skip)]
    pub call_up_by_kit: bool,
    /// The class that joins the reserve within the law's class, and the mobilization within the
    /// men there are (`Switches::call_up_from_all`); set by the switch.
    #[serde(skip)]
    pub call_up_from_all: bool,
    /// CV1 (`Switches::essential_men`, with `call_up_from_all`): the call-up leaves
    /// `Rules::reserved_share` of the men of service age at work; set by the switch.
    #[serde(skip)]
    pub essential_men: bool,
    /// D2, the depot's ceiling (`Switches::depot_cap`); `None` with the switch off: the room left
    /// over the needs fills the depot without end.
    #[serde(default)]
    pub depot_cap: Option<DepotCap>,
    /// MU1 (`Switches::depot_ammunition`): the war on land draws on the depot the ammunition the
    /// market did not deliver; set by the switch.
    #[serde(skip)]
    pub depot_ammunition: bool,
    /// `Switches::conversion_keeps_men`: a conversion gives the new type the men who left the old
    /// one, and averages the training over them.
    #[serde(skip)]
    pub conversion_keeps_men: bool,
    /// AE1 A (`Switches::no_army_no_orders`): in peace a country without forces buys nothing for
    /// the depot; set by the switch.
    #[serde(skip)]
    pub no_army_no_orders: bool,
    /// AE1 C (`Switches::no_army_no_purchases`): the same, and the AI's military target stays as
    /// it was; set by the switch.
    #[serde(skip)]
    pub no_army_no_purchases: bool,
    /// The AI's peace budget worked out in money, at the pace the rule says
    /// (`Switches::peace_budget_pace`); set by the switch.
    #[serde(skip)]
    pub budget_pace: bool,
    /// The AI's peace budget closes a share of the gap to its target, the excess over the pace
    /// paid by taxes and debt (`war::rearm`, `Switches::peace_budget_gap`); set by the switch.
    #[serde(skip)]
    pub budget_gap: bool,
    /// The AI's peace budget also answers the size of its largest hostile rival (GV2,
    /// `Switches::rival_race`); set by the switch.
    #[serde(skip)]
    pub rival_race: bool,
    /// GV3, the training that improves by the class (`war::training`, switch
    /// `training_by_class`); `None` off: every army trains to the full within months.
    #[serde(default)]
    pub training: Option<super::training::TrainingRule>,
    /// AE1a, the army of a country born during the campaign (`war::founding`, switch
    /// `founding_army`); `None` off: it never has one but by an order or a war.
    #[serde(default)]
    pub founding: Option<super::founding::FoundingRule>,
    /// The nuclear programme (N1, N2); `None`: no programme can start.
    #[serde(default)]
    pub nuclear_programme: Option<super::programme::ProgrammeRule>,
    /// The AI's military budget by the threat (`war::budget`, switch `ai_budget`).
    #[serde(default)]
    pub ai_budget: Option<super::budget::AiBudgetRule>,
    /// Conscription, service and research by the budget (`war::mobilise`, switch `ai_mobilise`).
    #[serde(default)]
    pub ai_mobilise: Option<super::mobilise::MobiliseRule>,
    /// MB1: the years of threat a conscription law takes (switch `law_by_years`).
    #[serde(default)]
    pub law_by_years: Option<super::mobilise::LawYearsRule>,
    /// CF1 (`fleet_fuel` in the file): the fleet's coal and oil, and the distance from the ports.
    #[serde(default, rename = "fleet_fuel")]
    pub fleet_fuel_rule: Option<super::fleet_fuel::FleetFuelRules>,
    /// The AI's nuclear ladder (`war::nuclear_ai`, switch `ai_nuclear`).
    #[serde(default)]
    pub ai_nuclear: Option<super::nuclear_ai::NuclearAiRules>,
    /// FN4, the forces age (`war::aging`, switch `force_aging`); `None` off.
    #[serde(default)]
    pub aging: Option<super::aging::AgingRules>,
    /// FN5 (switch `warhead_cap`): the programme stops its warhead order at the cap the player
    /// set (`GameWorld::warhead_caps`). Set at load, never read from the file.
    #[serde(skip)]
    pub warhead_cap: bool,
}

fn default_raise_weeks() -> u32 {
    12
}

/// Build weeks of a type not listed in [`PeaceRules::build_weeks`].
pub const DEFAULT_BUILD_WEEKS: u32 = 52;

impl PeaceRules {
    /// Weeks to build one batch of type `key`, at least one.
    pub fn build_weeks(&self, key: &str) -> u32 {
        self.build_weeks
            .iter()
            .find(|(k, _)| k == key)
            .map_or(DEFAULT_BUILD_WEEKS, |(_, w)| *w)
            .max(1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoldierRule {
    /// The pops hold the men of the formations.
    Forces,
    /// The rule from before the forces: this many per mille of the population are soldiers, and
    /// the state buys arms by its fixed basket. The forces are not loaded.
    PopulationShare(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PeaceSize {
    /// Each country keeps the share of its men of service age it had under arms in 1925.
    ShareOfServiceAge,
    /// The numbers of 1925, unchanged.
    Fixed1925,
}

/// OB1 A (`Switches::peace_army_budget`): the land army in peace is at most the men whose pay
/// and upkeep fit in `land_mille` per mille of last year's GDP. Those who serve complete their
/// term: a cut only makes the class that joins smaller (`cut_mille`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetCap {
    /// DESIGN VALUE (calibration): the land army's pay and upkeep, per mille of GDP.
    pub land_mille: u32,
    /// A conscript's pay in money, per mille of the state's average pay. The food and the
    /// clothes are in the upkeep. With `conscript_pay` on, its curve takes this one's place.
    pub conscript_pay_mille: u32,
    /// The months under arms of a volunteer.
    pub volunteer_months: u32,
    /// DESIGN VALUE (calibration): of the men whose term ends in a year, the share, per mille,
    /// the January's class may leave without a successor.
    pub cut_mille: u32,
}

/// D2 (`Switches::depot_cap`): the purchases above the needs stop, good by good, once the depot
/// holds `stock_mille` per mille of the equipment of the standing formations. What is already
/// above it is not taken away: it leaves by the wear and by what the forces draw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepotCap {
    /// DESIGN VALUE (calibration): the depot's ceiling over the standing formations' equipment.
    pub stock_mille: u32,
    /// The ceiling of the ammunition, which no formation holds as equipment: weeks of what the
    /// standing formations fire in combat.
    pub ammo_weeks: u32,
    /// The ammunition's ceiling also counts the men a mobilization would call today and those
    /// already called up, as infantry of the first generation; the equipment's does not.
    pub ammo_called: bool,
}

/// One body of the same unit type and generation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Formation {
    /// Index in [`Military::types`].
    pub unit: u16,
    pub generation: u8,
    /// Elements: thousands of men on land, ships at sea, aircraft in the air.
    pub elements: Fixed,
    /// Stationed in the colonies.
    pub colonial: bool,
    /// Reservists called up; they go back to the reserve on demobilization.
    pub called_up: bool,
    /// Equipment held, by good.
    pub equipment: Vec<(u16, Fixed)>,
    /// Training completed, 0 to 1.
    pub training: Fixed,
    /// Raised by an order (slice A2): outside the size in peace, which the January rule keeps
    /// to the share of the men of service age.
    pub raised: bool,
}

/// Forces a country ordered (slice A2), paid from the military budget right after the needs.
/// Land orders raise men a class a week over [`PeaceRules::raise_weeks`], untrained and drawing
/// their equipment from the depot and the purchases; ships, aircraft and strategic forces are
/// built over [`PeaceRules::build_weeks`] and join whole, when their equipment is complete.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForceOrder {
    /// Unit type key in `units.ron`; an order of a type the catalogue lacks is dropped.
    pub unit: String,
    /// The generation laid down: the newest the country could equip in the first week the order
    /// was paid; `None` until then.
    pub generation: Option<u8>,
    pub colonial: bool,
    /// Elements ordered, and of them delivered.
    pub ordered: Fixed,
    pub delivered: Fixed,
    /// Equipment of the elements still being built (ships on the slipway, aircraft on the line).
    pub built: Vec<(u16, Fixed)>,
    /// Of [`CountryWar::orders`], what this order buys this week; credited to `built` next week.
    pub buying: Vec<(u16, Fixed)>,
    /// Weeks in a row the order got nothing for want of room in the military budget.
    pub stalled: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountryWar {
    pub formations: Vec<Formation>,
    /// Trained men out of service.
    pub reserve: u64,
    /// Men under arms on land over the men of service age, measured the first January the
    /// pyramid exists (zero before), or taken from `share_override`.
    pub peace_share: Fixed,
    /// The `conscription` effect in force when the share was measured, per mille.
    pub law_then: i32,
    pub mobilized: bool,
    /// Military goods the state buys this week, by good: what the forces consume and what makes
    /// good their equipment. Paid before the rest of the state's goods.
    pub orders: Vec<(u16, Fixed)>,
    /// Of `orders`, the part that goes to the equipment (the rest is consumed).
    pub repair: Vec<(u16, Fixed)>,
    /// Of `orders`, equipment bought above what the formations need: the rest of the military
    /// budget once the needs and the modernization are paid. It goes to the depot.
    pub upgrade: Vec<(u16, Fixed)>,
    /// The war reserve: equipment held in store, by good. Formations that lack equipment draw on
    /// it first (reservists called up, a newer generation, the wear); it wears like the rest.
    pub depot: Vec<(u16, Fixed)>,
    /// Forces ordered and not yet delivered, in the order they were placed (slice A2).
    pub queue: Vec<ForceOrder>,
}

impl CountryWar {
    /// No formation, none ordered and no mobilization (AE1 A): nobody to arm. At war it says
    /// nothing: a country whose last formation fell still arms the next.
    pub fn without_forces(&self) -> bool {
        !self.mobilized
            && self.queue.is_empty()
            && !self.formations.iter().any(|f| f.elements.is_positive())
    }
}

/// The forces of the world. Empty when the forces are not loaded: the economy then runs the
/// rule from before them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarState {
    /// By market (country) index.
    pub countries: Vec<CountryWar>,
    /// Soldiers (workers) each region holds, by region index; set every month.
    pub soldiers: Vec<i64>,
    /// Crises open and wars under way (slice B); empty in peace, and out of the hash then.
    pub conflicts: super::crisis::Conflicts,
    /// The war on land (slice C): control, advance, postures, losses; empty in peace.
    pub fighting: super::fight::Fighting,
    /// The composition the governments fixed and the conversions under way; empty while the
    /// war is switched off.
    pub composition: super::composition::CompositionState,
    /// The colonial wars under way (G6), by war; empty without one.
    pub colonial: Vec<super::colonial::Colonial>,
    /// The war at sea of the last week (slice C2): fleets, control, blockades; empty in peace.
    pub sea: super::sea::SeaWar,
    /// The nuclear programmes under way (N1); empty without one.
    pub nuclear: super::programme::NuclearState,
    /// The reserves by cohort (`war::reserve`, switch `reserve_cohorts`); empty without it.
    pub reserve: super::reserve::ReserveState,
    /// Scorched earth (`war::scorch`, switch `scorched_earth`): the orders and what they burned;
    /// empty without it.
    pub scorch: super::scorch::ScorchState,
    /// The movement against the war (`war::antiwar`, switch `anti_war`); empty without it.
    pub antiwar: super::antiwar::AntiWarState,
    /// The player's fronts and divisions (`war::fronts`, switch `fronts`); empty without it.
    pub fronts: super::fronts::FrontsState,
    /// What the war screen reads (`war::record`): the week's inputs of the support and the
    /// reconstruction of the wrecked regions; empty in peace.
    pub record: super::record::WarRecord,
    /// The resettlements ordered in the colonial wars (GC7, `war::resettle`); empty without one.
    pub resettled: Vec<super::resettle::Resettlement>,
    /// The task forces the countries made of their navies (`war::sea::TaskForce`, MF1), by
    /// country and number, sorted; empty while every navy follows the natural rule.
    pub fleet_missions: Vec<super::sea::TaskForce>,
    /// MF4: (country, enemy state, fire) the bombarding task forces add to the land segment, from
    /// the last week at sea; empty without a bombardment.
    pub bombard: Vec<(u16, u16, Fixed)>,
    /// N11: the deaths the fallout committed by region and the late dead by country (switch
    /// `fallout_deaths`); empty without fallout.
    pub late: super::late::LateDeaths,
    /// The AI answers its calls to war by the account (switch `ai_honour`), as the forces system
    /// last set it: not saved and not hashed, a copy of the rule for the declaration to read.
    #[serde(skip)]
    pub ai_calls: bool,
}

impl WarState {
    pub fn is_empty(&self) -> bool {
        self.countries.is_empty()
    }

    /// The forces of `forces.ron` for the countries of the scenario, in market order, fully
    /// equipped and trained. Reserve rows go to [`CountryWar::reserve`].
    pub fn initial(military: &Military, forces: &ForcesFile, countries: &[CountryDef]) -> Self {
        let countries = countries
            .iter()
            .map(|c| {
                let mut cw = CountryWar::default();
                let Some(f) = forces.country(&c.tag) else {
                    return cw;
                };
                for row in &f.rows {
                    let Some(ty) = military.unit(&row.unit) else {
                        continue;
                    };
                    if row.reserve {
                        cw.reserve += row.count;
                        continue;
                    }
                    let elements = match military.types[ty as usize].domain {
                        Domain::Land => Fixed::from_ratio(row.count as i64, 1000),
                        _ => Fixed::from_int(row.count as i64),
                    };
                    let spec = military.spec(ty, 0);
                    cw.formations.push(Formation {
                        unit: ty,
                        generation: 0,
                        elements,
                        colonial: row.station == Station::Colonies,
                        called_up: false,
                        equipment: spec
                            .equipment
                            .iter()
                            .map(|(g, q)| (*g, *q * elements))
                            .collect(),
                        training: Fixed::ONE,
                        raised: false,
                    });
                }
                cw
            })
            .collect();
        Self {
            countries,
            soldiers: Vec::new(),
            conflicts: Default::default(),
            fighting: Default::default(),
            composition: Default::default(),
            colonial: Vec::new(),
            sea: Default::default(),
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }

    /// Military goods ordered this week by country `market`; `None` without forces, which keeps
    /// the state's fixed basket.
    pub fn orders(&self, market: usize) -> Option<&[(u16, Fixed)]> {
        if self.is_empty() {
            return None;
        }
        Some(
            self.countries
                .get(market)
                .map_or(&[][..], |c| &c.orders[..]),
        )
    }

    /// Soldiers (workers) region `region` should hold; `None` without forces.
    pub fn soldiers(&self, region: usize) -> Option<i64> {
        if self.is_empty() {
            return None;
        }
        Some(self.soldiers.get(region).copied().unwrap_or(0))
    }
}

/// Men in a formation: elements times the men per element of its generation.
pub fn men(military: &Military, f: &Formation) -> i64 {
    let spec = military.spec(f.unit, f.generation as usize);
    (f.elements * spec.men as i64).to_int_round()
}

impl HashState for Formation {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u16(self.unit);
        h.write_u8(self.generation);
        self.elements.hash_state(h);
        self.colonial.hash_state(h);
        self.called_up.hash_state(h);
        h.write_len(self.equipment.len());
        for (g, q) in &self.equipment {
            h.write_u16(*g);
            q.hash_state(h);
        }
        self.training.hash_state(h);
        // Only when set, and the queue only when it holds orders: a world where nobody ordered
        // anything hashes as before the orders (slice A).
        if self.raised {
            h.write_u8(1);
        }
    }
}

impl HashState for ForceOrder {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.unit.len());
        for b in self.unit.bytes() {
            h.write_u8(b);
        }
        match self.generation {
            None => h.write_u8(0),
            Some(g) => {
                h.write_u8(1);
                h.write_u8(g);
            }
        }
        self.colonial.hash_state(h);
        self.ordered.hash_state(h);
        self.delivered.hash_state(h);
        hash_goods(h, &self.built);
        hash_goods(h, &self.buying);
        h.write_u32(self.stalled);
    }
}

fn hash_goods(h: &mut StateHasher, list: &[(u16, Fixed)]) {
    h.write_len(list.len());
    for (g, q) in list {
        h.write_u16(*g);
        q.hash_state(h);
    }
}

impl HashState for CountryWar {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.formations.len());
        for f in &self.formations {
            f.hash_state(h);
        }
        h.write_u64(self.reserve);
        self.peace_share.hash_state(h);
        h.write_i64(i64::from(self.law_then));
        self.mobilized.hash_state(h);
        hash_goods(h, &self.orders);
        hash_goods(h, &self.repair);
        hash_goods(h, &self.upgrade);
        hash_goods(h, &self.depot);
        if !self.queue.is_empty() {
            h.write_len(self.queue.len());
            for o in &self.queue {
                o.hash_state(h);
            }
        }
    }
}

impl HashState for WarState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.countries.len());
        for c in &self.countries {
            c.hash_state(h);
        }
        h.write_i64_slice(&self.soldiers);
        if !self.conflicts.is_empty() {
            self.conflicts.hash_state(h);
        }
        if !self.fighting.is_empty() {
            self.fighting.hash_state(h);
        }
        if !self.composition.is_empty() {
            self.composition.hash_state(h);
        }
        if !self.colonial.is_empty() {
            h.write_len(self.colonial.len());
            for c in &self.colonial {
                c.hash_state(h);
            }
        }
        if !self.sea.is_empty() {
            self.sea.hash_state(h);
        }
        if !self.nuclear.is_empty() {
            self.nuclear.hash_state(h);
        }
        if !self.reserve.is_empty() {
            self.reserve.hash_state(h);
        }
        if !self.scorch.is_empty() {
            self.scorch.hash_state(h);
        }
        if !self.antiwar.is_empty() {
            self.antiwar.hash_state(h);
        }
        if !self.fronts.is_empty() {
            self.fronts.hash_state(h);
        }
        if !self.record.is_empty() {
            self.record.hash_state(h);
        }
        if !self.resettled.is_empty() {
            h.write_len(self.resettled.len());
            for r in &self.resettled {
                r.hash_state(h);
            }
        }
        if !self.fleet_missions.is_empty() {
            h.write_len(self.fleet_missions.len());
            for t in &self.fleet_missions {
                t.hash_state(h);
            }
        }
        if !self.bombard.is_empty() {
            h.write_len(self.bombard.len());
            for (c, st, f) in &self.bombard {
                h.write_u16(*c);
                h.write_u16(*st);
                f.hash_state(h);
            }
        }
        // Only when any: a world without late deaths hashes as before them (N11).
        if !self.late.is_empty() {
            self.late.hash_state(h);
        }
    }
}

/// [`WarState`] as versions 57 to 61 of the world wrote it, before the late deaths (N11).
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeLate {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
    nuclear: super::programme::NuclearState,
    reserve: super::reserve::ReserveState,
    scorch: super::scorch::ScorchState,
    antiwar: super::antiwar::AntiWarState,
    fronts: super::fronts::FrontsState,
    record: super::record::WarRecord,
    resettled: Vec<super::resettle::Resettlement>,
    fleet_missions: Vec<super::sea::TaskForce>,
    bombard: Vec<(u16, u16, Fixed)>,
}

impl From<WarStateBeforeLate> for WarState {
    fn from(w: WarStateBeforeLate) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: w.nuclear,
            reserve: w.reserve,
            scorch: w.scorch,
            antiwar: w.antiwar,
            fronts: w.fronts,
            record: w.record,
            resettled: w.resettled,
            fleet_missions: w.fleet_missions,
            bombard: w.bombard,
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as versions 53 and 54 of the world wrote it, before the fleet missions.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeFleet {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
    nuclear: super::programme::NuclearState,
    reserve: super::reserve::ReserveState,
    scorch: super::scorch::ScorchState,
    antiwar: super::antiwar::AntiWarState,
    fronts: super::fronts::FrontsState,
    record: super::record::WarRecord,
    resettled: Vec<super::resettle::Resettlement>,
}

impl From<WarStateBeforeFleet> for WarState {
    fn from(w: WarStateBeforeFleet) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: w.nuclear,
            reserve: w.reserve,
            scorch: w.scorch,
            antiwar: w.antiwar,
            fronts: w.fronts,
            record: w.record,
            resettled: w.resettled,
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 52 of the world wrote it, before the resettlements (GC7).
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeResettle {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
    nuclear: super::programme::NuclearState,
    reserve: super::reserve::ReserveState,
    scorch: super::scorch::ScorchState,
    antiwar: super::antiwar::AntiWarState,
    fronts: super::fronts::FrontsState,
    record: super::record::WarRecord,
}

impl From<WarStateBeforeResettle> for WarState {
    fn from(w: WarStateBeforeResettle) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: w.nuclear,
            reserve: w.reserve,
            scorch: w.scorch,
            antiwar: w.antiwar,
            fronts: w.fronts,
            record: w.record,
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 51 of the world wrote it, before the record the war screen reads.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeRecord {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
    nuclear: super::programme::NuclearState,
    reserve: super::reserve::ReserveState,
    scorch: super::scorch::ScorchState,
    antiwar: super::antiwar::AntiWarState,
    fronts: super::fronts::FrontsState,
}

impl From<WarStateBeforeRecord> for WarState {
    fn from(w: WarStateBeforeRecord) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: w.nuclear,
            reserve: w.reserve,
            scorch: w.scorch,
            antiwar: w.antiwar,
            fronts: w.fronts,
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 50 of the world wrote it, before the fronts drawn by the player.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeFronts {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
    nuclear: super::programme::NuclearState,
    reserve: super::reserve::ReserveState,
    scorch: super::scorch::ScorchState,
    antiwar: super::antiwar::AntiWarState,
}

impl From<WarStateBeforeFronts> for WarState {
    fn from(w: WarStateBeforeFronts) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: w.nuclear,
            reserve: w.reserve,
            scorch: w.scorch,
            antiwar: w.antiwar,
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 30 of the world wrote it, before the war at sea.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeSea {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
}

impl From<WarStateBeforeSea> for WarState {
    fn from(w: WarStateBeforeSea) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: Default::default(),
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 33 of the world wrote it, before the colonial war.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeColonial {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
}

impl From<WarStateBeforeColonial> for WarState {
    fn from(w: WarStateBeforeColonial) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: Vec::new(),
            sea: Default::default(),
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 37 of the world wrote it, before the nuclear tests and the crisis
/// rung.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeTests {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
    nuclear: super::programme::NuclearStateBeforeTests,
}

impl From<WarStateBeforeTests> for WarState {
    fn from(w: WarStateBeforeTests) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: w.nuclear.into(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 39 of the world wrote it, before the fallout.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeFallout {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
    nuclear: super::programme::NuclearStateBeforeFallout,
}

impl From<WarStateBeforeFallout> for WarState {
    fn from(w: WarStateBeforeFallout) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: w.nuclear.into(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 38 of the world wrote it, before the nuclear use.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeUse {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
    nuclear: super::programme::NuclearStateBeforeUse,
}

impl From<WarStateBeforeUse> for WarState {
    fn from(w: WarStateBeforeUse) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: w.nuclear.into(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 47 of the world wrote it, before the movement against the war.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeAntiWar {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
    nuclear: super::programme::NuclearState,
    reserve: super::reserve::ReserveState,
    scorch: super::scorch::ScorchState,
}

impl From<WarStateBeforeAntiWar> for WarState {
    fn from(w: WarStateBeforeAntiWar) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: w.nuclear,
            reserve: w.reserve,
            scorch: w.scorch,
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 46 of the world wrote it, before scorched earth.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeScorch {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
    nuclear: super::programme::NuclearState,
    reserve: super::reserve::ReserveState,
}

impl From<WarStateBeforeScorch> for WarState {
    fn from(w: WarStateBeforeScorch) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: w.nuclear,
            reserve: w.reserve,
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 45 of the world wrote it, before the reserves by cohort.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeReserve {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
    nuclear: super::programme::NuclearState,
}

impl From<WarStateBeforeReserve> for WarState {
    fn from(w: WarStateBeforeReserve) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: w.nuclear,
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 35 of the world wrote it, before the nuclear programmes.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeNuclear {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::Fighting,
    composition: super::composition::CompositionState,
    colonial: Vec<super::colonial::Colonial>,
    sea: super::sea::SeaWar,
}

impl From<WarStateBeforeNuclear> for WarState {
    fn from(w: WarStateBeforeNuclear) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting,
            composition: w.composition,
            colonial: w.colonial,
            sea: w.sea,
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 28 of the world wrote it, before the composition of the forces.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeComposition {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::FightingBeforeDoctrine,
}

impl From<WarStateBeforeComposition> for WarState {
    fn from(w: WarStateBeforeComposition) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting.into(),
            composition: Default::default(),
            colonial: Vec::new(),
            sea: Default::default(),
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 26 of the world wrote it, before the entrenchment.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeStill {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::FightingBeforeStill,
}

impl From<WarStateBeforeStill> for WarState {
    fn from(w: WarStateBeforeStill) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting.into(),
            composition: Default::default(),
            colonial: Vec::new(),
            sea: Default::default(),
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 29 of the world wrote it, before the generation of the armies.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeDoctrine {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::FightingBeforeDoctrine,
    composition: super::composition::CompositionState,
}

impl From<WarStateBeforeDoctrine> for WarState {
    fn from(w: WarStateBeforeDoctrine) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting.into(),
            composition: w.composition,
            colonial: Vec::new(),
            sea: Default::default(),
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as version 27 of the world wrote it, before the war support and the occupation.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeSupport {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
    fighting: super::fight::FightingBeforeSupport,
}

impl From<WarStateBeforeSupport> for WarState {
    fn from(w: WarStateBeforeSupport) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: w.fighting.into(),
            composition: Default::default(),
            colonial: Vec::new(),
            sea: Default::default(),
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`WarState`] as versions 15 to 19 of the world wrote it, before the crises (slice B).
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeCrises {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
}

impl From<WarStateBeforeCrises> for WarState {
    fn from(w: WarStateBeforeCrises) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: Default::default(),
            fighting: Default::default(),
            composition: Default::default(),
            colonial: Vec::new(),
            sea: Default::default(),
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// [`Formation`] as versions 9 to 14 of the world wrote it, before the orders (no `raised`).
#[derive(Deserialize)]
pub(crate) struct FormationBeforeOrders {
    unit: u16,
    generation: u8,
    elements: Fixed,
    colonial: bool,
    called_up: bool,
    equipment: Vec<(u16, Fixed)>,
    training: Fixed,
}

/// [`CountryWar`] as versions 9 to 14 of the world wrote it, before the orders (no `queue`).
#[derive(Deserialize)]
pub(crate) struct CountryWarBeforeOrders {
    formations: Vec<FormationBeforeOrders>,
    reserve: u64,
    peace_share: Fixed,
    law_then: i32,
    mobilized: bool,
    orders: Vec<(u16, Fixed)>,
    repair: Vec<(u16, Fixed)>,
    upgrade: Vec<(u16, Fixed)>,
    depot: Vec<(u16, Fixed)>,
}

/// [`WarState`] as versions 9 to 14 of the world wrote it, before the orders.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeOrders {
    countries: Vec<CountryWarBeforeOrders>,
    soldiers: Vec<i64>,
}

impl From<WarStateBeforeOrders> for WarState {
    fn from(w: WarStateBeforeOrders) -> Self {
        Self {
            countries: w
                .countries
                .into_iter()
                .map(|c| CountryWar {
                    formations: c
                        .formations
                        .into_iter()
                        .map(|f| Formation {
                            unit: f.unit,
                            generation: f.generation,
                            elements: f.elements,
                            colonial: f.colonial,
                            called_up: f.called_up,
                            equipment: f.equipment,
                            training: f.training,
                            raised: false,
                        })
                        .collect(),
                    reserve: c.reserve,
                    peace_share: c.peace_share,
                    law_then: c.law_then,
                    mobilized: c.mobilized,
                    orders: c.orders,
                    repair: c.repair,
                    upgrade: c.upgrade,
                    depot: c.depot,
                    queue: Vec::new(),
                })
                .collect(),
            soldiers: w.soldiers,
            conflicts: Default::default(),
            fighting: Default::default(),
            composition: Default::default(),
            colonial: Vec::new(),
            sea: Default::default(),
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

impl From<WarStateBeforeOrders> for WarStateBeforeCrises {
    fn from(w: WarStateBeforeOrders) -> Self {
        let w: WarState = w.into();
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
        }
    }
}

/// [`super::crisis::Conflicts`] as versions 20 to 22 of the world wrote it, before the calls of
/// third parties (W4).
#[derive(Default, Deserialize)]
pub(crate) struct ConflictsBeforeCalls {
    crises: Vec<super::crisis::Crisis>,
    wars: Vec<super::crisis::War>,
    next_id: u32,
}

/// [`WarState`] as versions 20 to 22 of the world wrote it, before the calls of third parties.
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeCalls {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: ConflictsBeforeCalls,
}

impl From<WarStateBeforeCalls> for WarState {
    fn from(w: WarStateBeforeCalls) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: super::crisis::Conflicts {
                crises: w.conflicts.crises,
                wars: w.conflicts.wars,
                next_id: w.conflicts.next_id,
                calls: Vec::new(),
            },
            fighting: Default::default(),
            composition: Default::default(),
            colonial: Vec::new(),
            sea: Default::default(),
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}

/// Men per element of a land formation: every land type of `units.ron` counts its elements in
/// thousands of men.
const LAND_MEN_PER_ELEMENT: u64 = 1000;

/// The elements `disband` would take from formation `index` of `c`, and their equipment in the
/// formation's order; `None` when nothing would be disbanded (no such formation, called-up
/// reservists, none asked).
fn disbanded(c: &CountryWar, index: usize, elements: u32) -> Option<(Fixed, Vec<(u16, Fixed)>)> {
    let f = c.formations.get(index)?;
    if f.called_up || !f.elements.is_positive() || elements == 0 {
        return None;
    }
    let n = Fixed::from_int(i64::from(elements)).min(f.elements);
    let share = n / f.elements;
    Some((
        n,
        f.equipment.iter().map(|(g, q)| (*g, *q * share)).collect(),
    ))
}

/// What disbanding `elements` elements of formation `index` would send to the depot, by good:
/// what the forces tab shows before the click. The same account as [`disband`].
pub fn disband_preview(c: &CountryWar, index: usize, elements: u32) -> Vec<(u16, Fixed)> {
    disbanded(c, index, elements)
        .map(|(_, freed)| freed.into_iter().filter(|(_, q)| q.is_positive()).collect())
        .unwrap_or_default()
}

/// Disbands `elements` whole elements of formation `index` of `c` (fewer if it holds fewer):
/// their share of its equipment goes to the depot, and the men of a raised (ordered) land
/// formation join the reserve. A formation left empty leaves the list. Called-up reservists are
/// left to `Mobilize`. Returns the elements disbanded.
pub fn disband(c: &mut CountryWar, index: usize, elements: u32) -> Fixed {
    let Some((n, freed)) = disbanded(c, index, elements) else {
        return Fixed::ZERO;
    };
    let f = &mut c.formations[index];
    for (e, (_, q)) in f.equipment.iter_mut().zip(&freed) {
        e.1 -= *q;
    }
    f.elements -= n;
    if f.raised {
        c.reserve += (n * LAND_MEN_PER_ELEMENT as i64).to_int_floor().max(0) as u64;
    }
    for (g, q) in freed {
        if q.is_positive() {
            match c.depot.binary_search_by_key(&g, |(k, _)| *k) {
                Ok(i) => c.depot[i].1 += q,
                Err(i) => c.depot.insert(i, (g, q)),
            }
        }
    }
    if !c.formations[index].elements.is_positive() {
        c.formations.remove(index);
    }
    n
}

/// [`WarState`] as versions 23 to 25 of the world wrote it, before the war on land (slice C).
#[derive(Default, Deserialize)]
pub(crate) struct WarStateBeforeFighting {
    countries: Vec<CountryWar>,
    soldiers: Vec<i64>,
    conflicts: super::crisis::Conflicts,
}

impl From<WarStateBeforeFighting> for WarState {
    fn from(w: WarStateBeforeFighting) -> Self {
        Self {
            countries: w.countries,
            soldiers: w.soldiers,
            conflicts: w.conflicts,
            fighting: Default::default(),
            composition: Default::default(),
            colonial: Vec::new(),
            sea: Default::default(),
            nuclear: Default::default(),
            reserve: Default::default(),
            scorch: Default::default(),
            antiwar: Default::default(),
            fronts: Default::default(),
            record: Default::default(),
            resettled: Default::default(),
            fleet_missions: Default::default(),
            bombard: Default::default(),
            late: Default::default(),
            ai_calls: false,
        }
    }
}
