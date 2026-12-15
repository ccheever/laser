mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

fn main() {
    let (mut seed, mut checked, mut mismatches) = (0xb4e2f061u32, 0, 0);
    let mut ulps = 0;
    while checked < 1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = f32::from_bits(seed);
        if x.is_nan() {
            continue;
        }
        let expected = libm::ceilf(x).to_bits();
        assert_eq!(k::base_ceilf(seed).unwrap(), expected, "ceilf({seed:08x})");
        let delta = expected.abs_diff(x.ceil().to_bits());
        mismatches += u32::from(delta > 0);
        ulps = ulps.max(delta);
        checked += 1;
    }
    println!("{checked} {mismatches} {ulps}");
}
