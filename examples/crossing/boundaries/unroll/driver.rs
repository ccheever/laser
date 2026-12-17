// @ref LLP 0049.012.008#revision — all candidates see the same
// original vectors, including the final partial group in each one.
#![allow(unexpected_cfgs, dead_code, unused_imports)]
use layout::analyze::RegSet;
use std::{hint::black_box, time::Instant};
#[cfg(feature = "memory")]
include!("pairs.rs");
#[path = "eight/read.rs"]
mod eight;
#[path = "free/read.rs"]
mod free;
mod neon;
#[path = "one/read.rs"]
mod one;
#[path = "ordered/read.rs"]
mod ordered;
#[path = "partial/read.rs"]
mod partial;
mod r1;
mod r4;
mod r4p;
mod r8;
mod r8p;
mod rot;
#[path = "rotate/read.rs"]
mod rotate;
#[path = "serial/read.rs"]
mod serial;
#[path = "two/read.rs"]
mod two;
mod widen;
type Row = [u64; 4];

// INSERT PAIRED TIMER

fn check(xs: &[u64], expected: Option<u64>) {
    macro_rules! verify {
        ($($a:ident),*) => {$(
            match $a::value_tally(xs) {
                Ok(n) => assert_eq!(Some(n), expected),
                Err($a::LaserError::ContractViolation) => assert!(expected.is_none()),
                e => panic!("{e:?}"),
            }
        )*};
    }
    verify!(
        partial, one, ordered, two, eight, serial, free, rotate, r1, r4, r4p, r8, r8p, rot, widen
    );
}

fn edges() {
    for n in 0..=129 {
        let mut xs = vec![0; 4 * n + 3];
        let mut sum = n as u64;
        check(&xs[..4 * n], Some(sum));
        for i in 0..n {
            if (i * i + n) % 7 < 4 {
                xs[4 * i + (i + n) % 4] = 1 << ((17 * i + n) % 64);
                sum -= 1;
            }
        }
        check(&xs[..4 * n], Some(sum));
        for k in 1..=3 {
            check(&xs[..4 * n + k], None);
        }
    }
    for i in 0..256 {
        let mut xs = [0; 4 * 17];
        xs[4 * (i % 17) + i / 64] = 1 << (i % 64);
        check(&xs, Some(16));
    }
}

fn measure(trial: usize, app: &str, bytes: &[u8]) {
    #[cfg(feature = "memory")]
    {
        use std::sync::atomic::Ordering::Relaxed;
        let expected = ibex_aot::emit_c_module(bytes).unwrap();
        selected::emit::CALLS.store(0, Relaxed);
        memory::record(app, "emit", "partial", &mut || {
            assert_eq!(selected::emit_c_module(bytes).unwrap(), expected);
        });
        let calls = selected::emit::CALLS.load(Relaxed);
        assert!(calls > 0);
        eprintln!("{app} {calls} calls, {} bytes", expected.len());
        memory::record(app, "emit", "ship", &mut || {
            assert_eq!(ibex_aot::emit_c_module(bytes).unwrap(), expected);
        });
    }
    let m = ibex_bc::verify_module_header(bytes).unwrap();
    let mut data = vec![];
    for i in 0..m.header.num_functions {
        let a = layout::analyze::analyze_function(&m, i).unwrap();
        let b = ibex_aot::analyze::analyze_function(&m, i).unwrap();
        for (xs, ys) in [(a.live_in, b.live_in), (a.live_after, b.live_after)] {
            let rows = RegSet::rows(&xs);
            assert!(rows.iter().copied().eq(ys.iter().map(|r| r.words())));
            let expected = ys.iter().filter(|r| r.is_empty()).count() as u64;
            check(rows.as_flattened(), Some(expected));
            assert_eq!(neon::horizontal(rows), expected);
            data.push((xs, ys));
        }
    }
    for (case, lo, hi) in [
        ("all", 0, usize::MAX),
        ("short", 0, 15),
        ("middle", 16, 63),
        ("long", 64, usize::MAX),
    ] {
        let (groups, cargo): (Vec<_>, Vec<_>) = data
            .iter()
            .filter(|(_, ys)| (lo..=hi).contains(&ys.len()))
            .map(|(xs, ys)| (RegSet::rows(xs), ys.as_slice()))
            .unzip();
        assert!(!groups.is_empty());
        let expected = cargo
            .iter()
            .flat_map(|s| s.iter())
            .filter(|r| r.is_empty())
            .count() as u64;
        #[cfg(feature = "memory")]
        eprintln!(
            "{app} {case} {} vectors, {} rows, {expected} empty",
            groups.len(),
            groups.iter().map(|s| s.len()).sum::<usize>()
        );
        macro_rules! scan {
            ($f:expr) => {
                &mut || black_box(&groups).iter().map(|s| ($f)(s)).sum()
            };
        }
        macro_rules! vector {
            ($a:ident) => {
                scan!(|s: &[Row]| $a::value_tally(s.as_flattened()).unwrap())
            };
        }
        run(
            trial,
            app,
            case,
            64,
            expected,
            &mut [
                ("partial", vector!(partial)),
                ("ordered", vector!(ordered)),
                ("one", vector!(one)),
                ("two", vector!(two)),
                ("eight", vector!(eight)),
                ("serial", vector!(serial)),
                ("rotate", vector!(rotate)),
                ("free", vector!(free)),
                ("r1", vector!(r1)),
                ("r4", vector!(r4)),
                ("r4p", vector!(r4p)),
                ("r8", vector!(r8)),
                ("r8p", vector!(r8p)),
                ("rot", vector!(rot)),
                ("widen", vector!(widen)),
                ("horizontal", scan!(neon::horizontal)),
                ("ship", &mut || {
                    black_box(&cargo)
                        .iter()
                        .flat_map(|s| s.iter())
                        .map(|r| u64::from(r.is_empty()))
                        .sum()
                }),
            ],
        );
    }
}

// INSERT MAIN
