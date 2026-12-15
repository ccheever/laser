use exact_game_physics_3d::solve_2x2_friction;
use std::hint::black_box;

const CASES: [[f32; 5]; 4] = [
    [2., 1., 3., 5., 5.],
    [2., 2., 2., -4., 6.],
    [1., 2., 4., -4., 6.],
    [0., 0., 0., 1., 1.],
];

#[inline(never)]
fn sample<const LASER: bool>(rounds: u32) -> u64 {
    let mut sum = 0_u64;
    for _ in 0..rounds {
        for [a, b, c, x, y] in black_box(CASES) {
            let (i, j) = if LASER {
                let v = p3_bridge::p3_solve_2x2_friction(a, b, c, x, y).unwrap();
                (v.x, v.y)
            } else {
                solve_2x2_friction(a, b, c, x, y)
            };
            sum = sum.rotate_left(3) ^ u64::from(i.to_bits()) ^ (u64::from(j.to_bits()) << 32);
        }
    }
    sum
}

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let f = if k { sample::<true> } else { sample::<false> };
    black_box(f(1000));
    let start = std::time::Instant::now();
    let checksum = f(250_003);
    println!("{} {}", start.elapsed().as_nanos(), checksum);
}
