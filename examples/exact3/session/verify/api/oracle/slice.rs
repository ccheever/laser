use api::*;
use crate::driver::k;
pub fn run() {
    let mut seed = 0x1196_u64;
    let mut count = 0;
    for (m, merge) in [Merge::Path, Merge::Key, Merge::ExactState]
        .into_iter()
        .enumerate()
    {
        for degraded in [false, true] {
            for i in 0..100 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let cut = match i {
                    0 => 0,
                    1 => 1,
                    2 => u64::MAX,
                    _ => seed,
                };
                let walk = Walked {
                    roots: vec!["/".into()],
                    depth: 2,
                    budget: 10,
                    states: 3,
                    deepest: 2,
                    events: 4,
                    cut,
                    merge,
                    exact_degraded: if degraded {
                        vec!["opaque: seeded".into()]
                    } else {
                        vec![]
                    },
                    varied: vec![],
                    fixed: vec![],
                    elapsed_ms: 1,
                };
                let tag = k::sv_evidence(m as u32, cut, degraded).unwrap();
                assert_eq!(
                    Evidence::of(walk).kind(),
                    ["invalid", "exhaustive", "tested"][tag as usize]
                );
                count += 1;
            }
        }
    }
    println!("{count} evidence comparisons");
}
