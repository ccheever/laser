use exact_motion::{Value, VelocityTracker};
use std::{hint::black_box, time::Instant};

fn drag() -> u64 {
    let mut tracker = VelocityTracker::new();
    for i in 0..=6 {
        let t = black_box(i as f64 / 60.0);
        tracker.push(t, Value::new(100.0 * t, 0.));
    }
    let v = tracker.estimate(black_box(0.1));
    v.x.to_bits() ^ v.y.to_bits()
}

fn main() {
    for _ in 0..10000 {
        black_box(drag());
    }
    let start = Instant::now();
    let mut hash = 0u64;
    for _ in 0..100000 {
        hash = hash.rotate_left(5).wrapping_add(black_box(drag()));
    }
    println!(
        "{} {} {} {}",
        start.elapsed().as_nanos(),
        hash,
        drag(),
        std::mem::size_of::<VelocityTracker>()
    );
}
