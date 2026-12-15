use crate::{bridge, Shadows};
use exact_game_core::{math::Vec3, Camera};
use g3_native as k;
include!("quality_static.rs");
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadowQualityFault {
    SkipVogelRotation,
    SkipReceiverPlaneBias,
    SkipCascadeBlend,
}

pub fn cascade_room(s: &Shadows) -> f32 {
    f32::from_bits(k::g3_cascade_room(&bridge::shadows(*s)).unwrap())
}
#[cfg(all(debug_assertions, not(exact_baked_shaders)))]
pub(crate) fn apply_high_shadow_fault(text: String, fault: Option<ShadowQualityFault>) -> String {
    let tag = fault.map_or(3, |x| x as u32);
    let write = |buf: &mut [u8]| k::g3_sun_fault(text.as_bytes(), tag, buf).unwrap();
    let n = write(&mut []);
    assert_ne!(
        n,
        u64::MAX,
        "{:?} anchor missing",
        fault.unwrap_or(ShadowQualityFault::SkipVogelRotation)
    );
    let mut dst = vec![0; n as usize];
    assert_eq!(write(&mut dst), n);
    String::from_utf8(dst).unwrap()
}
pub fn check_cascade_room_invariant(
    c: &Camera,
    aspect: f32,
    toward: Vec3,
    s: &Shadows,
    room: Option<f32>,
) -> Result<f32, f32> {
    let cam = crate::cascade::camera(c, aspect, toward);
    let v = k::g3_cascade_slack(
        &cam,
        &bridge::shadows(*s),
        room.unwrap_or_else(|| cascade_room(s)).to_bits(),
    )
    .unwrap();
    let slack = f32::from_bits(v as u32);
    match v >> 32 {
        1 => Ok(slack),
        2 => Err(slack),
        _ => panic!("valid camera for cascade fit"),
    }
}
