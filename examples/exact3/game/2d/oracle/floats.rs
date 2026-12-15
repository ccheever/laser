// Check all binary exponents at transitions and a deterministic mantissa sample.
fn main() {
    let mut count = 0;
    let mut check = |bits: u32| {
        let x = f32::from_bits(bits);
        let expected = format!("Shape::Circle radius ({x}) must be positive");
        let mut bytes = [0; 128];
        let n = k::g2_message(8, &[bits.into()], &[], &mut bytes).unwrap();
        assert_eq!(
            std::str::from_utf8(&bytes[..n as usize]).unwrap(),
            expected,
            "{bits:x}"
        );
        count += 1;
    };
    let mantissas = [0, 1, 2, 0x3fffff, 0x7ffffe, 0x7fffff];
    let random = 16384;
    for exp in 0..256 {
        for m in mantissas {
            check((exp << 23) | m);
            check(0x80000000 | (exp << 23) | m);
        }
    }
    let mut seed = 310129u32;
    for _ in 0..random {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        check(seed);
    }
    assert_eq!(count, 2 * 256 * mantissas.len() + random);
    println!("{count}");
}
