#[path = "adapter/lib.rs"]
mod port;
use exact_game_core::math::Vec3;
fn main() {
    macro_rules! time {
        ($new:expr) => {{
            let start = std::time::Instant::now();
            let mut h = 0u64;
            for i in 0..10000 {
                let mut b = $new;
                b.add_oriented_box(
                    Vec3::Y,
                    Vec3::splat(0.5),
                    i as f32 * 0.004,
                    0.2,
                    -0.1,
                    [230; 4],
                );
                let shape = std::hint::black_box(b.finish().unwrap());
                for v in shape.vertices {
                    h = h.wrapping_add(v.position.x.to_bits() as u64);
                }
            }
            println!("{} {h}", start.elapsed().as_nanos());
        }};
    }
    if std::env::args().nth(1).unwrap() == "Rust" {
        time!(exact_game_mesh_gen::MeshBuilder::new())
    } else {
        time!(port::MeshBuilder::new())
    }
}
