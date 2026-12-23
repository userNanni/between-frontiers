//! A plant that loses money weighs a new method against its real loss (switch
//! `switch_by_real_loss`, off; docs/trades-1925.pt-BR.md, "O prejuízo real").

use bf_sim::econ::yearly::worth_switching;
use laplace_schelling::Fixed;

fn f(n: i64) -> Fixed {
    Fixed::from_int(n)
}

#[test]
fn a_smaller_loss_is_worth_a_switch_only_with_the_rule() {
    assert!(!worth_switching(f(-50), f(-100), false));
    assert!(worth_switching(f(-50), f(-100), true));
}

#[test]
fn the_loss_must_shrink_by_the_margin() {
    // A tenth, the margin a profit must beat.
    assert!(!worth_switching(f(-95), f(-100), true));
    assert!(!worth_switching(f(-90), f(-100), true));
    assert!(worth_switching(f(-89), f(-100), true));
    assert!(!worth_switching(f(-120), f(-100), true));
}

#[test]
fn a_plant_that_earns_decides_as_before() {
    for current in [0, 10, 100] {
        for new in [-50, 0, 5, 10, 11, 12, 109, 110, 111, 200] {
            assert_eq!(
                worth_switching(f(new), f(current), true),
                worth_switching(f(new), f(current), false),
                "{new} against {current}"
            );
        }
    }
}

#[test]
fn a_method_that_earns_always_replaces_a_loss() {
    for rule in [false, true] {
        assert!(worth_switching(f(1), f(-100), rule));
    }
}
