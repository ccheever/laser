//! @ref LLP 0049.011.003#revision — observations at the original producer.
#![allow(dead_code, unused_imports, unexpected_cfgs)]
use layout::analyze::RegSet;
use std::{arch::aarch64::*, hint::black_box, time::Instant};
#[cfg(feature = "memory")]
include!("pairs.rs");
mod external;
#[path = "fast/read.rs"]
mod fast;
#[path = "fast/words.rs"]
mod local;
#[path = "lone/read.rs"]
mod lone;
#[path = "plain/words.rs"]
mod plain;
#[path = "portable/read.rs"]
mod portable;
#[path = "repeat/read.rs"]
mod repeat;
#[path = "slow/read.rs"]
mod slow;
#[path = "wide/read.rs"]
mod wide;
type Row = [u64; 4];

#[inline(always)]
fn counts(r: &Row) -> uint8x16_t {
    // Two unaligned 16-byte loads cover exactly this row.
    unsafe {
        let a = vcntq_u8(vreinterpretq_u8_u64(vld1q_u64(r.as_ptr())));
        let b = vcntq_u8(vreinterpretq_u8_u64(vld1q_u64(r.as_ptr().add(2))));
        vaddq_u8(a, b)
    }
}
fn neon(rows: &[Row]) -> u64 {
    rows.iter()
        .map(|r| unsafe { u64::from(vaddlvq_u8(counts(r))) })
        .sum()
}
fn delayed<const TWO: bool>(rows: &[Row]) -> u64 {
    let mut sum = 0;
    // At most fifteen rows each contributing at most 16 per byte.
    unsafe {
        for part in rows.chunks(if TWO { 30 } else { 15 }) {
            let mut a = vdupq_n_u8(0);
            let mut b = a;
            if TWO {
                let mut pairs = part.chunks_exact(2);
                for pair in &mut pairs {
                    a = vaddq_u8(a, counts(&pair[0]));
                    b = vaddq_u8(b, counts(&pair[1]));
                }
                if let Some(r) = pairs.remainder().first() {
                    a = vaddq_u8(a, counts(r));
                }
                sum += u64::from(vaddlvq_u8(b));
            } else {
                for r in part {
                    a = vaddq_u8(a, counts(r));
                }
            }
            sum += u64::from(vaddlvq_u8(a));
        }
    }
    sum
}

fn truth(words: &[u64]) -> u64 {
    words.iter().map(|w| u64::from(w.count_ones())).sum()
}

fn edges() {
    for bit in 0..256 {
        let mut row = [0u64; 4];
        row[bit / 64] = 1 << (bit % 64);
        assert_eq!(fast::value_cleared(&row), Ok(0));
        assert_eq!(fast::value_score(&row), Ok(1));
        assert_eq!(wide::value_twice(&row), Ok(1));
    }
    let mut x = 15842971u64;
    let values: Vec<_> = (0..4100)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        })
        .collect();
    for words in [values, vec![u64::MAX; 4100], vec![0; 4100]] {
        for offset in 0..2 {
            for n in (0..=384).chain(4088..4096) {
                let s = &words[offset..offset + n];
                let expected = (n % 4 == 0).then(|| truth(s));
                macro_rules! compare {
                    ($module:ident, $entry:ident) => {
                        assert_eq!(
                            $module::$entry(s),
                            expected.ok_or($module::ffi::LaserError::ContractViolation)
                        );
                    };
                }
                compare!(fast, batch);
                compare!(fast, value_batch);
                compare!(repeat, value_batch);
                compare!(lone, value_batch);
                compare!(local, value_local);
                compare!(slow, value_batch);
                compare!(wide, value_twice);
                compare!(portable, value_batch);
                compare!(external, value_batch);
                compare!(plain, value_body);
                compare!(plain, value_extracted);
                let row = s
                    .get(..4)
                    .map(truth)
                    .ok_or(fast::ffi::LaserError::BoundsTrap);
                assert_eq!(fast::value_score(s), row);
                assert_eq!(fast::value_cleared(s), row.map(|sum| u64::from(sum == 0)));
                let (rows, _) = s.as_chunks::<4>();
                let got = truth(rows.as_flattened());
                assert_eq!(neon(rows), got);
                assert_eq!(delayed::<false>(rows), got);
                assert_eq!(delayed::<true>(rows), got);
            }
        }
    }
}

fn run(
    trial: usize,
    app: &str,
    case: &str,
    reps: usize,
    expected: u64,
    arms: &mut [(&str, &mut dyn FnMut() -> u64)],
) {
    #[cfg(feature = "memory")]
    let _ = reps;
    let n = arms.len();
    arms.rotate_left(trial / 2 % n);
    if trial % 2 == 1 {
        arms.reverse();
    }
    for (_, f) in arms.iter_mut() {
        assert_eq!(f(), expected);
    }
    for (name, f) in arms {
        #[cfg(feature = "memory")]
        memory::record(app, case, name, &mut || assert_eq!(f(), expected));
        #[cfg(not(feature = "memory"))]
        {
            let start = Instant::now();
            let mut total = 0;
            for _ in 0..reps {
                total += black_box(f());
            }
            let ns = start.elapsed().as_nanos() as f64 / reps as f64;
            assert_eq!(total, expected * reps as u64);
            println!("{trial},{app},{case},{name},{ns:.3}");
        }
    }
}

fn batch(xs: &[RegSet]) -> u64 {
    fast::value_batch(RegSet::rows(xs).as_flattened()).unwrap()
}

fn fresh(bytes: &[u8], f: impl Fn(&[RegSet]) -> u64) -> u64 {
    let m = ibex_bc::verify_module_header(bytes).unwrap();
    let mut sum = 0;
    for i in 0..m.header.num_functions {
        let a = layout::analyze::analyze_function(&m, i).unwrap();
        sum += f(&a.live_in) + f(&a.live_after);
    }
    sum
}

macro_rules! original {
    ($krate:ident,$bytes:expr) => {{
        let m = ibex_bc::verify_module_header($bytes).unwrap();
        let mut total = 0u64;
        for i in 0..m.header.num_functions {
            let a = $krate::analyze::analyze_function(&m, i).unwrap();
            for xs in [&a.live_in, &a.live_after] {
                total += xs.iter().map(|s| s.len() as u64).sum::<u64>();
            }
        }
        total
    }};
}

fn measure(trial: usize, app: &str, bytes: &[u8]) {
    let module = ibex_bc::verify_module_header(bytes).unwrap();
    let mut groups = vec![];
    let mut cargo = vec![];
    for i in 0..module.header.num_functions {
        let a = layout::analyze::analyze_function(&module, i).unwrap();
        let b = ibex_aot::analyze::analyze_function(&module, i).unwrap();
        let c = control::analyze::analyze_function(&module, i).unwrap();
        for (x, y, z) in [
            (a.live_in, b.live_in, c.live_in),
            (a.live_after, b.live_after, c.live_after),
        ] {
            assert!(x.iter().map(|r| r.words()).eq(y.iter().map(|r| r.words())));
            assert!(x.iter().map(|r| r.words()).eq(z.iter().map(|r| r.words())));
            groups.push(x);
            cargo.push(y);
        }
    }
    let pooled: Vec<_> = groups.iter().flatten().copied().collect();
    let shipping: Vec<_> = cargo.iter().flatten().copied().collect();
    let view = RegSet::rows(&pooled).as_flattened();
    let expected = truth(view);
    let mut scratch = Vec::with_capacity(pooled.len());
    if cfg!(feature = "memory") {
        eprintln!(
            "{app} vectors {} empty {} sets {} sum {expected} scratch {}",
            groups.len(),
            groups.iter().filter(|v| v.is_empty()).count(),
            pooled.len(),
            scratch.capacity() * 32
        );
    }
    let pool = || black_box(view);
    run(
        trial,
        app,
        "pool",
        100,
        expected,
        &mut [
            ("body", &mut || plain::value_body(pool()).unwrap()),
            ("private", &mut || plain::value_extracted(pool()).unwrap()),
            ("local", &mut || local::value_local(pool()).unwrap()),
            ("fast", &mut || fast::value_batch(pool()).unwrap()),
            ("slow", &mut || slow::value_batch(pool()).unwrap()),
            ("repeat", &mut || repeat::value_batch(pool()).unwrap()),
            ("wide", &mut || wide::value_twice(pool()).unwrap()),
            ("lone", &mut || lone::value_batch(pool()).unwrap()),
            ("ship", &mut || {
                black_box(&shipping).iter().map(|s| s.len() as u64).sum()
            }),
            ("layout", &mut || {
                black_box(&pooled).iter().map(|s| s.len() as u64).sum()
            }),
            ("external", &mut || external::value_batch(pool()).unwrap()),
            ("neon", &mut || neon(RegSet::rows(black_box(&pooled)))),
            ("delay", &mut || {
                delayed::<false>(RegSet::rows(black_box(&pooled)))
            }),
            ("dual", &mut || {
                delayed::<true>(RegSet::rows(black_box(&pooled)))
            }),
            ("each", &mut || {
                black_box(&pooled)
                    .iter()
                    .map(|s| fast::value_score(&s.words()).unwrap())
                    .sum()
            }),
            ("fill", &mut || {
                scratch.clear();
                scratch.extend(black_box(&shipping).iter().map(|s| s.words()));
                fast::value_batch(scratch.as_flattened()).unwrap()
            }),
        ],
    );
    let vectors = || black_box(&groups).iter();
    run(
        trial,
        app,
        "vectors",
        80,
        expected,
        &mut [
            ("layout", &mut || {
                vectors()
                    .map(|s| s.iter().map(|r| r.len() as u64).sum::<u64>())
                    .sum()
            }),
            ("fast", &mut || vectors().map(|s| batch(s)).sum()),
            ("slow", &mut || {
                vectors()
                    .map(|s| slow::value_batch(RegSet::rows(s).as_flattened()).unwrap())
                    .sum()
            }),
            ("wide", &mut || {
                vectors()
                    .map(|s| wide::value_twice(RegSet::rows(s).as_flattened()).unwrap())
                    .sum()
            }),
            ("external", &mut || {
                vectors()
                    .map(|s| external::value_batch(RegSet::rows(s).as_flattened()).unwrap())
                    .sum()
            }),
            ("ship", &mut || {
                black_box(&cargo)
                    .iter()
                    .map(|xs| xs.iter().map(|s| s.len() as u64).sum::<u64>())
                    .sum()
            }),
            ("neon", &mut || {
                vectors().map(|s| neon(RegSet::rows(s))).sum()
            }),
            ("delay", &mut || {
                vectors().map(|s| delayed::<false>(RegSet::rows(s))).sum()
            }),
            ("dual", &mut || {
                vectors().map(|s| delayed::<true>(RegSet::rows(s))).sum()
            }),
        ],
    );
    let data = || black_box(bytes);
    run(
        trial,
        app,
        "fresh",
        2,
        expected,
        &mut [
            ("fast", &mut || fresh(data(), batch)),
            ("external", &mut || {
                fresh(data(), |s| {
                    external::value_batch(RegSet::rows(s).as_flattened()).unwrap()
                })
            }),
            ("layout", &mut || {
                fresh(data(), |s| s.iter().map(|r| r.len() as u64).sum())
            }),
            ("ship", &mut || original!(ibex_aot, data())),
            ("control", &mut || original!(control, data())),
            ("neon", &mut || fresh(data(), |s| neon(RegSet::rows(s)))),
            ("delay", &mut || {
                fresh(data(), |s| delayed::<false>(RegSet::rows(s)))
            }),
            ("dual", &mut || {
                fresh(data(), |s| delayed::<true>(RegSet::rows(s)))
            }),
            ("wide", &mut || {
                fresh(data(), |s| {
                    wide::value_twice(RegSet::rows(s).as_flattened()).unwrap()
                })
            }),
        ],
    );
    let text = ibex_aot::emit_c_module(bytes).unwrap();
    assert_eq!(text, control::emit_c_module(bytes).unwrap());
    assert_eq!(text, layout::emit_c_module(bytes).unwrap());
    #[cfg(feature = "memory")]
    integrated::emit::CALLS.store(0, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(text, integrated::emit_c_module(bytes).unwrap());
    #[cfg(feature = "memory")]
    assert!(integrated::emit::CALLS.load(std::sync::atomic::Ordering::Relaxed) > 0);
    #[cfg(feature = "memory")]
    eprintln!(
        "{app} emitted {} bytes calls {}",
        text.len(),
        integrated::emit::CALLS.load(std::sync::atomic::Ordering::Relaxed)
    );
    run(
        trial,
        app,
        "emit",
        1,
        text.len() as u64,
        &mut [
            ("fast", &mut || {
                black_box(integrated::emit_c_module(data()).unwrap()).len() as u64
            }),
            ("control", &mut || {
                black_box(control::emit_c_module(data()).unwrap()).len() as u64
            }),
            ("layout", &mut || {
                black_box(layout::emit_c_module(data()).unwrap()).len() as u64
            }),
            ("ship", &mut || {
                black_box(ibex_aot::emit_c_module(data()).unwrap()).len() as u64
            }),
        ],
    );
}

fn main() {
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    if action == "check" {
        edges();
        return;
    }
    let trial = action.parse().unwrap();
    let mut files: Vec<_> = args.collect();
    if trial % 4 >= 2 {
        files.reverse();
    }
    for file in files {
        measure(
            trial,
            std::path::Path::new(&file)
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap(),
            &std::fs::read(&file).unwrap(),
        );
    }
}
