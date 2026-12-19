// @ref LLP 0049.017.013.007#decide-by-transfer
unsafe extern "C" {
    fn laser_k_groups__join_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__middle_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__wide_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__alternate_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__seed_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_middle(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn four_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__join_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn laser_k_groups__join_ribbon(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn laser_k_groups__seed_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
}

fn methods(repair: bool, name: &str) -> Vec<(&'static str, Method)> {
    if name == "ribbon" {
        return vec![
            ("k", Sparse(laser_k_groups__join_ribbon)),
            ("copy", Sparse(copy_ribbon)),
            ("rust", Sparse(fast_ribbon)),
            ("tuned", Sparse(tuned_ribbon)),
        ];
    }
    if repair {
        return vec![
            ("k", Sparse(laser_k_groups__join_repair)),
            ("same", Sparse(laser_k_groups__join_repair)),
            ("copy", Sparse(copy_repair)),
            ("previous", Sparse(laser_k_groups__seed_repair)),
            ("rust", Sparse(fast_repair)),
            ("scalar", Sparse(scalar_repair)),
            ("select", Sparse(select_repair)),
            ("simple", Sparse(simple_repair)),
            ("tuned", Sparse(tuned_repair)),
            ("repeat", Sparse(fast_repair)),
        ];
    }
    let mut arms = vec![
        ("k", Pair(laser_k_groups__middle_lift)),
        ("same", Pair(laser_k_groups__middle_lift)),
        ("copy", Pair(copy_middle)),
        ("previous", Pair(laser_k_groups__seed_lift)),
        ("direct", Pair(laser_k_groups__join_lift)),
        ("control", Pair(copy_lift)),
        ("rust", Pair(fast_lift)),
        ("ordered", Pair(ordered_lift)),
        ("scalar", Pair(scalar_lift)),
        ("tuned", Pair(tuned_lift)),
        ("four", Pair(four_lift)),
        ("repeat", Pair(fast_lift)),
    ];
    if name == "lift" {
        arms.push(("wide", Pair(laser_k_groups__wide_lift)));
        arms.push(("alternate", Pair(laser_k_groups__alternate_lift)));
    }
    arms
}

fn time(rounds: usize, placement: usize) {
    assert!(rounds == 12 || rounds % 60 == 0);
    let names = ["lift_chain", "lift_free", "repair_chain", "repair_free"];
    for rep in 0..=rounds {
        for (kind, name) in names.into_iter().enumerate() {
            let repair = name.starts_with("repair");
            let independent = name.ends_with("free");
            for (case, width) in [4096, 0, 257, 4].into_iter().enumerate() {
                let batch = if width == 0 { 32768 } else { 262144 / width };
                let stride = match width {
                    0 => 22,
                    4 => 7,
                    n => n,
                };
                let mut z = (if rounds == 12 { 3000 } else { 30 }) + rep as u32;
                let mut lens = (0..batch)
                    .map(|j| match width {
                        0 => j % 22,
                        4 => 4 + j % 4,
                        n => n,
                    })
                    .collect::<Vec<_>>();
                shuffle(&mut lens, &mut (z as u64));
                let input = (0..stride * batch)
                    .map(|_| {
                        let a = random(&mut z);
                        if repair && a >> 30 == 0 { 0 } else { a }
                    })
                    .collect::<Vec<_>>();
                let dest = (0..stride * batch)
                    .map(|_| random(&mut z))
                    .collect::<Vec<_>>();
                let (mut x, mut y) = (input.clone(), dest.clone());
                let arms = timed(repair, name, width);
                let mut expected = None;
                let mut results = vec![0; batch];
                for pos in balanced(arms.len(), rep, placement * 16 + kind * 4 + case) {
                    let (tag, f) = arms[pos];
                    x.copy_from_slice(&input);
                    y.copy_from_slice(&dest);
                    let mut s = 13;
                    let start = Instant::now();
                    for (i, &n) in lens.iter().enumerate() {
                        let k = i * stride;
                        let v = invoke(f, &mut x[k..k + n], &mut y[k..k + n], s, 0x358fa998);
                        results[i] = v;
                        if !independent {
                            s = v;
                        }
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
