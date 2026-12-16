use std::hint::black_box;
fn main() {
    for (a, b) in [(0.0_f64, 0.0_f64), (0.0, -0.0), (-0.0, 0.0), (-0.0, -0.0)] {
        let (x, y) = black_box((a as f32, b as f32));
        let (u, v) = black_box((a, b));
        println!("{} {} {} {} {} {}", x.to_bits() >> 31, y.to_bits() >> 31,
            x.min(y).to_bits() >> 31, x.max(y).to_bits() >> 31,
            u.min(v).to_bits() >> 63, u.max(v).to_bits() >> 63);
    }
}
