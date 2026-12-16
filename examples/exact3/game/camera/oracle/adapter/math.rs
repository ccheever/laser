use crate::{abi::ffi, driver::*, pack::*, refusal};
#[cfg(test)]
use exact_game_core::{math::Pose, Camera, Curve, Lens};
use exact_game_core::{Insets, Rect, Size};
use exact_game_math::{Quat, Vec3};

pub fn safe_rect(s: Size, i: Insets) -> Rect {
    let mut a = [s.width, s.height, i.top, i.right, i.bottom, i.left].map(f32::to_bits);
    let status = ffi::cam_rect(&mut a).unwrap();
    if status != 0 {
        refusal::raise(100 + status, &[0; 200], &[0; 50])
    }
    Rect {
        x: f(a[0]),
        y: f(a[1]),
        width: f(a[2]),
        height: f(a[3]),
    }
}
pub fn look_rotation(d: Vec3, up: Vec3) -> Quat {
    let mut m = Machine::from_words([0; 200]);
    m.set(6, &[v(d), v(up)].concat());
    quat(&m.words.get()[29..])
}
#[cfg(test)]
fn pose(translation: Vec3, rotation: Quat) -> Pose {
    let mut dst = [0; 10];
    assert_eq!(
        ffi::cam_pose(&mut dst, &v(translation), &q(rotation)).unwrap(),
        0
    );
    Pose {
        translation: vec3(&dst),
        rotation: quat(&dst[3..]),
        scale: vec3(&dst[7..]),
    }
}
#[cfg(test)]
pub(crate) fn blend_camera(
    a: Camera,
    b: Camera,
    c: Curve,
    (el, dur): (u32, u32),
    near: bool,
) -> Camera {
    let mut args = [0; 50];
    args[..4].copy_from_slice(&[c as u32, el, dur, near as u32]);
    args[16..33].copy_from_slice(&shot(crate::Shot::new(a, false, false)));
    args[33..].copy_from_slice(&shot(crate::Shot::new(b, false, false)));
    let (status, out) = command(&[0; 200], 9, &args, &[]);
    if status >= 100 {
        refuse(&out, &args)
    }
    unpack(&out[5..]).camera
}
