use exact_apple_account_origin::wait_ns as rust;
use std::hint::black_box;
use std::time::{Duration, Instant};
mod k {
    include!(env!("AO_BINDINGS"));
}
include!(concat!(env!("AO_ORACLE"), "/adapter/wait.rs"));
type Input = (bool, Option<Instant>, Instant);
fn sample(inputs: &[Input], f: fn(bool, Option<Instant>, Instant) -> u64) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0u64;
    for _ in 0..500 {
        for &(s, d, n) in black_box(inputs) {
            sum = sum.wrapping_add(black_box(f)(s, d, n));
        }
    }
    (start.elapsed().as_nanos(), black_box(sum))
}
fn main() {
    let now = Instant::now();
    let inputs: Vec<_> = (0..1024)
        .map(|i| {
            (
                i % 5 == 0,
                (i % 3 != 0).then_some(now + Duration::from_nanos(i)),
                now + Duration::from_nanos(400),
            )
        })
        .collect();
    for i in 0..24 {
        let (a, b) = if i % 2 == 0 {
            (sample(&inputs, rust), sample(&inputs, wait_ns))
        } else {
            let b = sample(&inputs, wait_ns);
            (sample(&inputs, rust), b)
        };
        let c = sample(&inputs, rust);
        assert_eq!((a.1, b.1), (c.1, c.1));
        if i >= 3 {
            println!("{} {} {}", a.0, b.0, c.0);
        }
    }
}
