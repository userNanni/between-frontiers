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
//! devalued on gold (`econ::gold`, switch `ai_currency`).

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
}

/// A move a folder made by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderMove {
    pub lever: Lever,
    /// Whom or what it falls on: for a tariff by partner, the partner's index.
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

/// The moves kept, the newest last.
pub const LOG_MAX: usize = 48;

/// What the folders of the player's country remember; empty while no country is played with the
/// switch on. `GameWorld::delegation`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delegation {
    /// The country the rest is about; `None` until the folders first look at it.
    pub country: Option<u16>,
    /// The levers taken that their own values do not tell ([`Lever::PartnerTariffs`]).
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

/// The folders look at the player's country for the first time. In a campaign from before them,
/// points already set by partner are the player's own.
fn adopt(world: &mut GameWorld, ci: usize) {
    let Ok(c) = u16::try_from(ci) else { return };
    if world.delegation.country == Some(c) {
        return;
    }
    let before = world.delegation.country.is_none();
    let own = before && taken(world, ci, Lever::PartnerTariffs);
    world.delegation = Delegation::of(c);
    if own {
        world.delegation.taken.push(Lever::PartnerTariffs);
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
    if lever != Lever::PartnerTariffs || player(world) != Some(ci) {
        return;
    }
    adopt(world, ci);
    if !world.delegation.taken.contains(&lever) {
        world.delegation.taken.push(lever);
    }
}

/// The player set the points of a partner by hand: the lever is theirs from then on.
pub fn set_by_hand(world: &mut GameWorld, ci: usize) {
    if world
        .delegation
        .country
        .is_some_and(|c| usize::from(c) == ci)
    {
        take(world, ci, Lever::PartnerTariffs);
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
    world
        .delegation
        .renew(|a| a != RareAct::Devalue, &offers, date);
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
        // The points stay: the folder walks them from there, a step a quarter.
        Lever::PartnerTariffs => {
            if player(world) == Some(ci) {
                adopt(world, ci);
                world.delegation.taken.retain(|l| *l != lever);
            }
        }
    }
}
