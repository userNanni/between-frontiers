//! Prints of a payment past what the treasury can pay at sight (PG1) at the negotiation table:
//! France asks the United Kingdom, played, for more than its cash and credit. The proposal
//! received cannot be accepted as it is; the counter shows the clause past the limit and "Move
//! the rest to a debt"; after it, the payment is within the limit beside the debt. Portuguese and
//! English at 1280 × 720.
//! `cargo test -p bf-client --release --test shots_at_sight -- --ignored`; images in
//! `target/screenshots/at-sight/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use bf_client::App;
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::treaty_table::Pending;
use egui::Key;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;
use shots::*;

fn wait(h: &mut Harness<'_, App>) {
    h.event(egui::Event::PointerGone);
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Scrolls the button that has `part` into view, then clicks it where it is now.
fn press(h: &mut Harness<'_, App>, part: &str) {
    let find = |h: &Harness<'_, App>, go: bool| {
        let b = h
            .query_all(egui_kittest::kittest::by().label_contains(part))
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .unwrap_or_else(|| panic!("button with {part}"));
        if go { b.click() } else { b.scroll_to_me() }
    };
    find(h, false);
    h.run_steps(4);
    find(h, true);
    wait(h);
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn the_payment_past_the_limit() {
    let env = rules_env::rules_env();
    let dir = root().join("data");
    let rd1 = bf_sim::data::GameData::profile(&dir, "rd1").expect("rd1");
    env.set(&format!("{rd1},payment_within_cash"));
    let switches = bf_sim::data::GameData::switches_in(&dir).expect("switches");
    let today = Date::new(1925, 2, 3);
    let mut s = session("GBR", today, switches);
    let limit = bf_sim::treaty_table::at_sight(s.world(), "GBR").total();
    assert!(limit > Fixed::ZERO);
    let clause = |kind, giver, receiver| Clause {
        kind,
        giver,
        receiver,
        until: None,
        note: None,
    };
    let amount = limit * Fixed::from_ratio(3, 2);
    s.sim.world_mut().treaties.table.open.push(Pending {
        id: 900,
        from: "FRA".into(),
        to: "GBR".into(),
        proposal: Proposal {
            side_a: vec!["FRA".into()],
            side_b: vec!["GBR".into()],
            clauses: vec![
                clause(ClauseKind::Payment { amount }, Side::Junior, Side::Senior),
                clause(ClauseKind::NonAggression, Side::Senior, Side::Junior),
            ],
            term_years: Some(20),
            notice_years: 2,
        },
        sent: today,
        deadline: Date::new(1925, 3, 3),
        round: 1,
    });
    let user = std::env::temp_dir().join(format!("bf-shots-at-sight-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, name, offer, counter, debt) in [
        (
            "pt-BR",
            "pt-1280",
            "propõe um acordo",
            "Contrapropor…",
            "Passar o que falta para dívida",
        ),
        (
            "en",
            "en-1280",
            "proposes an agreement",
            "Counter…",
            "Move the rest to a debt",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Londres", "GBR");
        let mut h = harness(home, locale, egui::vec2(1280.0, 720.0));
        open(&mut h, save);
        h.key_press(Key::J);
        wait(&mut h);
        press(&mut h, offer);
        shot(&mut h, "at-sight", &format!("500-received-{name}"));
        // The answers are on the first screen: the page ends at 680.
        let answer = h.get_by_label_contains(counter).rect();
        assert!(answer.bottom() <= 680.0, "{name}: {answer:?}");
        press(&mut h, counter);
        shot(&mut h, "at-sight", &format!("501-past-the-limit-{name}"));
        press(&mut h, debt);
        shot(&mut h, "at-sight", &format!("502-rest-as-debt-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
