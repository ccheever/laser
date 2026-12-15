mod reference {
    include!(concat!(env!("OUT_DIR"), "/reference.rs"));
}

fn main() {
    let mut cases = vec![
        (7, 7, 6, 7, false),
        (7, 7, 7, 7, false),
        (0, 0, 0, 0, true),
        (8, 7, 7, 999999, true),
        (9, 8, 7, 6, false),
        (u64::MAX, u64::MAX - 1, u64::MAX - 2, u64::MAX, true),
    ];
    let mut seed = 41_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    cases.extend((0..12).map(|_| (next(), next(), next(), next(), next() & 1 == 0)));
    for (e, a, p, w, h) in cases {
        let r = reference::presented(e, a, p, w, h);
        let tag = if r.is_ok() { 0 } else { 5 };
        println!(
            "{e}\t{a}\t{p}\t{w}\t{h}\t{tag}\t{}",
            r.unwrap_or_else(|s| s)
        );
    }
}
