mod lc {
    include!(concat!(env!("LC_LIB"), "/ledger.rs"));
}

fn main() {
    use std::{hint::black_box, time::Instant};
    let trees: Vec<_> = (0..19000).map(generate::generate).collect();
    let run = |k: bool| {
        let start = Instant::now();
        let mut sum = 0u64;
        for doc in &trees {
            let flags = if k {
                adapter::strata(black_box(doc))
            } else {
                ledger::strata(black_box(doc))
            };
            for bit in flags {
                sum = sum.wrapping_mul(31).wrapping_add(bit as u64);
            }
        }
        (start.elapsed().as_nanos() as u64, sum)
    };
    let k = std::env::args().nth(1).unwrap() == "k";
    let warm = run(k);
    let sample = run(k);
    assert_eq!(warm.1, sample.1);
    println!("{} {} {}", trees.len(), sample.0, sample.1);
}
