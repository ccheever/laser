// @ref LLP 0049.017.013.013#paired-timings
fn time(rounds: usize, placement: usize) {
    let cases: &[(&str, &[usize])] = &[
        ("dense", &[0, 1, 4, 8, 16, 17, 33, 257, 4096, 1048576]),
        ("sparse", &[0, 257, 4096, 1048576]),
        ("pages", &[0, 257, 4096, 1048576]),
        ("short", &[0, 257, 4096, 1048576]),
        ("left", &[257]),
        ("right", &[257]),
        ("both", &[257]),
    ];
    for rep in 0..=rounds {
        for (kind, &(name, sizes)) in cases.iter().enumerate() {
            for (case, &width) in sizes.iter().enumerate() {
                let batch = if width == 0 {
                    32768
                } else {
                    (262144 / width).max(1)
                };
                let stride = if width == 0 { 33 } else { width };
                let mut z = (if rounds == 12 { 59000 } else { 36000 }) + rep as u32;
                let offset = rep % 16;
                // Sample different relative positions even in the 12-round calibration.
                let skew = if rounds == 12 {
                    (7 * rep) % 16
                } else {
                    (rep / 16) % 16
                };
                let mut lens = (0..batch)
                    .map(|i| if width == 0 { i % 34 } else { width })
                    .collect::<Vec<_>>();
                shuffle(&mut lens, &mut (z as u64));
                let chain = !matches!(name, "dense" | "sparse");
                let separate = matches!(name, "left" | "right" | "both");
                let spans = lens
                    .iter()
                    .enumerate()
                    .map(|(i, &n)| {
                        let k = offset + i * stride;
                        let a = if name == "short" && batch == 1 {
                            n / 4 + random(&mut z) as usize % (n / 2)
                        } else if separate {
                            1 + random(&mut z) as usize % (n - 1)
                        } else if chain {
                            random(&mut z) as usize % (n + 1)
                        } else {
                            n
                        };
                        let b = n - a;
                        let fail = match name {
                            "short" if batch == 1 => 1 + random(&mut z) as usize % 2,
                            "short" => 1 + random(&mut z) as usize % 3,
                            "left" => 1,
                            "right" => 2,
                            "both" => 3,
                            _ => 0,
                        };
                        (
                            k,
                            a,
                            b,
                            a.saturating_sub(fail & 1),
                            b.saturating_sub(fail >> 1),
                        )
                    })
                    .collect::<Vec<_>>();
                let input = (0..stride * batch + offset + skew + 1)
                    .map(|_| random(&mut z))
                    .collect::<Vec<_>>();
                let edits = input
                    .iter()
                    .map(|_| {
                        if name == "sparse" && random(&mut z) >> 28 != 0 {
                            0
                        } else {
                            random(&mut z)
                        }
                    })
                    .collect::<Vec<_>>();
                let (mut x, mut y) = (input.clone(), edits.clone());
                let mut expected = vec![(0, 0); batch];
                let mut results = expected.clone();
                let origins = (0..batch).map(|_| random(&mut z)).collect::<Vec<_>>();
                for (i, &(k, a, b, u, v)) in spans.iter().enumerate() {
                    let mid = oracle(
                        false,
                        "flowline",
                        &mut x[k..k + a],
                        &mut y[k + skew..k + skew + u],
                        origins[i],
                        0,
                    );
                    let origin = oracle(
                        false,
                        "flowline",
                        &mut x[k + a..k + a + b],
                        &mut y[k + skew + a..k + skew + a + v],
                        mid,
                        0,
                    );
                    expected[i] = (mid, origin);
                }
                let (want_x, want_y) = (x.clone(), y.clone());
                let arms = timed(rounds == 12, name, width);
                for pos in balanced(arms.len(), rep, placement * 100 + kind * 20 + case) {
                    let (tag, f) = arms[pos];
                    x.copy_from_slice(&input);
                    y.copy_from_slice(&edits);
                    let start = Instant::now();
                    for (i, &(k, a, b, u, v)) in spans.iter().enumerate() {
                        let mid = invoke(
                            f,
                            &mut x[k..k + a],
                            &mut y[k + skew..k + skew + u],
                            origins[i],
                            0,
                        );
                        let s = if chain {
                            invoke(
                                f,
                                &mut x[k + a..k + a + b],
                                &mut y[k + skew + a..k + skew + a + v],
                                mid,
                                0,
                            )
                        } else {
                            mid
                        };
                        results[i] = (mid, s);
                    }
                    let ns = start.elapsed().as_nanos();
                    black_box((&x, &y, &results));
                    assert!(
                        x == want_x && y == want_y && results == expected,
                        "{name} {tag} {width} {rep}"
                    );
                    if rep != 0 {
                        println!("{placement},{rep},{name},{width},{tag},{batch},{ns}");
                    }
                }
            }
        }
    }
}
fn timed(calibration: bool, name: &str, width: usize) -> Vec<(&'static str, Method)> {
    let mut arms = methods(false, name);
    if !calibration {
        let choice = std::env::var(format!("REPEAT_{name}_{width}")).expect("missing calibration");
        assert!(
            matches!(choice.as_str(), "safe" | "tuned" | "vector" | "other")
                || (cfg!(any(broadcast_trial, tree_trial, schedule_trial)) && choice == "matched")
        );
        let selected = arms.iter().find(|(s, _)| *s == choice).unwrap().1;
        let last = arms.last_mut().unwrap();
        assert_eq!(last.0, "repeat");
        last.1 = selected;
    }
    arms
}
