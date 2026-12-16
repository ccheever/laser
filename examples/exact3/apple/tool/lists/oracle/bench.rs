use std::{hint::black_box, time::Instant};
#[allow(dead_code)]
#[path = "abi/lists.rs"]
mod lists;

#[inline(never)]
fn cadence(times: &[f64]) -> u32 {
    if times.chunks_exact(2).any(|t| !(t[0] <= t[1])) { return 1; }
    if times.len() % 2 != 0 { return 2; }
    if times.len() != 20 { return 3; }
    for pair in times.windows(4).step_by(2) {
        let min = pair[2] - pair[1] - 0.01;
        let max = pair[3] - pair[0] + 0.01;
        if !(min >= 3.5 && max <= 6.0) { return 4; }
    }
    0
}

fn main() {
    let rows: &[(&[f64], u32)] = include!("inputs.rs");
    let k = std::env::args().nth(1).unwrap() == "k";
    let mut sum = 0u64;
    let start = Instant::now();
    for _ in 0..10000 {
        for &(t, expected) in rows {
            let t = black_box(t);
            let got = if k { lists::at_lists_cadence(t).unwrap() } else { cadence(t) };
            assert_eq!(expected, got);
            sum += u64::from(got);
        }
    }
    println!("{} {sum}", start.elapsed().as_nanos());
}
