fn track_mix(kind: u32, a: &mut [f32], b: &[f32], x: &mut [u8], y: &[u8], t: f32) {
    assert!(crate::gc::gc_looks_mix(kind, a, b, x, y, t).unwrap());
}

#[doc(hidden)]
pub use crate::gc::GcLookTrack as __LookTrack;

#[doc(hidden)]
pub fn __look_until(full: bool, body: u32, tracks: &[__LookTrack]) -> Option<Tick> {
    let end = crate::gc::gc_looks_until(full, body, tracks).unwrap();
    match end.status {
        0 => None,
        1 => Some(Tick(end.tick)),
        _ => unreachable!(),
    }
}
