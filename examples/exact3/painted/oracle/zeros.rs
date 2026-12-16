fn main() {
    for a in [0u32, 1 << 31] {
        for b in [0u32, 1 << 31] {
            let x = std::hint::black_box(f32::from_bits(a));
            let y = std::hint::black_box(f32::from_bits(b));
            println!("{a} {b} {} {} {}", x.min(y).to_bits(), x.max(y).to_bits(), cfg!(target_arch="aarch64"));
        }
    }
}
