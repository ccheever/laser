// @ref LLP 0049.017.013.008#experiment-before-raising-limits
unsafe extern "C" {
    fn laser_k_groups__laser_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_supply(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__laser_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__short_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_short(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn iterator_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn selective_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn four_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn eight_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn sixteen_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn matched_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
}

fn methods(_: bool, name: &str) -> Vec<(&'static str, Method)> {
    if name == "lift" {
        return vec![
            ("k", Pair(laser_k_groups__laser_lift)),
            ("copy", Pair(copy_supply)),
            ("rust", Pair(fast_lift)),
        ];
    }
    vec![
        ("k", Pair(laser_k_groups__laser_delta)),
        ("same", Pair(laser_k_groups__laser_delta)),
        ("copy", Pair(copy_delta)),
        ("rust", Pair(iterator_delta)),
        ("selective", Pair(selective_delta)),
        ("four", Pair(four_delta)),
        ("eight", Pair(eight_delta)),
        ("sixteen", Pair(sixteen_delta)),
        ("matched", Pair(matched_delta)),
        ("short", Pair(laser_k_groups__short_delta)),
        ("twin", Pair(copy_short)),
        ("repeat", Pair(iterator_delta)),
    ]
}

fn time(rounds: usize, placement: usize) {
    assert!(rounds == 12 || rounds % 60 == 0);
    for rep in 0..=rounds {
        for (kind, name) in ["still", "sparse", "half", "cluster", "dense"]
            .into_iter()
            .enumerate()
        {
            let widths = [4096, 0, 257, 1048576].into_iter().chain(1..=21);
            for (case, width) in widths.enumerate() {
                if case >= 3 && name != "half" {
                    continue;
                }
                let batch = if width == 0 {
                    32768
                } else {
                    (262144 / width).max(1)
                };
                let stride = if width == 0 { 22 } else { width };
                let offset = 1 + rep % 4;
                let mut z = (if rounds == 12 { 3000 } else { 30 }) + rep as u32;
                let mut lens = (0..batch)
                    .map(|j| if width == 0 { j % 22 } else { width })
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
