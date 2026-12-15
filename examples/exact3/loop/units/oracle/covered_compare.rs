pub(super) fn lo_covered_compare() -> usize {
    let mut seed = 0xa297da50u64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 33)
    };
    let samples = lo_path_samples();
    for _ in 0..1_000_000 {
        let (base, root, target, fail) = &samples[draw() as usize % samples.len()];
        let extra = &samples[draw() as usize % samples.len()].0;
        let word = match draw() % 3 {
            1 => format!("{base}/{extra}"),
            2 => format!("{extra}./{base}"),
            _ => base.clone(),
        };
        let mut want = Vec::new();
        let mut seen = Vec::new();
        let mut names = Vec::new();
        let mut calls = Vec::new();
        let resolve = |arg: Option<&Path>, requests: &mut Vec<_>| {
            requests.push(arg.map(|p| p.as_os_str().to_os_string()));
            if arg.is_none() {
                root.clone()
            } else {
                target.clone()
            }
        };
        let answer = lo_stock_path(
            &word,
            |arg| resolve(arg, &mut want),
            |s| {
                names.push(s.to_string());
                names.len() != *fail
            },
        );
        let result = lo_covered(
            &word,
            |arg| resolve(arg, &mut seen),
            |s| {
                calls.push(s.to_string());
                calls.len() != *fail
            },
        );
        assert_eq!((answer, want, names), (result, seen, calls));
    }
    1_000_000
}
