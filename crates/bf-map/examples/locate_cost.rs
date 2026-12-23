//! What the click by the borders costs: `cargo run --release -p bf-map --example locate_cost`.

use std::time::Instant;

fn main() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/map/provinces.arcs"
    );
    let bytes = std::fs::read(path).expect("provinces.arcs");
    let t = Instant::now();
    let arcs = bf_map::Arcs::from_bytes(&bytes).expect("a valid file");
    let read = t.elapsed();
    let t = Instant::now();
    let locator = bf_map::Locator::new(&arcs);
    println!(
        "read {read:?}, index {:?}, {} bytes",
        t.elapsed(),
        locator.bytes()
    );
    let n = 200_000u32;
    let mut land = 0;
    let (mut worst, start) = (std::time::Duration::ZERO, Instant::now());
    for i in 0..n {
        // A spread of points over the whole map.
        let x = f64::from(i).mul_add(0.618_033_988_7, 0.0).fract() * f64::from(arcs.width);
        let y = f64::from(i) / f64::from(n) * f64::from(arcs.height);
        let t = Instant::now();
        land += u32::from(locator.at(x, y) != 0);
        worst = worst.max(t.elapsed());
    }
    println!(
        "mean {:?}, worst {worst:?}, {land} of {n} on land",
        start.elapsed() / n
    );
}
