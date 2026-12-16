use std::hint::black_box;
fn main() {
    for a in [0.0_f64, -0.0] {
        for b in [0.0_f64, -0.0] {
            let (a, b) = (black_box(a), black_box(b));
            println!("{} {} {}", a.to_bits(), b.to_bits(), a.max(b).to_bits());
        }
    }
}
