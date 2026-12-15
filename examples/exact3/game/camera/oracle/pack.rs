use exact_game_core::{
    math::{Pose, Quat, Vec2, Vec3},
    Camera, Lens, Shot,
};

pub fn v(p: Vec3) -> [u32; 3] {
    [p.x, p.y, p.z].map(f32::to_bits)
}
pub fn q(p: Quat) -> [u32; 4] {
    [p.x, p.y, p.z, p.w].map(f32::to_bits)
}
pub fn lens(l: Lens) -> [u32; 5] {
    let (tag, x, y) = match l {
        Lens::Orthographic { height, .. } => (0, height, 0.),
        Lens::Perspective { fov_y, near, .. } => (1, fov_y, near),
        _ => unreachable!(),
    };
    [
        tag,
        x.to_bits(),
        y.to_bits(),
        l.shift().x.to_bits(),
        l.shift().y.to_bits(),
    ]
}
pub fn shot(s: Shot) -> [u32; 17] {
    let p = s.camera.pose;
    let mut out = [0; 17];
    out[..3].copy_from_slice(&v(p.translation));
    out[3..7].copy_from_slice(&q(p.rotation));
    out[7..10].copy_from_slice(&v(p.scale));
    out[10..15].copy_from_slice(&lens(s.camera.lens));
    out[15] = s.cut as u32;
    out[16] = s.moving as u32;
    out
}
pub fn vec3(a: &[u32]) -> Vec3 {
    Vec3::new(f(a[0]), f(a[1]), f(a[2]))
}
pub fn quat(a: &[u32]) -> Quat {
    Quat {
        x: f(a[0]),
        y: f(a[1]),
        z: f(a[2]),
        w: f(a[3]),
    }
}
pub fn unpack(a: &[u32]) -> Shot {
    let pose = Pose {
        translation: vec3(a),
        rotation: quat(&a[3..]),
        scale: vec3(&a[7..]),
    };
    let mut lens = if a[10] == 0 {
        Lens::orthographic(f(a[11]))
    } else {
        Lens::perspective(f(a[11]), f(a[12]))
    };
    // The types are non-exhaustive. Fill public fields directly so that
    // forwarding a caller's camera does not run the validating builders.
    match &mut lens {
        Lens::Orthographic { shift, .. } | Lens::Perspective { shift, .. } => {
            *shift = Vec2::new(f(a[13]), f(a[14]))
        }
        _ => unreachable!(),
    }
    let mut camera = Camera::new(pose, Lens::orthographic(1.));
    camera.lens = lens;
    Shot::new(camera, a[15] != 0, a[16] != 0)
}
pub fn f(x: u32) -> f32 {
    f32::from_bits(x)
}
