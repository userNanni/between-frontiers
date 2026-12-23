//! The rare decisions of a war, drawn on their own: scorched earth tells once what is the same in
//! every region, and the resettlement's second step opens just below the state picked;
//! and a crisis says when the nuclear ceiling blocks the declaration.

mod common;

use bf_client::screens::{journal, resettle, scorch};
use bf_client::war_view::{Resettle, ResettleCandidate, Scorch, ScorchRegion};
use bf_i18n::{I18n, Locale};
use egui_kittest::Harness;
use egui_kittest::kittest::{Queryable, by};

fn i18n() -> I18n {
    I18n::load(&common::layout::root().join("assets/i18n"), Locale::PtBr).expect("the texts")
}

/// The top of the first text that holds `part`.
fn top<S>(h: &Harness<'_, S>, part: &str) -> Option<f32> {
    h.query_all(by().label_contains(part))
        .next()
        .map(|n| n.rect().top())
}

fn region(state: u16, weeks: u16) -> ScorchRegion {
    ScorchRegion {
        state,
        levels: 40,
        output: 0.1,
        weeks,
        would_burn: 125 * i32::from(weeks + 1),
    }
}

#[test]
fn what_is_alike_in_every_region_is_told_once() {
    let i18n = i18n();
    for (regions, column) in [
        (vec![region(1, 1), region(2, 1)], false),
        (vec![region(1, 1), region(2, 2)], true),
        (vec![region(1, 1)], true),
    ] {
        let s = Scorch {
            ordered: false,
            regions,
            burned: Vec::new(),
            first_week: 125,
            cap: 500,
            full_weeks: 4,
        };
        let mut st = scorch::ScorchUi::default();
        let mut h = Harness::builder()
            .with_size(egui::vec2(700.0, 600.0))
            .build_ui(|ui| {
                bf_ui_kit::theme::install(ui.ctx());
                let mut out = journal::Response::default();
                scorch::show(ui, &i18n, None, "POL", &s, &mut st, &mut out);
            });
        h.run_steps(3);
        assert_eq!(top(&h, "Semanas de luta").is_some(), column);
        assert_eq!(top(&h, "Em todas, 1 semana de luta").is_some(), !column);
        // The rule reads below the regions, beside the button.
        let (table, rule) = (top(&h, "Níveis de edifício"), top(&h, "Com a ordem dada"));
        assert!(table.unwrap() < rule.unwrap());
        assert!(rule.unwrap() < top(&h, "Dar a ordem…").unwrap());
    }
}

#[test]
fn the_second_step_opens_below_the_state_picked() {
    let i18n = i18n();
    let candidate = |region: u32| ResettleCandidate {
        region,
        state: region as u16,
        people: 1000 * u64::from(region),
        deaths_year: 10,
        cost: 1e6,
        rise: 55.0,
    };
    let r = Resettle {
        colony: "MYS".into(),
        share: 600,
        weeks: 52,
        recruit_cut: 500,
        deaths_per_mille: 10,
        resentment: 100,
        unit_people: 100_000,
        moved_share: 0,
        candidates: (901..=905).map(candidate).collect(),
        orders: Vec::new(),
    };
    let mut st = resettle::ResettleUi::default();
    let mut h = Harness::builder()
        .with_size(egui::vec2(760.0, 800.0))
        .build_ui(|ui| {
            bf_ui_kit::theme::install(ui.ctx());
            let mut out = journal::Response::default();
            resettle::show(ui, &i18n, None, &r, &mut st, &mut out);
        });
    h.run_steps(3);
    assert!(top(&h, "Confirmar o reassentamento").is_none());
    h.query_all(by().label("Reassentar…"))
        .nth(1)
        .expect("the second state's button")
        .click();
    h.run_steps(5);
    let row = |n: u32| {
        h.query_all(by().label(&n.to_string()))
            .next()
            .unwrap_or_else(|| panic!("no state {n}"))
            .rect()
    };
    let explain = h
        .query_all(by().label_contains("Reassentar 902"))
        .next()
        .expect("the costs again")
        .rect();
    let yes = h.get_by_label("Confirmar o reassentamento").rect();
    assert!(row(902).bottom() <= explain.top() + 1.0);
    assert!(explain.bottom() <= yes.top() + 1.0);
    assert!(
        yes.bottom() <= row(903).top() + 1.0,
        "{yes:?} over {:?}",
        row(903)
    );
    // The sentence takes the table's width, not one column's.
    assert!(explain.width() > 300.0, "{explain:?}");
}

/// Under the nuclear ceiling the refused demand says why the declaration is blocked, and its
/// button does nothing; without it, the sentence is not there and the button asks to confirm.
#[test]
fn a_crisis_says_when_the_declaration_is_blocked() {
    use bf_client::crisis_view::{CrisisLine, Role};
    use bf_client::screens::crisis;
    let i18n = i18n();
    for blocked in [true, false] {
        let line = CrisisLine {
            id: 3,
            by: "SOV".into(),
            target: "USA".into(),
            role: Role::Demander,
            stage: bf_sim::war::Stage::Refused,
            weeks_left: 0,
            deadline_weeks: 4,
            casus_belli: true,
            demand: bf_sim::treaty::Proposal {
                side_a: vec!["SOV".into()],
                side_b: vec!["USA".into()],
                clauses: Vec::new(),
                term_years: None,
                notice_years: 0,
            },
            states: Vec::new(),
            union: true,
            money: 0.0,
            weighing: bf_sim::war::Weighing {
                ratio: 1000,
                share: 1000,
                needed: None,
                yields: false,
                coerced: false,
                nuclear: 0,
            },
            land_by: 100_000,
            land_target: 100_000,
            joiners: None,
            nuclear: None,
            reach: None,
            blocked,
            by_mobilized: false,
            target_mobilized: false,
        };
        let mut st = crisis::CrisisUi::default();
        {
            let mut h = Harness::builder()
                .with_size(egui::vec2(900.0, 800.0))
                .build_ui(|ui| {
                    bf_ui_kit::theme::install(ui.ctx());
                    let mut out = journal::Response::default();
                    crisis::show_crisis(ui, &i18n, None, &line, &mut st, &mut out);
                });
            h.run_steps(3);
            assert_eq!(top(&h, "A declaração está bloqueada").is_some(), blocked);
            h.query_all(by().label("Declarar guerra…"))
                .next()
                .expect("the declaration")
                .click();
            h.run_steps(3);
        }
        assert_eq!(st.confirm, (!blocked).then_some((3, true)));
    }
}
