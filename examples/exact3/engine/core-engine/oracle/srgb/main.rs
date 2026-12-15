// The channel transfer function from border.rs with both math backends.
fn main() {
    for channel in 0..256 {
        let v = channel as f32 / 255.0;
        let (reference, platform) = if v <= 0.04045 {
            (v / 12.92, v / 12.92)
        } else {
            let base = (v + 0.055) / 1.055;
            (libm::powf(base, 2.4), base.powf(2.4))
        };
        println!("{}\t{:08x}\t{:08x}", channel, reference.to_bits(), platform.to_bits());
    }
}
