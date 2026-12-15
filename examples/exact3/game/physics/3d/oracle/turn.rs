// The private tumble module is copied byte-for-byte from the pin. Its Body
// loan reads only these fields. The linked 3D crate advances orientation.
use exact_game_math::{Quat, Vec3 as V};
use exact_game_physics_3d::{integrate_quat, MassProps3D, Mat3Sym};
use exact_game_physics_core::wide::Point;

#[path = "stock_tumble.rs"]
mod tumble;
use tumble::{Axes, Turn};

#[derive(Clone, Copy)]
struct Body {
    rot: Quat,
    mass: MassProps3D,
    axes: Axes,
    spin: V,
    momentum: Option<Point>,
}

fn emit(v: V) {
    for x in [v.x, v.y, v.z] {
        print!(" {:08x}", x.to_bits());
    }
}

fn held(p: Option<Point>) {
    print!(" {:08x}", u32::from(p.is_some()));
    for x in p.unwrap_or_default().0 {
        let bits = x.to_bits();
        print!(" {:08x} {:08x}", bits as u32, bits >> 32);
    }
}

fn sample(mut b: Body, n: V, h: f32) -> Body {
    let turn = Turn::new(&b, h);
    let bound = tumble::speed_bound(&b);
    let projection = tumble::normal_spin(&b, n);
    print!("P3 turn");
    let q = b.rot;
    for x in [q.x, q.y, q.z, q.w].into_iter().chain(b.mass.inv_inertia) {
        print!(" {:08x}", x.to_bits());
    }
    emit(b.spin);
    emit(n);
    print!(" {:08x}", h.to_bits());
    held(b.momentum);
    print!(" {:08x} {:08x}", b.axes as u32, bound.to_bits());
    emit(projection);
    emit(turn.rate);
    b.rot = integrate_quat(b.rot, turn.rate, h).unwrap();
    turn.finish(&mut b);
    emit(b.spin);
    held(b.momentum);
    println!();
    b
}

fn start(i: Mat3Sym, rot: Quat, spin: V) -> Body {
    Body {
        rot,
        spin,
        axes: Axes::of(i),
        momentum: None,
        mass: MassProps3D {
            inv_inertia: i,
            ..Default::default()
        },
    }
}

fn main() {
    let rate = V::new(2., 3., 7.);
    let q = Quat::from_axis_angle(V::new(1., -2., 3.).normalize_or_zero(), 0.8);
    let eps = f32::EPSILON;
    let h = 1. / 240.;
    for i in [
        [1., 2., 0., 0., 0., 0.],
        [1., 0., 0., 0., 0., 0.],
        [0.; 6],
        [1., 1., 1., 0., 0., 0.],
        [1., 1., 1. + 2. * eps, 0., 0., 0.],
        [1., 1., 1. + 3. * eps, 0., 0., 0.],
        [1., 1., 2., 1., 0., 0.],
        [1., 1., 1., 1., 1., 1.],
        [1., 1. + eps, 2., 1., 0., 0.],
        [eps, 1., 1., 0., 0., 0.],
        [f32::from_bits(eps.to_bits() + 1), 1., 1., 0., 0., 0.],
        [1e-9, 2., 3., 0., 0., 0.],
        [3., 1e-9, 2., 0., 0., 0.],
        [2., 3., 1e-9, 0., 0., 0.],
        [2., 3., 5., -0.25, 0.5, 0.75],
        [2., 3., 5., 0., 0., 0.],
    ] {
        let b = start(i, Quat::IDENTITY, V::X);
        for z in [
            0.,
            4e-7,
            8. * eps,
            f32::from_bits((8. * eps).to_bits() + 1),
            1.,
        ] {
            sample(b, V::new(1., 0., z), h);
        }
        for n in [V::ZERO, V::Y, V::ONE] {
            sample(start(i, q, rate), n, h);
        }
        sample(start(i, Quat::IDENTITY, V::ZERO), V::X, 0.);
    }
    let i = [2., 3., 5., -0.25, 0.5, 0.75];
    for speed in [0., 0.25, 7., 21., 1e4] {
        let b = start(i, q, rate * speed);
        sample(b, V::X, 0.);
        let mut rotated = sample(b, V::Y, h);
        sample(rotated, V::Z, h);
        rotated.spin.x += 1.;
        sample(rotated, V::ONE, h);
    }
    let mut seed = 1188u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as f32 / (u32::MAX as f32)
    };
    for _ in 0..36 {
        let i = [
            rnd() + 1.,
            rnd() + 1.,
            rnd() + 1.,
            rnd() * 0.1,
            -rnd() * 0.1,
            rnd() * 0.1,
        ];
        let n = V::new(rnd(), rnd(), rnd()).normalize_or_zero();
        let q = Quat::from_axis_angle(n, rnd() * 3.);
        let b = start(i, q, V::new(rnd(), -rnd(), rnd()) * 100.);
        let after = sample(b, n, rnd() * 0.03);
        sample(after, V::Z, h);
    }

    // Project oblique directions within a two-axis plane, and normals
    // consisting entirely of a very small locked component.
    let plate = start([1., 2., 0., 0., 0., 0.], Quat::IDENTITY, V::X);
    for n in [
        V::new(1., 1., 0.),
        V::new(0., 0., 4e-7),
        V::new(1., 0., 8. * eps),
    ] {
        sample(plate, n, h);
    }
    let line = start([1., 0., 0., 0., 0., 0.], Quat::IDENTITY, V::X);
    sample(line, V::Y, h);
    // Private classifier boundary before public body admission.
    sample(
        start([-1., 2., 3., 0., 0., 0.], Quat::IDENTITY, V::X),
        V::X,
        h,
    );

    // Keep the rank-two axis even when the last cofactor vanishes.
    let yz = start([0., 2., 3., 0., 0., 0.], Quat::IDENTITY, V::Y);
    sample(yz, V::new(0., 1., 1.), h);
    // A sphere takes the short binary32 projection before any frame change.
    let ball = start([1., 1., 1., 0., 0., 0.], q, rate);
    sample(ball, V::new(0.13, -0.7, 1.3), h);
    // Straddle the cutoff at the fifth midpoint. The larger step would
    // resolve in a sixth pass, beyond the fixed budget.
    let box_spin = start([2., 3., 5., 0., 0., 0.], Quat::IDENTITY, rate);
    sample(box_spin, V::Z, 0.68);
    sample(box_spin, V::Z, 0.70);

    // The middle addend disappears in the binary32 dot product. A generic
    // tensor projection with binary64 intermediates would retain it.
    let spin = V::new(1_073_741_824., 1., -1_073_741_824.);
    let cancel = start([1., 1., 1., 0., 0., 0.], Quat::IDENTITY, spin);
    sample(cancel, V::ONE.normalize_or_zero(), 0.);
}
