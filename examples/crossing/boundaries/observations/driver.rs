// @ref LLP 0049.012.007#revision — same borrowed rows in scans and
// the four original decisions inside the complete Ibex3 emitter.
#![allow(unexpected_cfgs, dead_code, unused_imports)]
use layout::analyze::RegSet;
use std::{hint::black_box, time::Instant};

#[cfg(feature = "memory")]
include!("pairs.rs");
#[path = "flat_binding.rs"]
mod flat;
#[path = "free/read.rs"]
mod free;
mod neon;
#[path = "simd/read.rs"]
mod simd;
#[path = "total/read.rs"]
mod total;
#[path = "whole/read.rs"]
mod whole;
#[path = "widen_binding.rs"]
mod widen;
type Row = [u64; 4];

// INSERT PAIRED TIMER

fn edges() {
    for n in 0..=17 {
        let xs = &[0; 17][..n];
        for v in [total::value_tally(xs).ok(), widen::value_tally(xs).ok()] {
            assert_eq!(v, (n % 4 == 0).then_some((n / 4) as u64));
        }
    }
    for i in 0..768 {
        let mut xs = [0; 12];
        xs[i / 64] = 1 << (i % 64);
        assert_eq!(total::value_tally(&xs), Ok(2));
        assert_eq!(widen::value_tally(&xs), Ok(2));
    }
    for r in [
        [0; 4],
        [256; 4],
        [u64::MAX; 4],
        [1, u64::MAX, 0, 0],
        [u64::MAX, 0, 1, 0],
    ] {
        let want = u64::from(r == [0; 4]);
        assert_eq!(total::fixed_4_cleared(&r), want);
        assert_eq!(widen::fixed_4_cleared(&r), want);
        assert_eq!(total::value_tally(&r), Ok(want));
    }
}

fn measure(trial: usize, app: &str, bytes: &[u8]) {
    let m = ibex_bc::verify_module_header(bytes).unwrap();
    let mut groups = vec![];
    let mut cargo = vec![];
    for i in 0..m.header.num_functions {
        let a = layout::analyze::analyze_function(&m, i).unwrap();
        let b = ibex_aot::analyze::analyze_function(&m, i).unwrap();
        for (xs, ys) in [(a.live_in, b.live_in), (a.live_after, b.live_after)] {
            let rows = RegSet::rows(&xs);
            assert!(rows.iter().copied().eq(ys.iter().map(|r| r.words())));
            let expected = ys.iter().filter(|r| r.is_empty()).count() as u64;
            for (r, orig) in rows.iter().zip(&ys) {
                let want = u64::from(orig.is_empty());
                assert_eq!(total::fixed_4_cleared(r), want);
                assert_eq!(widen::fixed_4_cleared(r), want);
            }
            for arm in [
                whole::value_tally(rows.as_flattened()).ok(),
                simd::value_tally(rows.as_flattened()).ok(),
                total::value_tally(rows.as_flattened()).ok(),
                free::value_tally(rows.as_flattened()).ok(),
                flat::value_tally(rows.as_flattened()).ok(),
                widen::value_tally(rows.as_flattened()).ok(),
            ] {
                assert_eq!(arm, Some(expected));
            }
            assert_eq!(neon::horizontal(rows), expected);
            assert_eq!(neon::across(rows), expected);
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
    macro_rules! vector {
        ($a:ident) => {
            scan!(|s: &[Row]| $a::value_tally(s.as_flattened()).unwrap())
        };
    }
    run(
        trial,
        app,
        "scan",
        64,
        expected,
        &mut [
            ("total", vector!(total)),
            ("widen", vector!(widen)),
            ("whole", vector!(whole)),
            ("free", vector!(free)),
            ("flat", vector!(flat)),
            ("simd", vector!(simd)),
            ("horizontal", scan!(neon::horizontal)),
            ("across", scan!(neon::across)),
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
        ],
    );

    let text = ibex_aot::emit_c_module(bytes).unwrap();
    #[cfg(feature = "memory")]
    observed::emit::OBSERVED.store(0, std::sync::atomic::Ordering::Relaxed);
    for emit in [
        control::emit_c_module,
        layout::emit_c_module,
        integrated::emit_c_module,
        fixed::emit_c_module,
        matched::emit_c_module,
        observed::emit_c_module,
        prior::emit_c_module,
        paired::emit_c_module,
        inlined::emit_c_module,
    ] {
        assert_eq!(emit(bytes).unwrap(), text);
    }
    #[cfg(feature = "memory")]
    {
        let calls = observed::emit::OBSERVED.load(std::sync::atomic::Ordering::Relaxed);
        assert!(calls > 0);
        eprintln!(
            "{app} calls {calls}, emitted {} bytes, {} live sets",
            text.len(),
            cargo.iter().map(Vec::len).sum::<usize>()
        );
    }
    macro_rules! emit {
        ($a:ident) => {
            &mut || black_box($a::emit_c_module(black_box(bytes)).unwrap()).len() as u64
        };
    }
    run(
        trial,
        app,
        "emit",
        1,
        text.len() as u64,
        &mut [
            ("total", emit!(observed)),
            ("widen", emit!(paired)),
            ("simd", emit!(prior)),
            ("inline_widen", emit!(inlined)),
            ("matched", emit!(matched)),
            ("fixed", emit!(fixed)),
            ("copy", emit!(integrated)),
            ("control", emit!(control)),
            ("layout", emit!(layout)),
            ("ship", emit!(ibex_aot)),
        ],
    );
}

// INSERT MAIN
