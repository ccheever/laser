mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

fn main() {
    let arm = cfg!(target_arch = "aarch64");
    for a in [0.0f32, -0.0] {
        for b in [0.0f32, -0.0] {
            let (x, y) = (std::hint::black_box(a), std::hint::black_box(b));
            for (minimum, want) in [(true, x.min(y)), (false, x.max(y))] {
                assert_eq!(
                    k::ah_measure_zero(x.to_bits(), y.to_bits(), minimum, arm).unwrap(),
                    want.to_bits()
                );
            }
        }
    }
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
