include!(concat!(env!("S"), "/abi/asset.rs"));
use exact_game_core::math::{Pose, Vec3};
use std::{mem::size_of, slice};

// The native shim exposes only nonescaping loans. Every i16 bit pattern
// is valid. The host must use little endian PCM.
#[cfg(not(target_endian = "little"))]
compile_error!("provide a byte-swapping PCM adapter");
pub fn pcm_bytes(src: &[i16]) -> &[u8] {
    unsafe { slice::from_raw_parts(src.as_ptr().cast(), std::mem::size_of_val(src)) }
}
pub fn pcm_output(dst: &mut [i16]) -> &mut [u8] {
    unsafe { slice::from_raw_parts_mut(dst.as_mut_ptr().cast(), std::mem::size_of_val(dst)) }
}
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(transparent)]
pub struct Matrix(pub [[f32; 4]; 3]);

// Pose and its vector/quaternion fields are repr(C) in game/math/vector.rs.
// These size assertions exclude inter-field padding. Matrix exclusively
// wraps twelve f32 values. The mutable loans cannot alias either input.
const _: () = assert!(size_of::<Pose>() == 40 && size_of::<Matrix>() == 48);
fn pose_words(src: &[Pose]) -> &[f32] {
    unsafe { slice::from_raw_parts(src.as_ptr().cast(), src.len() * 10) }
}
fn matrices(dst: &mut [Matrix]) -> &mut [f32] {
    unsafe { slice::from_raw_parts_mut(dst.as_mut_ptr().cast(), dst.len() * 12) }
}
impl Matrix {
    pub const IDENTITY: Self = Self([[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]]);
    pub fn of(p: Pose) -> Self {
        let mut m = Self::IDENTITY;
        ga_matrix(pose_words(&[p]), m.0.as_flattened_mut()).unwrap();
        m
    }
    pub fn point(self, v: Vec3) -> Vec3 {
        let mut xyz = [0.; 3];
        ga_point(self.0.as_flattened(), &[v.x, v.y, v.z], &mut xyz).unwrap();
        Vec3::new(xyz[0], xyz[1], xyz[2])
    }
    pub fn times(self, b: Self) -> Self {
        let mut m = Self::IDENTITY;
        ga_times(
            self.0.as_flattened(),
            b.0.as_flattened(),
            m.0.as_flattened_mut(),
        )
        .unwrap();
        m
    }
}
pub fn compose(
    nodes: &[u8],
    joints: &[u8],
    poses: &[Pose],
    worlds: &mut [Matrix],
    palette: &mut [Matrix],
) -> u32 {
    ga_compose(
        nodes,
        joints,
        pose_words(poses),
        matrices(worlds),
        matrices(palette),
    )
    .unwrap()
}
