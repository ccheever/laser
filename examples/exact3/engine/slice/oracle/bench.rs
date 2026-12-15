mod k {
    include!(env!("LANE_ABI"));
}
use exact_engine_slice::Outcome;
use std::{hint::black_box, time::Instant};
fn main() {
    let step = Outcome {
        name: "step".into(),
        awaits: "a.rs:1".into(),
        holds: false,
        fails: "writes".into(),
        failed: vec![("writes".into(), "seen".into())],
    };
    let pairs = b"\x06\0\0\0writes\x04\0\0\0seen";
    let run = |native: bool| {
        let now = Instant::now();
        for _ in 0..100000 {
            let x = black_box(&step);
            let pass = if native {
                k::slice_wrong(x.holds, x.fails.as_bytes(), black_box(pairs)).unwrap() == 0
            } else {
                x.wrong().is_none()
            };
            assert!(black_box(pass));
        }
        now.elapsed().as_nanos()
    };
    match std::env::args().nth(1).unwrap().as_str() {
        "rust" => println!("{}", run(false)),
        "k" => println!("{}", run(true)),
        _ => {
            for i in 0..9 {
                let first = run(i % 2 == 1);
                let second = run(i % 2 == 0);
                let (r, k) = if i % 2 == 1 {
                    (second, first)
                } else {
                    (first, second)
                };
                println!("{r} {k}");
            }
        }
    }
}
