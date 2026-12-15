// Explicit, like the ignored bits.rs test. Cargo selected force-soft-floats.
include!(concat!(env!("O"), "/native/math.rs"));
fn main() {
    for word in 0..=u32::MAX {
        let x = f32::from_bits(word);
        let got = ffi::gm_sqrt(x).unwrap();
        let want = libm::sqrtf(x);
        assert!(
            got.to_bits() == want.to_bits() || (got.is_nan() && want.is_nan()),
            "{word:08x}"
        );
    }
    println!("4294967296 square roots matched software libm");
}
