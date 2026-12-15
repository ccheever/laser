#[path = "physics_baseline.rs"]
mod physics;

fn main() {
    let mut x = 0x8db1f771_u32;
    for ticks in [0, 1, 2, 4, 5, 12, 50, 300, 600, 65536].into_iter().chain((0..16).map(|_| {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        x >> 22
    })) {
        println!("physics {ticks} {}", physics::run(ticks));
    }
}
