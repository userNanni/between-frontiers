//! What the demand screen reads: the player's pending independence demands (`bf_sim::borders::
//! independence::demands_of`) and the price of each answer (`answer_effects`), computed by the
//! simulation once a month.

use bf_sim::borders::independence::{
    Answer, DemandView, Effects, IndependenceSetup, SelfRuleBound,
};
use bf_sim::game::GameWorld;
use laplace_schelling::calendar::Date;

/// The answers the player can give, in the order the screen offers them.
pub const ANSWERS: [Answer; 4] = [
    Answer::SelfRule,
    Answer::Dominion,
    Answer::Independence,
    Answer::Refused,
];

#[derive(Clone, Debug, PartialEq)]
pub struct Demand {
    pub view: DemandView,
    /// The price of each of [`ANSWERS`], in that order.
    pub effects: Vec<Option<Effects>>,
    /// I1 (`self_rule_literacy`): the self-rule condition's bound lifted by the unit's literacy;
    /// `None` with the switch off.
    pub self_rule: Option<SelfRuleBound>,
    /// `account_full_value`: the parts of the value (tribute, captive market, capital, settlers),
    /// each its share of today's total (`independence::value_terms`); `None` with the switch off.
    pub value_terms: Option<[f64; 4]>,
    /// `account_by_people`: the unit's share of the world's colonial people, which weighs the
    /// international cost (`independence::world_colonial_part`); `None` with the switch off.
    pub people_part: Option<f64>,
    /// I2 (`self_rule_by_bond`): the unit's bond to its owner and whether the owner already granted
    /// self-rule to that bond (`IndependenceSetup::bond_of`, `granted`); `None` with the switch off.
    pub bond: Option<(bf_sim::scenario::SubjectKind, bool)>,
    /// NLD3 (`secession_debt`): the public debt the unit takes if it separates (independence,
    /// dominion or revolt), its income share (`op::preview`); `None` with the switch off.
    pub debt: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DemandsView {
    pub month: (i32, u8),
    pub tag: String,
    pub demands: Vec<Demand>,
    /// Every country's tag in the simulation's order, for the payers' names.
    pub tags: Vec<String>,
}

/// The demands pending on country `tag`; `None` without a player or the independence rules.
pub fn read(
    world: &GameWorld,
    setup: Option<&IndependenceSetup>,
    borders: Option<&bf_sim::borders::op::BorderRules>,
    tag: Option<&str>,
    date: Date,
) -> Option<DemandsView> {
    let setup = setup?;
    let tag = tag?;
    let owner = world.countries.iter().position(|(_, c)| c.tag == tag)? as u16;
    let demands = bf_sim::borders::independence::demands_of(setup, world, owner)
        .into_iter()
        // An answer given and not yet acted on takes the demand off the list.
        .filter(|v| !world.independence.answers.iter().any(|(u, _)| *u == v.unit))
        .map(|view| {
            let effects = ANSWERS
                .iter()
                .map(|a| {
                    bf_sim::borders::independence::answer_effects(setup, world, &view.unit, *a)
                })
                .collect();
            let self_rule =
                bf_sim::borders::independence::self_rule_bound(setup, world, &view.unit);
            let unit = world.independence.units.iter().find(|u| u.key == view.unit);
            let value_terms = unit
                .and_then(|u| bf_sim::borders::independence::value_terms(setup, world, u))
                .and_then(|t| {
                    let total = t.total().to_f64_lossy();
                    (total > 0.0).then(|| {
                        [t.tribute, t.trade, t.capital, t.settlers]
                            .map(|x| x.to_f64_lossy() / total)
                    })
                });
            let people_part = unit
                .and_then(|u| bf_sim::borders::independence::world_colonial_part(setup, world, u))
                .map(|x| x.to_f64_lossy());
            let bond = setup
                .bond_of(&view.unit)
                .map(|k| (k, setup.granted(world, owner, &view.unit)));
            let debt = borders
                .filter(|b| b.secession_debt)
                .and_then(|b| {
                    bf_sim::borders::op::preview(world, b, usize::from(owner), &view.states)
                })
                .map(|p| p.debt.to_f64_lossy());
            Demand {
                view,
                effects,
                self_rule,
                value_terms,
                people_part,
                bond,
                debt,
            }
        })
        .collect();
    Some(DemandsView {
        month: (date.year, date.month),
        tag: tag.to_owned(),
        demands,
        tags: world.countries.iter().map(|(_, c)| c.tag.clone()).collect(),
    })
}

pub fn answer_key(a: Answer) -> &'static str {
    match a {
        Answer::Pending => "independence-answer-pending",
        Answer::SelfRule => "independence-answer-self_rule",
        Answer::Dominion => "independence-answer-dominion",
        Answer::Independence => "independence-answer-independence",
        Answer::Refused => "independence-answer-refused",
    }
}
