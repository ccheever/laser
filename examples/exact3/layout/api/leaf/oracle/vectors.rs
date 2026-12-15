use exact_layout::*;
type U = LayoutUnit;
fn raw(v: U) -> u64 {
    v.raw() as u32 as u64
}
fn opt(v: Option<U>) -> u64 {
    v.map_or(0, |v| (1 << 32) | raw(v))
}
fn metrics(m: LeafMetrics) -> [u64; 11] {
    let [a, b] = m.contributions;
    [
        0,
        raw(m.size[0]),
        raw(m.size[1]),
        m.has_natural_size as u64,
        raw(a.min_content),
        raw(a.max_content),
        raw(b.min_content),
        raw(b.max_content),
        m.ratio.is_some() as u64,
        m.ratio.unwrap_or_default().to_bits(),
        opt(m.baseline),
    ]
}
fn sample(m: LeafMetrics, known: [Option<U>; 2]) {
    let mut args = vec![1, opt(known[0]), opt(known[1])];
    args.extend(metrics(m));
    let answer = match m.measure(known) {
        Ok(x) => metrics(x).to_vec(),
        Err(e) => vec![e as u64 + 1],
    };
    println!("{args:?}\t{answer:?}");
}
fn main() {
    let u = U::from_raw;
    let mut seed = 0x5eed_u32;
    for (a, b) in [
        (12 * 64, 7 * 64),
        (30 * 64, 15 * 64),
        // 1 / (1 / 93) rounds just below 93 without exact components.
        (1, 93),
        (93, 1),
        (0, 1),
        (1, 0),
        (0, 0),
        (i32::MAX, 1),
        (-1, 4),
    ] {
        let mut m = LeafMetrics::fixed([u(a), u(b)]);
        for r in [
            None,
            Some(0.),
            Some(f64::NAN),
            Some(f64::INFINITY),
            Some(1.43),
            // Make the invalid input portable even when 0/0 folds differently.
            Some(if a == 0 && b == 0 {
                f64::from_bits(0xfff8_0000_0000_0000)
            } else {
                a as f64 / b as f64
            }),
            Some(f64::MIN_POSITIVE),
        ] {
            m.ratio = r;
            m.baseline = Some(u(-1));
            for k in [
                [None, None],
                [Some(u(a)), None],
                [None, Some(u(b))],
                [Some(u(1)), Some(u(0))],
            ] {
                sample(m, k);
            }
        }
    }
    for i in 0..64 {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 2) as i32
        };
        let (a, b) = (next(), next());
        let mut m = LeafMetrics::fixed([u(a), u(b)]);
        m.ratio = Some(a as f64 / b as f64);
        let mut k = [None, None];
        k[i % 2] = Some(u(next()));
        sample(m, k);
    }
}
