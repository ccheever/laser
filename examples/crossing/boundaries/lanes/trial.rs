// @ref LLP 0049.012.001#revision — use the batch study's producer,
// original Rust, NEON controls, rotated timer, and fresh analysis.
#[path = "carry/read.rs"]
mod carry;
#[path = "carry/lanes.rs"]
mod lanes;
#[path = "scalar/lanes.rs"]
mod reference;
#[path = "scalar/read.rs"]
mod scalar;

mod edge;
include!("controls.rs");

fn widen(rows: &[Row]) -> u64 {
    let mut sum = 0;
    // Each u16 lane receives at most 4095 pairs of byte counts.
    unsafe {
        for part in rows.chunks(4095) {
            let mut a = vdupq_n_u16(0);
            let mut b = a;
            for r in part {
                let [x, y] = halves(r);
                a = vpadalq_u8(a, x);
                b = vpadalq_u8(b, y);
            }
            sum += u64::from(vaddlvq_u16(a)) + u64::from(vaddlvq_u16(b));
        }
    }
    sum
}

fn validate(input: &[u64]) {
    let (rows, rem) = input.as_chunks::<4>();
    if rem.is_empty() {
        let want = truth(input);
        for got in [
            carry::value_run(input).unwrap(),
            scalar::value_run(input).unwrap(),
            carry::value_pair(input).unwrap(),
            scalar::value_pair(input).unwrap(),
            edge::value_pair(input).unwrap(),
            edge::value_run(input).unwrap(),
            pair30(rows),
            split::<false>(rows),
            split::<true>(rows),
            widen(rows),
        ] {
            assert_eq!(want, got);
        }
    } else {
        assert!(edge::value_pair(input).is_err() && edge::value_run(input).is_err());
        assert!(carry::value_pair(input).is_err() && scalar::value_pair(input).is_err());
        assert!(carry::value_run(input).is_err() && scalar::value_run(input).is_err());
    }
    seeded(input, [0xffff80ff0000fe01u64, 7, 0x123456789abcdef0, !1]);
}

fn seeded(input: &[u64], seed: Row) {
    let [a, b, c, d] = seed;
    for i in 0..4 {
        for count in 1..=2 {
            let (got, other) = if count == 1 {
                (
                    lanes::seed(input, a, b, c, d, i as u64),
                    reference::seed(input, a, b, c, d, i as u64),
                )
            } else {
                (
                    lanes::pair_seed(input, a, b, c, d, i as u64),
                    reference::pair_seed(input, a, b, c, d, i as u64),
                )
            };
            if input.len() < 4 * count {
                assert!(got.is_err() && other.is_err());
                continue;
            }
            let mut bytes = seed[i].to_le_bytes();
            for j in 0..count {
                for (v, x) in bytes.iter_mut().zip(input[4 * j + i].to_le_bytes()) {
                    *v = v.wrapping_add(x.count_ones() as u8);
                }
            }
            assert_eq!(got.unwrap(), u64::from_le_bytes(bytes));
            assert_eq!(other.unwrap(), u64::from_le_bytes(bytes));
        }
    }
    for i in 0..2 {
        let got = lanes::checksum(input, a, b, i as u64);
        let other = reference::checksum(input, a, b, i as u64);
        if input.len() % 2 != 0 {
            assert!(got.is_err() && other.is_err());
        } else {
            let mut bytes = seed[i].to_le_bytes();
            for word in input.iter().skip(i).step_by(2) {
                for (v, x) in bytes.iter_mut().zip(word.to_le_bytes()) {
                    *v = v.wrapping_add(x);
                }
            }
            assert_eq!(got.unwrap(), u64::from_le_bytes(bytes));
            assert_eq!(other.unwrap(), u64::from_le_bytes(bytes));
        }
    }
}

fn check_carry() {
    for x in [0, 1, 0x8000ff00aa000001, !0u64] {
        let want = x.to_le_bytes().iter().map(|b| *b as u64).sum::<u64>() + 2040;
        assert_eq!(lanes::flush(x, !0).unwrap(), want);
        assert_eq!(reference::flush(x, !0).unwrap(), want);
    }
    for bit in 0..512 {
        let mut row = [0u64; 8];
        row[bit / 64] = 1 << (bit % 64);
        validate(&row);
    }
    let mut state = 91u64;
    let mut word = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state
    };
    seeded(&[!0; 8], [!0; 4]);
    for n in 0..=256 {
        let seed = std::array::from_fn(|_| word());
        let row: [u64; 8] = std::array::from_fn(|_| word());
        seeded(&row[..n.min(8)], seed);
    }
    let mut x = 41u64;
    for n in (0..=260).chain([4094, 4095, 4096, 8191].map(|n| n * 4)) {
        for fill in [0, 1, 2] {
            let data: Vec<_> = (0..n + 1)
                .map(|_| {
                    x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                    [0, !0, x][fill]
                })
                .collect();
            validate(&data[..n]);
            validate(&data[1..]);
        }
    }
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
    let expected = truth(RegSet::rows(&pooled).as_flattened());
    if cfg!(feature = "memory") {
        let mut lens: Vec<_> = groups.iter().map(Vec::len).collect();
        lens.sort_unstable();
        let long: usize = lens.iter().filter(|n| **n >= 31).sum();
        println!(
            "{app} {} sets, {} vectors, {} empty, median {}, p90 {}, max {}, {} with >=31 rows covering {} sets, sum {}",
            pooled.len(),
            lens.len(),
            lens.partition_point(|n| *n == 0),
            lens[lens.len() / 2],
            lens[lens.len() * 9 / 10],
            lens.last().unwrap(),
            lens.len() - lens.partition_point(|n| *n < 31),
            long,
            expected
        );
        for s in &groups {
            validate(RegSet::rows(s).as_flattened());
        }
    }
    // All typed controls receive the same borrowed slices with no copy.
    macro_rules! consume {
        ($case:literal,$reps:expr,$apply:ident,$ship:expr,$base:literal,$extra:expr) => {
            run(
                trial,
                app,
                $case,
                $reps,
                expected,
                &mut [
                    ("carry", &mut || {
                        apply!($apply, |s| carry::value_run(RegSet::rows(s).as_flattened())
                            .unwrap())
                    }),
                    ("paired", &mut || {
                        apply!($apply, |s| carry::value_pair(
                            RegSet::rows(s).as_flattened()
                        )
                        .unwrap())
                    }),
                    ("out_split", &mut || {
                        apply!($apply, |s| edge::value_run(RegSet::rows(s).as_flattened())
                            .unwrap())
                    }),
                    ("out_pair", &mut || {
                        apply!($apply, |s| edge::value_pair(RegSet::rows(s).as_flattened())
                            .unwrap())
                    }),
                    ("pair30", &mut || {
                        apply!($apply, |s| pair30(RegSet::rows(s)))
                    }),
                    ("fast", &mut || apply!($apply, batch)),
                    ("wide", &mut || {
                        apply!($apply, |s| wide::value_twice(
                            RegSet::rows(s).as_flattened()
                        )
                        .unwrap())
                    }),
                    ("layout", &mut || {
                        apply!($apply, |s| s.iter().map(|r| r.len() as u64).sum())
                    }),
                    ("neon", &mut || apply!($apply, |s| neon(RegSet::rows(s)))),
                    ("delay", &mut || {
                        apply!($apply, |s| delayed::<false>(RegSet::rows(s)))
                    }),
                    ("dual", &mut || {
                        apply!($apply, |s| delayed::<true>(RegSet::rows(s)))
                    }),
                    ("split", &mut || {
                        apply!($apply, |s| split::<false>(RegSet::rows(s)))
                    }),
                    ("four", &mut || {
                        apply!($apply, |s| split::<true>(RegSet::rows(s)))
                    }),
                    ("widen", &mut || apply!($apply, |s| widen(RegSet::rows(s)))),
                    ("ship", &mut || $ship),
                    ($base, &mut || $extra),
                ],
            )
        };
    }
    // Monomorphize the inlined controls. Keep the workload opaque.
    fn once(s: &[RegSet], f: impl Fn(&[RegSet]) -> u64) -> u64 {
        f(s)
    }
    macro_rules! apply {
        (pool, $f:expr) => {
            once(black_box(&pooled), $f)
        };
        (vectors, $f:expr) => {
            black_box(&groups).iter().map(|g| once(g, $f)).sum()
        };
        (analysis, $f:expr) => {
            fresh(black_box(bytes), $f)
        };
    }
    consume!(
        "pool",
        100,
        pool,
        black_box(&shipping).iter().map(|r| r.len() as u64).sum(),
        "safe",
        truth(RegSet::rows(black_box(&pooled)).as_flattened())
    );
    consume!(
        "vectors",
        80,
        vectors,
        black_box(&cargo)
            .iter()
            .map(|s| s.iter().map(|r| r.len() as u64).sum::<u64>())
            .sum(),
        "safe",
        black_box(&groups)
            .iter()
            .map(|g| truth(RegSet::rows(g).as_flattened()))
            .sum()
    );
    consume!(
        "fresh",
        2,
        analysis,
        original!(ibex_aot, black_box(bytes)),
        "control",
        original!(control, black_box(bytes))
    );
}
