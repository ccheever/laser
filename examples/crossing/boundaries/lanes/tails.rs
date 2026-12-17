// @ref LLP 0049.012.001#odd-rows — same chunks, two legal read orders.
#[path = "ahead/read.rs"]
mod ahead;
#[path = "carry/read.rs"]
mod carry;
#[path = "folded/read.rs"]
mod folded;
include!("controls.rs");

fn fused<const FIRST: bool>(mut rows: &[Row]) -> u64 {
    let mut total = 0;
    while !rows.is_empty() {
        let n = if rows.len() > 31 { 30 } else { rows.len() };
        let (pairs, tail) = rows[..n].as_chunks::<2>();
        // At most 15 contributions of 16 and a final 8 per lane.
        unsafe {
            let mut a = vdupq_n_u8(0);
            let mut b = a;
            if FIRST && !tail.is_empty() {
                [a, b] = halves(&tail[0]);
            }
            for pair in pairs {
                let [x, y] = halves(&pair[0]);
                let [z, w] = halves(&pair[1]);
                a = vaddq_u8(a, vaddq_u8(x, z));
                b = vaddq_u8(b, vaddq_u8(y, w));
            }
            if !FIRST && !tail.is_empty() {
                let [x, y] = halves(&tail[0]);
                a = vaddq_u8(a, x);
                b = vaddq_u8(b, y);
            }
            total += u64::from(vaddlvq_u8(a)) + u64::from(vaddlvq_u8(b));
        }
        rows = &rows[n..];
    }
    total
}

fn observe(xs: &[Row]) {
    let data = xs.as_flattened();
    let expected = truth(data);
    for n in [
        ahead::value_pair(data).unwrap(),
        folded::value_pair(data).unwrap(),
        fused::<true>(xs),
        fused::<false>(xs),
        split::<false>(xs),
    ] {
        assert_eq!(n, expected);
    }
}

fn check_tails() {
    let mut seed = 91u64;
    for n in 0..=125 {
        observe(&vec![[!0; 4]; n]);
        let data: Vec<Row> = (0..n)
            .map(|_| {
                std::array::from_fn(|_| {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    seed
                })
            })
            .collect();
        observe(&data);
        for extra in 1..4 {
            let mut short = data.as_flattened().to_vec();
            short.extend(vec![!0; extra]);
            assert!(ahead::value_pair(&short).is_err() && folded::value_pair(&short).is_err());
        }
    }
}

fn measure(trial: usize, app: &str, bytes: &[u8]) {
    let module = ibex_bc::verify_module_header(bytes).unwrap();
    let mut groups = vec![];
    for i in 0..module.header.num_functions {
        let a = layout::analyze::analyze_function(&module, i).unwrap();
        groups.extend([a.live_in, a.live_after]);
    }
    for label in ["all", "odd", "even", "short", "long"] {
        let sets: Vec<_> = groups
            .iter()
            .filter(|s| match label {
                "odd" => s.len() % 2 == 1,
                "even" => s.len() % 2 == 0,
                "short" => s.len() <= 31,
                "long" => s.len() > 31,
                _ => true,
            })
            .map(|s| RegSet::rows(s))
            .collect();
        if trial == 0 {
            eprintln!(
                "{app} {label} {} vectors {} sets",
                sets.len(),
                sets.iter().map(|s| s.len()).sum::<usize>()
            );
            for s in &sets {
                observe(s);
            }
        }
        let expected = sets.iter().map(|s| truth(s.as_flattened())).sum();
        let inputs = || black_box(&sets).iter().copied();
        run(
            trial,
            app,
            label,
            160,
            expected,
            &mut [
                ("paired", &mut || {
                    inputs()
                        .map(|s| carry::value_pair(s.as_flattened()).unwrap())
                        .sum()
                }),
                ("folded", &mut || {
                    inputs()
                        .map(|s| folded::value_pair(s.as_flattened()).unwrap())
                        .sum()
                }),
                ("ahead", &mut || {
                    inputs()
                        .map(|s| ahead::value_pair(s.as_flattened()).unwrap())
                        .sum()
                }),
                ("last", &mut || inputs().map(fused::<false>).sum()),
                ("first", &mut || inputs().map(fused::<true>).sum()),
                ("split", &mut || inputs().map(split::<false>).sum()),
            ],
        );
    }
}
