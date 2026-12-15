use exact_game_physics_3d::TriMesh3D;
use exact_game_physics_heightfields::Heightfield;
fn main() {
    let start = std::time::Instant::now();
    let mut checksum = 0;
    for i in 0..300 {
        let mut h = [0.; 81];
        h[i % 81] = std::hint::black_box(i as f32);
        let mesh = TriMesh3D::heightfield([8, 8], [-4.; 2], [1.; 2], &h).unwrap();
        checksum += std::hint::black_box(mesh.topology().0[i % 81].y) as u64;
    }
    println!("{} {}", start.elapsed().as_nanos(), checksum);
}
