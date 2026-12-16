use std::{hint::black_box, time::Instant};

struct State {
    now_ms: f64,
}
struct Session {
    now_ms: f64,
    state: Option<State>,
}
enum ActionError {
    ClockOutOfRange,
    NonFiniteClock,
}
include!("advance.rs");

#[allow(dead_code, unused_imports)]
mod native {
    include!("abi/clock.rs");
}

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let inputs = [1., 1., 0., -1., f64::NAN, f64::INFINITY, f64::MAX];
    let mut hash = 0u64;
    let mut calls = 0u64;
    let start = Instant::now();
    for i in 0..100_000 {
        let initial = if i % 2 == 0 { MAX_CLOCK - 1. } else { 0. };
        let mut clock = [initial.to_bits()];
        let mut s = Session { now_ms: initial, state: None };
        for step in inputs {
            calls += 1;
            let delta = black_box(step);
            let (status, bits) = if k {
                let status = native::ffi::cp_session_advance(black_box(&mut clock), delta.to_bits()).unwrap();
                (status, clock[0])
            } else {
                let status = match black_box(&mut s).advance(delta) {
                    Ok(()) => 0,
                    Err(ActionError::NonFiniteClock) => 3,
                    Err(ActionError::ClockOutOfRange) => 4,
                };
                (status, s.now_ms.to_bits())
            };
            hash = hash.wrapping_mul(1000003) ^ bits ^ status as u64;
        }
    }
    println!("{} {hash} {calls}", start.elapsed().as_nanos());
}
