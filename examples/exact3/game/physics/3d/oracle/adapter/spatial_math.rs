use super::*;
use p3_bridge as k;

pub type Mat3Sym = [f32; 6];

pub(super) fn vec_in(v: Vec3) -> k::GMV3 {
    let Vec3 { x, y, z } = v;
    k::GMV3 { x, y, z }
}
pub(super) fn vec_out(v: k::GMV3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}
pub(super) fn quat_in(q: Quat) -> k::GMQuat {
    let Quat { x, y, z, w } = q;
    k::GMQuat { x, y, z, w }
}
pub(super) fn matrix([xx, yy, zz, xy, xz, yz]: Mat3Sym) -> k::P3Sym {
    k::P3Sym {
        xx,
        yy,
        zz,
        xy,
        xz,
        yz,
    }
}
pub fn integrate_quat(q: Quat, omega: Vec3, dt: f32) -> Result<Quat, StepError> {
    let r = k::p3_integrate_quat(quat_in(q), vec_in(omega), dt).unwrap();
    match r.status {
        0 => Ok(Quat {
            x: r.q.x,
            y: r.q.y,
            z: r.q.z,
            w: r.q.w,
        }),
        2 => Err(StepError::Invalid("quaternion")),
        status => panic!("unexpected K status {status}"),
    }
}
pub fn tangent_basis_3d(n: Vec3) -> (Vec3, Vec3) {
    let b = k::p3_tangent_basis_3d(vec_in(n)).unwrap();
    (vec_out(b.first), vec_out(b.second))
}
pub fn mul_vec(m: Mat3Sym, v: Vec3) -> Vec3 {
    vec_out(k::p3_mul_vec(&matrix(m), vec_in(v)).unwrap())
}
pub fn world_inv_inertia(q: Quat, local: Mat3Sym) -> Mat3Sym {
    let m = k::p3_world_inv_inertia(quat_in(q), &matrix(local)).unwrap();
    [m.xx, m.yy, m.zz, m.xy, m.xz, m.yz]
}
pub fn solve_2x2_friction(a: f32, b: f32, c: f32, x: f32, y: f32) -> (f32, f32) {
    let v = k::p3_solve_2x2_friction(a, b, c, x, y).unwrap();
    (v.x, v.y)
}

#[cfg(test)]
#[path = "../tests/unit/spatial_math.rs"]
mod spatial_math_tests;
