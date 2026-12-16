use std::hint::black_box;
use std::time::Instant;

fn main() {
    // Constructor input after both surfaces and drawers have been interned.
    let surfaces: Vec<u32> = (0..32).collect();
    let mut drawers: Vec<u32> = (32..48).collect();
    for round in 0..7 {
        let mut sample = [0; 2];
        for turn in 0..2 {
            let arm = (round + turn) % 2;
            let mut hits = 0;
            let start = Instant::now();
            for i in 0..20_000 {
                drawers[15] = i % 64;
                let s = black_box(&surfaces);
                let d = black_box(&drawers);
                let found = if arm == 0 {
                    s.iter().any(|id| d.contains(id))
                } else {
                    ffi::ce_requires_draws(s, d).unwrap()
                };
                hits += found as usize;
            }
            sample[arm] = start.elapsed().as_nanos();
            assert_eq!(hits, 10016);
        }
        println!("{round},{},{}", sample[0], sample[1]);
    }
}
