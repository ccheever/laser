extern crate exact_layout_grid;
use std::io::BufRead;
mod tracks {
    include!(env!("TRACKS_RS"));
    include!("measure.rs");
}
fn main() {
    let mut units = std::collections::BTreeSet::from([
        i64::MIN,
        i32::MIN as i64 - 1,
        i32::MIN as i64,
        -1,
        0,
        1,
        i32::MAX as i64,
        i32::MAX as i64 + 1,
        i64::MAX,
    ]);
    let mut cases = Vec::new();
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        if let Some(raw) = line.strip_prefix("unit ") {
            units.insert(raw.parse().unwrap());
        } else {
            cases.push(line);
        }
    }
    tracks::cases(cases);
    let mut seed = 0x3431c0de_u64;
    for _ in 0..32 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        units.insert(seed as i64);
    }
    for raw in units {
        println!("unit {raw} {}", tracks::unit(raw).raw());
    }
}
