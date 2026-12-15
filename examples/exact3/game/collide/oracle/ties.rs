// Calibrate only the implementation-defined choice between opposite zeros.
// Bit index = 2 * is_min + sign_bit(left). No game source is needed.
fn main() {
    let mut mask = 0u32;
    for (i, (a, b)) in [(0.0f64, -0.0f64), (-0.0, 0.0)].into_iter().enumerate() {
        let (a, b) = std::hint::black_box((a, b));
        mask |= u32::from(a.max(b).is_sign_negative()) << i;
        mask |= u32::from(a.min(b).is_sign_negative()) << (i + 2);
    }
    println!("{mask}");
}
