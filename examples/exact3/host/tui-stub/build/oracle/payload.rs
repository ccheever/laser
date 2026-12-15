fn check_payload(i: u32, seed: u64) {
    let raw = seed.to_le_bytes();
    let rest = &raw[..(seed % 9) as usize];
    let p = match i % 5 {
        0 => 0,
        1 => rest.len(),
        2 => usize::MAX - 32,
        _ => (seed >> 8) as usize % 9,
    };
    let n = match i % 5 {
        0 => rest.len(),
        1 => 0,
        _ => (seed >> 16) as usize % 10,
    };
    for kernel in [false, true] {
        let wanted = if kernel {
            reference_kernel(rest, n)
        } else {
            reference_bundle(rest, p, n)
        };
        let got = payload(seed, kernel, if kernel { 0 } else { p }, n, rest);
        assert_eq!(got, wanted, "kernel={kernel} p={p} n={n} {rest:?}")
    }
}
