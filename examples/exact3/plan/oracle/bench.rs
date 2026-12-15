// Only the oracle and measurement driver depend on exact_plan.
use std::hint::black_box;

use std::time::Instant;

mod k {
    include!(env!("PLAN_BINDINGS"));
}

fn main() {
    let inputs = ["Snapshot_2", "x-y9", "9", "A.invalid", "longerName-100_12"];
    let measure = |laser: bool| {
        let start = Instant::now();
        let mut yes = 0u32;
        for _ in 0..40000 {
            for s in inputs {
                let s = black_box(s);
                let found = if laser {
                    k::plan_entry_identifier(s.as_bytes()).unwrap()
                } else {
                    exact_plan::entry_identifier(s)
                };
                yes += black_box(found) as u32;
            }
        }
        assert_eq!(yes, 120000);
        start.elapsed().as_nanos()
    };
    measure(false);
    measure(true);
    println!("pair,rust_ns,k_ns,control_rust_ns");
    for i in 0..15 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        println!("{i},{r},{k},{}", measure(false));
    }
}
