// Pass the operands across an optimization boundary as the style crate does.
fn main() {
    for x in [0.0f32, -0.0] {
        for y in [0.0f32, -0.0] {
            let (a, b) = std::hint::black_box((x, y));
            println!("{} {}", a.min(b).to_bits(), a.max(b).to_bits());
        }
    }
}
