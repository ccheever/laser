// Compare the linked K library with the host toolchain, including the
// vendored Unicode table even though the worker never case-folds text.
include!("abi/worker.rs");

fn main() {
    let mut mappings = 0u64;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut src = [0; 4];
        let bytes = ch.encode_utf8(&mut src).as_bytes();
        for upper in [false, true] {
            let mut dst = [0; 12];
            let len = usize::try_from(base_case(bytes, upper, &mut dst).unwrap()).unwrap();
            let expected: String = if upper {
                ch.to_uppercase().collect()
            } else {
                ch.to_lowercase().collect()
            };
            assert_eq!(&dst[..len], expected.as_bytes(), "U+{:04X} upper={upper}", u32::from(ch));
            mappings += 1;
        }
    }
    let edges = [
        0, 1, 0x000fffffffffffff, 0x0010000000000000, 0x3ff0000000000000,
        0x7fefffffffffffff, 0x7ff0000000000000, 0x7ff0000000000001,
        0x7ff8000000000000, 0x7fffffffffffffff,
    ];
    let mut seed = 0x39594a23u64;
    let patterns = edges.into_iter().flat_map(|bits| [bits, bits | (1u64 << 63)]);
    let generated = (0..1_050_000).map(|i| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        if i % 4 != 0 {
            return seed;
        }
        let exponent = [0u64, 1, 0x3ff, 0x7fe, 0x7ff, 0x800, 0x801, 0xffe, 0xfff][i % 9];
        (seed & 0x000fffffffffffff) | (exponent << 52)
    });
    let mut readings = 0u64;
    for bits in patterns.chain(generated) {
        let mut s = [0u64; 54];
        s[0] = 1;
        s[20] = 1;
        let mut y = [0u64; 7];
        let x = [1, 0, 0, 0, 0, 0, 0, 0, 1, bits];
        let value = f64::from_bits(bits);
        let expected = if value.is_finite() && value >= 0.0 { (35, !bits) } else { (16, 0) };
        let code = ew_step(&mut s, &x, &mut y).unwrap();
        assert_eq!((code, y[2]), expected, "clock {bits:#018x}");
        readings += 1;
    }
    println!("{mappings} {readings}");
}
