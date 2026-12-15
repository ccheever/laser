use exact_game_core::math::{Pose, Quat, Vec3};
use exact_game_physics_sources::rigid::{SourceMotion as Motion, Window};

fn vector(v: Vec3) -> [u32; 3] {
    [v.x, v.y, v.z].map(f32::to_bits)
}
fn bounds(b: Window) -> [u32; 6] {
    let mut a = [0; 6];
    a[..3].copy_from_slice(&vector(b.min));
    a[3..].copy_from_slice(&vector(b.max));
    a
}
fn pose(p: Pose) -> [u32; 10] {
    let q = p.rotation;
    let mut a = [0; 10];
    a[..3].copy_from_slice(&vector(p.translation));
    a[3..7].copy_from_slice(&[q.x, q.y, q.z, q.w].map(f32::to_bits));
    a[7..].copy_from_slice(&vector(p.scale));
    a
}
fn motion(m: Motion, planar: bool) -> [u32; 22] {
    let (tag, a, b) = match m {
        Motion::Fixed => (0, Pose::IDENTITY, Pose::IDENTITY),
        Motion::Advance { previous, current } => (1, previous, current),
        Motion::Jump { previous, current } => (
            if previous.is_some() { 2 } else { 3 },
            previous.unwrap_or(Pose::IDENTITY),
            current,
        ),
    };
    let mut words = [0; 22];
    words[..2].copy_from_slice(&[tag, planar as u32]);
    words[2..12].copy_from_slice(&pose(a));
    words[12..].copy_from_slice(&pose(b));
    words
}
fn input(b: Window, m: Motion, planar: bool) -> [u32; 28] {
    let mut a = [0; 28];
    a[..22].copy_from_slice(&motion(m, planar));
    a[22..].copy_from_slice(&bounds(b));
    a
}
