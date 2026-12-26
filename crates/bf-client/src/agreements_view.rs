//! The agreements of the player's country (`docs/treaties.pt-BR.md`, sections 9 and 13): those
//! in force with their clauses, term and notice; those ended; the breaches that touch it and the
//! causes it holds or faces; and the two reputations (general and security) of every country,
//! for the journal's agreements screen, where the player also denounces. Read in the
//! simulation's thread when the agreements change.

use bf_sim::game::GameWorld;
use bf_sim::treaty::{Agreement, AgreementStatus, BreachCause};

/// One clause an agreement keeps.
#[derive(Clone, Debug, PartialEq)]
pub struct ClauseLine {
    pub key: &'static str,
    pub givers: Vec<String>,
    pub receivers: Vec<String>,
    /// The player's country gives it.
    pub mine: bool,
    /// The date it ends before the agreement (ISO), if any.
    pub until: Option<String>,
}

/// One agreement.
#[derive(Clone, Debug, PartialEq)]
pub struct AgreementLine {
    pub id: u32,
    /// `treaty-<key>` in the Fluent files; agreements signed in play are `agreement-<id>`.
    pub key: String,
    pub side_a: Vec<String>,
    pub side_b: Vec<String>,
    pub signed: i32,
    pub term_years: Option<u16>,
    pub notice_years: u16,
    pub clauses: Vec<ClauseLine>,
    /// The year it ended (ended ones) or will end by its term (in force), if any.
    pub ends: Option<i32>,
    /// The caps by type it puts on the player's country (AL1, `Switches::arms_by_type`): category
    /// and cap in the treaty's unit, and the clauses that hold them.
    pub arms: Vec<(bf_sim::treaty::ArmsCategory, u32)>,
    pub arms_clauses: usize,
    /// Who left it without notice (ended ones): the exit reads on the agreement's own line and
    /// not again among the breaches (UD3).
    pub left: Vec<ExitLine>,
}

impl AgreementLine {
    /// 3 (`shadow::peace_holds`): the parties across the table from `me` in a treaty signed
    /// there (`agreement-…`), whose AI opens no crisis against it while the treaty holds the
    /// pair; empty for any other treaty or with `me` on neither side.
    pub fn held_by_peace(&self, me: &str) -> &[String] {
        if !self.key.starts_with("agreement-") {
            return &[];
        }
        if self.side_a.iter().any(|t| t == me) {
            &self.side_b
        } else if self.side_b.iter().any(|t| t == me) {
            &self.side_a
        } else {
            &[]
        }
    }

    /// 3: the last month an ended treaty still holds the pair, `cooldown` months after the end
    /// of its last year (`shadow::peace_holds`: while `(end + 1) × 12 + cooldown > year × 12 +
    /// month`); `None` for one without an end.
    pub fn peace_until(&self, cooldown: u32) -> Option<(i32, u8)> {
        let last = (self.ends? + 1) * 12 + i32::try_from(cooldown).ok()? - 1;
        let year = (last - 1).div_euclid(12);
        Some((year, (last - year * 12) as u8))
    }

    /// The day (ISO) the last clause ends when every clause has its own end; `None` while one
    /// lasts without end. An agreement may end this way with no term of its own.
    pub fn clauses_until(&self) -> Option<&str> {
        let mut last = None;
        for c in &self.clauses {
            last = last.max(Some(c.until.as_deref()?));
        }
        last
    }

    /// [`Self::peace_until`] while the hold lasts, read in `now` (year, month).
    pub fn still_held(&self, cooldown: u32, now: (i32, u8)) -> Option<(i32, u8)> {
        self.peace_until(cooldown).filter(|&until| until >= now)
    }

    fn of(a: &Agreement, me: &str) -> Self {
        let tags = |v: Vec<&str>| v.into_iter().map(str::to_owned).collect::<Vec<_>>();
        AgreementLine {
            id: a.id,
            key: a.key.clone(),
            side_a: a.side_a.clone(),
            side_b: a.side_b.clone(),
            signed: a.signed,
            term_years: a.term_years,
            notice_years: a.notice_years,
            clauses: a
                .kept
                .iter()
                .map(|c| {
                    let givers = tags(a.side(&c.giver));
                    ClauseLine {
                        key: c.kind.key(),
                        mine: givers.iter().any(|g| g == me),
                        givers,
                        receivers: tags(a.side(&c.receiver)),
                        until: c.until.clone(),
                    }
                })
                .collect(),
            arms: a
                .kept
                .iter()
                .filter_map(|c| match &c.kind {
                    bf_sim::treaty::ClauseKind::ArmsLimit { caps } => Some(caps),
                    _ => None,
                })
                .flatten()
                .filter(|x| x.party == me && x.category.by_type())
                .map(|x| (x.category, x.max))
                .collect(),
            arms_clauses: a
                .kept
                .iter()
                .filter(|c| match &c.kind {
                    bf_sim::treaty::ClauseKind::ArmsLimit { caps } => {
                        caps.iter().any(|x| x.party == me && x.category.by_type())
                    }
                    _ => false,
                })
                .count(),
            left: Vec::new(),
            ends: match a.status {
                AgreementStatus::Ended { year } => Some(year),
                AgreementStatus::InForce => a.term_years.map(|t| a.signed + i32::from(t)),
            },
        }
    }

    /// The clauses the player's country gives: what denouncing without notice breaks.
    pub fn given(&self) -> impl Iterator<Item = &ClauseLine> {
        self.clauses.iter().filter(|c| c.mine)
    }
}

/// 3 (`shadow::peace_holds`): the countries whose AI opens no crisis against `me` for a treaty
/// signed at the table, by index, each with the last month it holds; `None` while one is in
/// force.
pub fn held_pairs(
    world: &GameWorld,
    me: &str,
    date: laplace_schelling::calendar::Date,
    cooldown: u32,
) -> Vec<(u16, Option<(i32, u8)>)> {
    let binds = |a: &AgreementLine, tag: &str| a.held_by_peace(me).iter().any(|t| t == tag);
    let lines = |v: &[Agreement]| -> Vec<AgreementLine> {
        v.iter().map(|a| AgreementLine::of(a, me)).collect()
    };
    let (in_force, ended) = (
        lines(&world.treaties.agreements),
        lines(&world.treaties.ended),
    );
    world
        .countries
        .iter()
        .enumerate()
        .filter(|(_, (_, c))| {
            c.tag != me && bf_sim::shadow::peace_holds(world, date, cooldown, me, &c.tag)
        })
        .map(|(i, (_, c))| {
            let until = if in_force.iter().any(|a| binds(a, &c.tag)) {
                None
            } else {
                ended
                    .iter()
                    .filter(|a| binds(a, &c.tag))
                    .filter_map(|a| a.peace_until(cooldown))
                    .max()
            };
            (i as u16, until)
        })
        .collect()
}

/// One breach that touches the player's country.
#[derive(Clone, Debug, PartialEq)]
pub struct BreachLine {
    /// The day of the last one, when the same breach repeats.
    pub date: laplace_schelling::calendar::Date,
    /// The day of the first one, and how many times it was recorded: a clause that fails its
    /// monthly test is one line, not one a month.
    pub since: laplace_schelling::calendar::Date,
    pub times: u32,
    pub agreement: String,
    pub clause: Option<&'static str>,
    pub by: String,
    pub harmed: Vec<String>,
    /// What the harmed lose with the last one, real dollars.
    pub value: f64,
    pub cause: BreachCause,
}

/// The breaches, latest first, with the repeats of one (same agreement, clause, breaker, harmed
/// and cause) on the line of its last day.
fn grouped(latest_first: impl Iterator<Item = BreachLine>) -> Vec<BreachLine> {
    let mut out: Vec<BreachLine> = Vec::new();
    for b in latest_first {
        let same = out.iter_mut().find(|o| {
            (&o.agreement, o.clause, &o.by, &o.harmed, &o.cause)
                == (&b.agreement, b.clause, &b.by, &b.harmed, &b.cause)
        });
        match same {
            Some(o) => {
                o.since = b.since;
                o.times += 1;
            }
            None => out.push(b),
        }
    }
    out
}

/// One country's reputation: what its broken promises weigh, by kind.
#[derive(Clone, Debug, PartialEq)]
pub struct ReputationLine {
    pub tag: String,
    pub general: f64,
    pub security: f64,
    /// Its GDP of the last year: a promise is discounted by the reputation over it.
    pub gdp: f64,
}

/// FN16: a pact a country left without notice (its `Denounced` breaches, the agreement ended),
/// one line per agreement and country.
#[derive(Clone, Debug, PartialEq)]
pub struct ExitLine {
    pub date: laplace_schelling::calendar::Date,
    pub by: String,
    pub agreement: String,
    /// The clauses it broke by leaving.
    pub clauses: Vec<&'static str>,
    /// The parties it owed the clauses to.
    pub partners: Vec<String>,
    /// What the partners lose, real dollars (the breaches' sum).
    pub value: f64,
    /// The player's country is among the partners.
    pub ours: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AgreementsView {
    pub me: String,
    pub in_force: Vec<AgreementLine>,
    pub ended: Vec<AgreementLine>,
    pub breaches: Vec<BreachLine>,
    /// Causes the player's country holds (`true`) or faces: (other party, value, held).
    pub causes: Vec<(String, f64, bool)>,
    /// The reputation is kept (`Switches::reputation`).
    pub reputation_on: bool,
    /// Every country with a reputation, the heaviest first; the player's always.
    pub reputation: Vec<ReputationLine>,
    /// Denunciations sent and not yet carried out (the table's next Monday).
    pub pending: Vec<u32>,
    /// The negotiation table runs (`Switches::negotiation`): it carries denunciations out.
    pub can_denounce: bool,
    /// With `Switches::arms_by_type`: what denouncing one clause of caps by type is worth to
    /// the other parties, real dollars (a year of months above the cap, AL6).
    pub arms_value: Option<f64>,
    /// AL9: the countries the player's suspects of rearming in secret, and those that suspect
    /// it (`GameWorld::arms.suspected`).
    pub suspects: Vec<String>,
    pub suspected_by: Vec<String>,
    /// FN16 (`Switches::ai_denounce`): the pacts other countries left, the latest first; `None`
    /// with the switch off.
    pub exits: Option<Vec<ExitLine>>,
    /// 3 (`Switches::crisis_after_peace`, with the AI's crises): the months after its end a
    /// treaty signed at the table still holds the pair (`ShadowRules::cooldown_months`); `None`
    /// with the switch off.
    pub peace_holds: Option<u32>,
    pub signature: Signature,
}

/// The agreements, ended ones, breaches, denunciations asked, reputations, the month, and the
/// caps by type in force (a denunciation of caps drops some).
pub type Signature = (usize, usize, usize, usize, usize, (i32, u8), usize, usize);

pub fn signature(world: &GameWorld, month: (i32, u8)) -> Signature {
    let t = &world.treaties;
    (
        t.agreements.len(),
        t.ended.len(),
        t.breaches.len(),
        t.table.denounce.len(),
        t.reputation.len(),
        month,
        t.agreements
            .iter()
            .flat_map(|a| &a.kept)
            .filter_map(|c| match &c.kind {
                bf_sim::treaty::ClauseKind::ArmsLimit { caps } => Some(caps.len()),
                _ => None,
            })
            .sum(),
        world.arms.suspected.len(),
    )
}

/// AL9: the tags `me` suspects (`mine`), or those that suspect it.
fn suspicion(world: &GameWorld, me: &str, mine: bool) -> Vec<String> {
    let Some(c) = world.countries.iter().position(|(_, x)| x.tag == me) else {
        return Vec::new();
    };
    let tag = |i: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(i))
            .map(|(_, x)| x.tag.clone())
    };
    world
        .arms
        .suspected
        .iter()
        .filter_map(|&(who, whom)| {
            if mine && usize::from(who) == c {
                tag(whom)
            } else if !mine && usize::from(whom) == c {
                tag(who)
            } else {
                None
            }
        })
        .collect()
}

/// The agreements a country left without notice, by agreement, the latest first. A denunciation of
/// the caps by type alone (AL6) leaves the agreement in force and is not here.
fn exits(t: &bf_sim::treaty::TreatyState, me: &str) -> Vec<(u32, ExitLine)> {
    let mut out: Vec<(u32, ExitLine)> = Vec::new();
    for b in t
        .breaches
        .iter()
        .rev()
        .filter(|b| matches!(b.cause, BreachCause::Denounced))
    {
        let Some(a) = t.ended.iter().find(|a| a.id == b.agreement) else {
            continue;
        };
        let value = b.value.to_f64_lossy();
        let clause = a.kept.get(usize::from(b.clause)).map(|c| c.kind.key());
        if let Some((_, x)) = out.iter_mut().find(|(id, x)| *id == a.id && x.by == b.by) {
            x.value += value;
            if let Some(c) = clause.filter(|c| !x.clauses.contains(c)) {
                x.clauses.push(c);
            }
            for h in &b.harmed {
                if !x.partners.contains(h) {
                    x.partners.push(h.clone());
                }
            }
            x.ours |= b.harmed.iter().any(|h| h == me);
            continue;
        }
        out.push((
            a.id,
            ExitLine {
                date: b.date,
                by: b.by.clone(),
                agreement: a.key.clone(),
                clauses: clause.into_iter().collect(),
                partners: b.harmed.clone(),
                value,
                ours: b.harmed.iter().any(|h| h == me),
            },
        ));
    }
    out
}

/// The player's agreements; `None` without a player or without any agreement on record.
/// `ai_denounce`: the pacts other countries left are read too (FN16).
pub fn read(
    world: &GameWorld,
    me: &str,
    month: (i32, u8),
    can_denounce: bool,
    ai_denounce: bool,
) -> Option<AgreementsView> {
    let t = &world.treaties;
    if t.agreements.is_empty() && t.ended.is_empty() {
        return None;
    }
    let mine = |a: &&Agreement| a.side_a.iter().chain(&a.side_b).any(|x| x == me);
    let in_force: Vec<AgreementLine> = t
        .agreements
        .iter()
        .filter(mine)
        .map(|a| AgreementLine::of(a, me))
        .collect();
    let left = exits(t, me);
    let ended: Vec<AgreementLine> = t
        .ended
        .iter()
        .rev()
        .filter(mine)
        .map(|a| AgreementLine {
            left: left
                .iter()
                .filter(|(id, _)| *id == a.id)
                .map(|(_, x)| x.clone())
                .collect(),
            ..AgreementLine::of(a, me)
        })
        .collect();
    let find = |id: u32| t.agreements.iter().chain(&t.ended).find(|a| a.id == id);
    let breaches = grouped(
        t.breaches
            .iter()
            .rev()
            .filter(|b| b.by == me || b.harmed.iter().any(|h| h == me))
            .filter(|b| {
                let told =
                    |a: &AgreementLine| a.id == b.agreement && a.left.iter().any(|x| x.by == b.by);
                !matches!(b.cause, BreachCause::Denounced) || !ended.iter().any(told)
            })
            .map(|b| {
                let a = find(b.agreement);
                let bond = b.agreement == bf_sim::war::third::BOND;
                BreachLine {
                    date: b.date,
                    since: b.date,
                    times: 1,
                    agreement: if bond {
                        crate::crisis_view::BOND_KEY.to_owned()
                    } else {
                        a.map_or_else(String::new, |a| a.key.clone())
                    },
                    clause: if bond {
                        Some("defence")
                    } else {
                        a.and_then(|a| a.kept.get(usize::from(b.clause)))
                            .map(|c| c.kind.key())
                    },
                    by: b.by.clone(),
                    harmed: b.harmed.clone(),
                    value: b.value.to_f64_lossy(),
                    cause: b.cause,
                }
            }),
    );
    let causes = t
        .causes
        .iter()
        .filter_map(|c| {
            if c.holder == me {
                Some((c.against.clone(), c.value.to_f64_lossy(), true))
            } else if c.against == me {
                Some((c.holder.clone(), c.value.to_f64_lossy(), false))
            } else {
                None
            }
        })
        .collect();
    let gdp = |tag: &str| {
        world
            .countries
            .iter()
            .position(|(_, c)| c.tag == tag)
            .and_then(|i| world.econ.markets.get(i))
            .map_or(0.0, |m| m.gdp_last_year.to_f64_lossy())
    };
    let mut reputation: Vec<ReputationLine> = t
        .reputation
        .iter()
        .filter(|(tag, r)| {
            tag.as_str() == me || r.general.is_positive() || r.security.is_positive()
        })
        .map(|(tag, r)| ReputationLine {
            tag: tag.clone(),
            general: r.general.to_f64_lossy(),
            security: r.security.to_f64_lossy(),
            gdp: gdp(tag),
        })
        .collect();
    if !reputation.iter().any(|r| r.tag == me) {
        reputation.push(ReputationLine {
            tag: me.to_owned(),
            general: 0.0,
            security: 0.0,
            gdp: gdp(me),
        });
    }
    reputation.sort_by(|a, b| {
        (b.general + b.security)
            .total_cmp(&(a.general + a.security))
            .then(a.tag.cmp(&b.tag))
    });
    Some(AgreementsView {
        me: me.to_owned(),
        in_force,
        ended,
        breaches,
        causes,
        reputation_on: t.reputation_on,
        reputation,
        pending: t
            .table
            .denounce
            .iter()
            .filter(|(_, tag)| tag == me)
            .map(|(id, _)| *id)
            .collect(),
        can_denounce,
        arms_value: None,
        peace_holds: None,
        suspects: suspicion(world, me, true),
        suspected_by: suspicion(world, me, false),
        exits: ai_denounce.then(|| {
            let others = left.into_iter().map(|(_, x)| x);
            others.filter(|x| x.by != me).collect()
        }),
        signature: signature(world, month),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(key: &str, ends: Option<i32>) -> AgreementLine {
        AgreementLine {
            id: 1,
            key: key.into(),
            side_a: vec!["CHN".into()],
            side_b: vec!["JAP".into(), "MAN".into()],
            signed: 1947,
            term_years: None,
            notice_years: 0,
            clauses: Vec::new(),
            ends,
            arms: Vec::new(),
            arms_clauses: 0,
            left: Vec::new(),
        }
    }

    #[test]
    fn a_breach_repeated_every_month_is_one_line() {
        let breach = |month: u8, by: &str, value: f64| {
            let date = laplace_schelling::calendar::Date::new(1931, month, 1);
            BreachLine {
                date,
                since: date,
                times: 1,
                agreement: "versailles".into(),
                clause: Some("arms_limit"),
                by: by.into(),
                harmed: vec!["FRA".into()],
                value,
                cause: BreachCause::TestFailed,
            }
        };
        let lines = grouped(
            [
                breach(7, "GER", 3.0),
                breach(6, "HUN", 9.0),
                breach(6, "GER", 2.0),
                breach(5, "GER", 1.0),
            ]
            .into_iter(),
        );
        assert_eq!(lines.len(), 2);
        assert_eq!((lines[0].times, lines[0].value), (3, 3.0));
        assert_eq!((lines[0].since.month, lines[0].date.month), (5, 7));
        assert_eq!((lines[1].by.as_str(), lines[1].times), ("HUN", 1));
    }

    /// The last month shown is the last one `shadow::peace_holds` counts: the hold is
    /// `(end + 1) × 12 + cooldown > year × 12 + month`.
    #[test]
    fn the_peace_holds_until_the_month_the_sim_reads() {
        for cooldown in [1, 11, 12, 13, 60] {
            for end in [1949, 1950] {
                let (y, m) = line("agreement-1", Some(end))
                    .peace_until(cooldown)
                    .unwrap();
                assert!((1..=12).contains(&m), "{cooldown} {end}: {m}");
                let holds =
                    |year: i32, month: i32| (end + 1) * 12 + cooldown as i32 > year * 12 + month;
                assert!(holds(y, i32::from(m)), "{cooldown} {end}: {y}-{m}");
                let (ny, nm) = if m == 12 {
                    (y + 1, 1)
                } else {
                    (y, i32::from(m) + 1)
                };
                assert!(!holds(ny, nm), "{cooldown} {end}: {ny}-{nm}");
            }
        }
        assert_eq!(
            line("agreement-1", Some(1950)).peace_until(60),
            Some((1955, 11))
        );
        assert_eq!(line("agreement-1", None).peace_until(60), None);
        // The line goes with the hold, in the middle of the year.
        let a = line("agreement-1", Some(1950));
        assert_eq!(a.still_held(54, (1955, 5)), Some((1955, 5)));
        assert_eq!(a.still_held(54, (1955, 6)), None);
    }

    /// The end of the last clause, and none while one clause has no end.
    #[test]
    fn an_agreement_ends_with_its_last_clause() {
        let clause = |until: Option<&str>| ClauseLine {
            key: "occupation",
            givers: vec!["GER".into()],
            receivers: vec!["FRA".into()],
            mine: true,
            until: until.map(str::to_owned),
        };
        let mut a = line("rhineland_occupation", None);
        assert_eq!(a.clauses_until(), None);
        a.clauses = vec![clause(Some("1935-03-01")), clause(Some("1935-01-10"))];
        assert_eq!(a.clauses_until(), Some("1935-03-01"));
        a.clauses.push(clause(None));
        assert_eq!(a.clauses_until(), None);
    }

    /// Only a treaty signed at the table, and only the parties across it from the player.
    #[test]
    fn the_peace_holds_the_parties_across_the_table() {
        let a = line("agreement-1", None);
        assert_eq!(a.held_by_peace("CHN"), ["JAP", "MAN"]);
        assert_eq!(a.held_by_peace("JAP"), ["CHN"]);
        assert!(a.held_by_peace("USA").is_empty());
        assert!(line("treaty-locarno", None).held_by_peace("CHN").is_empty());
    }
}
