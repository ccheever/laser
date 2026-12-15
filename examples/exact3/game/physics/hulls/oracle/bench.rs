#[path = "adapter/lib.rs"]
mod port;
use exact_game_math::Vec3 as V;
use exact_game_physics_3d::ConvexHull3D as H;
fn main() {
    let p: Vec<_> = (0..8)
        .map(|i| V::new((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2) as f32))
        .collect();
    let rust = std::env::args().nth(1).unwrap() == "Rust";
    let start = std::time::Instant::now();
    let mut h = 0;
    for _ in 0..2000 {
        let pts = std::hint::black_box(p.clone());
        let b = if rust {
            <H as exact_game_physics_hulls::AddedHulls>::from_points(pts)
        } else {
            <H as port::AddedHulls>::from_points(pts)
        }
        .unwrap();
        h += exact_game_data::encode(&b)
            .iter()
            .map(|&x| x as u64)
            .sum::<u64>();
    }
    println!("{} {h}", start.elapsed().as_nanos());
}
