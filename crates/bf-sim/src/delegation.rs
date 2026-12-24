//! Who decides each lever of the player's country: the player, the folder of the government it
//! belongs to, or the law (`docs/delegation.pt-BR.md`, `Switches::folder_delegation`).
//!
//! **The money folder.** No rule of the AI writes the values of its levers, only the player's
//! commands do, so a value set there already says the player took the lever. A bank under the rule
//! by cause ([`crate::econ::bank`]) is still the folder's.
//!
//! **The trade folder.** The rate by good works the same way. The points by partner are written by
//! the folder too, with the rule of the AI (`pressure`, switch `ai_economic_pressure`), so
//! [`Delegation`] keeps who holds them, and what the folder moved and why.
//!
//! **Rare acts.** What costs to undo the folder never does by itself: it leaves an [`Offer`] with
//! its reason, and the player signs it (the command of the act itself) or refuses it. A refused
//! offer comes back only after its reason has passed. So far the embargo, its end, and a parity
//! devalued on gold (`econ::gold`, switch `ai_currency`), a nuclear programme
//! (`war::nuclear_ai`, switch `ai_nuclear`) and a conscription law (`war::mobilise`, switch
//! `ai_mobilise`).
//!
//! **The defence folder.** The military share of the state's purchases is the plan of the AI
//! (`war::budget`, switch `ai_budget`), within the deficit cap and the purchases of the treasury.
//! The orders of ships and aircraft of January are the AI's
//! (`war::ai_orders`), and with the folder they take the place of the lever of IU2. The months of
//! service move each January by the drive of `war::mobilise`.
//!
//! **The treasury folder.** The same plan moves the deficit cap and the purchases, in the same step:
//! the cap opens in any war and pays with debt, and the purchases go over the rule's only when the
//! largest military share is not enough. A lever the player took stays, and the plan fits in it.
//! The payroll, the public pay, the reserve and the propaganda have no rule of the AI: a value set
//! there says the player took them, as in the money folder.
//!
//! **The research folder.** The focus is the military one of `war::mobilise`; without it the points
//! go to the cheapest science of any field, as in every country. A focus already found out stays
//! with who set it: nothing goes back to the folder without an act of the player.
//!
//! **The works folder.** The weights and the order of the queue are the rule's, and only the
//! player's commands change them. The order tells whose it is; the weights have no value of their
//! own for the rule's, so [`Delegation`] keeps whose they are. A work the player asks for takes
//! neither.

use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use laplace_schelling::{Date, Fixed, HashState, StateHasher, Weekday};
use serde::{Deserialize, Serialize};

use crate::econ::gold::{AiCurrency, Change, Posture, Regime};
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
    /// The tariff of each good.
    GoodsTariffs,
    /// The points added to or taken off the tariff of each partner.
    PartnerTariffs,
    /// The military share of the state's purchases.
    MilitaryShare,
    /// The ships and aircraft ordered each January.
    ArmsOrders,
    /// The months of military service.
    ServiceMonths,
    /// The technology whose science the country looks for first.
    ResearchFocus,
    /// The weights of the public works by category.
    WorksWeights,
    /// The order of the public works.
    WorksOrder,
    /// The year's deficit for purchases.
    DeficitCap,
    /// The goods the state buys, over the rule's.
    Purchases,
    /// Servants and clergy per thousand people.
    Payroll,
    /// Public pay over the profession's private wage.
    PublicPay,
    /// The weeks of revenue kept in reserve, and what the surplus is for.
    Treasury,
    /// The paid propaganda.
    Propaganda,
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
    /// The trade folder's levers, in the order its page shows them.
    pub const TRADE: [Self; 2] = [Self::GoodsTariffs, Self::PartnerTariffs];
    /// The defence folder's levers, in the order its page shows them.
    pub const DEFENCE: [Self; 3] = [Self::MilitaryShare, Self::ServiceMonths, Self::ArmsOrders];
    /// The research folder's only lever.
    pub const RESEARCH: [Self; 1] = [Self::ResearchFocus];
    /// The works folder's levers, in the order its page shows them.
    pub const WORKS: [Self; 2] = [Self::WorksWeights, Self::WorksOrder];
    /// The treasury folder's levers, in the order the budget's page shows them.
    pub const TREASURY: [Self; 6] = [
        Self::Payroll,
        Self::PublicPay,
        Self::Treasury,
        Self::DeficitCap,
        Self::Purchases,
        Self::Propaganda,
    ];
    /// The levers whose value does not tell whose they are, as those a folder writes in the same
    /// place as the player's commands: [`Delegation::taken`] keeps it.
    const KEPT: [Self; 8] = [
        Self::PartnerTariffs,
        Self::MilitaryShare,
        Self::ArmsOrders,
        Self::ServiceMonths,
        Self::ResearchFocus,
        Self::WorksWeights,
        Self::DeficitCap,
        Self::Purchases,
    ];
}

/// Why a folder moved a lever or offers an act.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motive {
    /// The hostility between the two countries, 0 to 1,000.
    Hostility(u16),
    /// The hostility fell to this.
    Calmer(u16),
    /// The partner sells this share of the country's imports, per mille: too much to press it.
    Dependence(u16),
    /// The partner is the only seller of something the country buys.
    NoSubstitute,
    /// At war with the partner.
    War,
    /// A crisis is open with the partner.
    Crisis,
    /// Neither war nor crisis with the partner any more.
    Peace,
    /// On gold, the cover has been below the legal one for this many weeks, and unemployment rose
    /// by this much over the year, per mille.
    Cover { weeks: u16, unemployment: u16 },
    /// The hostile powers that reach the country over its own power, per mille.
    Threat(u16),
    /// At war: the support for it, per mille.
    WarSupport(u16),
    /// No forces and none ordered.
    NoForces,
    /// This share of the year's room over the forces' needs is ordered, per mille.
    Spare(u16),
    /// A hostile country tested a nuclear weapon.
    RivalBomb,
    /// At war with another great power, being one.
    PowersWar,
    /// The drive of `war::mobilise`, per mille: the military budget over the floor of the forces,
    /// with what the agendas and the movements add.
    Drive(u16),
    /// The country is at war.
    WarTime,
    /// The months of service that the conscription law in force sets.
    ServiceLaw,
    /// No military technology is in its time (`Switches::military_focus_in_time`).
    NothingInTime,
}

/// A move a folder made by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderMove {
    pub lever: Lever,
    /// Whom or what it falls on: for a tariff by partner, the partner's index; for an order, the
    /// type of the unit (`war::catalogue`); 0 for a lever that is one number.
    pub subject: u16,
    pub from: i32,
    pub to: i32,
    pub motive: Motive,
    pub year: i32,
    pub month: u8,
}

/// A rare act a folder may ask the player to sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RareAct {
    Embargo {
        target: u16,
    },
    LiftEmbargo {
        target: u16,
    },
    /// Move the parity and stay on gold.
    Devalue,
    /// Start a nuclear programme at this share of GDP a year, per mille.
    NuclearProgramme {
        share: u16,
    },
    /// Ask for this law of the `conscription` group.
    ConscriptionLaw {
        law: u16,
    },
}

/// An act a folder proposes in the Agendas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    pub act: RareAct,
    pub motive: Motive,
    /// Since when it stands.
    pub year: i32,
    pub month: u8,
    /// The player said no: kept, unseen, until the reason passes.
    pub refused: bool,
}

/// In a [`FolderMove`] of the research focus, no technology chosen.
pub const NO_FOCUS: i32 = -1;

/// The moves kept, the newest last.
pub const LOG_MAX: usize = 48;

/// What the folders of the player's country remember; empty while no country is played with the
/// switch on. `GameWorld::delegation`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delegation {
    /// The country the rest is about; `None` until the folders first look at it.
    pub country: Option<u16>,
    /// The levers taken that their own values do not tell ([`Lever::KEPT`]).
    pub taken: Vec<Lever>,
    pub log: Vec<FolderMove>,
    pub offers: Vec<Offer>,
    /// The targets of the embargoes signed from an offer: the only ones the folder offers to lift.
    pub signed: Vec<u16>,
}

impl Delegation {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The folders of a country the player has just come to: all delegated.
    fn of(country: u16) -> Self {
        Self {
            country: Some(country),
            ..Self::default()
        }
    }

    /// The offers waiting for an answer.
    pub fn open(&self) -> impl Iterator<Item = &Offer> {
        self.offers.iter().filter(|o| !o.refused)
    }

    pub fn record(&mut self, m: FolderMove) {
        self.log.push(m);
        let over = self.log.len().saturating_sub(LOG_MAX);
        self.log.drain(..over);
    }

    /// Records the move of a lever that walks by small steps: one line a year, from where the
    /// year began to where it is now.
    pub fn record_year(&mut self, m: FolderMove) {
        let same = |l: &FolderMove| l.lever == m.lever && l.subject == m.subject;
        match self.log.iter().rposition(same) {
            Some(i) if self.log[i].year == m.year => {
                let from = self.log.remove(i).from;
                if from != m.to {
                    self.record(FolderMove { from, ..m });
                }
            }
            _ if m.from != m.to => self.record(m),
            _ => {}
        }
    }

    /// Leaves among the offers `mine` chooses exactly the acts of `now`: an offer whose reason
    /// lasts keeps its date and the player's answer, one whose reason passed goes away.
    pub fn renew(&mut self, mine: impl Fn(RareAct) -> bool, now: &[(RareAct, Motive)], date: Date) {
        self.offers
            .retain(|o| !mine(o.act) || now.iter().any(|(a, _)| *a == o.act));
        for &(act, motive) in now {
            match self.offers.iter_mut().find(|o| o.act == act) {
                Some(o) => o.motive = motive,
                None => self.offers.push(Offer {
                    act,
                    motive,
                    year: date.year,
                    month: date.month,
                    refused: false,
                }),
            }
        }
    }
}

/// The save's own bytes: whatever it keeps is part of the state.
impl HashState for Delegation {
    fn hash_state(&self, h: &mut StateHasher) {
        let bytes = laplace_schelling::save::encode_snapshot(self).expect("plain data encodes");
        h.write_bytes(&bytes);
    }
}

/// The player's country, by index.
pub fn player(world: &GameWorld) -> Option<usize> {
    let p = world.player?;
    world.countries.iter().position(|(id, _)| id == p)
}

/// Whether the AI's rule moves `lever` of country `ci`: every country without a player, and with
/// the folders on (`folders`) the player's, unless its government took the lever.
pub fn ai_moves(world: &GameWorld, folders: bool, ci: usize, lever: Lever) -> bool {
    player(world) != Some(ci) || (folders && !taken(world, ci, lever))
}

/// The folders look at the player's country for the first time. In a campaign from before them,
/// what is already set in the levers of [`Lever::KEPT`] is the player's own.
fn adopt(world: &mut GameWorld, ci: usize) {
    let Ok(c) = u16::try_from(ci) else { return };
    if world.delegation.country == Some(c) {
        return;
    }
    let before = world.delegation.country.is_none();
    let own: Vec<Lever> = Lever::KEPT
        .into_iter()
        .filter(|l| before && taken(world, ci, *l))
        .collect();
    world.delegation = Delegation::of(c);
    world.delegation.taken = own;
}

/// Whether somebody plays and the folders have not looked at a country yet.
pub fn unopened(world: &GameWorld) -> bool {
    world.player.is_some() && world.delegation.country.is_none()
}

/// The folders look at the player's country ahead of its first order, which may come before their
/// first Tuesday ([`FolderWeek`]).
pub fn open(world: &mut GameWorld) {
    if let Some(ci) = player(world) {
        adopt(world, ci);
    }
}

/// The player took a country nobody played ([`GameCommand::OpenFoldersDelegated`]): whatever its
/// levers hold the AI set, so all are delegated. Nothing once the folders are open.
///
/// [`GameCommand::OpenFoldersDelegated`]: crate::game::GameCommand::OpenFoldersDelegated
pub fn open_delegated(world: &mut GameWorld) {
    if unopened(world)
        && let Some(Ok(c)) = player(world).map(u16::try_from)
    {
        world.delegation = Delegation::of(c);
    }
}

/// The player moved to country `ci`, whose levers the AI had until now: all delegated.
pub fn moved_to(world: &mut GameWorld, ci: usize) {
    if world.delegation.country.is_some()
        && let Ok(c) = u16::try_from(ci)
        && world.delegation.country != Some(c)
    {
        world.delegation = Delegation::of(c);
    }
}

/// Country `ci` takes `lever` at the value it has. The levers whose values tell by themselves are
/// taken by their own commands.
pub fn take(world: &mut GameWorld, ci: usize, lever: Lever) {
    if !Lever::KEPT.contains(&lever) || player(world) != Some(ci) {
        return;
    }
    adopt(world, ci);
    if !world.delegation.taken.contains(&lever) {
        world.delegation.taken.push(lever);
    }
}

/// Whether the folders are at work in country `ci`.
fn at_work(world: &GameWorld, ci: usize) -> bool {
    let c = world.delegation.country;
    c.is_some_and(|c| usize::from(c) == ci)
}

/// The player set `lever` by hand: it is theirs from then on.
pub fn set_by_hand(world: &mut GameWorld, ci: usize, lever: Lever) {
    if at_work(world, ci) {
        take(world, ci, lever);
    }
}

/// The player put `lever` back at its rule by hand: the folder has it again.
pub fn unset_by_hand(world: &mut GameWorld, ci: usize, lever: Lever) {
    if at_work(world, ci) {
        world.delegation.taken.retain(|l| *l != lever);
    }
}

/// The defence folder is about to move the military share of the purchases (`war::budget`).
/// Called before the share changes: a country the folders had not looked at is looked at now.
/// Nothing is recorded of a share the player took: the plan of the other levers carries it along.
pub fn military_moved(
    world: &mut GameWorld,
    ci: usize,
    (from, to): (i32, i32),
    motive: Motive,
    date: Date,
) {
    adopt(world, ci);
    if taken(world, ci, Lever::MilitaryShare) {
        return;
    }
    world.delegation.record_year(FolderMove {
        lever: Lever::MilitaryShare,
        subject: 0,
        from,
        to,
        motive,
        year: date.year,
        month: date.month,
    });
}

/// The treasury folder is about to move the deficit cap (per mille of GDP a year) or the purchases
/// (per mille of the rule's), by `war::budget`. The cap keeps a line for each move, as each one
/// changes what the country owes; the purchases, one a year.
pub fn treasury_moved(
    world: &mut GameWorld,
    ci: usize,
    lever: Lever,
    (from, to): (i32, i32),
    motive: Motive,
    date: Date,
) {
    adopt(world, ci);
    if taken(world, ci, lever) {
        return;
    }
    let m = FolderMove {
        lever,
        subject: 0,
        from,
        to,
        motive,
        year: date.year,
        month: date.month,
    };
    if lever != Lever::DeficitCap {
        world.delegation.record_year(m);
    } else if from != to {
        world.delegation.record(m);
    }
}

/// The defence folder ordered these elements by type of unit (`war::ai_orders`).
pub fn arms_ordered(
    world: &mut GameWorld,
    ci: usize,
    units: &[(u16, i32)],
    motive: Motive,
    date: Date,
) {
    adopt(world, ci);
    for &(unit, n) in units {
        world.delegation.record(FolderMove {
            lever: Lever::ArmsOrders,
            subject: unit,
            from: 0,
            to: n,
            motive,
            year: date.year,
            month: date.month,
        });
    }
}

/// The nuclear programme the defence folder would start this January, if any
/// (`war::nuclear_ai`).
pub fn programme_january(world: &mut GameWorld, ci: usize, now: &[(RareAct, Motive)], date: Date) {
    adopt(world, ci);
    world
        .delegation
        .renew(|a| matches!(a, RareAct::NuclearProgramme { .. }), now, date);
}

/// A nuclear programme was started or ended for `ci`: an offer of one is answered.
pub fn programme_set(world: &mut GameWorld, ci: usize) {
    if at_work(world, ci) {
        world
            .delegation
            .offers
            .retain(|o| !matches!(o.act, RareAct::NuclearProgramme { .. }));
    }
}

/// The defence folder moved the months of service (`war::mobilise`). Called before they change.
pub fn service_moved(
    world: &mut GameWorld,
    ci: usize,
    (from, to): (u16, u16),
    motive: Motive,
    date: Date,
) {
    adopt(world, ci);
    world.delegation.record(FolderMove {
        lever: Lever::ServiceMonths,
        subject: 0,
        from: i32::from(from),
        to: i32::from(to),
        motive,
        year: date.year,
        month: date.month,
    });
}

/// The research folder moved the focus (`war::mobilise`), by technology. Called before it changes.
pub fn focus_moved(
    world: &mut GameWorld,
    ci: usize,
    (from, to): (Option<u16>, Option<u16>),
    motive: Motive,
    date: Date,
) {
    adopt(world, ci);
    let of = |t: Option<u16>| t.map_or(NO_FOCUS, i32::from);
    world.delegation.record(FolderMove {
        lever: Lever::ResearchFocus,
        subject: 0,
        from: of(from),
        to: of(to),
        motive,
        year: date.year,
        month: date.month,
    });
}

/// The conscription law the defence folder would ask for this January, if any
/// (`war::mobilise`).
pub fn conscription_january(
    world: &mut GameWorld,
    ci: usize,
    now: &[(RareAct, Motive)],
    date: Date,
) {
    adopt(world, ci);
    world
        .delegation
        .renew(|a| matches!(a, RareAct::ConscriptionLaw { .. }), now, date);
}

/// `ci` asked for `law`: an offer of it is answered.
pub fn law_asked(world: &mut GameWorld, ci: usize, law: u16) {
    if at_work(world, ci) {
        let act = RareAct::ConscriptionLaw { law };
        world.delegation.offers.retain(|o| o.act != act);
    }
}

/// The player refuses the offer of `act`.
pub fn refuse(world: &mut GameWorld, ci: usize, act: RareAct) {
    if world
        .delegation
        .country
        .is_some_and(|c| usize::from(c) == ci)
        && let Some(o) = world.delegation.offers.iter_mut().find(|o| o.act == act)
    {
        o.refused = true;
    }
}

/// An embargo of `ci` was ordered or lifted: the offer of it is answered.
pub fn embargo_set(world: &mut GameWorld, ci: usize, target: u16, on: bool) {
    let d = &mut world.delegation;
    if d.country.is_none_or(|c| usize::from(c) != ci) {
        return;
    }
    let act = if on {
        RareAct::Embargo { target }
    } else {
        RareAct::LiftEmbargo { target }
    };
    let offered = d.offers.iter().any(|o| o.act == act && !o.refused);
    d.offers.retain(|o| o.act != act);
    d.signed.retain(|t| *t != target);
    if on && offered {
        d.signed.push(target);
    }
}

/// A regime was chosen for `ci`: an offer to devalue is answered.
pub fn regime_chosen(world: &mut GameWorld, ci: usize) {
    let d = &mut world.delegation;
    if d.country.is_some_and(|c| usize::from(c) == ci) {
        d.offers.retain(|o| o.act != RareAct::Devalue);
    }
}

/// The quarter's moves of the trade folder on the points by partner, and the embargoes it offers
/// (`pressure`).
pub fn trade_quarter(
    world: &mut GameWorld,
    ci: usize,
    moves: &[(crate::pressure::Move, Motive)],
    date: Date,
) {
    use crate::pressure::Move;
    adopt(world, ci);
    let own = taken(world, ci, Lever::PartnerTariffs);
    let mut offers = Vec::new();
    for (m, motive) in moves {
        match *m {
            Move::Tariff(_, _, _) if own => {}
            Move::Tariff(_, partner, to) => {
                let table = world.tariffs.table_mut(ci);
                let from = table.points(partner);
                table.set_partner(partner, to);
                world.delegation.record(FolderMove {
                    lever: Lever::PartnerTariffs,
                    subject: partner,
                    from: i32::from(from),
                    to: i32::from(to.unwrap_or(0)),
                    motive: *motive,
                    year: date.year,
                    month: date.month,
                });
            }
            Move::Embargo(_, target, true) => offers.push((RareAct::Embargo { target }, *motive)),
            // An embargo the player ordered alone is theirs to lift.
            Move::Embargo(_, target, false) => {
                if world.delegation.signed.contains(&target) {
                    offers.push((RareAct::LiftEmbargo { target }, *motive));
                }
            }
        }
    }
    let mine = |a| matches!(a, RareAct::Embargo { .. } | RareAct::LiftEmbargo { .. });
    world.delegation.renew(mine, &offers, date);
}

/// Why the money folder would devalue now, as the AI does on gold (`econ::gold::step`): once in a
/// passage through gold, with the cover short for its weeks and unemployment up on the year.
fn devalue_motive(world: &GameWorld, rule: AiCurrency, ci: usize) -> Option<Motive> {
    let s = world.gold.countries.get(ci)?;
    let rise = world.ai_currency.rise.get(ci).copied()?;
    if s.regime != Regime::Gold
        || s.posture != Posture::Rule
        || s.pending.is_some()
        || s.weeks_short < rule.weeks
        || rise < rule.rise
    {
        return None;
    }
    // Since it last went on gold.
    let done = world
        .gold
        .events
        .iter()
        .rev()
        .filter(|e| usize::from(e.market) == ci)
        .take_while(|e| e.change != Change::Join)
        .any(|e| e.change == Change::Devalue);
    (!done).then(|| Motive::Cover {
        weeks: s.weeks_short,
        unemployment: (rise * Fixed::from_int(1000)).to_int_round().clamp(0, 1000) as u16,
    })
}

/// The folders' week, after the economy's: a country just taken up, and the devaluation the
/// money folder offers (`Switches::folder_delegation`). Nothing without a player.
pub struct FolderWeek {
    /// How the AI meets a run on its parity; `None`: it never devalues by choice.
    pub ai: Option<AiCurrency>,
}

impl System<GameWorld> for FolderWeek {
    /// The player's country and the reason to devalue.
    type Changes = Option<(usize, Option<Motive>)>;

    fn name(&self) -> &'static str {
        "folder_delegation"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Weekly(Weekday::Tuesday)
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .write(crate::econ::week::ECON)
    }

    fn compute(&self, _ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        let ci = player(world)?;
        Some((ci, self.ai.and_then(|r| devalue_motive(world, r, ci))))
    }

    fn apply(&self, ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        if let Some((ci, motive)) = changes {
            adopt(world, ci);
            let now: Vec<_> = motive.map(|m| (RareAct::Devalue, m)).into_iter().collect();
            world
                .delegation
                .renew(|a| a == RareAct::Devalue, &now, ctx.date);
        }
    }
}

/// Whether the government of country `ci` took `lever` from its folder.
pub fn taken(world: &GameWorld, ci: usize, lever: Lever) -> bool {
    let market = world.econ.markets.get(ci);
    match lever {
        Lever::CentralBank => market.is_some_and(|m| m.money.bank.fixed()),
        Lever::PolicyRate => market.is_some_and(|m| m.money.rate_command.is_some()),
        Lever::Issuance => market.is_some_and(|m| m.levers.issuance.is_some()),
        Lever::GoldPosture => world
            .gold
            .countries
            .get(ci)
            .is_some_and(|s| s.posture != Posture::Rule),
        Lever::CapitalControls => world.capital.chosen.get(ci).copied().flatten().is_some(),
        Lever::GoodsTariffs => world
            .tariffs
            .countries
            .get(ci)
            .is_some_and(|t| !t.goods.is_empty()),
        Lever::PartnerTariffs => match world.delegation.country {
            Some(c) => usize::from(c) == ci && world.delegation.taken.contains(&lever),
            None => world
                .tariffs
                .countries
                .get(ci)
                .is_some_and(|t| !t.partners.is_empty()),
        },
        Lever::MilitaryShare => match world.delegation.country {
            Some(c) => usize::from(c) == ci && world.delegation.taken.contains(&lever),
            None => market.is_some_and(|m| m.levers.military.is_some()),
        },
        // Before the folders nothing was fixed here: the lever of IU2 was off or on, and the
        // months of service do not tell who set them.
        Lever::ArmsOrders | Lever::ServiceMonths => {
            at_work(world, ci) && world.delegation.taken.contains(&lever)
        }
        Lever::ResearchFocus => match world.delegation.country {
            Some(c) => usize::from(c) == ci && world.delegation.taken.contains(&lever),
            None => world.research.focus.get(ci).copied().flatten().is_some(),
        },
        Lever::WorksWeights => match world.delegation.country {
            Some(c) => usize::from(c) == ci && world.delegation.taken.contains(&lever),
            None => {
                market.is_some_and(|m| m.budget.priority != crate::econ::public::DEFAULT_PRIORITY)
            }
        },
        Lever::WorksOrder => world.levers.order(ci).is_some(),
        Lever::DeficitCap => match world.delegation.country {
            Some(c) => usize::from(c) == ci && world.delegation.taken.contains(&lever),
            None => market.is_some_and(|m| m.levers.deficit_cap.is_some()),
        },
        Lever::Purchases => match world.delegation.country {
            Some(c) => usize::from(c) == ci && world.delegation.taken.contains(&lever),
            None => market.is_some_and(|m| m.levers.purchases.is_some()),
        },
        Lever::Payroll => market.is_some_and(|m| m.levers.payroll.is_some()),
        Lever::PublicPay => market.is_some_and(|m| m.levers.public_pay.is_some()),
        Lever::Treasury => {
            market.is_some_and(|m| m.levers.reserve_weeks.is_some() || m.levers.surplus.is_some())
        }
        Lever::Propaganda => world.media.fixed(ci).is_some(),
    }
}

/// Country `ci` hands `lever` back to its folder.
pub fn give_back(world: &mut GameWorld, ci: usize, lever: Lever) {
    if lever == Lever::CentralBank {
        return crate::econ::bank::leave_to_rule(world, ci);
    }
    let market = world.econ.markets.get_mut(ci);
    match lever {
        Lever::CentralBank => {}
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
        Lever::GoodsTariffs => {
            if let Some(t) = world.tariffs.countries.get_mut(ci) {
                t.goods.clear();
            }
        }
        // The folder never lets go of a focus outside its field, so the player's goes with the
        // lever.
        Lever::ResearchFocus => {
            if player(world) == Some(ci) {
                adopt(world, ci);
                world.delegation.taken.retain(|l| *l != lever);
                if let Some(f) = world.research.focus.get_mut(ci) {
                    *f = None;
                }
            }
        }
        Lever::WorksWeights => {
            if let Some(m) = market {
                m.budget.priority = crate::econ::public::DEFAULT_PRIORITY;
            }
            unset_by_hand(world, ci, lever);
        }
        Lever::WorksOrder => {
            if market.is_some() {
                world.levers.set_order(ci, None);
            }
        }
        // The levers go back to the rule at once: the plan of the AI starts from there, and
        // without it nothing else would move them.
        Lever::DeficitCap
        | Lever::Purchases
        | Lever::Payroll
        | Lever::PublicPay
        | Lever::Treasury => {
            if market.is_some() {
                world
                    .levers
                    .set(&mut world.econ.markets, ci, |l| match lever {
                        Lever::DeficitCap => l.deficit_cap = None,
                        Lever::Purchases => l.purchases = None,
                        Lever::Payroll => l.payroll = None,
                        Lever::PublicPay => l.public_pay = None,
                        _ => {
                            l.reserve_weeks = None;
                            l.surplus = None;
                        }
                    });
            }
            unset_by_hand(world, ci, lever);
        }
        Lever::Propaganda => world.media.set_propaganda(ci, None),
        // The value stays: the folder walks it from there, at its own pace.
        Lever::PartnerTariffs | Lever::MilitaryShare | Lever::ArmsOrders | Lever::ServiceMonths => {
            if player(world) == Some(ci) {
                adopt(world, ci);
                world.delegation.taken.retain(|l| *l != lever);
            }
        }
    }
}
