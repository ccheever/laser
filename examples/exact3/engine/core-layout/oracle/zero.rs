fn main() {
    for x in [0.0f32, -0.0] {
        for y in [0.0f32, -0.0] {
            let (x, y) = std::hint::black_box((x, y));
            println!("{} {} {} {}", x.to_bits(), y.to_bits(),
                     x.min(y).to_bits(), x.max(y).to_bits());
        }
    }
}
