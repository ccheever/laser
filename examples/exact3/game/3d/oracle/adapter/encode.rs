use crate::{bridge, Environment, Fill, Material, Sun};
use g3_native as k;

pub(crate) const PAYLOAD: usize = 128;

pub(crate) fn check_sun(v: &Sun) {
    assert!(k::g3_check_sun(&bridge::sun(v)).unwrap(),
        "a `Sun` has no direction, a negative or unbounded illuminance or colour: give a direction and finite, non-negative light");
}
pub(crate) fn check_fill(v: &Fill) {
    assert!(k::g3_check_fill(&bridge::fill(v)).unwrap(),
        "a `Fill` has no direction, a negative or unbounded illuminance or colour: give a direction and finite, non-negative light");
}
pub(crate) fn check_environment(v: &Environment) {
    assert!(k::g3_check_environment(&bridge::environment(v)).unwrap(),
        "an `Environment` has a negative or unbounded colour, disc, ambient or fog: give finite, non-negative ones");
}
pub(crate) fn check(m: &Material, cutoff: f32) {
    assert!(k::g3_check(&bridge::material(*m),cutoff.to_bits()).unwrap(),
        "a material's base, metallic, roughness, clearcoat, cut-out, pattern_strength or translucency is outside 0..=1, pattern_scale is not positive, or its emission is negative or not finite: give each in its range");
}
#[cfg(test)]
pub(crate) fn pack_fx_and_pattern(m: &Material) -> f32 {
    f32::from_bits(k::g3_pack_fx_and_pattern(&bridge::material(*m)).unwrap())
}
pub(crate) fn encode(m: &Material) -> [u8; PAYLOAD] {
    let mut dst = [0; PAYLOAD];
    assert!(k::g3_encode(&bridge::material(*m), &mut dst).unwrap());
    dst
}
pub(crate) fn bytes(slots: &[f32; 32]) -> [u8; PAYLOAD] {
    let mut dst = [0; PAYLOAD];
    assert!(k::g3_bytes(&slots.map(f32::to_bits), &mut dst).unwrap());
    dst
}
