// @ref LLP 0049.012.005#one-call-per-vector — keep the original
// vector boundaries and the zero-length case.
#![allow(unexpected_cfgs, dead_code, unused_imports)]
use layout::analyze::RegSet;
use std::{hint::black_box, time::Instant};
#[cfg(feature = "memory")]
include!("pairs.rs");
#[path = "extent/read.rs"]
mod fixed;
#[cfg(feature = "extra")]
#[path = "flat_binding.rs"]
mod flat;
#[cfg(feature = "extra")]
#[path = "free/read.rs"]
mod free;
#[path = "whole/read.rs"]
mod whole;
#[cfg(feature = "regroup")]
#[path = "simd/read.rs"]
mod simd;
#[cfg(feature = "regroup")]
#[path = "reduced/read.rs"]
mod reduced;
type Row = [u64; 4];
#[cfg(feature = "tuned")]
mod neon;

#[inline(never)]
fn count(rows: &[Row]) -> u64 {
    rows.iter()
        .map(|r| u64::from(((r[0] | r[1]) | (r[2] | r[3])) == 0))
        .sum()
}

fn edges() {
    #[cfg(feature = "regroup")]
    for i in 0..=12 {
        let xs = &[0; 12][..i];
        for v in [simd::value_tally(xs).ok(), reduced::value_tally(xs).ok()] {
            assert_eq!(v, (i % 4 == 0).then_some((i / 4) as u64));
        }
    }
    assert_eq!(whole::value_tally(&[]), Ok(0));
    for i in 1..=11 {
        assert_eq!(whole::value_tally(&[0; 12][..i]).is_err(), i % 4 != 0);
    }
    #[cfg(feature = "extra")]
    for n in 0..=12 {
        let xs = &[0; 12][..n];
        if n % 4 == 0 {
            assert_eq!(free::value_tally(xs), Ok((n / 4) as u64));
            assert_eq!(flat::value_tally(xs), Ok((n / 4) as u64));
        } else {
            assert_eq!(
                free::value_tally(xs),
                Err(free::LaserError::ContractViolation)
            );
            assert_eq!(
                flat::value_tally(xs),
                Err(flat::LaserError::ContractViolation)
            );
        }
    }
    for i in 0..512 {
        let mut xs = [0; 12];
        xs[i / 64] = 1 << (i % 64);
        assert_eq!(whole::value_tally(&xs), Ok(2));
        #[cfg(feature = "regroup")]
        {
            assert_eq!(simd::value_tally(&xs), Ok(2));
            assert_eq!(reduced::value_tally(&xs), Ok(2));
        }
        #[cfg(feature = "extra")]
        {
            assert_eq!(free::value_tally(&xs), Ok(2));
            assert_eq!(flat::value_tally(&xs), Ok(2));
        }
    }
}

// INSERT PAIRED TIMER

fn measure(trial: usize, app: &str, bytes: &[u8]) {
    let module = ibex_bc::verify_module_header(bytes).unwrap();
    let mut groups = vec![];
    let mut cargo = vec![];
    for i in 0..module.header.num_functions {
        let a = layout::analyze::analyze_function(&module, i).unwrap();
        let b = ibex_aot::analyze::analyze_function(&module, i).unwrap();
        for (xs, ys) in [(a.live_in, b.live_in), (a.live_after, b.live_after)] {
            let rows = RegSet::rows(&xs);
            assert!(rows.iter().copied().eq(ys.iter().map(|r| r.words())));
            let expected = ys.iter().filter(|r| r.is_empty()).count() as u64;
            assert_eq!(count(rows), expected);
            assert_eq!(whole::value_tally(rows.as_flattened()), Ok(expected));
            #[cfg(feature = "extra")]
            {
                assert_eq!(free::value_tally(rows.as_flattened()), Ok(expected));
                assert_eq!(flat::value_tally(rows.as_flattened()), Ok(expected));
            }
            #[cfg(feature = "tuned")]
            {
                assert_eq!(neon::horizontal(rows), expected);
                assert_eq!(neon::across(rows), expected);
            }
            #[cfg(feature = "regroup")]
            {
                assert_eq!(simd::value_tally(rows.as_flattened()), Ok(expected));
                assert_eq!(reduced::value_tally(rows.as_flattened()), Ok(expected));
            }
            groups.push(xs);
            cargo.push(ys);
        }
    }
    let expected = cargo.iter().flatten().filter(|r| r.is_empty()).count() as u64;
    macro_rules! scan {
        ($f:expr) => {
            &mut || {
                black_box(&groups)
                    .iter()
                    .map(|s| ($f)(RegSet::rows(s)))
                    .sum()
            }
        };
    }
    run(
        trial,
        app,
        "scan",
        64,
        expected,
        &mut [
            (
                "whole",
                scan!(|s: &[Row]| whole::value_tally(s.as_flattened()).unwrap()),
            ),
            #[cfg(feature = "extra")]
            (
                "free",
                scan!(|s: &[Row]| free::value_tally(s.as_flattened()).unwrap()),
            ),
            #[cfg(feature = "extra")]
            (
                "flat",
                scan!(|s: &[Row]| flat::value_tally(s.as_flattened()).unwrap()),
            ),
            #[cfg(feature = "tuned")]
            ("horizontal", scan!(neon::horizontal)),
            #[cfg(feature = "tuned")]
            ("across", scan!(neon::across)),
            #[cfg(feature = "regroup")]
            (
                "simd",
                scan!(|s: &[Row]| simd::value_tally(s.as_flattened()).unwrap()),
            ),
            #[cfg(feature = "regroup")]
            (
                "reduced",
                scan!(|s: &[Row]| reduced::value_tally(s.as_flattened()).unwrap()),
            ),
            ("matched", scan!(count)),
            (
                "fixed",
                scan!(|s: &[Row]| s.iter().map(fixed::fixed_4_cleared).sum::<u64>()),
            ),
            ("inline", &mut || {
                black_box(&groups)
                    .iter()
                    .flatten()
                    .map(|r| u64::from(r.is_empty()))
                    .sum()
            }),
            ("ship", &mut || {
                black_box(&cargo)
                    .iter()
                    .flatten()
                    .map(|r| u64::from(r.is_empty()))
                    .sum()
            }),
            (
                "paired",
                scan!(|s: &[Row]| s
                    .iter()
                    .map(|r| u64::from(((r[0] | r[1]) | (r[2] | r[3])) == 0))
                    .sum::<u64>()),
            ),
        ],
    );
}

// INSERT MAIN
