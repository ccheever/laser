use exact_apple_account_origin::wait_ns;
use std::time::{Duration, Instant};

fn main() {
    let epoch = Instant::now();
    let mut seed = 417u64;
    // tests/lifecycle.rs idle_law, a_request_in_flight_with_no_deadline...
    for delta in [0,1,5_000_000, u32::MAX as u64, 1 << 42].into_iter()
        .chain((0..8).map(|_| {seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1); seed >> 10})) {
        for (at,now) in [(0,delta),(delta,0)] {
            for (s,p) in [(false,false),(true,true),(false,true),(true,false)] {
                let answer=wait_ns(s,p.then_some(epoch+Duration::from_nanos(at)),epoch+Duration::from_nanos(now));
                println!("pub fn test_ao_wait_{delta}_{now}_{s}_{p}() -> bool:\n\treturn ao_wait(settled: {s},present: {p},at: {at},now: {now})=={answer}");
            }
            if delta==0 {break}
        }
    }
}
