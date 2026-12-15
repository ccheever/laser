// The adapter gets the same inputs as the three-arm replay. Only the
// two provider-only operations bypass this join.
use exact_game_math::{Quat, Vec3};
use exact_game_physics_3d::{MassProps3D, StepError};
use exact_game_physics_core::wide::Point;
use spatial_math::*;
use tumble::{Axes, Turn};
type V = Vec3;

mod spatial_math;
mod tumble;

struct Body {
    rot: Quat,
    mass: MassProps3D,
    axes: Axes,
    spin: V,
    momentum: Option<Point>,
}

fn check(op: &str, w: &[u32]) -> bool {
    let f = |i: usize| f32::from_bits(w[i]);
    let v = |i| V::new(f(i), f(i + 1), f(i + 2));
    let q = || Quat {
        x: f(0),
        y: f(1),
        z: f(2),
        w: f(3),
    };
    let m = |i: usize| std::array::from_fn(|j| f(i + j));
    let bits = |x: f32| {
        if x.is_nan() {
            f32::NAN.to_bits()
        } else {
            x.to_bits()
        }
    };
    let eq = |i: usize, a: V| [a.x, a.y, a.z].map(bits) == w[i..i + 3];
    let held = |i: usize| {
        (w[i] == 1).then(|| {
            Point(std::array::from_fn(|j| {
                let at = i + 1 + 2 * j;
                f64::from_bits(u64::from(w[at]) | (u64::from(w[at + 1]) << 32))
            }))
        })
    };
    match op {
        "friction" => {
            let (x, y) = solve_2x2_friction(f(0), f(1), f(2), f(3), f(4));
            [bits(x), bits(y)] == w[5..]
        }
        "integrate" => match integrate_quat(q(), v(4), f(7)) {
            Ok(a) => w[8] == 0 && [a.x, a.y, a.z, a.w].map(bits) == w[9..],
            Err(StepError::Invalid("quaternion")) => w[8] == 2f32.to_bits(),
            _ => false,
        },
        "basis" => {
            let (a, b) = tangent_basis_3d(v(0));
            eq(3, a) && eq(6, b)
        }
        "multiply" => eq(9, mul_vec(m(0), v(6))),
        "inertia" => world_inv_inertia(q(), m(4)).map(bits) == w[10..],
        "turn" => {
            let mut b = Body {
                rot: q(),
                mass: MassProps3D {
                    inv_inertia: m(4),
                    ..Default::default()
                },
                axes: Axes::of(m(4)),
                spin: v(10),
                momentum: held(17),
            };
            let t = Turn::new(&b, f(16));
            if b.axes as u32 != w[24]
                || bits(tumble::speed_bound(&b)) != w[25]
                || !eq(26, tumble::normal_spin(&b, v(13)))
                || !eq(29, t.rate)
                || (f(16) == 0. && !eq(29, Turn::straight(b.spin).rate))
            {
                return false;
            }
            let Ok(next) = integrate_quat(b.rot, t.rate, f(16)) else {
                return false;
            };
            b.rot = next;
            t.finish(&mut b);
            let repr = |p: Point| p.0.map(f64::to_bits);
            eq(32, b.spin) && b.momentum.map(repr) == held(35).map(repr)
        }
        _ => panic!("unknown operation {op}"),
    }
}

fn main() {
    let mut n = 0;
    for row in include_str!("vectors.txt").lines() {
        let mut input = row.split_whitespace();
        let op = input.next().unwrap();
        if matches!(op, "canonical" | "tangent") {
            continue;
        }
        let w: Vec<_> = input.map(|s| u32::from_str_radix(s, 16).unwrap()).collect();
        if !check(op, &w) {
            println!("mismatch {op} at {}", n + 1);
            std::process::exit(7);
        }
        n += 1;
    }
    println!("{n}");
}
