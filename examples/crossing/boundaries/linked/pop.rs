// @ref LLP 0049.012.009#revision — count bits in the same original sets.
#![allow(unexpected_cfgs, dead_code, unused_imports)]
use layout::analyze::RegSet;
use std::{arch::aarch64::*, hint::black_box, time::Instant};
#[cfg(feature = "memory")]
include!("pairs.rs");
mod external;
#[path = "pop/read.rs"]
mod pop;
mod same;
// INSERT KERNELS
// INSERT TIMER

fn edges() {
    let mut xs = [0; 4 * 129 + 3];
    for (i, x) in xs.iter_mut().enumerate() {
        *x = (i as u64).wrapping_mul(0x9e3779b97f4a7c15);
    }
    for n in 0..=xs.len() {
        let want = if n % 4 == 0 {
            Some(truth(&xs[..n]))
        } else {
            None
        };
        assert_eq!(pop::value_batch(&xs[..n]).ok(), want);
        assert_eq!(same::value_batch(&xs[..n]).ok(), want);
        assert_eq!(external::value_batch(&xs[..n]).ok(), want);
    }
}

fn measure(trial: usize, app: &str, bytes: &[u8]) {
    let m = ibex_bc::verify_module_header(bytes).unwrap();
    let mut sets = vec![];
    let mut cargo = vec![];
    for i in 0..m.header.num_functions {
        let a = layout::analyze::analyze_function(&m, i).unwrap();
        let b = ibex_aot::analyze::analyze_function(&m, i).unwrap();
        for (xs, ys) in [(a.live_in, b.live_in), (a.live_after, b.live_after)] {
            let rows = RegSet::rows(&xs);
            assert!(rows.iter().copied().eq(ys.iter().map(|r| r.words())));
            let count = ys.iter().map(|s| s.len() as u64).sum::<u64>();
            let words = rows.as_flattened();
            assert_eq!(pop::value_batch(words), Ok(count));
            assert_eq!(same::value_batch(words), Ok(count));
            assert_eq!(external::value_batch(words), Ok(count));
            for n in [
                truth(words),
                neon(rows),
                delayed::<true>(rows),
                delayed::<false>(rows),
            ] {
                assert_eq!(n, count);
            }
            sets.push(xs);
            cargo.push(ys);
        }
    }
    let groups: Vec<_> = sets.iter().map(|s| RegSet::rows(s)).collect();
    let ship: Vec<_> = cargo.iter().map(Vec::as_slice).collect();
    let expected = cargo.iter().flatten().map(|s| s.len() as u64).sum();
    #[cfg(feature = "memory")]
    eprintln!("{app} {expected} bits");
    macro_rules! scan {
        ($f:expr) => {
            &mut || black_box(&groups).iter().map(|s| ($f)(s)).sum()
        };
    }
    macro_rules! vector {
        ($a:ident) => {
            scan!(|r: &[Row]| $a::value_batch(r.as_flattened()).unwrap())
        };
    }
    run(
        trial,
        app,
        "pop",
        64,
        expected,
        &mut [
            ("pop", vector!(pop)),
            ("same", vector!(same)),
            ("external", vector!(external)),
            ("inline", scan!(neon)),
            ("delay", scan!(delayed::<false>)),
            ("dual", scan!(delayed::<true>)),
            ("words", scan!(|r: &[Row]| truth(r.as_flattened()))),
            ("ship", &mut || {
                black_box(&ship)
                    .iter()
                    .flat_map(|s| s.iter())
                    .map(|s| s.len() as u64)
                    .sum()
            }),
        ],
    );
}
// INSERT MAIN
