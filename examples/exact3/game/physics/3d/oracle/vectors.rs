// Compile the original unit tests under a recording parent module. Each
// wrapper calls the linked, unmodified crate and records its return.
use exact_game_math::Vec3;
use exact_game_physics_3d as p;
use p::{canonical_quat, integrate_quat, mul_vec, tangent_2d, tangent_basis_3d, world_inv_inertia, StepError};

#[path = "spatial_math_cases.rs"]
mod cases;

fn record(op: &str, input: &[f32], output: &[f32]) {
    print!("P3 {op}");
    for x in input.iter().chain(output) {
        print!(" {:08x}", if x.is_nan() { f32::NAN.to_bits() } else { x.to_bits() });
    }
    println!();
}

fn solve_2x2_friction(a: f32, b: f32, c: f32, x: f32, y: f32) -> (f32, f32) {
    let r = p::solve_2x2_friction(a, b, c, x, y);
    record("friction", &[a,b,c,x,y], &[r.0,r.1]);
    r
}

#[test]
fn edge_and_seed() {
    let zero = f32::from_bits(1);
    for a in [-1., -zero, -0., 0., zero, 1., 4., f32::MAX] {
        for c in [-1., -0., 0., zero, 1., 4.] {
            solve_2x2_friction(a, 0., c, -3., 7.);
        }
    }
    for i in 7..=10 {
        solve_2x2_friction(1., f32::from_bits(1f32.to_bits()-i), 1., 4., -3.);
    }
    let mut seed = 1188_u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed as i32 as f32) / 268435456.
    };
    for _ in 0..64 {
        solve_2x2_friction(rnd().abs(), rnd(), rnd().abs(), rnd(), rnd());
    }
}
