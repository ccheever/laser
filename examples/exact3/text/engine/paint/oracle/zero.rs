fn main() {
    for left in [0., -0.0f64] {
        for right in [0., -0.0f64] {
            let a = std::hint::black_box(left);
            let b = std::hint::black_box(right);
            println!("{} {} {} {} {} {}", a.to_bits(), b.to_bits(), a.min(b).to_bits(),
                     a.max(b).to_bits(), (a as f32).min(b as f32).to_bits(), (a as f32).max(b as f32).to_bits());
        }
    }
}
