// Compile the original unit tests under a recording parent module. Each
// wrapper calls the linked, unmodified crate and records its return.
use exact_game_math::Vec3;
use exact_game_physics_3d as p;
use p::StepError;

#[path = "spatial_math_cases.rs"]
mod cases;

fn record(op: &str, input: &[f32], output: &[f32]) {
    print!("P3 {op}");
    for x in input.iter().chain(output) {
        print!(
            " {:08x}",
            if x.is_nan() {
                f32::NAN.to_bits()
            } else {
                x.to_bits()
            }
        );
    }
    println!();
}

fn solve_2x2_friction(a: f32, b: f32, c: f32, x: f32, y: f32) -> (f32, f32) {
    let r = p::solve_2x2_friction(a, b, c, x, y);
    record("friction", &[a, b, c, x, y], &[r.0, r.1]);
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
        solve_2x2_friction(1., f32::from_bits(1f32.to_bits() - i), 1., 4., -3.);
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

use exact_game_math::{Quat, Vec2};

fn v3(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}
fn q4(q: Quat) -> [f32; 4] {
    [q.x, q.y, q.z, q.w]
}

fn quat_result(
    op: &str,
    input: &[f32],
    result: Result<Quat, StepError>,
) -> Result<Quat, StepError> {
    match result {
        Ok(q) => record(op, input, &[0., q.x, q.y, q.z, q.w]),
        Err(StepError::Invalid("quaternion")) => record(op, input, &[2., 0., 0., 0., 0.]),
        _ => panic!("unexpected quaternion result"),
    }
    result
}

fn canonical_quat(q: Quat) -> Result<Quat, StepError> {
    quat_result("canonical", &q4(q), p::canonical_quat(q))
}
fn tangent_2d(v: Vec2) -> Vec2 {
    let t = p::tangent_2d(v);
    record("tangent", &[v.x, v.y], &[t.x, t.y]);
    t
}
fn integrate_quat(q: Quat, v: Vec3, dt: f32) -> Result<Quat, StepError> {
    quat_result(
        "integrate",
        &[q.x, q.y, q.z, q.w, v.x, v.y, v.z, dt],
        p::integrate_quat(q, v, dt),
    )
}
fn tangent_basis_3d(n: Vec3) -> (Vec3, Vec3) {
    let (a, b) = p::tangent_basis_3d(n);
    record("basis", &v3(n), &[a.x, a.y, a.z, b.x, b.y, b.z]);
    (a, b)
}
fn mul_vec(m: p::Mat3Sym, v: Vec3) -> Vec3 {
    let r = p::mul_vec(m, v);
    record("multiply", &[&m[..], &v3(v)].concat(), &v3(r));
    r
}
fn world_inv_inertia(q: Quat, local: p::Mat3Sym) -> p::Mat3Sym {
    let r = p::world_inv_inertia(q, local);
    record("inertia", &[&q4(q)[..], &local].concat(), &r);
    r
}

#[test]
fn axis_boundaries() {
    let s = f32::from_bits(1);
    for v in [
        Vec3::ZERO,
        Vec3::Y,
        Vec3::splat(s),
        Vec3::new(1., 2., 1.),
        Vec3::new(-1., 1., 2.),
        Vec3::new(2., 1., 2.),
        Vec3::new(-0., -0., -1.),
        Vec3::new(1., 0., 1.),
    ] {
        tangent_basis_3d(v);
    }
    for a in [0., s, 1e-20, 1e-10, 1., 1e20, f32::INFINITY, f32::NAN] {
        let q = Quat {
            x: a,
            y: -a,
            z: a,
            w: -a,
        };
        let _ = integrate_quat(q, Vec3::ZERO, 0.);
    }
    world_inv_inertia(Quat::IDENTITY, [s, s, s, -s, s, -s]);
    let mut seed = 0x12345678_u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed as i32 as f32) / 268435456.
    };
    for _ in 0..48 {
        let q = Quat {
            x: rnd(),
            y: rnd(),
            z: rnd(),
            w: rnd(),
        }
        .normalize();
        let v = Vec3::new(rnd(), rnd(), rnd());
        let m = std::array::from_fn(|_| rnd());
        tangent_basis_3d(v);
        mul_vec(m, v);
        world_inv_inertia(q, m);
        integrate_quat(q, v, rnd()).unwrap();
    }
}
