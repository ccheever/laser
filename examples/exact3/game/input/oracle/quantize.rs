mod k {
    include!(concat!(env!("W"), "/q/quantize.rs"));
}
fn main() {
    let mut seed = 0x7130_ab1du32;
    let cases = [
        0, 1, 0x80000000, 0x7f7fffff, 0xff7fffff, 0x47800000, 0xc7800000, 0x3affffff, 0x3b000000,
        0xbb000000, 0x7fc00000, 0x7f800000,
    ];
    let mut count = 0;
    for v in cases.into_iter().chain((0..100_000).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    })) {
        let got = f32::from_bits(k::gi_quantize(v).unwrap());
        let expected = exact_game_input::quantize(f32::from_bits(v));
        if expected.is_nan() {
            assert!(got.is_nan(), "{v:x}");
        } else {
            assert_eq!(got.to_bits(), expected.to_bits(), "{v:x}");
        }
        count += 1;
    }
    println!("{count} quantizations agreed");
}
