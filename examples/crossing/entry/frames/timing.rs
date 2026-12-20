fn time(rounds: usize, placement: usize) {
    assert!(rounds == 12 || rounds % 60 == 0);
    #[cfg(not(any(return_trial, effect_trial, window_trial)))]
    let names = ["still", "sparse", "half", "cluster", "dense"];
    #[cfg(return_trial)]
    let names = ["delta", "brief", "undo", "empty", "empty_undo", "flat"];
    #[cfg(effect_trial)]
    let names = ["delta", "empty"];
    #[cfg(interval_trial)]
    let names = ["twist"];
    #[cfg(all(window_trial, not(interval_trial)))]
    let names = ["delta", "empty", "twist"];
    for rep in 0..=rounds {
        for (kind, name) in names.into_iter().enumerate() {
            #[cfg(not(any(return_trial, effect_trial, window_trial)))]
            let widths = [4096, 0, 257, 1048576].into_iter().chain(1..=21);
            #[cfg(return_trial)]
            let widths = [4096, 0, 257, 1048576, 1, 2, 3, 4, 16, 21].into_iter();
            #[cfg(effect_trial)]
            let widths = [
                4096, 0, 257, 1048576, 1, 2, 3, 4, 15, 16, 17, 21, 31, 32, 33,
            ]
            .into_iter();
            #[cfg(interval_trial)]
            let widths = [
                4096, 0, 257, 1048576, 1, 2, 3, 4, 5, 7, 8, 15, 16, 17, 23, 24, 31, 32, 33,
            ]
            .into_iter();
            #[cfg(all(window_trial, not(interval_trial)))]
            let widths = [
                4096, 0, 257, 1048576, 1, 2, 3, 4, 5, 6, 7, 8, 9, 15, 16, 17, 20, 21, 31, 32, 33,
            ]
            .into_iter();
            for (case, width) in widths.enumerate() {
                #[cfg(all(window_trial, not(interval_trial)))]
                if name == "twist" && !matches!(width, 0 | 2 | 3 | 4 | 5 | 257 | 4096 | 1048576) {
                    continue;
                }
                #[cfg(any(effect_trial, window_trial))]
                if name == "empty" && width != 0 {
                    continue;
                }
                #[cfg(not(any(return_trial, effect_trial, window_trial)))]
                if case >= 3 && name != "half" {
                    continue;
                }
                #[cfg(return_trial)]
                if (name.starts_with("empty") && width != 0)
                    || (matches!(name, "brief" | "flat") && case >= 3)
                {
                    continue;
                }
                let batch = if width == 0 {
                    32768
                } else {
                    (262144 / width).max(1)
                };
                let mix = if cfg!(interval_trial) { 34 } else { 22 };
                let stride = if width == 0 { mix } else { width };
                let offset = 1 + rep % 4;
                let base = if cfg!(interval_trial) {
                    30000
                } else if cfg!(window_trial) {
                    23000
                } else if cfg!(effect_trial) {
                    16000
                } else if cfg!(return_trial) {
                    7000
                } else {
                    0
                };
                let mut z = base + (if rounds == 12 { 3000 } else { 30 }) + rep as u32;
                let mut lens = (0..batch)
                    .map(|j| {
                        if name.starts_with("empty") {
                            0
                        } else if width == 0 {
                            j % mix
                        } else {
                            width
                        }
                    })
                    .collect::<Vec<_>>();
                shuffle(&mut lens, &mut (z as u64));
                let input = (0..stride * batch + offset + 1)
                    .map(|_| random(&mut z))
                    .collect::<Vec<_>>();
                let dest = input
                    .iter()
                    .enumerate()
                    .map(|(i, &old)| {
                        let change = match name {
                            "still" => false,
                            "sparse" => random(&mut z) >> 28 == 0,
                            "half" => random(&mut z) >> 31 == 0,
                            "cluster" => i % 128 < 64,
                            #[cfg(any(return_trial, effect_trial, window_trial))]
                            _ => random(&mut z) >> 31 == 0,
                            #[cfg(not(any(return_trial, effect_trial, window_trial)))]
                            _ => true,
                        };
                        if change {
                            old ^ (random(&mut z) | 1)
                        } else {
                            old
                        }
                    })
                    .collect::<Vec<_>>();
                let (mut x, mut y) = (input.clone(), dest.clone());
                let arms = timed(false, name, width);
                let mut expected = None;
                let mut results = vec![0; batch];
                for pos in balanced(arms.len(), rep, placement * 125 + kind * 25 + case) {
                    let (tag, f) = arms[pos];
                    x.copy_from_slice(&input);
                    y.copy_from_slice(&dest);
                    let mut s = 13;
                    let start = Instant::now();
                    for (i, &n) in lens.iter().enumerate() {
                        let k = i * stride + offset;
                        s = invoke(f, &mut x[k..k + n], &mut y[k..k + n], s, 0);
                        results[i] = s;
                    }
                    let ns = start.elapsed().as_nanos();
                    black_box((&x, &y, &results));
                    if let Some((ref a, ref b, ref v)) = expected {
                        assert!(x == *a && y == *b && results == *v);
                    } else {
                        expected = Some((x.clone(), y.clone(), results.clone()));
                    }
                    if rep != 0 {
                        println!("{placement},{rep},{name},{width},{tag},{batch},{ns}");
                    }
                }
            }
        }
    }
}

fn timed(repair: bool, name: &str, width: usize) -> Vec<(&'static str, Method)> {
    let mut arms = methods(repair, name);
    if let Ok(choice) = std::env::var(format!("REPEAT_{name}_{width}")) {
        let selected = arms.iter().find(|(s, _)| *s == choice).unwrap().1;
        let last = arms.last_mut().unwrap();
        assert_eq!(last.0, "repeat");
        last.1 = selected;
    }
    arms
}
