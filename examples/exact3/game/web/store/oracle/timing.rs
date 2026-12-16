use std::{hint::black_box, time::Instant};
include!(env!("TINY_ABI"));
include!(env!("TINY_BENCH"));
fn main() {
    let n = std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    for round in 0..8 {
        let mut sums = [0u64; 3];
        let mut times = [0; 3];
        for j in 0..3 {
            let slot = (j + round) % 3;
            let begin = Instant::now();
            for i in 0..n {
                sums[slot] = sums[slot].wrapping_add(black_box(pair(black_box(i), slot == 1)));
            }
            times[slot] = begin.elapsed().as_nanos();
        }
        assert_eq!(sums[0], sums[1]);
        assert_eq!(sums[0], sums[2]);
        println!("{round} {} {} {} {}", times[0], times[1], times[2], sums[0]);
    }
}
