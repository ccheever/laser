mod k {
    include!(env!("LANE_ABI"));
}
use exact_session_host::splice_range;
use std::{hint::black_box, time::Instant};
fn main() {
    let a = "aé.\n".repeat(40) + "x🧰";
    let b = "aé.\n".repeat(40) + "z🧰";
    let run = |native: bool| {
        let now = Instant::now();
        for _ in 0..10000 {
            let (x, y) = (black_box(a.as_str()), black_box(b.as_str()));
            let span = if native {
                let packed = k::host_splice(x.as_bytes(), y.as_bytes()).unwrap();
                (packed >> 32) as usize..(packed as u32) as usize
            } else {
                splice_range(x, y)
            };
            assert_eq!(black_box(span), 200..201);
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
