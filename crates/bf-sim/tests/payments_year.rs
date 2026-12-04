//! The last full year of the balance of payments (`econ::payments::view`) between January 1 and
//! the first economy week of a year: the record has not closed the old year yet, but the year
//! is over. The view reads it as the last full year, with the GDP of that same year, before and
//! after the January 1 tick and after the first Monday.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::payments::view;
use bf_sim::game::{Session, Switches};
use laplace_schelling::{Date, Fixed};

#[test]
fn the_closed_year_reads_with_its_own_gdp_until_the_first_monday() {
    let d = GameData::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules_with(Switches::shipped())),
    );
    // 1926-01-01 is a Friday and the first economy week of 1926 is Monday the 4th.
    assert_eq!(
        Date::new(1926, 1, 4).weekday(),
        Date::new(1925, 1, 5).weekday()
    );
    s.sim.run_until(Date::new(1926, 1, 1));
    let w = s.world();
    let ci = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "USA")
        .expect("USA");
    assert_eq!(w.payments.year, 1925, "the record still holds 1925");
    let lines = w.payments.markets[ci].year;
    let gdp_1925 = w.econ.markets[ci].gdp_running;
    assert!(gdp_1925 > Fixed::ZERO);
    let share = |x: Fixed, g: Fixed| x.raw() as f64 / g.raw() as f64;
    let expect = share(lines.current_account(), gdp_1925);
    // Clock on January 1, before its tick; on January 2, after the yearly close of the GDP;
    // on January 5, after the first Monday closed the record's year.
    for date in [
        Date::new(1926, 1, 1),
        Date::new(1926, 1, 2),
        Date::new(1926, 1, 5),
    ] {
        s.sim.run_until(date);
        let v = view(s.world(), ci, date.year);
        assert_eq!(v.year, 1925, "{date}: the last full year");
        assert_eq!(v.gdp, gdp_1925, "{date}: the GDP of 1925");
        assert_eq!(
            v.current_account,
            lines.current_account(),
            "{date}: the lines of 1925"
        );
        assert_eq!(share(v.current_account, v.gdp), expect, "{date}");
    }
    let w = s.world();
    assert_eq!(w.payments.year, 1926, "the first Monday closed 1925");
    assert_eq!(w.econ.markets[ci].gdp_last_year, gdp_1925);
}
