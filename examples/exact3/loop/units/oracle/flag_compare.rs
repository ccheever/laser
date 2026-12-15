pub(super) fn lo_flags_compare() -> usize {
    let domains = [
        ("Cargo", CARGO_FLAGS, CARGO_VALUES),
        ("harness", HARNESS_FLAGS, HARNESS_VALUES),
        ("Bun", &[][..], BUN_VALUES),
    ];
    let mut state = 0x9ca11ab1effu64;
    let mut draw = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state ^ (state >> 33)
    };
    let other = [
        "",
        "--",
        "-v",
        "a",
        "b",
        "a=b",
        "--profile=dev",
        "--profile=release",
        "--skip=",
        "--test-threads=2",
        "🍏",
        "file.js",
        "--timeout=-1",
        "--",
        "-",
        "=",
        "test",
        "dev",
        "--bin=a=b",
    ];
    for n in 0..1_000_000 {
        let (kind, switches, values) = domains[n % 3];
        let mut words = Vec::new();
        for _ in 0..draw() % 12 {
            let from = match draw() % 4 {
                0 if !switches.is_empty() => switches,
                1 => values,
                _ => &other[..],
            };
            words.push(from[(draw() as usize) % from.len()]);
        }
        let mut positions = Vec::new();
        let a = flags(
            &words,
            switches,
            values,
            |w| {
                positions.push(w.to_string());
                true
            },
            kind,
        );
        let mut seen = Vec::new();
        let b = lo_flags_port(
            &words,
            |w| {
                seen.push(w.to_string());
                true
            },
            kind,
        );
        assert_eq!((a, positions), (b, seen), "case {n} words {words:?}");
    }
    1_000_000
}
