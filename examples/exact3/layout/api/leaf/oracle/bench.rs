use exact_layout::*;
use std::hint::black_box;
use std::time::Instant;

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
fn workload(k: bool) -> (u128, u64) {
    let mut m = LeafMetrics::fixed([U::from_raw(768), U::from_raw(448)]);
    m.ratio = Some(768. / 448.);
    m.baseline = Some(U::from_raw(357));
    let mut hash = 0_u64;
    let start = Instant::now();
    for i in 0..100_000 {
        let mut known = [None; 2];
        known[i % 2] = Some(U::from_raw((i as i32 * 359) % 10001));
        let m = black_box(m);
        let known = black_box(known);
        let mut d = [0; 11];
        if k {
            let mut args = [0; 14];
            args[..3].copy_from_slice(&[1, opt(known[0]), opt(known[1])]);
            args[3..].copy_from_slice(&metrics(m));
            assert_eq!(leaf_k::la_leaf_call(&args, &mut d).unwrap(), 11);
        } else {
            d = metrics(m.measure(known).unwrap());
        }
        for word in black_box(d) {
            hash = hash.rotate_left(5) ^ word;
        }
    }
    (start.elapsed().as_nanos(), hash)
}
fn main() {
    for pair in 0..10 {
        let k_first = pair % 2 == 0;
        let a = workload(k_first);
        let b = workload(!k_first);
        assert_eq!(a.1, b.1);
        let (r, k) = if k_first { (b, a) } else { (a, b) };
        println!("{} {} {} {}", pair, r.0, k.0, r.1);
    }
}
