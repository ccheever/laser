include!("abi/artifacts.rs");
use std::{hint::black_box, time::Instant};

fn main() {
    let log = "running 1 test\ntest leaf ... ok\ntest result: ok. 1 passed; 0 failed;\nrunning 124 tests\n".repeat(128);
    for i in 0..12 {
        for j in 0..3 {
            let arm = (i + j) % 3;
            let mut result = 0;
            let begin = Instant::now();
            for _ in 0..500 {
                let input = black_box(log.as_str());
                result += black_box(if arm == 1 {
                    lo_artifacts_count(input.as_bytes(), false).unwrap()
                } else {
                    libtest_count(input)
                });
            }
            let elapsed = begin.elapsed().as_nanos();
            assert_eq!(result, 8_000_000);
            println!("{i},{arm},{elapsed}");
        }
    }
}
