use std::{hint::black_box, time::Instant};
mod k {
    include!("session.rs");
}
include!("digest.rs");

fn main() {
    let bytes = black_box(include_bytes!("fixture.txt"));
    let rounds = 20000;
    let time = |which| {
        let start = Instant::now();
        let mut h = 0;
        for _ in 0..rounds {
            h = match which {
                0 | 2 => digest(black_box(h), black_box(bytes)),
                _ => k::ses_launch_digest(black_box(h), black_box(bytes)).unwrap(),
            };
        }
        (h, start.elapsed().as_nanos())
    };
    for sample in 0..13 {
        let mut results = [(0, 0); 3];
        for j in 0..3 {
            let which = (sample + j) % 3;
            results[which] = time(which);
        }
        assert!(results.iter().all(|r| r.0 == results[0].0));
        if sample != 0 {
            println!(
                "{} {} {} {} {} {}",
                bytes.len(),
                rounds,
                results[0].0,
                results[0].1,
                results[1].1,
                results[2].1
            );
        }
    }
}
