// Record the optimizer's standalone lowering separately from the actual
// crate. The consumer's Cargo test profile decides the reference result.
fn main() {
    for a in [0.0f32, -0.0] {
        for b in [0.0f32, -0.0] {
            let (a,b) = std::hint::black_box((a,b));
            println!("{} {}", a.min(b).to_bits(), a.max(b).to_bits());
        }
    }
}
