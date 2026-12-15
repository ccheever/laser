// Run as an example inside a scratch copy of the pinned workspace.
// exact-motion already depends on the workspace's locked libm crate.
mod k {
    include!(env!("CD_ABI"));
}

fn ordered(n: u64) -> u64 {
    if n >> 63 != 0 { !n } else { n ^ (1 << 63) }
}

include!(concat!(env!("CD_HARNESS"), "/empty.rs"));

fn main() {
    empty_scratch();
    let mut scalars = 0u32;
    let mut mappings = 0u32;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(k::base_whitespace(c.into()).unwrap(), c.is_whitespace(), "{c:?}");
        let mut bytes = [0; 4];
        let input = c.encode_utf8(&mut bytes);
        for upper in [false, true] {
            let mut dst = [0; 16];
            let n = k::base_case(input.as_bytes(), upper, &mut dst).unwrap() as usize;
            let expected = if upper { c.to_uppercase().to_string() } else { c.to_lowercase().to_string() };
            assert_eq!(&dst[..n], expected.as_bytes(), "{c:?}, upper={upper}");
            mappings += 1;
        }
        scalars += 1;
    }
    let mut diffs = 0;
    let mut max_ulp = 0;
    let mut count = 0;
    let mut seed = 0x3946abcd1234_u64;
    let random = (0..8192).map(|_| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        f64::from_bits(seed)
    });
    for x in [0., -0., 1., -1., 0.5, -0.5, f64::INFINITY, f64::NEG_INFINITY,
              f64::NAN, f64::from_bits(0xfff0000000000001), f64::from_bits(1),
              -f64::from_bits(1), 4503599627370495.5, -4503599627370495.5]
              .into_iter().chain(random) {
        let x = std::hint::black_box(x);
        let expected = libm::floor(x);
        let got = f64::from_bits(k::base_floor(x.to_bits()).unwrap());
        let native = x.floor();
        count += 1;
        if expected.is_nan() {
            assert!(got.is_nan() && native.is_nan());
        } else {
            assert_eq!(got.to_bits(), expected.to_bits(), "floor({x:?})");
            assert!(!native.is_nan());
            let ulp = ordered(native.to_bits()).abs_diff(ordered(expected.to_bits()));
            max_ulp = max_ulp.max(ulp);
            diffs += u32::from(ulp != 0);
        }
    }
    println!("CD_PLATFORM {scalars} {mappings} {count} {diffs} {max_ulp}");
}
