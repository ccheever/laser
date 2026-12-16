fn main() {
    for a in [0.0f32, -0.0] {
        for b in [0.0f32, -0.0] {
            let a = std::hint::black_box(a);
            let b = std::hint::black_box(b);
            println!("{} {} {} {}", a.to_bits(), b.to_bits(), a.min(b).to_bits(), a.max(b).to_bits());
        }
    }
}
