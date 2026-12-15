use crate::{events::rows, ffi::*};
use exact_motion::{gesture::*, Property};
pub const MAX_F64_IN: usize = 64;
pub const MAX_SAFE_JS_INT: f64 = 9007199254740991.;
pub const TAG_LIFECYCLE: f64 = 1.;
pub const TAG_PRESENT: f64 = 2.;
pub const TAG_HAPTIC: f64 = 3.;
pub const TAG_COMMIT: f64 = 4.;
pub const STATUS_ACCEPTED: u32 = 1;
pub const STATUS_HAS_EVENTS: u32 = 2;
pub const STATUS_RELEASED: u32 = 4;
pub fn node_from_f64(x: f64) -> Option<u64> {
    let id = wm_node_from_f64(x).unwrap();
    (id != u64::MAX).then_some(id)
}
pub fn decode_hit_chain(a: &[f64]) -> Option<Vec<u64>> {
    let mut dst = [0; MAX_F64_IN];
    let bits = a.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    wm_decode_hit_chain(&bits, &mut dst)
        .unwrap()
        .then(|| dst[..a.len()].to_vec())
}
pub fn property_from_u32(x: u32) -> Option<Property> {
    [crate::TARGETS.as_slice(), &[Property::Height]]
        .concat()
        .get(wm_property(x).unwrap() as usize)
        .copied()
}
pub fn property_to_f64(p: Property) -> f64 {
    wm_property_code(p as _).unwrap()
}
pub fn commit_direction_from_u32(x: u32) -> Option<CommitDirection> {
    use CommitDirection::*;
    [Positive, Negative, Either]
        .get(wm_direction(x).unwrap() as usize)
        .copied()
}
pub fn pointer_phase_from_u32(x: u32) -> Option<PointerPhase> {
    use PointerPhase::*;
    [Down, Move, Up, Cancel, LostCapture]
        .get(wm_phase(x).unwrap() as usize)
        .copied()
}
pub fn event_kind_to_f64(k: GestureEventKind) -> f64 {
    wm_event_kind(k as _).unwrap()
}
pub fn haptic_kind_to_f64(k: HapticKind) -> f64 {
    wm_haptic_kind(k as _).unwrap()
}
pub fn touch_action_to_u32(t: TouchAction) -> u32 {
    wm_touch_action(t.bits() as _).unwrap()
}
pub fn encode_program_events(ev: &[GestureProgramEvent], out: &mut Vec<f64>) {
    let mut dst = vec![0; ev.len() * 10];
    let n = wm_encode(&rows(ev), &mut dst).unwrap();
    out.clear();
    out.extend(dst[..n as usize].iter().copied().map(f64::from_bits));
}
pub fn status_bitmask(ev: &[GestureProgramEvent]) -> u32 {
    wm_status(&rows(ev)).unwrap()
}
