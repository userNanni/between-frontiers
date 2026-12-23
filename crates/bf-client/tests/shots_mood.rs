//! Prints of the mood of the share market (`share_market`, `market_mood`, over the `rd1` profile) in the money tab: the
//! folded row with its tip, the chart open with the crises marked, a month under the pointer and a
//! second country beside. The game runs from 1925 until `BF_MOOD_UNTIL` (1945), with the countries
//! that had a crisis written to the output; `BF_MOOD_TAG` chooses the country.
//! `cargo test -p bf-client --release --test shots_mood -- --ignored`; images in
//! `target/screenshots/mood/<country>/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn market_mood() {
    let env = rules_env::rules_env();
    let rules = bf_sim::data::GameData::profile(&root().join("data"), "rd1").expect("rd1");
    let rules = format!("{rules},share_market,market_mood");
    env.set(&rules);
    let var = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.into());
    let tag = var("BF_MOOD_TAG", "USA");
    let until: i32 = var("BF_MOOD_UNTIL", "1945").parse().expect("a year");
    // Where on the time axis the pointer reads.
    let at: f32 = var("BF_MOOD_AT", "0.9").parse().expect("a fraction");
    // The switches of the game, `data/rules.ron` with the profile on top, not the profile alone.
    let switches = bf_sim::data::GameData::switches_in(&root().join("data")).expect("switches");
    let mut s = session(&tag, Date::new(until, 7, 1), switches);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let rules = data.rules();
    for ci in 0..s.world().countries.len() {
        let v = bf_client::mood_view::read(s.world(), ci, rules.shares.as_deref());
        if let Some(v) = &v {
            let most = v.home.points.iter().map(|p| p.price).max();
            println!("{} most {most:?}", v.home.tag);
        }
        if let Some(v) = v.filter(|v| !v.home.crises.is_empty()) {
            let years: Vec<i32> = v.home.crises.iter().map(|a| a.div_euclid(12)).collect();
            println!("{}: {years:?}", v.home.tag);
        }
    }
    // `BF_MOOD_STRETCH` multiplies the player's recorded prices, per cent, to see the scale above
    // 150 %; the images say so in their folder.
    let stretch: u32 = var("BF_MOOD_STRETCH", "100").parse().expect("per cent");
    let ci = (0..s.world().countries.len())
        .find(|&i| {
            s.world()
                .countries
                .iter()
                .nth(i)
                .is_some_and(|c| c.1.tag == tag)
        })
        .expect("the country");
    let chart = &mut s.sim.world_mut().mood.markets[ci].chart;
    for p in chart.months.iter_mut().chain(&mut chart.years) {
        p.price = (u32::from(p.price) * stretch / 100) as u16;
    }
    let theme = match stretch {
        100 => format!("mood/{tag}"),
        n => format!("mood/{tag}-stretched-{n}"),
    };
    let user = std::env::temp_dir().join(format!("bf-shots-mood-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name, tab, head, compare, chart, beside) in [
        (
            "pt-BR",
            egui::vec2(1280.0, 720.0),
            "pt-1280",
            "Moeda e dívida",
            "Humor do mercado",
            "Comparar com",
            "Humor: esperança",
            "Reino Unido",
        ),
        (
            "pt-BR",
            egui::vec2(1920.0, 1080.0),
            "pt-1920",
            "Moeda e dívida",
            "Humor do mercado",
            "Comparar com",
            "Humor: esperança",
            "Reino Unido",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "Money and debt",
            "Mood of the share",
            "Compare with",
            "Mood: hope",
            "United Kingdom",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Humor", &tag);
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        assert!(click_containing(&mut h, tab), "no tab {tab}");
        h.run_steps(4);
        let to = |h: &mut egui_kittest::Harness<'_, bf_client::App>, label: &str| {
            h.query_all(egui_kittest::kittest::by().label_contains(label))
                .last()
                .unwrap_or_else(|| panic!("no {label}"))
                .scroll_to_me();
            h.run_steps(8);
        };
        let wait = |h: &mut egui_kittest::Harness<'_, bf_client::App>| {
            for _ in 0..20 {
                std::thread::sleep(std::time::Duration::from_millis(25));
                h.run_steps(1);
            }
        };
        to(&mut h, head);
        h.get_by(|n| n.label().is_some_and(|l| l.contains(head)))
            .hover();
        wait(&mut h);
        shot(&mut h, &theme, &format!("283-mood-folded-{name}"));
        assert!(click_containing(&mut h, head));
        to(&mut h, chart);
        h.run_steps(4);
        shot(&mut h, &theme, &format!("284-mood-open-{name}"));
        let rect = h
            .query_all(egui_kittest::kittest::by().label_contains(chart))
            .last()
            .expect("the chart")
            .rect();
        h.hover_at(egui::pos2(rect.left() + rect.width() * at, rect.center().y));
        wait(&mut h);
        shot(&mut h, &theme, &format!("285-mood-month-{name}"));
        assert!(click_containing(&mut h, compare));
        // The list starts with the largest economies; the last match is the one in it.
        h.query_all(egui_kittest::kittest::by().label_contains(beside))
            .last()
            .unwrap_or_else(|| panic!("no {beside} in the list"))
            .click();
        h.run_steps(8);
        shot(&mut h, &theme, &format!("286-mood-compare-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}
