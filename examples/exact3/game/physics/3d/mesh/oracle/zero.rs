// Rust's optimized zero ties are target-dependent. Keep both operands
// live so the comparison executes at run time.
fn main() {
    let arm = cfg!(target_arch = "aarch64");
    let mut pairs = 0;
    for a in [0.0_f32, -0.0, 1.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN, f32::from_bits(1)] {
        for b in [0.0_f32, -0.0, 1.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN, f32::from_bits(1)] {
            let (a, b) = std::hint::black_box((a,b));
            for (high, expected) in [(false,a.min(b)), (true,a.max(b))] {
                let got = group_bridge::p3_mesh_extreme(a,b,high,arm).unwrap();
                assert_eq!(got.to_bits(),expected.to_bits(),"{a:?} {b:?} {high}");
                pairs+=1;
            }
        }
    }
    println!("{pairs}");
}
