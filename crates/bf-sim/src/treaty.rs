//! Treaties as sets of clauses (phase 4). Design: `docs/treaties.pt-BR.md`.
//!
//! An agreement is a list of [`Clause`]s, each with the side that gives and the side that
//! receives. Peace, independence, recognition, subjection and alliance are not kinds of treaty:
//! they are agreements with certain clauses. This module holds the contract, out of the tick:
//!
//! - the clause catalogue ([`ClauseCatalogue`], `data/diplomacy/clauses.ron`): for every
//!   [`ClauseKind`], whether it acts once or holds while the treaty is in force, the front of the
//!   simulation it needs ([`Front`]: a clause whose front is not live is *dormant* and the screen
//!   says why and what wakes it), its weight in sovereignty, what the interest groups weigh in it,
//!   the subject bundles and the owner's switches ([`Policy`]);
//! - the proposal and its evaluation ([`Proposal`], [`evaluate`]): the same open account for the
//!   AI and for the player, term by term, clause by clause;
//! - the ledger of debts between states ([`Ledger`], [`InterstateDebt`]): debtor and creditor by
//!   name, conserved by construction (each line is one debt and one claim of the same amount);
//! - the war debts of 1925 ([`WarDebtsFile`], `data/scenario/1925/war_debts.ron`), switched by
//!   [`Policy::war_debts_1925`].
//!
//! Everything is integer fixed point and free of randomness. Names and texts live in
//! `assets/i18n/*/treaties.ftl`: `clause-<key>`, `clause-<key>-effect`, `front-<key>`,
//! `term-<key>`, `bundle-<key>`.

use std::collections::{BTreeMap, BTreeSet};

use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use crate::scenario::{SubjectKind, Tag};

// ---------------------------------------------------------------------------------------------
// Clauses
// ---------------------------------------------------------------------------------------------

/// Who gives or receives a clause, among the parties of a treaty.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    /// The strong side (`Treaty::senior`): guarantors, victors, overlords, creditors.
    Senior,
    /// The other parties.
    Junior,
    /// Every party, to every other party (a mutual clause).
    All,
    /// The named parties.
    Parties(Vec<Tag>),
}

/// One clause: what it does, who gives it and who receives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clause {
    pub kind: ClauseKind,
    pub giver: Side,
    pub receiver: Side,
    /// The clause ends before the treaty (the evacuation of a zone, a frozen tariff).
    #[serde(default)]
    pub until: Option<String>,
    /// What the data could not say exactly (a zone covering states only in part).
    #[serde(default)]
    pub note: Option<String>,
}

/// Limit on armed forces: absolute, or a share of another party's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmsCap {
    pub party: Tag,
    pub category: ArmsCategory,
    /// Tonnage (ships) or men (army).
    pub max: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ArmsCategory {
    /// Men under arms.
    Army,
    /// Standard displacement of capital ships, tons.
    CapitalShips,
    /// Standard displacement of aircraft carriers, tons.
    Carriers,
    /// Tanks and armoured cars: the `armor` and `mechanized` types (`Switches::arms_by_type`).
    /// Caps by type are in the treaty's unit (tanks, aircraft, submarines, guns), converted from
    /// the catalogue's elements by `data/military/arms.ron` (the owner's AL2).
    Armor,
    /// Military aircraft: every type of the air domain (`Switches::arms_by_type`).
    Aircraft,
    /// Submarines: `submarine` and `missile_submarine` (`Switches::arms_by_type`).
    Submarines,
    /// Guns: the `artillery` type (`Switches::arms_by_type`, the owner's AL1). The game has no
    /// calibre, so the cap counts every gun of the type.
    Artillery,
}

impl ArmsCategory {
    /// The categories by type of `Switches::arms_by_type` (the owner's AL1, pending): left out of
    /// the data with the switch off.
    pub fn by_type(self) -> bool {
        matches!(
            self,
            Self::Armor | Self::Aircraft | Self::Submarines | Self::Artillery
        )
    }
}

/// What a clause does. The mechanics live here; limits, weights and texts in the catalogue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClauseKind {
    // Once, on entry into force.
    /// The states pass from the giver to the receiver (`borders::Transfer`).
    CedeStates { states: Vec<String> },
    /// The states become a new country, sovereign or a subject in `bundle` (`borders::Secede`).
    ReleaseCountry {
        states: Vec<String>,
        tag: Tag,
        bundle: Option<String>,
    },
    /// The giver joins the receiver (`borders::Annex`).
    Union,
    /// A debt of the giver to the receiver, in the ledger. The amounts of the 1925 debts live in
    /// `war_debts.ron` under the treaty's key; a debt written in play carries its terms.
    Debt { terms: Option<DebtTerms> },
    /// The receiver takes over this share of the giver's market debt (succession).
    AssumeDebt { share: Fixed },
    /// The creditor (giver) changes the terms of the debts of `treaty` (moratorium, rescheduling,
    /// forgiveness).
    ReviseDebt { treaty: String, terms: DebtTerms },
    /// One payment from the giver's treasury to the receiver's, in reference units.
    Payment { amount: Fixed },
    /// Techniques taken or handed over (`borders::TechniqueTerm`).
    Techniques,
    // While in force.
    /// The giver recognises the receiver as a state; with `border`, its present borders too.
    Recognition { border: bool },
    /// The giver starts no crisis and no war against the receiver.
    NonAggression,
    /// The giver goes to war if the receiver is attacked.
    Defence,
    /// The giver consults the receiver before acting in the region.
    Consultation,
    /// The giver defends the receiver's border against any party.
    BorderGuarantee,
    /// The giver keeps no troops nor fortifications in the states.
    Demilitarized { states: Vec<String> },
    /// Ceilings on the giver's forces.
    ArmsLimit { caps: Vec<ArmsCap> },
    /// The receiver keeps a base and a garrison in the giver's states (or sea zone).
    Base { at: Vec<String> },
    /// The giver lets the receiver's forces through.
    Passage,
    /// The receiver occupies the giver's states as a guarantee.
    Occupation { states: Vec<String> },
    /// The giver's tariff on the receiver's goods at most `rate`; `None`: frozen where it was.
    TariffCap { rate: Option<Fixed> },
    /// The giver lowers its tariff for the receiver by `margin`.
    TariffPreference { margin: Fixed },
    /// The giver applies the receiver's tariff and joins its customs territory.
    CustomsUnion,
    /// The giver's currency is tied to the receiver's.
    CurrencyPeg,
    /// A common currency.
    MonetaryUnion,
    /// The giver does not take the receiver's capital without paying.
    CapitalProtection,
    /// The receiver's officials collect and spend part of the giver's revenue (customs
    /// receivership, reparation commission).
    FinancialControl,
    /// A yearly payment from the giver to the receiver, in reference units.
    Tribute { yearly: Fixed },
    /// The giver signs no treaty without the receiver.
    ForeignPolicy,
    /// The receiver may impose a law or a government on the giver.
    Intervention,
    /// The giver protects a community (`communities`, by id) from targeted laws.
    Minorities { community: Option<u16> },
    /// The giver puts troops at the receiver's disposal.
    TroopsQuota,
    /// The giver goes to war beside the receiver in a war the receiver starts, against the
    /// parties named (`casus foederis`; all when empty). ATOP's offence obligation (Leeds and
    /// others, 2002): the Pact of Steel of 1939, art. III, is offence and defence.
    Offence { against: Vec<Tag> },
    /// The giver does not help whoever is at war with the receiver. ATOP's neutrality (Leeds and
    /// others, 2002); type IIa of the COW Formal Alliances (Gibler, 2009).
    Neutrality,
    /// AL10: the giver lets the receiver make and test arms and train men on its territory, out
    /// of the sight of the receiver's other treaties (the German-Soviet military cooperation after
    /// Rapallo: Lipetsk, 1925–1933; Kama, 1926–1933). Behind `Switches::arms_abroad`.
    MilitaryCooperation,
}

/// Terms of a debt between states, in reference units (the economy's 2011 dollars at 1925 base
/// prices, as `Money::debt_fx`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebtTerms {
    pub principal: Fixed,
    /// Yearly interest, as a fraction.
    pub rate: Fixed,
    /// Yearly payment due (interest and amortization).
    pub annuity: Fixed,
    pub years: u16,
    #[serde(default)]
    pub currency: Currency,
    /// Share of the annuity the debtor may defer (the Young plan).
    #[serde(default)]
    pub deferrable: Fixed,
    /// Share of the debtor's revenue above which the service is deferred, not defaulted (Dawes).
    #[serde(default)]
    pub transfer_cap: Option<Fixed>,
    #[serde(default)]
    pub pledge: Option<Pledge>,
    /// Nominal part, outside every sum until a condition of the treaty is met (the C bonds).
    #[serde(default)]
    pub contingent: Fixed,
    /// Years without service from the start (moratorium).
    #[serde(default)]
    pub grace_years: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Currency {
    /// Gold value: reference units (as `Money::debt_fx`).
    #[default]
    Reference,
    /// The debtor's currency: its inflation erodes the debt.
    Debtor,
    /// The creditor's currency.
    Creditor,
}

/// Revenue pledged to the service before it reaches the budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Pledge {
    Customs,
    ConsumptionTaxes,
    Railways,
}

impl ClauseKind {
    /// Catalogue key: `clause-<key>` in the Fluent files.
    pub fn key(&self) -> &'static str {
        use ClauseKind::*;
        match self {
            CedeStates { .. } => "cede_states",
            ReleaseCountry { .. } => "release_country",
            Union => "union",
            Debt { .. } => "debt",
            AssumeDebt { .. } => "assume_debt",
            ReviseDebt { .. } => "revise_debt",
            Payment { .. } => "payment",
            Techniques => "techniques",
            Recognition { .. } => "recognition",
            NonAggression => "non_aggression",
            Defence => "defence",
            Consultation => "consultation",
            BorderGuarantee => "border_guarantee",
            Demilitarized { .. } => "demilitarized",
            ArmsLimit { .. } => "arms_limit",
            Base { .. } => "base",
            Passage => "passage",
            Occupation { .. } => "occupation",
            TariffCap { .. } => "tariff_cap",
            TariffPreference { .. } => "tariff_preference",
            CustomsUnion => "customs_union",
            CurrencyPeg => "currency_peg",
            MonetaryUnion => "monetary_union",
            CapitalProtection => "capital_protection",
            FinancialControl => "financial_control",
            Tribute { .. } => "tribute",
            ForeignPolicy => "foreign_policy",
            Intervention => "intervention",
            Minorities { .. } => "minorities",
            TroopsQuota => "troops_quota",
            Offence { .. } => "offence",
            Neutrality => "neutrality",
            MilitaryCooperation => "military_cooperation",
        }
    }

    /// Every catalogue key, in declaration order.
    pub const KEYS: [&'static str; 33] = [
        "cede_states",
        "release_country",
        "union",
        "debt",
        "assume_debt",
        "revise_debt",
        "payment",
        "techniques",
        "recognition",
        "non_aggression",
        "defence",
        "consultation",
        "border_guarantee",
        "demilitarized",
        "arms_limit",
        "base",
        "passage",
        "occupation",
        "tariff_cap",
        "tariff_preference",
        "customs_union",
        "currency_peg",
        "monetary_union",
        "capital_protection",
        "financial_control",
        "tribute",
        "foreign_policy",
        "intervention",
        "minorities",
        "troops_quota",
        "offence",
        "neutrality",
        "military_cooperation",
    ];
}

// ---------------------------------------------------------------------------------------------
// The catalogue
// ---------------------------------------------------------------------------------------------

/// A part of the simulation a clause needs. A clause whose front is not live is dormant: it is
/// signed, shown, and has no effect, and the screen says which front wakes it (`front-<key>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Front {
    /// The border operations (borders part B).
    Borders,
    /// The ledger of debts between states, in the weekly tick.
    Ledger,
    /// Recognition between states.
    Recognition,
    /// The tariff inside the world trade.
    Trade,
    /// The monetary regime driving the exchange rate.
    Money,
    /// Forces, crises and war (phase 5).
    War,
    /// Communities inside the pops.
    Communities,
    /// Foreign capital in the tick.
    ForeignCapital,
    /// Research with its transfers.
    Research,
    /// The interest groups and the laws (already live).
    Politics,
}

impl Front {
    pub const ALL: [Front; 10] = [
        Front::Borders,
        Front::Ledger,
        Front::Recognition,
        Front::Trade,
        Front::Money,
        Front::War,
        Front::Communities,
        Front::ForeignCapital,
        Front::Research,
        Front::Politics,
    ];

    /// `front-<key>` in the Fluent files: why the clause sleeps and what wakes it.
    pub fn key(self) -> &'static str {
        match self {
            Front::Borders => "borders",
            Front::Ledger => "ledger",
            Front::Recognition => "recognition",
            Front::Trade => "trade",
            Front::Money => "money",
            Front::War => "war",
            Front::Communities => "communities",
            Front::ForeignCapital => "foreign_capital",
            Front::Research => "research",
            Front::Politics => "politics",
        }
    }
}

/// The fronts live in this build. Grows as each front enters the tick; a clause reads it to
/// know whether it acts ([`ClauseCatalogue::dormant`]).
pub const LIVE_FRONTS: &[Front] = &[
    Front::Politics,
    Front::Ledger,
    Front::Borders,
    Front::Recognition,
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClauseCatalogue {
    pub clauses: Vec<ClauseDef>,
    /// Subject grades as bundles of clauses, from the overlord's point of view (the subject
    /// gives, the overlord receives, unless the line says `overlord_gives`).
    pub bundles: Vec<Bundle>,
    pub policy: Policy,
    /// Weights that turn the unpriced terms into reference units, shown on the screen.
    pub weights: Weights,
    /// Forces, crises and war run (`Switches::war`): the clauses that need `Front::War` count
    /// on the table. Set with the rules, not read from the file.
    #[serde(skip)]
    pub war_live: bool,
    /// RV3, `Switches::land_not_for_sale`: what the AI does not give in peace
    /// ([`crate::treaty_table::locked`]). `None` off. Set with the rules, not read from the file.
    #[serde(skip)]
    pub land_lock: Option<LandLock>,
    /// PG1, `Switches::payment_within_cash`: what a payment at sight may reach
    /// ([`crate::treaty_table::unpaid`]). Set with the rules, not read from the file.
    #[serde(skip)]
    pub within_cash: bool,
    /// `Switches::debt_worth_by_flow`: a debt is worth what the ledger will pay on it
    /// ([`crate::debt_worth`]), with the payments already fixed for later years. `None` off. Set
    /// with the rules, not read from the file.
    #[serde(skip)]
    pub debt_flow: Option<Vec<AnnuityStep>>,
}

/// The claims the lock on land reads: (claimant, holder, last year; `None`: no end).
#[derive(Clone, Debug, Default)]
pub struct LandLock {
    pub claims: Vec<(Tag, Tag, Option<i32>)>,
    /// RV3, step 2 (`Switches::land_price`): the land that has a price. `None` off.
    pub sale: Option<LandSale>,
}

/// `data/diplomacy/land_sales.ron`: the land the AI sells and buys in peace, and its price.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandSalesFile {
    /// The price, in years of the land's value added.
    pub years: u16,
    /// State keys for sale besides the colonies.
    pub also: Vec<String>,
    /// State keys never for sale.
    pub never: Vec<String>,
    /// RV3c: the historical offers the AI repeats.
    #[serde(default)]
    pub cases: Vec<crate::land_offers::LandCase>,
}

/// [`LandSalesFile`] with what the price is read with.
#[derive(Clone, Debug, Default)]
pub struct LandSale {
    pub rule: LandSalesFile,
    /// The map's state ids by key.
    pub ids: std::sync::Arc<BTreeMap<String, u16>>,
    pub goods: std::sync::Arc<crate::econ::catalogue::Catalogue>,
    /// RV3c: the claims (`claims.ron`), with their states and dates.
    pub claims: Vec<crate::relations::Claim>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClauseDef {
    pub key: String,
    /// Acts once on entry into force (`true`) or holds while the treaty is in force.
    pub once: bool,
    /// Fronts the clause needs to act; empty: always acts.
    pub needs: Vec<Front>,
    /// Points of sovereignty the giver yields (design choice; the screen shows them).
    #[serde(default)]
    pub sovereignty: u16,
    /// What the interest groups weigh: effect key of `politics::EFFECTS` or one of the two new
    /// ones (`sovereignty`, `burden`), with the weight for the giver, −3 to 3.
    #[serde(default)]
    pub concerns: Vec<(String, i8)>,
    pub source: String,
    /// Bounds of the clause's parameters, for the table's editor and its check
    /// ([`limit_violations`]). Design choices, noted in `clauses.ron`.
    #[serde(default)]
    pub limits: Vec<Limit>,
}

/// The bounds of one parameter of a clause.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Limit {
    /// The parameter: `amount`, `yearly`, `principal`, `rate`, `years`, `deferrable`, `share`,
    /// `margin`.
    pub param: String,
    pub unit: LimitUnit,
    pub min: Fixed,
    pub max: Fixed,
    /// The step of the editor's arrows, in the same unit.
    pub step: Fixed,
}

/// What a limit's numbers mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LimitUnit {
    /// A share of the giving side's yearly GDP (a payment, a debt's principal).
    ShareOfGdp,
    /// A share of the giving side's yearly GDP, every year (a tribute).
    ShareOfGdpYearly,
    /// A fraction, 0 to 1 (a rate, a share).
    Fraction,
    /// Years.
    Years,
}

/// The numeric parameters of a clause, by the names of [`Limit::param`].
pub fn params(kind: &ClauseKind) -> Vec<(&'static str, Fixed)> {
    match kind {
        ClauseKind::Payment { amount } => vec![("amount", *amount)],
        ClauseKind::Tribute { yearly } => vec![("yearly", *yearly)],
        ClauseKind::Debt { terms: Some(t) } => vec![
            ("principal", t.principal),
            ("rate", t.rate),
            ("years", Fixed::from_int(i64::from(t.years))),
            ("deferrable", t.deferrable),
        ],
        ClauseKind::ReviseDebt { terms: t, .. } => vec![
            ("principal", t.principal),
            ("rate", t.rate),
            ("years", Fixed::from_int(i64::from(t.years))),
            ("grace", Fixed::from_int(i64::from(t.grace_years))),
        ],
        ClauseKind::AssumeDebt { share } => vec![("share", *share)],
        ClauseKind::TariffCap { rate: Some(r) } => vec![("rate", *r)],
        ClauseKind::TariffPreference { margin } => vec![("margin", *margin)],
        _ => Vec::new(),
    }
}

/// The parameters of `proposal` outside the catalogue's limits: (clause index, parameter). A
/// share of GDP is of the giving side's yearly GDP, summed over its members (`gdp`).
pub fn limit_violations(
    cat: &ClauseCatalogue,
    proposal: &Proposal,
    gdp: &BTreeMap<Tag, Fixed>,
) -> Vec<(usize, &'static str)> {
    let mut out = Vec::new();
    for (ci, c) in proposal.clauses.iter().enumerate() {
        let Some(def) = cat.get(c.kind.key()) else {
            continue;
        };
        let giving: Fixed = side_members(&c.giver, proposal)
            .iter()
            .map(|t| gdp.get(*t).copied().unwrap_or_default())
            .sum();
        for (name, value) in params(&c.kind) {
            let Some(l) = def.limits.iter().find(|l| l.param == name) else {
                continue;
            };
            let (lo, hi) = match l.unit {
                LimitUnit::ShareOfGdp | LimitUnit::ShareOfGdpYearly => {
                    (giving * l.min, giving * l.max)
                }
                LimitUnit::Fraction | LimitUnit::Years => (l.min, l.max),
            };
            if value < lo || value > hi {
                out.push((ci, name));
            }
        }
    }
    out
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bundle {
    pub key: String,
    /// The subject grades of `countries.ron` this bundle stands for.
    pub grades: Vec<SubjectKind>,
    pub clauses: Vec<BundleLine>,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BundleLine {
    pub clause: String,
    /// The overlord gives (defence of a dominion); by default the subject gives.
    #[serde(default)]
    pub overlord_gives: bool,
}

/// The owner's switches (decisions 3 to 6 of the design), with the recommended defaults.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Policy {
    pub subject_exit: SubjectExit,
    pub recognition_default: RecognitionDefault,
    pub ratify_below_threshold: RatifyBelow,
    /// The war debts of 1925 (`war_debts.ron`) enter the ledger on the start date.
    pub war_debts_1925: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubjectExit {
    /// Before war exists, a denunciation holds only when the pressure to leave passes the
    /// overlord's control (recommended).
    PressureOverControl,
    /// Any denunciation holds.
    Free,
    /// Only by negotiation.
    NegotiatedOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecognitionDefault {
    /// Everyone recognises everyone in 1925 except the listed pairs; a new country is recognised
    /// only by the signatories of the treaty that made it (recommended).
    AllExceptListed,
    /// Everyone recognises everyone, always.
    Everyone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RatifyBelow {
    /// The player may ratify below the threshold paying legitimacy; the AI never does
    /// (recommended).
    PlayerOnly,
    /// Nobody ratifies below the threshold.
    Nobody,
    /// Ratification is automatic.
    Automatic,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weights {
    /// Value of one point of sovereignty, as a share of the giver's yearly GDP.
    pub sovereignty_point: Fixed,
    /// Years over which a continuous clause without a term is valued.
    pub horizon_years: u16,
    /// Yearly decay of the breach memory.
    pub reputation_decay: Fixed,
}

impl ClauseCatalogue {
    pub fn get(&self, key: &str) -> Option<&ClauseDef> {
        self.clauses.iter().find(|c| c.key == key)
    }

    pub fn bundle(&self, key: &str) -> Option<&Bundle> {
        self.bundles.iter().find(|b| b.key == key)
    }

    /// The bundle that stands for a subject grade of `countries.ron`.
    pub fn bundle_for(&self, grade: &SubjectKind) -> Option<&Bundle> {
        self.bundles.iter().find(|b| b.grades.contains(grade))
    }

    /// The first front a clause needs that is not live: why it sleeps. `None`: it acts.
    pub fn dormant(&self, key: &str, live: &[Front]) -> Option<Front> {
        self.get(key)?
            .needs
            .iter()
            .copied()
            .find(|f| !live.contains(f))
    }

    /// Checks the catalogue: one row per clause kind and no other, a source on each, weights in
    /// range, bundles naming known clauses, every subject grade in exactly one bundle.
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        let mut seen = BTreeSet::new();
        for c in &self.clauses {
            if !seen.insert(c.key.as_str()) {
                errors.push(format!("clause {}: listed twice", c.key));
            }
            if !ClauseKind::KEYS.contains(&c.key.as_str()) {
                errors.push(format!("clause {}: no such clause kind", c.key));
            }
            if c.source.trim().is_empty() {
                errors.push(format!("clause {}: no source", c.key));
            }
            for (effect, w) in &c.concerns {
                if !(-3..=3).contains(w) {
                    errors.push(format!(
                        "clause {}: weight {w} of {effect} out of -3..3",
                        c.key
                    ));
                }
                if !is_concern(effect) {
                    errors.push(format!("clause {}: unknown concern {effect}", c.key));
                }
            }
        }
        for k in ClauseKind::KEYS {
            if !seen.contains(k) {
                errors.push(format!("clause kind {k}: no catalogue row"));
            }
        }
        let mut grades: BTreeMap<String, &str> = BTreeMap::new();
        for b in &self.bundles {
            if b.source.trim().is_empty() {
                errors.push(format!("bundle {}: no source", b.key));
            }
            for l in &b.clauses {
                match self.get(&l.clause) {
                    None => errors.push(format!("bundle {}: unknown clause {}", b.key, l.clause)),
                    Some(d) if d.once => {
                        errors.push(format!("bundle {}: {} acts once", b.key, l.clause))
                    }
                    _ => {}
                }
            }
            for g in &b.grades {
                if let Some(other) = grades.insert(format!("{g:?}"), &b.key) {
                    errors.push(format!("grade {g:?} in bundles {other} and {}", b.key));
                }
            }
        }
        for g in [
            SubjectKind::Dominion,
            SubjectKind::Mandate,
            SubjectKind::Protectorate,
            SubjectKind::Satellite,
            SubjectKind::CrownColony,
        ] {
            if !grades.contains_key(&format!("{g:?}")) {
                errors.push(format!("grade {g:?}: no bundle"));
            }
        }
        if self.weights.horizon_years == 0 || self.weights.horizon_years > 99 {
            errors.push("weights: horizon_years out of 1..99".into());
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

/// The two concerns treaties add to the effects the interest groups already weigh.
pub const NEW_CONCERNS: [&str; 2] = ["sovereignty", "burden"];

fn is_concern(key: &str) -> bool {
    NEW_CONCERNS.contains(&key) || crate::politics::EFFECTS.iter().any(|e| e.key == key)
}

// ---------------------------------------------------------------------------------------------
// Proposal and evaluation
// ---------------------------------------------------------------------------------------------

/// An agreement on the table: two sides, the clauses each gives, the term.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    /// Side A proposes; side B answers.
    pub side_a: Vec<Tag>,
    pub side_b: Vec<Tag>,
    /// Clauses, with `Side::Senior` read as side A and `Side::Junior` as side B.
    pub clauses: Vec<Clause>,
    /// Years; `None`: indefinite.
    pub term_years: Option<u16>,
    /// Years of notice to denounce.
    pub notice_years: u16,
}

/// The named terms of a valuation, `term-<key>` in the Fluent files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ValueTerm {
    /// Present value of the payments (debt, tribute, payment).
    Money,
    /// Tariff revenue and trade surplus.
    Trade,
    /// Value added and people of the states that change hands.
    Territory,
    /// Defence promised against the measured threat.
    Security,
    /// Clauses that yield foreign policy, bases, intervention.
    Sovereignty,
    /// Opposition of the interest groups at home, in legitimacy.
    Politics,
    /// Discount on what the other side promises for later, by its breaches.
    Trust,
}

impl ValueTerm {
    pub const ALL: [ValueTerm; 7] = [
        ValueTerm::Money,
        ValueTerm::Trade,
        ValueTerm::Territory,
        ValueTerm::Security,
        ValueTerm::Sovereignty,
        ValueTerm::Politics,
        ValueTerm::Trust,
    ];

    pub fn key(self) -> &'static str {
        match self {
            ValueTerm::Money => "money",
            ValueTerm::Trade => "trade",
            ValueTerm::Territory => "territory",
            ValueTerm::Security => "security",
            ValueTerm::Sovereignty => "sovereignty",
            ValueTerm::Politics => "politics",
            ValueTerm::Trust => "trust",
        }
    }
}

/// One line of the account: a term of one clause, for one party, in reference units.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ValueLine {
    pub clause: usize,
    pub term: ValueTerm,
    pub value: Fixed,
    /// The clause is dormant: valued at zero, and this front would wake it.
    pub dormant: Option<Front>,
}

/// The account of one party on a proposal: every line and the total. The screen shows the lines.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Valuation {
    pub party: Tag,
    pub lines: Vec<ValueLine>,
    pub total: Fixed,
}

impl Valuation {
    /// Sum of the lines of one term.
    pub fn term(&self, term: ValueTerm) -> Fixed {
        self.lines
            .iter()
            .filter(|l| l.term == term)
            .map(|l| l.value)
            .sum()
    }
}

/// What the evaluation reads of the world, gathered by the caller.
#[derive(Clone, Debug)]
pub struct EvalInputs<'a> {
    /// The world rate used to discount, as a yearly fraction.
    pub discount: Fixed,
    /// Yearly GDP of each party, reference units.
    pub gdp: &'a BTreeMap<Tag, Fixed>,
    /// Breach memory of each party by kind (0: clean), reference units
    /// (`TreatyState::reputation`); discounted over the party's GDP.
    pub reputation: &'a BTreeMap<Tag, Reputation>,
    pub live: &'a [Front],
    /// The open lines of the ledger, for the price of a revision (`revise_debt`).
    pub debts: &'a [DebtView],
    /// `Switches::debt_worth_by_flow`: a revision is worth what the ledger will pay, with the
    /// default each debtor's purse foresees. `None` off: the yearly payment times the years.
    pub purses: Option<&'a BTreeMap<Tag, crate::debt_worth::Purse>>,
}

/// One open line of the ledger as the evaluation reads it ([`EvalInputs::debts`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebtView {
    pub debtor: Tag,
    pub creditor: Tag,
    pub treaty: String,
    pub annuity: Fixed,
    pub years_left: u16,
    /// What the creditor's account reads with `Switches::debt_worth_by_flow`; the steps are the
    /// caller's to fill.
    pub line: crate::debt_worth::Line,
}

impl DebtView {
    /// The open lines of `ledger`, with the tags of `tags` (country index order).
    pub fn of(ledger: &Ledger, tags: &[Tag]) -> Vec<DebtView> {
        let tag = |i: u16| tags.get(usize::from(i)).cloned().unwrap_or_default();
        ledger
            .debts
            .iter()
            .map(|d| DebtView {
                debtor: tag(d.debtor),
                creditor: tag(d.creditor),
                treaty: d.treaty.clone(),
                annuity: d.annuity,
                years_left: d.years_left,
                line: crate::debt_worth::Line {
                    principal: d.principal,
                    rate: d.rate,
                    annuity: d.annuity,
                    arrears: d.arrears,
                    years: d.years_left,
                    paused: if d.suspended_until > 0 {
                        u16::try_from(d.suspended_until + 1 - ledger.year).unwrap_or(0)
                    } else {
                        0
                    },
                    steps: Vec::new(),
                },
            })
            .collect()
    }
}

/// Present value of a revision for the creditor `creditor` of the lines of `treaty` owed by
/// `debtor`: what the new terms are worth less what the lines are worth today (negative for a
/// moratorium or a forgiveness). Every line takes the new annuity and term, the first
/// `grace_years` without service.
fn revision_value(
    inputs: &EvalInputs,
    creditor: &str,
    debtor: &str,
    treaty: &str,
    terms: &DebtTerms,
) -> Fixed {
    if let Some(purses) = inputs.purses {
        // Every line of the debtor: the default limit looks at them together.
        let owed: Vec<&DebtView> = inputs.debts.iter().filter(|d| d.debtor == debtor).collect();
        let ours = |d: &DebtView| d.creditor == creditor && d.treaty == treaty;
        let now: Vec<_> = owed.iter().map(|d| d.line.clone()).collect();
        let new: Vec<_> = owed
            .iter()
            .map(|d| {
                if ours(d) {
                    d.line.revised(terms)
                } else {
                    d.line.clone()
                }
            })
            .collect();
        let purse = purses.get(debtor).copied();
        let worth = |lines: &[crate::debt_worth::Line]| -> Fixed {
            crate::debt_worth::worth(lines, purse, inputs.discount)
                .iter()
                .zip(&owed)
                .filter(|(_, d)| ours(d))
                .map(|(w, _)| *w)
                .sum()
        };
        return worth(&new) - worth(&now);
    }
    let lines: Vec<&DebtView> = inputs
        .debts
        .iter()
        .filter(|d| d.creditor == creditor && d.debtor == debtor && d.treaty == treaty)
        .collect();
    let now: Fixed = lines
        .iter()
        .map(|d| present_value(d.annuity, inputs.discount, d.years_left))
        .sum();
    let paid = terms.years.saturating_sub(terms.grace_years);
    let mut one = present_value(terms.annuity, inputs.discount, paid);
    let step = Fixed::ONE + inputs.discount;
    for _ in 0..terms.grace_years {
        one = one.mul_div(Fixed::ONE, step);
    }
    one * Fixed::from_int(lines.len() as i64) - now
}

/// Present value of `years` yearly payments of `annuity` at `rate`, paid at the end of each year.
/// Integer loop: the same on every machine.
pub fn present_value(annuity: Fixed, rate: Fixed, years: u16) -> Fixed {
    let mut factor = Fixed::ONE;
    let mut total = Fixed::ZERO;
    let step = Fixed::ONE + rate.max(Fixed::ZERO);
    for _ in 0..years {
        factor = factor.mul_div(Fixed::ONE, step);
        total += annuity * factor;
    }
    total
}

pub(crate) fn side_members<'a>(side: &'a Side, p: &'a Proposal) -> Vec<&'a str> {
    match side {
        Side::Senior => p.side_a.iter().map(String::as_str).collect(),
        Side::Junior => p.side_b.iter().map(String::as_str).collect(),
        Side::All => p
            .side_a
            .iter()
            .chain(&p.side_b)
            .map(String::as_str)
            .collect(),
        Side::Parties(t) => t.iter().map(String::as_str).collect(),
    }
}

/// The account of `party` on `proposal`. The same function for the AI and the player: the AI
/// accepts when the total is positive (and ratification passes); the player sees every line.
///
/// Priced now: money (present value of debts, tributes and payments, split among the members of
/// the receiving and the giving side) and sovereignty (catalogue points times the weight times
/// the giver's GDP). The other terms appear as their fronts enter the tick; until then the
/// clause shows as dormant.
pub fn evaluate(
    cat: &ClauseCatalogue,
    inputs: &EvalInputs,
    proposal: &Proposal,
    party: &str,
) -> Valuation {
    let mut lines = Vec::new();
    let horizon = proposal
        .term_years
        .unwrap_or(cat.weights.horizon_years)
        .min(cat.weights.horizon_years);
    for (ci, c) in proposal.clauses.iter().enumerate() {
        let givers = side_members(&c.giver, proposal);
        let receivers = side_members(&c.receiver, proposal);
        let gives = givers.contains(&party);
        let receives = receivers.contains(&party);
        if !gives && !receives {
            continue;
        }
        let key = c.kind.key();
        let dormant = cat.dormant(key, inputs.live);
        // A revision: the creditor (giver) gains what the new terms are worth over today's, the
        // debtor (receiver) the opposite.
        if let ClauseKind::ReviseDebt { treaty, terms } = &c.kind {
            let mut value = Fixed::ZERO;
            for g in &givers {
                for r in &receivers {
                    let v = revision_value(inputs, g, r, treaty, terms);
                    if *g == party {
                        value += v;
                    }
                    if *r == party {
                        value -= v;
                    }
                }
            }
            lines.push(ValueLine {
                clause: ci,
                term: ValueTerm::Money,
                value: if dormant.is_some() {
                    Fixed::ZERO
                } else {
                    value
                },
                dormant,
            });
        }
        // Money: what flows from the giving side to the receiving side, split evenly.
        let flow = match &c.kind {
            ClauseKind::Debt { terms: Some(t) } => Some(present_value(
                t.annuity,
                inputs.discount,
                t.years.saturating_sub(t.grace_years),
            )),
            ClauseKind::Payment { amount } => Some(*amount),
            ClauseKind::Tribute { yearly } => {
                Some(present_value(*yearly, inputs.discount, horizon))
            }
            _ => None,
        };
        if let Some(pv) = flow {
            let mut value = Fixed::ZERO;
            if receives && !receivers.is_empty() {
                // Promises paid later are discounted by the payer's breaches.
                // Each clause by the reputation of its kind (owner's decision P1), as a share
                // of the promiser's yearly GDP.
                let security = is_security(&c.kind);
                let trust = givers
                    .iter()
                    .map(|g| {
                        let r = inputs.reputation.get(*g).copied().unwrap_or_default();
                        let held = if security { r.security } else { r.general };
                        match inputs.gdp.get(*g) {
                            Some(y) if *y > Fixed::ZERO => held / *y,
                            _ => Fixed::ZERO,
                        }
                    })
                    .max()
                    .unwrap_or_default();
                let kept = (Fixed::ONE - trust).clamp(Fixed::ZERO, Fixed::ONE);
                let share = pv.mul_ratio(1, receivers.len() as i64);
                value += share;
                if kept < Fixed::ONE {
                    lines.push(ValueLine {
                        clause: ci,
                        term: ValueTerm::Trust,
                        value: -(share - share * kept),
                        dormant,
                    });
                }
            }
            if gives && !givers.is_empty() {
                value -= pv.mul_ratio(1, givers.len() as i64);
            }
            lines.push(ValueLine {
                clause: ci,
                term: ValueTerm::Money,
                value: if dormant.is_some() {
                    Fixed::ZERO
                } else {
                    value
                },
                dormant,
            });
        }
        // Sovereignty: the giver yields points of its GDP.
        let points = cat.get(key).map(|d| d.sovereignty).unwrap_or(0);
        if points > 0 && gives {
            let gdp = inputs.gdp.get(party).copied().unwrap_or_default();
            let value = -(gdp * cat.weights.sovereignty_point * Fixed::from_int(points as i64));
            lines.push(ValueLine {
                clause: ci,
                term: ValueTerm::Sovereignty,
                value: if dormant.is_some() {
                    Fixed::ZERO
                } else {
                    value
                },
                dormant,
            });
        }
    }
    let total = lines.iter().map(|l| l.value).sum();
    Valuation {
        party: party.to_string(),
        lines,
        total,
    }
}

// ---------------------------------------------------------------------------------------------
// The ledger of debts between states
// ---------------------------------------------------------------------------------------------

/// One debt between two governments. It is at once the debtor's debt and the creditor's claim:
/// every change touches it once, so the two never differ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterstateDebt {
    pub id: u32,
    /// Country indices (the scenario order, stable).
    pub debtor: u16,
    pub creditor: u16,
    /// Key of the treaty that made or last revised it.
    pub treaty: String,
    pub currency: Currency,
    /// Outstanding principal, reference units.
    pub principal: Fixed,
    pub rate: Fixed,
    /// Yearly payment due.
    pub annuity: Fixed,
    pub years_left: u16,
    pub deferrable: Fixed,
    pub transfer_cap: Option<Fixed>,
    pub pledge: Option<Pledge>,
    /// Nominal part, outside the sums.
    pub contingent: Fixed,
    /// Service due and not paid.
    pub arrears: Fixed,
    /// Year until which the service is suspended (moratorium); 0: none.
    pub suspended_until: i32,
    /// Service paid since the line was written (since the start date for the lines of 1925),
    /// reference units, interest and principal together.
    pub paid: Fixed,
    /// Written off since the line was written: defaults, forgiveness and repudiation.
    pub written_off: Fixed,
    /// Open, or closed and kept for the record.
    pub status: Obligation,
}

/// Where a line of the ledger stands. Open lines are `Ledger::debts`: only they owe, are
/// served, count in the sums and can be cut. A closed line is in `Ledger::closed`, the record of
/// what happened (`paid`, `written_off`).
/// Arrears and moratorium are not states: they are read off the open line's fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Obligation {
    #[default]
    Open,
    /// Paid off, or the term ran out with nothing in arrears.
    Closed { year: i32 },
    /// The debtor denounced the clause: the whole line was written off at once, a breach
    /// with that creditor (`docs/treaties.pt-BR.md`, section 5, "repúdio").
    Repudiated { year: i32 },
}

impl Obligation {
    fn hash_code(self) -> (u8, i32) {
        match self {
            Obligation::Open => (0, 0),
            Obligation::Closed { year } => (1, year),
            Obligation::Repudiated { year } => (2, year),
        }
    }
}

impl InterstateDebt {
    pub fn is_open(&self) -> bool {
        self.status == Obligation::Open
    }

    /// A new open line, nothing paid nor in arrears (the id is the ledger's).
    pub fn new(debtor: u16, creditor: u16, treaty: String, terms: &DebtTerms) -> Self {
        InterstateDebt {
            id: 0,
            debtor,
            creditor,
            treaty,
            currency: terms.currency,
            principal: terms.principal,
            rate: terms.rate,
            annuity: terms.annuity,
            years_left: terms.years,
            deferrable: terms.deferrable,
            transfer_cap: terms.transfer_cap,
            pledge: terms.pledge,
            contingent: terms.contingent,
            arrears: Fixed::ZERO,
            suspended_until: 0,
            paid: Fixed::ZERO,
            written_off: Fixed::ZERO,
            status: Obligation::Open,
        }
    }
}

/// A line as saves of format 8 and before wrote it: no record of what was paid or written off,
/// and a line that ended was dropped (so every line read is open).
#[derive(Serialize, Deserialize)]
pub(crate) struct DebtBeforeObligations {
    id: u32,
    debtor: u16,
    creditor: u16,
    treaty: String,
    currency: Currency,
    principal: Fixed,
    rate: Fixed,
    annuity: Fixed,
    years_left: u16,
    deferrable: Fixed,
    transfer_cap: Option<Fixed>,
    pledge: Option<Pledge>,
    contingent: Fixed,
    arrears: Fixed,
    suspended_until: i32,
}

/// The ledger of format 8 and before.
#[derive(Default, Serialize, Deserialize)]
pub(crate) struct LedgerBeforeObligations {
    debts: Vec<DebtBeforeObligations>,
    next_id: u32,
    year: i32,
}

impl From<LedgerBeforeObligations> for Ledger {
    fn from(l: LedgerBeforeObligations) -> Self {
        Ledger {
            debts: l
                .debts
                .into_iter()
                .map(|d| InterstateDebt {
                    id: d.id,
                    debtor: d.debtor,
                    creditor: d.creditor,
                    treaty: d.treaty,
                    currency: d.currency,
                    principal: d.principal,
                    rate: d.rate,
                    annuity: d.annuity,
                    years_left: d.years_left,
                    deferrable: d.deferrable,
                    transfer_cap: d.transfer_cap,
                    pledge: d.pledge,
                    contingent: d.contingent,
                    arrears: d.arrears,
                    suspended_until: d.suspended_until,
                    paid: Fixed::ZERO,
                    written_off: Fixed::ZERO,
                    status: Obligation::Open,
                })
                .collect(),
            next_id: l.next_id,
            year: l.year,
            record: false,
            closed: Vec::new(),
        }
    }
}

/// Reads a ledger written in the layout of formats 14 and before.
pub(crate) fn ledger_before_obligations<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Ledger, D::Error> {
    LedgerBeforeObligations::deserialize(d).map(Into::into)
}

impl LedgerBeforeObligations {
    /// The old layout of an open ledger (for the tests that write old saves).
    #[cfg(test)]
    pub(crate) fn of(l: &Ledger) -> Self {
        LedgerBeforeObligations {
            debts: l
                .debts
                .iter()
                .map(|d| DebtBeforeObligations {
                    id: d.id,
                    debtor: d.debtor,
                    creditor: d.creditor,
                    treaty: d.treaty.clone(),
                    currency: d.currency,
                    principal: d.principal,
                    rate: d.rate,
                    annuity: d.annuity,
                    years_left: d.years_left,
                    deferrable: d.deferrable,
                    transfer_cap: d.transfer_cap,
                    pledge: d.pledge,
                    contingent: d.contingent,
                    arrears: d.arrears,
                    suspended_until: d.suspended_until,
                })
                .collect(),
            next_id: l.next_id,
            year: l.year,
        }
    }
}

/// The ledger: `GameWorld::treaties.debts` once in the tick.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    pub debts: Vec<InterstateDebt>,
    pub next_id: u32,
    /// Year of the last service: on a new year the lines lose a year of their term.
    #[serde(default)]
    pub year: i32,
    /// The lines keep their record (`game::Switches::ledger_record`): what was paid and written
    /// off, and a closed line moves to `closed`. Off, a line that ends leaves the ledger and
    /// nothing is recorded.
    #[serde(default)]
    pub record: bool,
    /// Lines that ended (paid off, out of term, repudiated), in order of closing: the record.
    /// Kept apart so that the weekly service walks only the open lines (`debts`), however long
    /// the game.
    #[serde(default)]
    pub closed: Vec<InterstateDebt>,
}

impl HashState for InterstateDebt {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u32(self.id);
        h.write_u16(self.debtor);
        h.write_u16(self.creditor);
        h.write_str(&self.treaty);
        h.write_u8(self.currency as u8);
        self.principal.hash_state(h);
        self.rate.hash_state(h);
        self.annuity.hash_state(h);
        h.write_u16(self.years_left);
        self.deferrable.hash_state(h);
        self.transfer_cap.hash_state(h);
        h.write_u8(self.pledge.map_or(0, |p| p as u8 + 1));
        self.contingent.hash_state(h);
        self.arrears.hash_state(h);
        h.write_i64(i64::from(self.suspended_until));
        // The record enters only where there is one: off, a line hashes as it did.
        if self.paid != Fixed::ZERO || self.written_off != Fixed::ZERO || !self.is_open() {
            self.paid.hash_state(h);
            self.written_off.hash_state(h);
            let (k, y) = self.status.hash_code();
            h.write_u8(k);
            h.write_i64(i64::from(y));
        }
    }
}

impl HashState for Ledger {
    fn hash_state(&self, h: &mut StateHasher) {
        self.debts.hash_state(h);
        h.write_u32(self.next_id);
        h.write_i64(i64::from(self.year));
        if self.record || !self.closed.is_empty() {
            h.write_u8(u8::from(self.record));
            self.closed.hash_state(h);
        }
    }
}

/// One week's service of one line: paid (moved between treasuries) and deferred to arrears.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Service {
    pub paid: Fixed,
    pub deferred: Fixed,
    /// The part of `paid` that repaid principal; the rest is interest, arrears included (the
    /// balance of payments, `econ::payments`).
    pub principal: Fixed,
}

impl Ledger {
    pub fn is_empty(&self) -> bool {
        self.debts.is_empty()
    }

    /// Adds a debt, returns its id.
    pub fn create(&mut self, mut debt: InterstateDebt) -> u32 {
        debt.id = self.next_id;
        self.next_id += 1;
        self.debts.push(debt);
        self.next_id - 1
    }

    /// What `country` owes other governments, principal plus arrears.
    pub fn owed_by(&self, country: u16) -> Fixed {
        self.debts
            .iter()
            .filter(|d| d.debtor == country)
            .map(|d| d.principal + d.arrears)
            .sum()
    }

    /// What other governments owe `country`'s treasury (`Money::claims` of the borders design,
    /// as a sum of the ledger instead of a stored field).
    pub fn claims_of(&self, country: u16) -> Fixed {
        self.debts
            .iter()
            .filter(|d| d.creditor == country)
            .map(|d| d.principal + d.arrears)
            .sum()
    }

    /// One week of service, out of the treasuries (indexed by country) into the creditors'.
    /// `exchange` is each debtor's real exchange rate over parity (1: at parity): a weak currency
    /// makes the same payment cost more of the treasury, as `Money::debt_fx_local` does, and the
    /// creditor receives what left the debtor (the market's foreign debt works the same way).
    /// `revenue_week` caps the service where the line has a transfer cap; interest that passes
    /// the cap goes to arrears. A gold debt loses `world_inflation` a year (fractions, not
    /// percent); a debt in the debtor's currency loses the debtor's inflation. Money only moves
    /// between treasuries: their sum does not change.
    pub fn service_week(
        &mut self,
        treasuries: &mut [Fixed],
        revenue_week: &[Fixed],
        exchange: &[Fixed],
        inflation: &[Fixed],
        world_inflation: Fixed,
        year: i32,
    ) -> Vec<Service> {
        let mut out = Vec::with_capacity(self.debts.len());
        let weekly = |x: Fixed| x.mul_ratio(1, 52);
        let new_year = self.year != 0 && year > self.year;
        self.year = year;
        let record = self.record;
        for d in &mut self.debts {
            let mut s = Service::default();
            if new_year {
                d.years_left = d.years_left.saturating_sub(1);
            }
            if d.suspended_until < year && d.years_left > 0 {
                let interest = weekly(d.principal * d.rate);
                let scheduled = weekly(d.annuity).max(interest).min(d.principal + interest);
                let due = scheduled + d.arrears.mul_ratio(1, 52);
                let ex = exchange[d.debtor as usize].max(Fixed::EPSILON);
                let cap = d
                    .transfer_cap
                    .map(|c| (revenue_week[d.debtor as usize] * c).mul_div(Fixed::ONE, ex))
                    .unwrap_or(Fixed::MAX);
                let paid = due.min(cap).max(Fixed::ZERO);
                s.paid = paid * ex;
                s.deferred = due - paid;
                treasuries[d.debtor as usize] -= s.paid;
                treasuries[d.creditor as usize] += s.paid;
                if record {
                    d.paid += paid;
                }
                // The schedule first (interest, then principal), then the arrears. Interest not
                // paid goes to arrears; amortization not paid stays in the principal.
                let on_schedule = paid.min(scheduled);
                let on_interest = on_schedule.min(interest);
                s.principal = ((on_schedule - on_interest) * ex).min(s.paid);
                d.principal = (d.principal - (on_schedule - on_interest)).max(Fixed::ZERO);
                d.arrears += interest - on_interest;
                d.arrears = (d.arrears - (paid - on_schedule)).max(Fixed::ZERO);
            }
            let erosion = match d.currency {
                Currency::Reference | Currency::Creditor => world_inflation,
                Currency::Debtor => inflation[d.debtor as usize],
            }
            .max(Fixed::ZERO);
            d.principal -= weekly(d.principal * erosion);
            out.push(s);
        }
        out
    }

    /// Moves the lines still on their treaty's schedule to the payment of `step`. A line whose
    /// payment an agreement changed left the schedule and stays as agreed.
    pub fn step_annuity(&mut self, step: &AnnuityStep) {
        for d in &mut self.debts {
            if d.treaty == step.treaty && step.before.contains(&d.annuity) {
                d.annuity = step.annuity;
            }
        }
    }

    /// Yearly service `debtor` owes on its lines in force, reference units (for the default
    /// limit of `econ::money`).
    pub fn yearly_service(&self, debtor: u16, year: i32) -> Fixed {
        self.debts
            .iter()
            .filter(|d| d.debtor == debtor && d.suspended_until < year && d.years_left > 0)
            .map(|d| {
                let interest = d.principal * d.rate;
                d.annuity.max(interest).min(d.principal + interest) + d.arrears
            })
            .sum()
    }

    /// Default of `debtor`: `share` of every line it owes is written off. Returns the loss of
    /// each creditor, by country.
    pub fn haircut(&mut self, debtor: u16, share: Fixed) -> BTreeMap<u16, Fixed> {
        let mut lost = BTreeMap::new();
        let record = self.record;
        for d in self.debts.iter_mut().filter(|d| d.debtor == debtor) {
            let cut = (d.principal + d.arrears) * share;
            let from_arrears = cut.min(d.arrears);
            d.arrears -= from_arrears;
            d.principal -= cut - from_arrears;
            if record {
                d.written_off += cut;
            }
            *lost.entry(d.creditor).or_insert(Fixed::ZERO) += cut;
        }
        lost
    }

    /// `annexed` joins `into`: its lines pass to `into`, as debtor and as creditor; a line that
    /// ends owed by `into` to itself disappears from both sides at once.
    pub fn on_annex(&mut self, annexed: u16, into: u16) {
        for d in &mut self.debts {
            if d.debtor == annexed {
                d.debtor = into;
            }
            if d.creditor == annexed {
                d.creditor = into;
            }
        }
        self.debts.retain(|d| d.debtor != d.creditor);
    }

    /// Lines that end in `year`: paid off, or out of years with nothing in arrears. They close
    /// and stay as the record; what principal the term left is written off (the erosion of a
    /// schedule that outran its principal, or a line served to its end).
    pub fn settle(&mut self, year: i32) {
        if !self.record {
            // Without the record, as before: a line that ends leaves both sides at once.
            self.debts.retain(|d| {
                d.principal + d.arrears > Fixed::ZERO
                    && (d.years_left > 0 || d.arrears > Fixed::ZERO)
            });
            return;
        }
        let mut i = 0;
        while i < self.debts.len() {
            let d = &self.debts[i];
            let done = d.principal + d.arrears <= Fixed::ZERO
                || (d.years_left == 0 && d.arrears <= Fixed::ZERO);
            if done {
                let mut d = self.debts.remove(i);
                d.written_off += d.principal.max(Fixed::ZERO);
                d.principal = Fixed::ZERO;
                d.status = Obligation::Closed { year };
                self.closed.push(d);
            } else {
                i += 1;
            }
        }
    }

    /// `debtor` repudiates line `id`: the whole of it is written off at once and the line closes
    /// as repudiated. Returns the creditor and its loss; `None` if the line is not `debtor`'s
    /// or not open. Both sides of the line go together, so the ledger still sums to zero.
    pub fn repudiate(&mut self, id: u32, debtor: u16, year: i32) -> Option<(u16, Fixed)> {
        let i = self
            .debts
            .iter()
            .position(|d| d.id == id && d.debtor == debtor)?;
        let mut d = self.debts.remove(i);
        let loss = d.principal + d.arrears;
        let creditor = d.creditor;
        if self.record {
            d.written_off += loss;
            d.principal = Fixed::ZERO;
            d.arrears = Fixed::ZERO;
            d.status = Obligation::Repudiated { year };
            self.closed.push(d);
        }
        Some((creditor, loss))
    }
}

// ---------------------------------------------------------------------------------------------
// Recognition
// ---------------------------------------------------------------------------------------------

/// Who does not recognise whom. Only the exceptions are kept: in 1925 nearly everyone recognises
/// everyone (owner's decision 4). A country that is not recognised is not a stored state: it is
/// the share of the world that recognises it ([`Recognition::recognised_by_share`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recognition {
    /// `(from, to)`: `from` does not recognise `to`. Country indices.
    pub withheld: BTreeSet<(u16, u16)>,
}

impl HashState for Recognition {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.withheld.len());
        for (a, b) in &self.withheld {
            h.write_u16(*a);
            h.write_u16(*b);
        }
    }
}

impl Recognition {
    pub fn is_empty(&self) -> bool {
        self.withheld.is_empty()
    }

    pub fn recognises(&self, from: u16, to: u16) -> bool {
        from == to || !self.withheld.contains(&(from, to))
    }

    /// Both recognise each other: the condition for any clause but recognition itself and
    /// one-off exchanges.
    pub fn mutual(&self, a: u16, b: u16) -> bool {
        self.recognises(a, b) && self.recognises(b, a)
    }

    pub fn grant(&mut self, from: u16, to: u16) {
        self.withheld.remove(&(from, to));
    }

    pub fn withhold(&mut self, from: u16, to: u16) {
        if from != to {
            self.withheld.insert((from, to));
        }
    }

    /// Share of the world's GDP, other than its own, held by the countries that recognise `to`.
    pub fn recognised_by_share(&self, to: u16, gdp: &[Fixed]) -> Fixed {
        let mut all = Fixed::ZERO;
        let mut yes = Fixed::ZERO;
        for (i, g) in gdp.iter().enumerate() {
            let i = i as u16;
            if i == to {
                continue;
            }
            all += *g;
            if self.recognises(i, to) {
                yes += *g;
            }
        }
        if all > Fixed::ZERO {
            yes / all
        } else {
            Fixed::ONE
        }
    }

    /// A country is born (`borders::Secede`): recognised only by the signatories of the treaty
    /// that made it (none when it leaves by a movement), under the decided policy.
    pub fn on_new_country(
        &mut self,
        new: u16,
        countries: u16,
        signatories: &[u16],
        policy: RecognitionDefault,
    ) {
        if policy == RecognitionDefault::Everyone {
            return;
        }
        for c in 0..countries {
            if c != new && !signatories.contains(&c) {
                self.withhold(c, new);
            }
        }
    }

    /// `annexed` is gone: the pairs that named it go with it.
    pub fn on_annex(&mut self, annexed: u16) {
        self.withheld
            .retain(|(a, b)| *a != annexed && *b != annexed);
    }
}

/// Whether a clause may be signed between two governments that do not recognise each other:
/// only recognition itself and the one-off exchanges (a payment, a cession, a debt) may.
pub fn allowed_without_recognition(kind: &ClauseKind, cat: &ClauseCatalogue) -> bool {
    matches!(kind, ClauseKind::Recognition { .. }) || cat.get(kind.key()).is_some_and(|d| d.once)
}

/// The clauses of `proposal` that recognition forbids: `(clause, giver, receiver)` for each pair
/// of a giver and a receiver that do not recognise each other. `index` turns a tag into the
/// country index.
pub fn recognition_conflicts(
    proposal: &Proposal,
    rec: &Recognition,
    cat: &ClauseCatalogue,
    index: impl Fn(&str) -> Option<u16>,
) -> Vec<(usize, Tag, Tag)> {
    let mut out = Vec::new();
    for (ci, c) in proposal.clauses.iter().enumerate() {
        if allowed_without_recognition(&c.kind, cat) {
            continue;
        }
        for g in side_members(&c.giver, proposal) {
            for r in side_members(&c.receiver, proposal) {
                if g == r {
                    continue;
                }
                if let (Some(a), Some(b)) = (index(g), index(r))
                    && !rec.mutual(a, b)
                {
                    out.push((ci, g.to_string(), r.to_string()));
                }
            }
        }
    }
    out
}

/// Who did not recognise whom on the start date, `data/scenario/1925/recognition.ron`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecognitionFile {
    pub start_date: String,
    pub withheld: Vec<Withheld>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Withheld {
    /// The country not recognised.
    pub to: Tag,
    /// Who withholds recognition: these countries, or everyone but `except`.
    pub by: WithheldBy,
    /// When the history granted it: a reference for the scorecard, never a script.
    #[serde(default)]
    pub until: Option<String>,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum WithheldBy {
    Countries(Vec<Tag>),
    AllExcept(Vec<Tag>),
}

impl RecognitionFile {
    /// The recognition state on the start date.
    pub fn start(
        &self,
        countries: &crate::scenario::CountriesFile,
        policy: &Policy,
    ) -> Recognition {
        let mut rec = Recognition::default();
        if policy.recognition_default == RecognitionDefault::Everyone {
            return rec;
        }
        let index = |t: &str| {
            countries
                .countries
                .iter()
                .position(|c| c.tag == t)
                .map(|i| i as u16)
        };
        for w in &self.withheld {
            let Some(to) = index(&w.to) else { continue };
            match &w.by {
                WithheldBy::Countries(list) => {
                    for f in list.iter().filter_map(|t| index(t)) {
                        rec.withhold(f, to);
                    }
                }
                WithheldBy::AllExcept(except) => {
                    for (i, c) in countries.countries.iter().enumerate() {
                        if !except.contains(&c.tag) {
                            rec.withhold(i as u16, to);
                        }
                    }
                }
            }
        }
        rec
    }

    pub fn validate(&self, countries: &crate::scenario::CountriesFile) -> Result<(), Vec<String>> {
        let tags: BTreeSet<&str> = countries.countries.iter().map(|c| c.tag.as_str()).collect();
        let mut errors = Vec::new();
        for w in &self.withheld {
            let at = format!("recognition of {}", w.to);
            let named = match &w.by {
                WithheldBy::Countries(l) | WithheldBy::AllExcept(l) => l,
            };
            for t in std::iter::once(&w.to).chain(named) {
                if !tags.contains(t.as_str()) {
                    errors.push(format!("{at}: unknown tag {t}"));
                }
            }
            if matches!(&w.by, WithheldBy::Countries(l) if l.is_empty()) {
                errors.push(format!("{at}: nobody withholds"));
            }
            if w.source.trim().is_empty() {
                errors.push(format!("{at}: no source"));
            }
            if let Some(u) = &w.until
                && !crate::diplomacy::is_iso_date(u)
            {
                errors.push(format!("{at}: bad date {u}"));
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

/// The diplomatic state of the world that is not money: recognition now; agreements in force,
/// proposals and the memory of breaches as they enter the tick. `GameWorld::treaties`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreatyState {
    pub recognition: Recognition,
    /// The agreements in force signed in play, in order of signature, with the clauses that
    /// hold while they are in force (`treaty_exec::queue` writes them).
    pub agreements: Vec<Agreement>,
    /// Agreements that ended, in order of ending: the record, apart from those in force.
    pub ended: Vec<Agreement>,
    pub next_agreement: u32,
    /// Breaches of clauses in force, in order (section 9.1 of the design).
    pub breaches: Vec<Breach>,
    /// What each breach gave the parties it harmed (9.3): a cause against the one who broke.
    pub causes: Vec<Cause>,
    /// The memory of each country's breaches (9.4), by kind of clause, in reference units: what
    /// its broken promises were worth, losing a tenth a year. Kept only with
    /// `Switches::reputation` (`reputation_on`).
    pub reputation: BTreeMap<Tag, Reputation>,
    /// Breaches raise the reputation (`Switches::reputation`, off; set when the world is made).
    pub reputation_on: bool,
    /// The negotiation table: proposals open and closed (`treaty_table`).
    pub table: crate::treaty_table::Table,
}

/// What a country's broken promises weigh, by kind (owner's decision P1, 2026-11-18): `security`
/// for the clauses of war ([`is_security`]), `general` for the others. The debt of the ledger
/// keeps its own memory (`Money::default_history`). Reference units; a promise is discounted by
/// this over the promiser's yearly GDP (`evaluate`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reputation {
    pub general: Fixed,
    pub security: Fixed,
}

impl HashState for Reputation {
    fn hash_state(&self, h: &mut StateHasher) {
        self.general.hash_state(h);
        self.security.hash_state(h);
    }
}

/// The clauses whose breach weighs on the security reputation (owner's decision P1): defence,
/// offence, neutrality, non-aggression, consultation, border guarantee and troops quota.
pub fn is_security(kind: &ClauseKind) -> bool {
    matches!(
        kind,
        ClauseKind::Defence
            | ClauseKind::Offence { .. }
            | ClauseKind::Neutrality
            | ClauseKind::NonAggression
            | ClauseKind::Consultation
            | ClauseKind::BorderGuarantee
            | ClauseKind::TroopsQuota
    )
}

impl TreatyState {
    pub fn is_empty(&self) -> bool {
        self.recognition.is_empty() && self.next_agreement == 0 && self.table.is_empty()
    }

    /// Records a signed agreement; returns its id.
    pub fn sign(&mut self, mut a: Agreement) -> u32 {
        let id = self.next_agreement;
        a.id = id;
        self.next_agreement += 1;
        self.agreements.push(a);
        id
    }

    /// The agreements in force of 1925 (`diplomacy.ron`, the treaties in force on the start
    /// date that have clauses), with their continuous clauses; the one-off clauses acted before
    /// the start. The parties of the strong side (`senior`) are side A; of an even treaty, all
    /// are side A. The ends written in the file (`until`) are history, not a script; with `terms`
    /// (`game::Switches::treaty_terms`) each clause takes the end already fixed on the start date
    /// (`term_end`), if its own is not sooner.
    pub fn seed_1925(
        &mut self,
        diplomacy: &crate::diplomacy::DiplomacyFile,
        cat: &ClauseCatalogue,
        terms: bool,
    ) {
        for t in diplomacy.treaties_on(&diplomacy.start_date) {
            if let Some(a) = Agreement::of_treaty(t, cat, terms) {
                self.sign(a);
            }
        }
    }

    /// Ends agreement `id` in `year` and moves it to `ended` (a denunciation).
    pub fn end(&mut self, id: u32, year: i32) {
        if let Some(i) = self.agreements.iter().position(|a| a.id == id) {
            let mut a = self.agreements.remove(i);
            a.status = AgreementStatus::Ended { year };
            self.ended.push(a);
        }
    }

    /// The agreements whose every clause has passed its own end on `date` (ISO): nothing binds
    /// the parties any more. In the order of the agreements.
    pub fn lapsed(&self, date: &str) -> Vec<u32> {
        self.agreements
            .iter()
            .filter(|a| {
                !a.kept.is_empty()
                    && a.kept
                        .iter()
                        .all(|c| c.until.as_deref().is_some_and(|u| u <= date))
            })
            .map(|a| a.id)
            .collect()
    }

    /// Pairs of countries bound by a customs union in force on `date` (ISO): an agreement in
    /// force with a `CustomsUnion` clause, its giver and receiver resolved by
    /// [`Agreement::side`], the clause's `until` not passed and the pair not broken between
    /// them (a breach of the agreement by one owed to the other suspends the pair, 9.2; the
    /// other members keep their union). Indices into `tags`, both orders, sorted,
    /// each once; in a union of several parties every pair of members. For the trade's rule on
    /// what crosses a border inside a union. Reads only: build it once a month, not per good.
    pub fn customs_unions(&self, tags: &[Tag], date: &str) -> Vec<(u16, u16)> {
        let index = |t: &str| tags.iter().position(|x| x == t).map(|i| i as u16);
        let mut out = Vec::new();
        for a in &self.agreements {
            for c in &a.kept {
                if !matches!(c.kind, ClauseKind::CustomsUnion) {
                    continue;
                }
                if c.until.as_deref().is_some_and(|u| u <= date) {
                    continue;
                }
                let givers = a.side(&c.giver);
                let receivers = a.side(&c.receiver);
                for g in &givers {
                    for r in &receivers {
                        if g == r || self.broken_between(a.id, g, r) {
                            continue;
                        }
                        if let (Some(x), Some(y)) = (index(g), index(r)) {
                            out.push((x, y));
                            out.push((y, x));
                        }
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Whether `giver` recognises the present border of `receiver` by an agreement in force
    /// (`Recognition` with `border`) that neither broke against the other. A clause with an end
    /// of its own is no lasting recognition and does not count.
    pub fn recognises_border(&self, giver: &str, receiver: &str) -> bool {
        giver != receiver
            && self.agreements.iter().any(|a| {
                a.kept.iter().any(|c| {
                    matches!(c.kind, ClauseKind::Recognition { border: true })
                        && c.until.is_none()
                        && a.side(&c.giver).contains(&giver)
                        && a.side(&c.receiver).contains(&receiver)
                }) && !self.broken_between(a.id, giver, receiver)
            })
    }

    /// Whether one of `x` and `y` broke agreement `agreement` against the other (9.2, by pair).
    fn broken_between(&self, agreement: u32, x: &str, y: &str) -> bool {
        self.breaches.iter().any(|b| {
            b.agreement == agreement
                && ((b.by == x && b.harmed.iter().any(|h| h == y))
                    || (b.by == y && b.harmed.iter().any(|h| h == x)))
        })
    }

    /// The tariff relations of the agreements in force on `date`, for the trade: a customs
    /// union both ways ([`TreatyState::customs_unions`]), a preference and a cap from giver to
    /// receiver, the clause's `until` not passed and the pair not broken between them. A frozen
    /// tariff (`TariffCap { rate: None }`) treats every partner alike and is not listed.
    /// Indices into `tags`, in the order of the agreements and their clauses.
    pub fn tariff_relations(&self, tags: &[Tag], date: &str) -> Vec<TariffLink> {
        let index = |t: &str| tags.iter().position(|x| x == t).map(|i| i as u16);
        let mut out = Vec::new();
        for a in &self.agreements {
            for c in &a.kept {
                let rule = match &c.kind {
                    ClauseKind::CustomsUnion => TariffTerm::Union,
                    ClauseKind::TariffPreference { margin } => TariffTerm::Margin(*margin),
                    ClauseKind::TariffCap { rate: Some(r) } => TariffTerm::Cap(*r),
                    _ => continue,
                };
                if c.until.as_deref().is_some_and(|u| u <= date) {
                    continue;
                }
                for g in a.side(&c.giver) {
                    for r in a.side(&c.receiver) {
                        if g == r || self.broken_between(a.id, g, r) {
                            continue;
                        }
                        let (Some(gi), Some(ri)) = (index(g), index(r)) else {
                            continue;
                        };
                        out.push(TariffLink {
                            giver: gi,
                            receiver: ri,
                            rule,
                        });
                        if rule == TariffTerm::Union {
                            out.push(TariffLink {
                                giver: ri,
                                receiver: gi,
                                rule,
                            });
                        }
                    }
                }
            }
        }
        out
    }

    /// Who leads each customs union in force on `date`: (member, senior) for every member of an
    /// agreement with a strong side (`side_b` not empty) whose `CustomsUnion` clause counts in
    /// [`TreatyState::customs_unions`]; the senior is the first of side A (Switzerland for
    /// Liechtenstein, France for Monaco and the Saar). A union of equals has no senior and is
    /// not listed. Indices into `tags`, sorted, each once.
    pub fn customs_union_seniors(&self, tags: &[Tag], date: &str) -> Vec<(u16, u16)> {
        let pairs = self.customs_unions(tags, date);
        let index = |t: &str| tags.iter().position(|x| x == t).map(|i| i as u16);
        let mut out = Vec::new();
        for a in self.agreements.iter().filter(|a| !a.side_b.is_empty()) {
            let Some(head) = a.side_a.first().and_then(|t| index(t)) else {
                continue;
            };
            if !a
                .kept
                .iter()
                .any(|c| matches!(c.kind, ClauseKind::CustomsUnion))
            {
                continue;
            }
            for m in a.side_b.iter().filter_map(|t| index(t)) {
                if pairs.binary_search(&(m, head)).is_ok() {
                    out.push((m, head));
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// An agreement in force by id.
    pub fn in_force(&self, id: u32) -> Option<&Agreement> {
        self.agreements.iter().find(|a| a.id == id)
    }

    /// `by` breaks clause `clause` (its index in `Agreement::kept`) of agreement `agreement`, on
    /// `date`, worth `value` (reference units: what the harmed parties lose by it). Records the
    /// breach (9.1) and gives each party the clause was owed to a cause against `by`, the value
    /// shared among them (9.3). `None`, and nothing recorded, when the agreement is not in
    /// force, the clause does not exist, `by` does not give it, or nobody else receives it. A
    /// breach of a clause already suspended for `by` ([`TreatyState::suspended`]) is not a
    /// breach: ask first. Reputation (9.4) reads these breaches once the owner decides its form.
    pub fn record_breach(
        &mut self,
        agreement: u32,
        clause: usize,
        by: &str,
        value: Fixed,
        date: Date,
        cause: BreachCause,
    ) -> Option<u32> {
        let a = self.in_force(agreement)?;
        let c = a.kept.get(clause)?;
        if !a.side(&c.giver).contains(&by) {
            return None;
        }
        let security = is_security(&c.kind);
        let harmed: Vec<Tag> = a
            .side(&c.receiver)
            .into_iter()
            .filter(|t| *t != by)
            .map(str::to_owned)
            .collect();
        if harmed.is_empty() {
            return None;
        }
        Some(self.add_breach(
            agreement,
            clause as u16,
            by,
            harmed,
            security,
            value,
            date,
            cause,
        ))
    }

    /// `by`, an overlord, leaves `subject` alone in a war (`Switches::overlord_defends`): a breach
    /// of a security promise like any other, recorded under `bond` for want of an agreement.
    pub fn record_broken_bond(
        &mut self,
        bond: u32,
        by: &str,
        subject: Tag,
        value: Fixed,
        date: Date,
        cause: BreachCause,
    ) -> Option<u32> {
        (subject != by)
            .then(|| self.add_breach(bond, 0, by, vec![subject], true, value, date, cause))
    }

    #[allow(clippy::too_many_arguments)]
    fn add_breach(
        &mut self,
        agreement: u32,
        clause: u16,
        by: &str,
        harmed: Vec<Tag>,
        security: bool,
        value: Fixed,
        date: Date,
        cause: BreachCause,
    ) -> u32 {
        let id = self.breaches.last().map_or(0, |b| b.id + 1);
        let share = value.max(Fixed::ZERO).mul_ratio(1, harmed.len() as i64);
        for h in &harmed {
            self.causes.push(Cause {
                holder: h.clone(),
                against: by.to_owned(),
                value: share,
                breach: id,
            });
        }
        self.breaches.push(Breach {
            id,
            agreement,
            clause,
            by: by.to_owned(),
            harmed,
            value: value.max(Fixed::ZERO),
            date,
            cause,
        });
        // 9.4: the breach weighs on the reputation of its kind.
        if self.reputation_on {
            let r = self.reputation.entry(by.to_owned()).or_default();
            if security {
                r.security += value.max(Fixed::ZERO);
            } else {
                r.general += value.max(Fixed::ZERO);
            }
        }
        id
    }

    /// H4 (HR2): a demand without a casus belli weighs on the general reputation of `by`, as a
    /// breach of that value would; nothing while the reputation is not kept.
    pub fn pretext(&mut self, by: &str, value: Fixed) {
        if self.reputation_on && value.is_positive() {
            self.reputation.entry(by.to_owned()).or_default().general += value;
        }
    }

    /// A year of forgetting: every reputation loses `decay` (a fraction; 10 %, `Weights`).
    pub fn decay_reputation(&mut self, decay: Fixed) {
        for r in self.reputation.values_mut() {
            r.general -= r.general * decay;
            r.security -= r.security * decay;
        }
        self.reputation
            .retain(|_, r| r.general > Fixed::ZERO || r.security > Fixed::ZERO);
    }

    /// A change of regime in `tag` halves its security reputation (owner's decision P3,
    /// Gibler 2008: the memory of an alliance clings to who governs).
    pub fn new_regime(&mut self, tag: &str) {
        if let Some(r) = self.reputation.get_mut(tag) {
            r.security = r.security.mul_ratio(1, 2);
        }
    }

    /// Whether clause `clause` of `agreement` is suspended for `by`: another party broke a
    /// clause of the same agreement owed to `by` before, and the harmed party may suspend what it
    /// gives in return (9.2; the Vienna Convention of 1969, art. 60). Not honouring a suspended
    /// clause is not a breach (Italy in 1939, after Germany broke the consultation of the Pact of
    /// Steel). DESIGN CHOICE: the suspension is automatic; choosing it is for the negotiation.
    pub fn suspended(&self, agreement: u32, clause: usize, by: &str) -> bool {
        let Some(a) = self.in_force(agreement) else {
            return false;
        };
        if a.kept.get(clause).is_none() {
            return false;
        }
        self.breaches
            .iter()
            .any(|b| b.agreement == agreement && b.by != by && b.harmed.iter().any(|h| h == by))
    }

    /// The causes `holder` has against `against`, summed (what the crisis reads as a casus
    /// belli).
    pub fn cause(&self, holder: &str, against: &str) -> Fixed {
        self.causes
            .iter()
            .filter(|c| c.holder == holder && c.against == against)
            .map(|c| c.value)
            .sum()
    }

    /// What the agreements in force ask of third parties when `attacker` goes to war against
    /// `attacked`: who must join each side, who must stay out, and whether the attacker itself
    /// breaks a non-aggression clause. In the order of the agreements and their clauses.
    pub fn duties(&self, attacker: &str, attacked: &str) -> Vec<Duty> {
        let mut out = Vec::new();
        for a in &self.agreements {
            for (i, c) in a.kept.iter().enumerate() {
                let givers = a.side(&c.giver);
                let receivers = a.side(&c.receiver);
                let mut push = |party: &str, kind: DutyKind| {
                    out.push(Duty {
                        agreement: a.id,
                        clause: i as u16,
                        party: party.to_owned(),
                        kind,
                    })
                };
                let third = |g: &str| g != attacker && g != attacked;
                match &c.kind {
                    ClauseKind::Defence | ClauseKind::BorderGuarantee
                        if receivers.contains(&attacked) =>
                    {
                        for g in givers.iter().copied().filter(|g| third(g)) {
                            push(g, DutyKind::JoinDefender);
                        }
                    }
                    ClauseKind::Offence { against }
                        if receivers.contains(&attacker)
                            && (against.is_empty() || against.iter().any(|t| t == attacked)) =>
                    {
                        for g in givers.iter().copied().filter(|g| third(g)) {
                            push(g, DutyKind::JoinAttacker);
                        }
                    }
                    ClauseKind::Neutrality
                        if receivers.contains(&attacked) || receivers.contains(&attacker) =>
                    {
                        for g in givers.iter().copied().filter(|g| third(g)) {
                            push(g, DutyKind::StayOut);
                        }
                    }
                    ClauseKind::NonAggression
                        if givers.contains(&attacker) && receivers.contains(&attacked) =>
                    {
                        push(attacker, DutyKind::NotAttack);
                    }
                    _ => {}
                }
            }
        }
        out
    }

    /// The term runs out in `year`: an agreement with a fixed term ends on the anniversary of
    /// its signature (no tacit renewal yet) and moves to `ended`.
    pub fn expire(&mut self, year: i32) {
        let mut i = 0;
        while i < self.agreements.len() {
            let a = &self.agreements[i];
            if a.term_years
                .is_some_and(|t| year >= a.signed + i32::from(t))
            {
                let mut a = self.agreements.remove(i);
                a.status = AgreementStatus::Ended { year };
                self.ended.push(a);
            } else {
                i += 1;
            }
        }
    }
}

/// One tariff relation of an agreement in force ([`TreatyState::tariff_relations`]): the tariff
/// `giver` charges on `receiver`'s goods follows `rule`. Indices into the caller's tags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TariffLink {
    pub giver: u16,
    pub receiver: u16,
    pub rule: TariffTerm,
}

/// What a tariff clause does to the giver's tariff on the receiver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TariffTerm {
    /// No tariff (customs union).
    Union,
    /// The tariff lowered by this margin (preference).
    Margin(Fixed),
    /// The tariff at most this rate (cap).
    Cap(Fixed),
}

impl TariffTerm {
    /// The giver's tariff `t` under this term, as the trade applies it
    /// (`econ::trade::PairRules::apply`): none in a union, less the margin but never below zero,
    /// at most the cap.
    pub fn apply(self, t: Fixed) -> Fixed {
        match self {
            TariffTerm::Union => Fixed::ZERO,
            TariffTerm::Margin(m) => (t - m).max(Fixed::ZERO),
            TariffTerm::Cap(c) => t.min(c),
        }
    }
}

/// One breach of a clause in force (9.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Breach {
    pub id: u32,
    pub agreement: u32,
    /// Index of the clause in `Agreement::kept`.
    pub clause: u16,
    pub by: Tag,
    /// The parties the clause was owed to, who hold a cause for it.
    pub harmed: Vec<Tag>,
    /// What the harmed lose by it, reference units.
    pub value: Fixed,
    pub date: Date,
    pub cause: BreachCause,
}

/// What failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BreachCause {
    /// A call of defence (or offence) not answered in war `war` (`war::War::id`).
    CallUnanswered { war: u32 },
    /// The service of a debt of the agreement not paid.
    ServiceUnpaid,
    /// The monthly test of a continuous clause failed (a tariff above the cap, troops in a
    /// demilitarized zone).
    TestFailed,
    /// The debtor denounced a debt of the agreement (`Ledger::repudiate`).
    Repudiated,
    /// A war started against a party promised non-aggression.
    Attacked { war: u32 },
    /// The agreement denounced without the notice it asks for (`treaty_table`).
    Denounced,
}

/// A cause one party holds against another for a breach (9.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cause {
    pub holder: Tag,
    pub against: Tag,
    pub value: Fixed,
    pub breach: u32,
}

/// What an agreement in force asks of a party when a war starts ([`TreatyState::duties`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Duty {
    pub agreement: u32,
    pub clause: u16,
    pub party: Tag,
    pub kind: DutyKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DutyKind {
    /// Defence or border guarantee: go to war beside the attacked.
    JoinDefender,
    /// Offence: go to war beside the attacker.
    JoinAttacker,
    /// Neutrality: help neither the partner's enemy.
    StayOut,
    /// Non-aggression: the attacker itself breaks it by attacking.
    NotAttack,
}

impl HashState for Breach {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u32(self.id);
        h.write_u32(self.agreement);
        h.write_u16(self.clause);
        h.write_str(&self.by);
        h.write_len(self.harmed.len());
        for t in &self.harmed {
            h.write_str(t);
        }
        self.value.hash_state(h);
        self.date.hash_state(h);
        let (k, w) = match self.cause {
            BreachCause::CallUnanswered { war } => (0, war),
            BreachCause::ServiceUnpaid => (1, 0),
            BreachCause::TestFailed => (2, 0),
            BreachCause::Repudiated => (3, 0),
            BreachCause::Attacked { war } => (4, war),
            BreachCause::Denounced => (5, 0),
        };
        h.write_u8(k);
        h.write_u32(w);
    }
}

impl HashState for Cause {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_str(&self.holder);
        h.write_str(&self.against);
        self.value.hash_state(h);
        h.write_u32(self.breach);
    }
}

/// The treaty state of format 24: the reputation, no negotiation table.
#[derive(Default, Serialize, Deserialize)]
pub(crate) struct TreatyStateBeforeTable {
    recognition: Recognition,
    agreements: Vec<Agreement>,
    ended: Vec<Agreement>,
    next_agreement: u32,
    breaches: Vec<Breach>,
    causes: Vec<Cause>,
    reputation: BTreeMap<Tag, Reputation>,
    reputation_on: bool,
}

impl From<TreatyStateBeforeTable> for TreatyState {
    fn from(t: TreatyStateBeforeTable) -> Self {
        TreatyState {
            recognition: t.recognition,
            agreements: t.agreements,
            ended: t.ended,
            next_agreement: t.next_agreement,
            breaches: t.breaches,
            causes: t.causes,
            reputation: t.reputation,
            reputation_on: t.reputation_on,
            ..Default::default()
        }
    }
}

/// The treaty state of format 22: breaches and causes, no reputation.
#[derive(Default, Serialize, Deserialize)]
pub(crate) struct TreatyStateBeforeReputation {
    recognition: Recognition,
    agreements: Vec<Agreement>,
    ended: Vec<Agreement>,
    next_agreement: u32,
    breaches: Vec<Breach>,
    causes: Vec<Cause>,
}

impl From<TreatyStateBeforeReputation> for TreatyState {
    fn from(t: TreatyStateBeforeReputation) -> Self {
        TreatyState {
            recognition: t.recognition,
            agreements: t.agreements,
            ended: t.ended,
            next_agreement: t.next_agreement,
            breaches: t.breaches,
            causes: t.causes,
            ..Default::default()
        }
    }
}

/// The treaty state of formats 16 to 21: no breaches nor causes.
#[derive(Default, Serialize, Deserialize)]
pub(crate) struct TreatyStateBeforeBreaches {
    recognition: Recognition,
    agreements: Vec<Agreement>,
    ended: Vec<Agreement>,
    next_agreement: u32,
}

impl From<TreatyStateBeforeBreaches> for TreatyState {
    fn from(t: TreatyStateBeforeBreaches) -> Self {
        TreatyState {
            recognition: t.recognition,
            agreements: t.agreements,
            ended: t.ended,
            next_agreement: t.next_agreement,
            ..Default::default()
        }
    }
}

/// The treaty state of format 8: recognition only.
#[derive(Default, Serialize, Deserialize)]
pub(crate) struct TreatyStateBeforeAgreements {
    pub(crate) recognition: Recognition,
}

impl From<TreatyStateBeforeAgreements> for TreatyState {
    fn from(t: TreatyStateBeforeAgreements) -> Self {
        TreatyState {
            recognition: t.recognition,
            ..Default::default()
        }
    }
}

/// A signed agreement: its parties, its term, and what of it still holds. The one-off clauses
/// (territory, debt, payment, revision) acted on signature and are in the ledger and the border
/// record; `kept` are the clauses that hold while it is in force, read with `Senior` as
/// `side_a` and `Junior` as `side_b`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agreement {
    pub id: u32,
    /// The key its debt lines carry (`InterstateDebt::treaty`).
    pub key: String,
    pub side_a: Vec<Tag>,
    pub side_b: Vec<Tag>,
    /// Year of signature.
    pub signed: i32,
    pub term_years: Option<u16>,
    pub notice_years: u16,
    pub kept: Vec<Clause>,
    pub status: AgreementStatus,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgreementStatus {
    #[default]
    InForce,
    /// The term ran out, or every party denounced it.
    Ended { year: i32 },
}

impl HashState for Agreement {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u32(self.id);
        h.write_str(&self.key);
        h.write_len(self.side_a.len());
        for t in &self.side_a {
            h.write_str(t);
        }
        h.write_len(self.side_b.len());
        for t in &self.side_b {
            h.write_str(t);
        }
        h.write_i64(i64::from(self.signed));
        h.write_u16(self.term_years.map_or(0, |y| y + 1));
        h.write_u16(self.notice_years);
        // The clauses are data with many shapes: their saved bytes are their state.
        let bytes = laplace_schelling::save::encode_snapshot(&self.kept).unwrap_or_default();
        h.write_bytes(&bytes);
        match self.status {
            AgreementStatus::InForce => h.write_u8(0),
            AgreementStatus::Ended { year } => {
                h.write_u8(1);
                h.write_i64(i64::from(year));
            }
        }
    }
}

impl HashState for TreatyState {
    fn hash_state(&self, h: &mut StateHasher) {
        self.recognition.hash_state(h);
        // Worlds without agreements keep the hash of the recognition alone.
        if self.next_agreement > 0 {
            self.agreements.hash_state(h);
            self.ended.hash_state(h);
            h.write_u32(self.next_agreement);
        }
        // Worlds without breaches keep their hash.
        if !self.breaches.is_empty() {
            self.breaches.hash_state(h);
            self.causes.hash_state(h);
        }
        // And worlds with nothing on the table.
        if !self.table.is_empty() {
            let bytes = laplace_schelling::save::encode_snapshot(&self.table).unwrap_or_default();
            h.write_bytes(&bytes);
        }
        // And worlds without a reputation kept.
        if self.reputation_on || !self.reputation.is_empty() {
            h.write_u8(u8::from(self.reputation_on));
            h.write_len(self.reputation.len());
            for (t, r) in &self.reputation {
                h.write_str(t);
                r.hash_state(h);
            }
        }
    }
}

impl Agreement {
    /// The agreement a treaty of `diplomacy.ron` is, or `None` without a continuous clause. With
    /// `terms`, see [`TreatyState::seed_1925`].
    pub fn of_treaty(
        t: &crate::diplomacy::Treaty,
        cat: &ClauseCatalogue,
        terms: bool,
    ) -> Option<Self> {
        let mut kept: Vec<Clause> = t
            .clauses
            .iter()
            .filter(|c| cat.get(c.kind.key()).is_some_and(|d| !d.once))
            .cloned()
            .collect();
        if kept.is_empty() {
            return None;
        }
        if terms && let Some(end) = &t.term_end {
            for c in &mut kept {
                if c.until.as_ref().is_none_or(|u| u > end) {
                    c.until = Some(end.clone());
                }
            }
        }
        let (side_a, side_b) = if t.senior.is_empty() {
            (t.parties.clone(), Vec::new())
        } else {
            let rest = t
                .parties
                .iter()
                .filter(|p| !t.senior.contains(p))
                .cloned()
                .collect();
            (t.senior.clone(), rest)
        };
        Some(Self {
            id: 0,
            key: t.key.clone(),
            side_a,
            side_b,
            signed: t.signed.get(..4).and_then(|y| y.parse().ok()).unwrap_or(0),
            term_years: None,
            notice_years: 0,
            kept,
            status: AgreementStatus::InForce,
        })
    }

    /// The treaties signed by the start date that enter into force after it, with that date
    /// (`game::Switches::signed_treaties_enter`). One signed later is history, not a script.
    pub fn entering(
        diplomacy: &crate::diplomacy::DiplomacyFile,
        cat: &ClauseCatalogue,
        terms: bool,
    ) -> Vec<(String, Self)> {
        let start = &diplomacy.start_date;
        diplomacy
            .treaties
            .iter()
            .filter(|t| t.signed <= *start && t.in_force > *start)
            .filter_map(|t| Some((t.in_force.clone(), Self::of_treaty(t, cat, terms)?)))
            .collect()
    }

    /// The parties a side names in this agreement (`Senior` is side A, `Junior` side B).
    pub fn side<'a>(&'a self, s: &'a Side) -> Vec<&'a str> {
        match s {
            Side::Senior => self.side_a.iter().map(String::as_str).collect(),
            Side::Junior => self.side_b.iter().map(String::as_str).collect(),
            Side::All => self
                .side_a
                .iter()
                .chain(&self.side_b)
                .map(String::as_str)
                .collect(),
            Side::Parties(t) => t.iter().map(String::as_str).collect(),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// War debts of 1925
// ---------------------------------------------------------------------------------------------

/// The debts between governments on the start date, `data/scenario/1925/war_debts.ron`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WarDebtsFile {
    pub start_date: String,
    /// Grams of fine gold in a 1925 dollar.
    pub dollar_gold_grams: f64,
    /// Reference units (the economy's 2011 dollars at 1925 base prices) per 1925 dollar.
    pub price_factor: f64,
    pub lines: Vec<WarDebtLine>,
    /// The yearly payments a treaty already fixed for later years (`annuity_steps`).
    #[serde(default)]
    pub schedules: Vec<DebtSchedule>,
}

/// The payments a treaty signed by the start date fixed for the years ahead (the Dawes plan's
/// rising annuity), read with `game::Switches::annuity_steps`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DebtSchedule {
    /// The treaty of the lines it moves.
    pub treaty: String,
    /// (day it starts, ISO; yearly payment of the whole treaty, in the lines' own money).
    pub steps: Vec<(String, f64)>,
    pub source: String,
}

/// One step of a [`DebtSchedule`] for one line, in reference units.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnnuityStep {
    /// The day it starts (ISO).
    pub from: String,
    pub treaty: String,
    /// The payments the schedule had for the line before this step.
    pub before: Vec<Fixed>,
    pub annuity: Fixed,
}

/// Every step of the schedules, line by line.
pub fn annuity_steps(debts: &WarDebtsFile) -> Vec<AnnuityStep> {
    let mut out = Vec::new();
    for s in &debts.schedules {
        for l in debts.lines.iter().filter(|l| l.treaty == s.treaty) {
            let terms = |l: &WarDebtLine| l.terms(debts.dollar_gold_grams, debts.price_factor);
            let mut before = vec![terms(l).annuity];
            for (from, amount) in &s.steps {
                let annuity = terms(&WarDebtLine {
                    annuity: Some(*amount),
                    ..l.clone()
                })
                .annuity;
                out.push(AnnuityStep {
                    from: from.clone(),
                    treaty: s.treaty.clone(),
                    before: before.clone(),
                    annuity,
                });
                before.push(annuity);
            }
        }
    }
    out
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WarDebtLine {
    /// Key of the treaty in `diplomacy.ron`.
    pub treaty: String,
    pub debtor: Tag,
    pub creditor: Tag,
    /// Amounts in the treaty's own money, with its gold content.
    pub unit: String,
    pub unit_gold_grams: f64,
    pub principal: f64,
    /// Yearly payment; `None`: the level annuity that pays the principal off in `years`.
    #[serde(default)]
    pub annuity: Option<f64>,
    #[serde(default)]
    pub contingent: f64,
    pub rate: f64,
    pub years: u16,
    /// Share of the treaty's total this creditor receives (Spa percentages), 0 to 1.
    #[serde(default = "one")]
    pub share: f64,
    #[serde(default)]
    pub pledge: Option<Pledge>,
    #[serde(default)]
    pub transfer_cap: Option<f64>,
    pub source: String,
}

fn one() -> f64 {
    1.0
}

/// The yearly payment that pays `principal` off in `years` at `rate`. Products only (no `powf`),
/// so every platform gives the same bits.
pub fn level_annuity(principal: f64, rate: f64, years: u16) -> f64 {
    if years == 0 {
        return principal;
    }
    if rate <= 0.0 {
        return principal / f64::from(years);
    }
    let mut growth = 1.0;
    for _ in 0..years {
        growth *= 1.0 + rate;
    }
    principal * rate * growth / (growth - 1.0)
}

impl WarDebtLine {
    /// The line in reference units: amounts times the creditor's share, into 1925 dollars by
    /// gold content, then into reference units by the price factor.
    pub fn terms(&self, dollar_gold_grams: f64, price_factor: f64) -> DebtTerms {
        let k = self.share * self.unit_gold_grams / dollar_gold_grams * price_factor;
        let annuity = self
            .annuity
            .unwrap_or_else(|| level_annuity(self.principal, self.rate, self.years));
        DebtTerms {
            principal: Fixed::from_f64_lossy(self.principal * k),
            rate: Fixed::from_f64_lossy(self.rate),
            annuity: Fixed::from_f64_lossy(annuity * k),
            years: self.years,
            currency: Currency::Reference,
            deferrable: Fixed::ZERO,
            transfer_cap: self.transfer_cap.map(Fixed::from_f64_lossy),
            pledge: self.pledge,
            contingent: Fixed::from_f64_lossy(self.contingent * k),
            grace_years: 0,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The 1925 treaties against the catalogue
// ---------------------------------------------------------------------------------------------

/// Places a clause names: states of the map or passages of the sea graph (canals, straits).
pub fn places(kind: &ClauseKind) -> &[String] {
    match kind {
        ClauseKind::CedeStates { states }
        | ClauseKind::ReleaseCountry { states, .. }
        | ClauseKind::Demilitarized { states }
        | ClauseKind::Occupation { states } => states,
        ClauseKind::Base { at } => at,
        _ => &[],
    }
}

/// Checks the treaties of `diplomacy.ron` against the clause catalogue, the countries and the war
/// debts: every treaty says what it does; sides name parties; a subjection carries the bundle of
/// its grade; a treaty's historical kind has the clause that makes it that kind; every debt
/// clause in force on the start date has its lines, and every line its treaty.
pub fn validate_treaties(
    diplomacy: &crate::diplomacy::DiplomacyFile,
    cat: &ClauseCatalogue,
    countries: &crate::scenario::CountriesFile,
    debts: &WarDebtsFile,
) -> Result<(), Vec<String>> {
    use crate::diplomacy::TreatyKind as K;
    use crate::scenario::Status;
    let mut errors = Vec::new();
    let grade_of: BTreeMap<&str, &SubjectKind> = countries
        .countries
        .iter()
        .filter_map(|c| match &c.status {
            Status::Subject { kind, .. } => Some((c.tag.as_str(), kind)),
            Status::Sovereign => None,
        })
        .collect();
    let tags: BTreeSet<&str> = countries.countries.iter().map(|c| c.tag.as_str()).collect();
    for t in &diplomacy.treaties {
        let at = format!("treaty {}", t.key);
        let parties: BTreeSet<&str> = t.parties.iter().map(String::as_str).collect();
        match (&t.bundle, t.clauses.is_empty()) {
            (Some(_), false) => errors.push(format!("{at}: both a bundle and clauses")),
            (None, true) => errors.push(format!("{at}: says nothing it does (no clause)")),
            _ => {}
        }
        if t.kind == K::Subjection {
            let junior = t.parties.iter().find(|p| !t.senior.contains(p));
            let wanted = junior
                .and_then(|j| grade_of.get(j.as_str()))
                .and_then(|g| cat.bundle_for(g))
                .map(|b| b.key.as_str());
            if t.bundle.as_deref() != wanted {
                errors.push(format!(
                    "{at}: bundle {:?}, the grade in countries.ron wants {wanted:?}",
                    t.bundle
                ));
            }
        } else if let Some(b) = &t.bundle {
            errors.push(format!(
                "{at}: bundle {b} on a treaty that is not a subjection"
            ));
        }
        if let Some(b) = &t.bundle
            && cat.bundle(b).is_none()
        {
            errors.push(format!("{at}: unknown bundle {b}"));
        }
        let check_side = |side: &Side, errors: &mut Vec<String>| match side {
            Side::Senior | Side::Junior if t.senior.is_empty() => {
                errors.push(format!("{at}: Senior/Junior on an even treaty"))
            }
            Side::Parties(p) if p.is_empty() => errors.push(format!("{at}: empty side")),
            Side::Parties(p) => {
                for x in p.iter().filter(|x| !parties.contains(x.as_str())) {
                    errors.push(format!("{at}: {x} is not a party"));
                }
            }
            _ => {}
        };
        for c in &t.clauses {
            check_side(&c.giver, &mut errors);
            check_side(&c.receiver, &mut errors);
            // A mutual clause among some parties names them on both sides; a single party or
            // one whole side given to itself is a mistake.
            let mutual = matches!(&c.giver, Side::All)
                || matches!(&c.giver, Side::Parties(p) if p.len() > 1);
            if c.giver == c.receiver && !mutual {
                errors.push(format!("{at}: {} given to its own giver", c.kind.key()));
            }
            if let Some(u) = &c.until
                && (!crate::diplomacy::is_iso_date(u) || *u <= t.in_force)
            {
                errors.push(format!("{at}: {} ends at a bad date {u}", c.kind.key()));
            }
        }
        let has = |key: &str| t.clauses.iter().any(|c| c.kind.key() == key);
        let wanted: &[&str] = match t.kind {
            K::DefensiveAlliance => &["defence"],
            K::ArmsLimitation => &["arms_limit"],
            K::Guarantee => &["border_guarantee"],
            K::Reparations | K::DebtSettlement => &["debt"],
            K::Occupation => &["occupation"],
            K::CustomsUnion => &["customs_union"],
            K::Consultation => &["consultation"],
            _ => &[],
        };
        for w in wanted {
            if !has(w) {
                errors.push(format!(
                    "{at}: a {:?} treaty without the clause {w}",
                    t.kind
                ));
            }
        }
        if t.kind == K::Protection
            && ![
                "foreign_policy",
                "intervention",
                "base",
                "financial_control",
            ]
            .iter()
            .any(|k| has(k))
        {
            errors.push(format!("{at}: a protection without a protecting clause"));
        }
        let debt_lines = debts.lines.iter().filter(|l| l.treaty == t.key).count();
        let in_force =
            crate::diplomacy::covers(&t.in_force, t.until.as_deref(), &diplomacy.start_date);
        if has("debt") && in_force && debt_lines == 0 {
            errors.push(format!(
                "{at}: a debt in force without lines in war_debts.ron"
            ));
        }
        if debt_lines > 0 && !has("debt") {
            errors.push(format!("{at}: lines in war_debts.ron but no debt clause"));
        }
    }
    let keys: BTreeSet<&str> = diplomacy.treaties.iter().map(|t| t.key.as_str()).collect();
    let mut shares: BTreeMap<&str, f64> = BTreeMap::new();
    for (i, l) in debts.lines.iter().enumerate() {
        let at = format!("war debt {i} ({})", l.treaty);
        if !keys.contains(l.treaty.as_str()) {
            errors.push(format!("{at}: unknown treaty"));
        }
        for tag in [&l.debtor, &l.creditor] {
            if !tags.contains(tag.as_str()) {
                errors.push(format!("{at}: unknown tag {tag}"));
            }
        }
        if l.debtor == l.creditor {
            errors.push(format!("{at}: owed to itself"));
        }
        if !(l.share > 0.0 && l.share <= 1.0) {
            errors.push(format!("{at}: share {} out of (0, 1]", l.share));
        }
        *shares.entry(l.treaty.as_str()).or_default() += l.share;
        if l.years == 0 || l.principal <= 0.0 || l.unit_gold_grams <= 0.0 {
            errors.push(format!("{at}: no years, no principal or no gold content"));
        }
        if !(0.0..0.2).contains(&l.rate) {
            errors.push(format!("{at}: rate {} out of 0..20 %", l.rate));
        }
        if l.source.trim().is_empty() {
            errors.push(format!("{at}: no source"));
        }
    }
    for (t, s) in shares {
        if s > 1.0 + 1e-9 {
            errors.push(format!("war debts of {t}: shares add up to {s}"));
        }
    }
    for s in &debts.schedules {
        let at = format!("schedule of {}", s.treaty);
        if !debts.lines.iter().any(|l| l.treaty == s.treaty) {
            errors.push(format!("{at}: no line of that treaty"));
        }
        let days = std::iter::once(&debts.start_date).chain(s.steps.iter().map(|(d, _)| d));
        if s.steps.is_empty() || !days.is_sorted_by(|a, b| a < b) {
            errors.push(format!(
                "{at}: steps missing or out of order after the start"
            ));
        }
        if s.steps.iter().any(|(_, a)| *a <= 0.0) || s.source.trim().is_empty() {
            errors.push(format!(
                "{at}: a payment that is not positive, or no source"
            ));
        }
    }
    if debts.start_date != diplomacy.start_date {
        errors.push("war_debts.ron: start_date differs from diplomacy.ron".into());
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Checks the 1925 treaties in force against recognition: a continuous clause other than
/// recognition needs the two governments to recognise each other, and a recognition clause in
/// force cannot be withheld.
pub fn validate_recognition(
    diplomacy: &crate::diplomacy::DiplomacyFile,
    cat: &ClauseCatalogue,
    rec: &Recognition,
    countries: &crate::scenario::CountriesFile,
) -> Result<(), Vec<String>> {
    let index = |t: &str| {
        countries
            .countries
            .iter()
            .position(|c| c.tag == t)
            .map(|i| i as u16)
    };
    let mut errors = Vec::new();
    for t in diplomacy.treaties_on(&diplomacy.start_date) {
        let proposal = Proposal {
            side_a: t.senior.clone(),
            side_b: t
                .parties
                .iter()
                .filter(|p| !t.senior.contains(p))
                .cloned()
                .collect(),
            clauses: t.clauses.clone(),
            term_years: None,
            notice_years: 0,
        };
        for (ci, g, r) in recognition_conflicts(&proposal, rec, cat, index) {
            errors.push(format!(
                "treaty {}: {} between {g} and {r}, who do not recognise each other",
                t.key,
                t.clauses[ci].kind.key()
            ));
        }
        for c in &t.clauses {
            if let ClauseKind::Recognition { .. } = c.kind {
                for g in side_members(&c.giver, &proposal) {
                    for r in side_members(&c.receiver, &proposal) {
                        if let (Some(a), Some(b)) = (index(g), index(r))
                            && !rec.recognises(a, b)
                        {
                            errors.push(format!(
                                "treaty {}: {g} recognises {r} by treaty but withholds it",
                                t.key
                            ));
                        }
                    }
                }
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// The ledger on the start date: the war debts in force, when the switch is on. Country indices
/// are the scenario order.
pub fn ledger_1925(
    debts: &WarDebtsFile,
    policy: &Policy,
    countries: &crate::scenario::CountriesFile,
) -> Ledger {
    let mut ledger = Ledger::default();
    if !policy.war_debts_1925 {
        return ledger;
    }
    let index = |tag: &str| {
        countries
            .countries
            .iter()
            .position(|c| c.tag == tag)
            .map(|i| i as u16)
    };
    for l in &debts.lines {
        let (Some(debtor), Some(creditor)) = (index(&l.debtor), index(&l.creditor)) else {
            continue;
        };
        let t = l.terms(debts.dollar_gold_grams, debts.price_factor);
        ledger.create(InterstateDebt {
            id: 0,
            debtor,
            creditor,
            treaty: l.treaty.clone(),
            currency: t.currency,
            principal: t.principal,
            rate: t.rate,
            annuity: t.annuity,
            years_left: t.years,
            deferrable: t.deferrable,
            transfer_cap: t.transfer_cap,
            pledge: t.pledge,
            contingent: t.contingent,
            arrears: Fixed::ZERO,
            suspended_until: 0,
            paid: Fixed::ZERO,
            written_off: Fixed::ZERO,
            status: Default::default(),
        });
    }
    ledger
}

#[cfg(test)]
mod tests {
    use super::*;

    fn debt(debtor: u16, creditor: u16, principal: i64, annuity: i64) -> InterstateDebt {
        InterstateDebt {
            id: 0,
            debtor,
            creditor,
            treaty: "t".into(),
            currency: Currency::Reference,
            principal: Fixed::from_int(principal),
            rate: Fixed::from_ratio(5, 100),
            annuity: Fixed::from_int(annuity),
            years_left: 30,
            deferrable: Fixed::ZERO,
            transfer_cap: None,
            pledge: None,
            contingent: Fixed::ZERO,
            arrears: Fixed::ZERO,
            suspended_until: 0,
            paid: Fixed::ZERO,
            written_off: Fixed::ZERO,
            status: Default::default(),
        }
    }

    fn balance(l: &Ledger, n: u16) -> Fixed {
        (0..n).map(|c| l.claims_of(c) - l.owed_by(c)).sum()
    }

    #[test]
    fn present_value_of_an_annuity() {
        // 100 a year for 10 years at 5 %: 772.17.
        let pv = present_value(Fixed::from_int(100), Fixed::from_ratio(5, 100), 10);
        assert!((pv.to_f64_lossy() - 772.17).abs() < 0.5, "{pv:?}");
        assert_eq!(
            present_value(Fixed::from_int(100), Fixed::ZERO, 3),
            Fixed::from_int(300)
        );
    }

    #[test]
    fn the_ledger_is_conserved_week_by_week() {
        let mut l = Ledger::default();
        l.create(debt(0, 1, 10_000, 600));
        l.create(debt(0, 2, 4_000, 300));
        let mut t = l.debts[1].clone();
        t.debtor = 2;
        t.creditor = 1;
        t.transfer_cap = Some(Fixed::from_ratio(1, 1000));
        l.create(t);
        let mut treasuries = vec![Fixed::from_int(50_000); 3];
        let revenue = vec![Fixed::from_int(2_000); 3];
        let inflation = vec![Fixed::from_ratio(10, 100); 3];
        let before: Fixed = treasuries.iter().copied().sum();
        for week in 0..520 {
            l.service_week(
                &mut treasuries,
                &revenue,
                &[Fixed::ONE; 3],
                &inflation,
                Fixed::from_ratio(2, 100),
                1925 + week / 52,
            );
            assert_eq!(treasuries.iter().copied().sum::<Fixed>(), before);
            assert_eq!(balance(&l, 3), Fixed::ZERO);
        }
        // The capped line built arrears instead of defaulting.
        assert!(l.debts[2].arrears > Fixed::ZERO);
        let lost = l.haircut(0, Fixed::from_ratio(1, 2));
        assert_eq!(lost.len(), 2);
        assert_eq!(balance(&l, 3), Fixed::ZERO);
        l.on_annex(2, 1);
        assert!(l.debts.iter().all(|d| d.debtor != d.creditor));
        assert_eq!(balance(&l, 3), Fixed::ZERO);
    }

    #[test]
    fn a_moratorium_stops_the_service() {
        let mut l = Ledger::default();
        let mut d = debt(0, 1, 1_000, 100);
        d.suspended_until = 1931;
        l.create(d);
        let mut tr = vec![Fixed::from_int(100); 2];
        let s = l.service_week(
            &mut tr,
            &[Fixed::from_int(10); 2],
            &[Fixed::ONE; 3],
            &[Fixed::ZERO; 2],
            Fixed::ZERO,
            1931,
        );
        assert_eq!(s[0].paid, Fixed::ZERO);
        assert_eq!(tr[0], Fixed::from_int(100));
        let s = l.service_week(
            &mut tr,
            &[Fixed::from_int(10); 2],
            &[Fixed::ONE; 3],
            &[Fixed::ZERO; 2],
            Fixed::ZERO,
            1932,
        );
        assert!(s[0].paid > Fixed::ZERO);
    }

    #[test]
    fn a_debt_in_the_debtors_money_erodes_with_its_inflation() {
        let mut l = Ledger::default();
        let mut d = debt(0, 1, 1_000, 0);
        d.rate = Fixed::ZERO;
        d.currency = Currency::Debtor;
        l.create(d);
        let mut tr = vec![Fixed::ZERO; 2];
        for _ in 0..52 {
            l.service_week(
                &mut tr,
                &[Fixed::ZERO; 2],
                &[Fixed::ONE; 3],
                &[Fixed::from_ratio(50, 100), Fixed::ZERO],
                Fixed::ZERO,
                1925,
            );
        }
        let p = l.debts[0].principal.to_f64_lossy();
        assert!(p < 700.0 && p > 550.0, "{p}");
        assert_eq!(l.owed_by(0), l.claims_of(1));
    }

    /// What left the debtor's treasury, at parity, is what the line records as paid; the
    /// principal at the start is what was amortized plus what is left plus what was written off.
    #[test]
    fn a_line_records_what_was_paid_and_written_off() {
        let mut l = Ledger {
            record: true,
            ..Default::default()
        };
        let mut d = debt(0, 1, 1_000, 200);
        d.years_left = 3;
        l.create(d);
        let mut tr = vec![Fixed::from_int(10_000); 2];
        let start = tr[0];
        for week in 0..(52 * 4) {
            let year = 1925 + week / 52;
            l.service_week(
                &mut tr,
                &[Fixed::from_int(10); 2],
                &[Fixed::ONE; 2],
                &[Fixed::ZERO; 2],
                Fixed::ZERO,
                year,
            );
            l.settle(year);
        }
        assert!(l.debts.is_empty());
        let d = &l.closed[0];
        assert_eq!(start - tr[0], d.paid);
        assert!(
            matches!(d.status, Obligation::Closed { .. }),
            "{:?}",
            d.status
        );
        // A closed line stays in the record, and owes nothing.
        assert_eq!(l.owed_by(0), Fixed::ZERO);
        assert_eq!(l.claims_of(1), Fixed::ZERO);
        // Nothing more moves on a closed line.
        let before = tr.clone();
        let s = l.service_week(
            &mut tr,
            &[Fixed::from_int(10); 2],
            &[Fixed::ONE; 2],
            &[Fixed::ZERO; 2],
            Fixed::ZERO,
            1930,
        );
        assert!(s.is_empty());
        assert_eq!(tr, before);
    }

    #[test]
    fn a_repudiation_writes_the_line_off_on_both_sides() {
        let mut l = Ledger {
            record: true,
            ..Default::default()
        };
        let a = l.create(debt(0, 1, 1_000, 100));
        l.create(debt(0, 2, 500, 50));
        l.debts[0].arrears = Fixed::from_int(30);
        // Only the debtor repudiates.
        assert_eq!(l.repudiate(a, 1, 1931), None);
        let (creditor, loss) = l.repudiate(a, 0, 1931).unwrap();
        assert_eq!((creditor, loss), (1, Fixed::from_int(1_030)));
        assert_eq!(l.closed[0].status, Obligation::Repudiated { year: 1931 });
        assert_eq!(l.closed[0].written_off, Fixed::from_int(1_030));
        assert_eq!(l.claims_of(1), Fixed::ZERO);
        assert_eq!(l.owed_by(0), Fixed::from_int(500));
        assert_eq!(balance(&l, 3), Fixed::ZERO);
        // Once.
        assert_eq!(l.repudiate(a, 0, 1932), None);
        // A default after it cuts only the open line.
        l.haircut(0, Fixed::from_ratio(1, 2));
        assert_eq!(l.closed[0].written_off, Fixed::from_int(1_030));
        assert_eq!(l.debts[0].written_off, Fixed::from_int(250));
        assert_eq!(l.yearly_service(0, 1932), l.debts[0].annuity);
    }

    #[test]
    fn agreements_are_recorded_in_order_and_end_with_their_term() {
        let mut t = TreatyState::default();
        assert!(t.is_empty());
        let a = |key: &str, term| Agreement {
            id: 99,
            key: key.into(),
            side_a: vec!["FRA".into()],
            side_b: vec!["GER".into()],
            signed: 1926,
            term_years: term,
            notice_years: 0,
            kept: Vec::new(),
            status: AgreementStatus::InForce,
        };
        assert_eq!(t.sign(a("x", Some(10))), 0);
        assert_eq!(t.sign(a("y", None)), 1);
        assert!(!t.is_empty());
        t.expire(1935);
        assert_eq!(t.agreements.len(), 2);
        t.expire(1936);
        assert_eq!(
            t.agreements
                .iter()
                .map(|a| a.key.as_str())
                .collect::<Vec<_>>(),
            ["y"]
        );
        assert_eq!(t.ended[0].status, AgreementStatus::Ended { year: 1936 });
        let mut h1 = StateHasher::new();
        t.hash_state(&mut h1);
        let mut h2 = StateHasher::new();
        TreatyState::default().hash_state(&mut h2);
        assert_ne!(h1.finish(), h2.finish());
    }

    /// Without the record (the default), a line that ends leaves the ledger as before and the
    /// lines hash as they did.
    #[test]
    fn without_the_record_the_ledger_is_as_before() {
        let mut l = Ledger::default();
        let mut d = debt(0, 1, 1_000, 200);
        d.years_left = 3;
        let fresh = d.clone();
        l.create(d);
        let mut tr = vec![Fixed::from_int(10_000); 2];
        for week in 0..(52 * 4) {
            let year = 1925 + week / 52;
            l.service_week(
                &mut tr,
                &[Fixed::from_int(10); 2],
                &[Fixed::ONE; 2],
                &[Fixed::ZERO; 2],
                Fixed::ZERO,
                year,
            );
            if week == 10 {
                assert_eq!(l.debts[0].paid, Fixed::ZERO);
            }
            l.settle(year);
        }
        assert!(l.debts.is_empty());
        let a = l.create(fresh.clone());
        assert!(l.repudiate(a, 0, 1930).is_some());
        assert!(l.debts.is_empty() && l.closed.is_empty());
        // A line without a record hashes without the new fields.
        let hash = |d: &InterstateDebt| {
            let mut h = StateHasher::new();
            d.hash_state(&mut h);
            h.finish()
        };
        let mut recorded = fresh.clone();
        recorded.paid = Fixed::ONE;
        assert_ne!(hash(&fresh), hash(&recorded));
    }
}
