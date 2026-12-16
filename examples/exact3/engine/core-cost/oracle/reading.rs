fn observed(f: impl FnOnce() -> Reading + std::panic::UnwindSafe) -> String {
    match std::panic::catch_unwind(f) {
        Ok(v) => format!("{v:?}"),
        Err(e) => e
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap(),
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut cases = 0;
    let mut check = |phases: &[(String, u64)], changes: &[usize]| {
        let expected = observed(|| reference::of(phases, changes, 5));
        let got = observed(|| Reading::of(phases, changes, 5));
        if expected != got {
            eprintln!("case {cases} {phases:?} {changes:?}: expected {expected:?}, got {got:?}");
            std::process::exit(1)
        }
        cases += 1;
    };
    check(&audit_phases(), &[1, 2, 1]);
    let names = [
        "layout",
        "take ",
        "take",
        "blocked-publication",
        "acknowledge",
        "layout+scene",
        "apply",
        "Take",
        "acknowledge\0",
        "α",
        "",
    ];
    let mut seed = 0x5ca1ab1e_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 16
    };
    for _ in 0..200_000 {
        let phases: Vec<_> = (0..next() % 10)
            .map(|_| {
                let label = names[next() as usize % names.len()];
                let cost = match next() % 6 {
                    0 => 0,
                    1 => u64::MAX,
                    2 => u64::MAX - 1,
                    _ => next(),
                };
                (label.to_string(), cost)
            })
            .collect();
        let changes = vec![1; next() as usize % 5];
        check(&phases, &changes);
    }
    println!(
        "Reading::of cases {cases} overflow {} debug assertions {}",
        cfg!(any(cc_checked, all(debug_assertions, not(cc_wrapping)))),
        cfg!(debug_assertions)
    );
}
