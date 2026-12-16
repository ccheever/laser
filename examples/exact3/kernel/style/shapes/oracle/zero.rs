use laser_style::ks_corner_apple_radius_limit as limit;
fn main() {
    let arm = cfg!(target_arch = "aarch64");
    for x in [0f32, -0.] {
        for y in [0f32, -0.] {
            let (w, h) = std::hint::black_box((x, y));
            let (lo, hi) = (w.min(h).to_bits(), w.max(h).to_bits());
            // Scaling preserves signed zero. max(x,y) = -min(-x,-y).
            assert_eq!(limit(w.to_bits(), h.to_bits(), arm).unwrap(), lo);
            assert_eq!(limit((-w).to_bits(), (-h).to_bits(), arm).unwrap() ^ (1 << 31), hi);
            println!("{} {} {lo} {hi}", w.to_bits(), h.to_bits());
        }
    }
}
