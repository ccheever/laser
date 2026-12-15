use std::hint::black_box;
use std::time::Instant;
include!("private.rs");
mod k {
    include!("abi/sources.rs");
}
fn main() {
    let inputs = pointer_cases();
    let mut totals = [0; 2];
    for i in 0..9 {
        let mut ns = [0; 2];
        for b in [i % 2, 1 - i % 2] {
            let start = Instant::now();
            let mut n = 0;
            for _ in 0..50000 {
                for &s in &inputs {
                    n += if b == 0 {
                        pointer_ok(black_box(s))
                    } else {
                        k::cl_sources_pointer_ok(black_box(s.as_bytes())).unwrap()
                    } as u32;
                }
            }
            ns[b] = start.elapsed().as_nanos();
            totals[b] = black_box(n);
        }
        assert_eq!(totals[0], totals[1]);
        println!("{} {} {}", ns[0], ns[1], totals[0]);
    }
}
