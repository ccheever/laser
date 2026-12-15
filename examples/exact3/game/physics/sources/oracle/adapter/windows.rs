use super::{k, rigid};
use exact_game_core::math::{Pose, Quat, Vec3};
use rigid::{SourceMotion as Motion, Window};

fn vec3(a: &[u32]) -> Vec3 {
    Vec3::new(
        f32::from_bits(a[0]),
        f32::from_bits(a[1]),
        f32::from_bits(a[2]),
    )
}
fn read(a: &[u32]) -> Window {
    Window {
        min: vec3(a),
        max: vec3(&a[3..]),
    }
}
fn decode(a: &[u32]) -> Pose {
    let [x, y, z, w] = std::array::from_fn(|i| f32::from_bits(a[i + 3]));
    Pose {
        translation: vec3(a),
        rotation: Quat { x, y, z, w },
        scale: vec3(&a[7..]),
    }
}
pub(crate) fn section(m: Motion, planar: bool) -> Motion {
    let mut dst = [0; 22];
    k::ps_project(&motion(m, planar), &mut dst).unwrap();
    let previous = decode(&dst[2..]);
    let current = decode(&dst[12..]);
    match dst[0] {
        0 => Motion::Fixed,
        1 => Motion::Advance { previous, current },
        tag => Motion::Jump {
            previous: (tag == 2).then_some(previous),
            current,
        },
    }
}
pub fn windows(b: Window, m: Motion, planar: bool, mut visit: impl FnMut(Window)) {
    let mut a = [0; 12];
    let n = k::ps_bounds(0, &input(b, m, planar), &mut a).unwrap();
    for row in a[..n as usize].chunks_exact(6) {
        visit(read(row));
    }
}
pub fn at_end(b: Window, m: Motion, planar: bool) -> Window {
    let mut a = [0; 12];
    k::ps_bounds(1, &input(b, m, planar), &mut a).unwrap();
    read(&a)
}
pub fn union(a: Window, b: Window) -> Window {
    let mut data = [0; 12];
    data[..6].copy_from_slice(&bounds(a));
    data[6..].copy_from_slice(&bounds(b));
    let mut dst = [0; 12];
    k::ps_bounds(2, &data, &mut dst).unwrap();
    read(&dst)
}
