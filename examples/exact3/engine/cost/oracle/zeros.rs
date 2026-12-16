// Use runtime inputs so the probe sees the target's lowering of min/max.
include!("abi/cost.rs");
fn width(a: f32, b: f32) -> f32 {
    let mut d = [0; 3];
    assert!(ffi::ec_plain(b"x", a, b, cfg!(target_arch = "x86_64"), &mut d).unwrap());
    f32::from_bits(d[0])
}
fn main() {
    for a in std::hint::black_box([0f32, -0.]) {
        for b in std::hint::black_box([0f32, -0.]) {
            let got = [width(a, b).to_bits(), (-width(-a, -b)).to_bits()];
            let expected = [a.min(b).to_bits(), a.max(b).to_bits()];
            println!("{a:?} {b:?} {expected:?} {got:?}");
            assert_eq!(got, expected);
        }
    }
}
