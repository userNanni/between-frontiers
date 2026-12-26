//! The player's treasury, currency and debt, copied out of the world for the government window.
//!
//! The simulation keeps last week's accounts; this view keeps them as they are (weekly, in real
//! dollars at 1925 base prices) and the screens say how they turn them into yearly figures.

use bf_sim::econ::money::Money;
use bf_sim::econ::public::CLASS_OF;
use bf_sim::econ::state::{Budget, Laws, TAX_CLASSES};
use bf_sim::game::GameWorld;
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

/// A work in the player's construction queue.
#[derive(Clone, Debug, PartialEq)]
pub struct Work {
    /// Index into the catalogue's buildings.
    pub kind: u16,
    /// Map state the work is in (0: unknown).
    pub state: u16,
    pub public: bool,
    /// Construction points the work costs and those still missing.
    pub points: f64,
    pub left: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GovernmentView {
    /// Date the view was read on.
    pub date: Date,
    pub budget: Budget,
    /// The budget levers (D1, D2, D4, D5): what the rule gives, what is fixed, the limits.
    pub levers: Option<bf_sim::econ::levers::LeversView>,
    /// The state's purchases and their military share (D3); filled where the catalogue is known.
    pub purchases: Option<bf_sim::econ::levers::PurchasesView>,
    /// Where the treasury issues (D9).
    pub issuance: Option<bf_sim::econ::levers::IssuanceView>,
    pub money: Money,
    /// `folder_delegation` is on: each lever shows whose it is, and the bank's autonomy keeps the
    /// rate from the government.
    pub folders: bool,
    /// What the folders propose and did; filled with the rules, `None` with the switch off.
    pub folder: Option<crate::folder_view::FolderView>,
    pub laws: Laws,
    /// Cash in the treasury (negative: bills nobody would lend for).
    pub treasury: f64,
    /// GDP of the last full year, real dollars.
    pub gdp_last_year: f64,
    /// Workers on the state payroll (civil servants, clergy, soldiers).
    pub gov_workers: i64,
    /// Last week's income after tax of each tax class, and the people in it.
    pub class_income: [f64; TAX_CLASSES],
    pub class_people: [i64; TAX_CLASSES],
    /// Whether the central bank lends the treasury what nobody else will, this year.
    pub subordinate: bool,
    /// The construction queue, oldest first.
    pub works: Vec<Work>,
    /// The terms of this week's purchases rule.
    pub goods_rule: GoodsRule,
    /// Last week's research and development: what the treasury paid (inside public services)
    /// and what the firms' fund paid, and the treasury's legal share (`research_state_share`).
    pub research: [f64; 2],
    pub research_state_share: f64,
    /// The adult literacy campaign, running or possible; `None` without schooling data.
    pub campaign: Option<bf_sim::demography::education::CampaignOutlook>,
    /// Last week's customs duties (`econ::customs`), inside `Budget::revenue`.
    pub customs: f64,
    /// What the debts between governments moved last week, received and paid, interest and
    /// principal. `econ::money::treaty_service` puts the paid side inside `Budget::interest`; the
    /// received side reaches the cash and is in no line of `Budget`. The transfers by treaty or
    /// occupation are in neither: monthly or one-off, a week of them says nothing of a year.
    pub between_governments: [f64; 2],
    /// What this treasury owes other governments (`treaty::Ledger::owed_by`) at today's exchange
    /// rate: the part of `Budget::debt` that `Money::total_debt` leaves out.
    pub owed_governments: f64,
    /// The balance of payments of the last full year (`econ::payments::view`).
    pub payments: bf_sim::econ::payments::PaymentsView,
    /// The exchange regime, reserves and capital; `None` while the gold standard is off.
    pub gold: Option<crate::gold_view::GoldView>,
    /// The state's offices with computers; `None` without `computer_efficiency` and
    /// `fiscal_capacity`.
    pub admin: Option<AdminLine>,
    /// Paid propaganda (MD4); `None` without the media's rules.
    pub propaganda: Option<crate::propaganda_view::PropagandaView>,
    /// The war economy (EG1); `None` with `war_economy` off.
    pub war_economy: Option<crate::war_economy_view::WarEconomyView>,
    /// The investment fund's debt (C2); `None` with `private_debt` off.
    pub private_debt: Option<crate::private_debt_view::PrivateDebtView>,
    /// The confidence (C3) and its series (C1); `None` with `confidence` off.
    pub confidence: Option<crate::confidence_view::ConfidenceView>,
    /// The mood of the share market and its chart; `None` with `market_mood` off.
    pub mood: Option<crate::mood_view::MoodView>,
    /// Capital across borders and its brake; `None` with `foreign_flow` off.
    pub foreign_capital: Option<crate::foreign_capital_view::ForeignCapitalView>,
}

/// The budget rule that sets the state's purchases (`econ::public::goods_budget`), term by
/// term, weekly.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GoodsRule {
    /// Average weekly revenue and the deficit the debt rule allows.
    pub revenue: f64,
    pub deficit_room: f64,
    /// What comes off: payroll, public services, public works, interest.
    pub committed: f64,
    /// The floor: a share of the payroll.
    pub floor: f64,
    /// Share of the plan kept (cash the treasury could not borrow, interest above a tenth of
    /// revenue), 0.25–1.
    pub austerity: f64,
    /// The rule's total, with a tenth of the cash beyond twice the reserve on top.
    pub total: f64,
}

fn f(x: Fixed) -> f64 {
    x.to_f64_lossy()
}

/// The state's offices with computers (`econ::admin`): what a servant collects against one by
/// hand, the technology behind it, and the computers ordered and found last week (lots).
#[derive(Clone, Debug, PartialEq)]
pub struct AdminLine {
    pub worth: f64,
    /// The newest computing technology at the industrial stage in the country; `None` before it.
    pub tech: Option<String>,
    pub computers: Option<(f64, f64)>,
}

/// The offices' line of country `ci`, from the market's outputs and the rule.
pub fn admin_line(
    world: &GameWorld,
    ci: usize,
    rules: Option<&bf_sim::econ::admin::AdminRules>,
    tree: Option<&bf_sim::research::TechTree>,
) -> Option<AdminLine> {
    let m = world.econ.markets.get(ci)?;
    let worth = m.admin_efficiency?;
    let tech = rules.zip(tree).and_then(|(r, t)| {
        let stages = world.research.stage.get(ci)?;
        r.steps
            .iter()
            .rev()
            .find(|(k, _, _)| {
                stages
                    .get(usize::from(*k))
                    .is_some_and(|s| *s >= bf_sim::research::Stage::Industrial)
            })
            .and_then(|(k, _, _)| t.techs.get(usize::from(*k)))
            .map(|x| x.key.clone())
    });
    Some(AdminLine {
        worth: worth.to_f64_lossy(),
        tech,
        computers: m
            .admin_computers
            .map(|(a, b)| (a.to_f64_lossy(), b.to_f64_lossy())),
    })
}

impl GovernmentView {
    /// Tax each class paid last week: its income after tax grossed up by its rate. The rates
    /// may have moved since the week was settled, so the classes are scaled to the treasury's
    /// own total.
    pub fn tax_by_class(&self) -> [f64; TAX_CLASSES] {
        let mut out = [0.0; TAX_CLASSES];
        for (c, o) in out.iter_mut().enumerate() {
            let rate = f(self.budget.tax_rates[c]).min(0.99);
            *o = self.class_income[c] * rate / (1.0 - rate);
        }
        let sum: f64 = out.iter().sum();
        let total = self.income_tax();
        if sum > 0.0 {
            for o in &mut out {
                *o *= total / sum;
            }
        }
        out
    }

    /// Last week's income tax: the revenue less the tax on consumption, the profit of state
    /// firms and the customs duties, which `Budget::revenue` holds too.
    pub fn income_tax(&self) -> f64 {
        let b = &self.budget;
        (f(b.revenue) - f(b.revenue_indirect) - f(b.revenue_firms) - self.customs).max(0.0)
    }

    /// Last week's revenue by source: income tax, tax on consumption, profit of state firms,
    /// customs duties. They add up to `Budget::revenue`.
    pub fn revenue_sources(&self) -> [f64; 4] {
        let b = &self.budget;
        [
            self.income_tax(),
            f(b.revenue_indirect),
            f(b.revenue_firms),
            self.customs,
        ]
    }

    /// Last week's interest on the public debt: `Budget::interest` without what was paid to other
    /// governments, which has a line of its own.
    pub fn debt_interest(&self) -> f64 {
        f(self.budget.interest) - self.between_governments[1]
    }

    /// Last week's spending: payroll, goods, public services, public works, interest on the
    /// public debt. With what was paid to other governments, it adds up to the `Budget`.
    pub fn spending(&self) -> [f64; 5] {
        let b = &self.budget;
        [
            f(b.payroll),
            f(b.goods),
            f(b.services),
            f(b.works),
            self.debt_interest(),
        ]
    }

    /// What came into the treasury last week: the revenue and what other governments paid on
    /// their debts.
    pub fn received(&self) -> f64 {
        f(self.budget.revenue) + self.between_governments[0]
    }

    /// What left it: the spending and what was paid to other governments on ours.
    pub fn paid_out(&self) -> f64 {
        self.spending().iter().sum::<f64>() + self.between_governments[1]
    }

    /// Last week's balance (bonds sold cover a deficit).
    pub fn balance(&self) -> f64 {
        self.received() - self.paid_out()
    }

    /// The rate the government fixes, where it is the one to decide.
    pub fn rate_fixed(&self) -> Option<Fixed> {
        self.money.rate_fixed(self.date.year, self.folders)
    }

    /// Cash the treasury keeps before it pays for new public works.
    pub fn reserve(&self) -> f64 {
        f(self.budget.revenue_avg) * bf_sim::econ::public::RESERVE_WEEKS as f64
    }
}

/// Reads the player's country; `None` without a player or an economy.
pub fn read(
    world: &GameWorld,
    tag: Option<&str>,
    date: Date,
    research: Option<u16>,
    education: Option<(&bf_sim::demography::education::EducationRules, f64)>,
) -> Option<GovernmentView> {
    let tag = tag?;
    let ci = world.countries.iter().position(|(_, c)| c.tag == tag)?;
    let m = world.econ.markets.get(ci)?;
    let mut class_income = [0.0; TAX_CLASSES];
    let mut class_people = [0i64; TAX_CLASSES];
    for r in world
        .econ
        .regions
        .iter()
        .filter(|r| usize::from(r.market) == ci)
    {
        for (pi, p) in r.pops.iter().enumerate() {
            let c = CLASS_OF.get(pi).copied().unwrap_or(0);
            class_income[c] += f(p.income).max(0.0);
            class_people[c] += p.size;
        }
    }
    let works = m
        .queue
        .iter()
        .map(|p| Work {
            kind: p.kind,
            state: world
                .econ
                .regions
                .get(p.region as usize)
                .map_or(0, |r| r.state),
            public: p.public,
            points: f(p.points),
            left: f(p.left),
        })
        .collect();
    Some(GovernmentView {
        date,
        budget: m.budget.clone(),
        money: m.money.clone(),
        folders: false,
        folder: None,
        laws: m.laws.clone(),
        treasury: f(m.treasury),
        gdp_last_year: f(m.gdp_last_year),
        gov_workers: m.gov_workers,
        class_income,
        class_people,
        subordinate: m.money.subordinate(date.year),
        works,
        research: {
            let (state, firms) = bf_sim::econ::public::research_spending_of(m, research);
            [f(state), f(firms)]
        },
        research_state_share: research
            .map_or(0.0, |g| f(m.laws.effects[0].public_share(usize::from(g)))),
        levers: Some(bf_sim::econ::levers::view(m)),
        purchases: None,
        issuance: Some(bf_sim::econ::levers::issuance_view(m)),
        campaign: education.and_then(|(rules, price)| {
            bf_sim::demography::education::campaign_outlook(world, rules, price, ci)
        }),
        customs: world.tariffs.revenue.get(ci).map_or(0.0, |r| f(*r)),
        between_governments: world.payments.markets.get(ci).map_or([0.0; 2], |p| {
            let w = &p.week;
            [
                f(w.ledger_interest_received + w.ledger_principal_received),
                // Never more than the bill it is part of.
                f((w.ledger_interest_paid + w.ledger_principal_repaid).min(m.budget.interest)),
            ]
        }),
        owed_governments: f(world
            .econ
            .ledger
            .owed_by(ci as u16)
            .mul_div(m.money.real_exchange(), bf_sim::econ::money::INDEX_BASE)),
        payments: bf_sim::econ::payments::view(world, ci, date.year),
        gold: None,
        admin: None,
        propaganda: None,
        war_economy: None,
        private_debt: None,
        confidence: None,
        mood: None,
        foreign_capital: None,
        goods_rule: {
            use bf_sim::econ::public::{GOODS_PER_PAYROLL, austerity, goods_budget};
            let b = &m.budget;
            GoodsRule {
                revenue: f(b.revenue_avg),
                deficit_room: f(bf_sim::econ::money::deficit_room(m)),
                committed: f(b.payroll + b.services + b.works + b.interest),
                floor: f(b.payroll * GOODS_PER_PAYROLL),
                austerity: f(austerity(m)),
                total: f(goods_budget(m)),
            }
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(revenue: i64, indirect: i64, firms: i64) -> GovernmentView {
        let budget = Budget {
            revenue: Fixed::from_int(revenue),
            revenue_indirect: Fixed::from_int(indirect),
            revenue_firms: Fixed::from_int(firms),
            ..Budget::default()
        };
        GovernmentView {
            date: Date::new(1940, 1, 1),
            budget,
            money: Money::default(),
            folders: false,
            folder: None,
            laws: Laws::default(),
            treasury: 0.0,
            gdp_last_year: 0.0,
            gov_workers: 0,
            class_income: [100.0, 50.0, 20.0],
            class_people: [10, 5, 1],
            subordinate: false,
            works: Vec::new(),
            goods_rule: GoodsRule::default(),
            research: [0.0; 2],
            research_state_share: 0.0,
            campaign: None,
            customs: 0.0,
            between_governments: [0.0; 2],
            owed_governments: 0.0,
            payments: Default::default(),
            gold: None,
            admin: None,
            propaganda: None,
            war_economy: None,
            private_debt: None,
            confidence: None,
            mood: None,
            foreign_capital: None,
            levers: None,
            purchases: None,
            issuance: None,
        }
    }

    #[test]
    fn what_goes_to_other_governments_counts_in_the_balance() {
        // An interest bill of 50 already holds the 45 paid to other governments.
        let mut v = view(100, 0, 0);
        v.budget.interest = Fixed::from_int(50);
        assert_eq!(v.balance(), 50.0);
        v.between_governments = [0.0, 45.0];
        assert_eq!((v.debt_interest(), v.paid_out()), (5.0, 50.0));
        assert_eq!(v.balance(), 50.0);
        v.between_governments[0] = 5.0;
        assert_eq!((v.received(), v.balance()), (105.0, 55.0));
    }

    /// Germany pays reparations, France is paid them: in a game, the lines of the spending add up
    /// to the `Budget`, and what is owed to governments to the debt it leaves out.
    #[test]
    fn the_lines_of_the_spending_add_up_to_the_budget() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let data = bf_sim::data::GameData::load(&root).expect("game data");
        let mut s = bf_sim::game::Session::new(
            data.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(data.rules()),
        );
        let until = Date::new(1926, 1, 15);
        while s.clock().date < until {
            s.sim.step();
        }
        let near = |a: f64, b: f64| assert!((a - b).abs() <= 1e-3 * b.abs().max(1.0), "{a} {b}");
        for (tag, pays) in [("GER", true), ("FRA", false)] {
            let v = read(s.world(), Some(tag), until, None, None).expect("a country");
            let b = &v.budget;
            let whole = f(b.payroll + b.goods + b.services + b.works + b.interest);
            let lines = v.spending().iter().sum::<f64>() + v.between_governments[1];
            near(lines, whole);
            near(v.paid_out(), whole);
            near(v.balance() - v.between_governments[0], f(b.revenue) - whole);
            near(v.owed_governments, f(b.debt - v.money.total_debt()));
            assert!(v.debt_interest() >= 0.0, "{tag}");
            assert_eq!(v.between_governments[1] > 0.0, pays, "{tag}");
            assert_eq!(v.between_governments[0] > 0.0, !pays, "{tag}");
        }
    }

    #[test]
    fn the_sources_add_up_to_the_revenue_and_the_classes_to_the_income_tax() {
        let v = view(100, 15, 5);
        let [income, indirect, firms, customs] = v.revenue_sources();
        assert_eq!((income, indirect, firms, customs), (80.0, 15.0, 5.0, 0.0));
        assert!((income + indirect + firms - 100.0).abs() < 1e-9);
        let classes: f64 = v.tax_by_class().iter().sum();
        assert!((classes - income).abs() < 1e-6, "{classes}");
        // Without the new sources, the classes take the whole revenue, as before.
        let v = view(100, 0, 0);
        assert!((v.tax_by_class().iter().sum::<f64>() - 100.0).abs() < 1e-6);
        // The customs duties come off the income tax, not on top of the revenue.
        let v = GovernmentView {
            customs: 10.0,
            ..view(100, 15, 5)
        };
        let s = v.revenue_sources();
        assert_eq!(s, [70.0, 15.0, 5.0, 10.0]);
        assert!((s.iter().sum::<f64>() - 100.0).abs() < 1e-9);
    }
}
