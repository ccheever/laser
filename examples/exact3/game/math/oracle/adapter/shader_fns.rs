use crate::ffi as k;
pub fn f32(x: u32) -> f32 {
    k::gm_f32(x).unwrap()
}
pub fn u32(x: f32) -> u32 {
    k::gm_u32(x).unwrap()
}
pub fn select(f: f32, t: f32, c: bool) -> f32 {
    k::gm_select(f, t, c).unwrap()
}
pub fn min(a: f32, b: f32) -> f32 {
    k::gm_min(a, b).unwrap()
}
pub fn max(a: f32, b: f32) -> f32 {
    k::gm_max(a, b).unwrap()
}
pub fn typed_length(s: &str) -> usize {
    let r = k::gm_typed_length(s.as_bytes()).unwrap();
    assert_eq!(r.status, 0);
    r.size as usize
}
pub fn typed<const N: usize>(s: &str) -> [u8; N] {
    let mut dst = [0; N];
    assert_eq!(k::gm_typed(s.as_bytes(), &mut dst).unwrap().status, 0);
    dst
}
fn parts(p: &[&str]) -> (Vec<u8>, Vec<u32>) {
    let mut pool = Vec::new();
    let mut spans = Vec::new();
    for part in p {
        spans.push(pool.len().try_into().unwrap());
        pool.extend_from_slice(part.as_bytes());
        spans.push(pool.len().try_into().unwrap());
    }
    (pool, spans)
}
pub fn length(p: &[&str]) -> usize {
    let (pool, spans) = parts(p);
    k::gm_length(&pool, &spans).unwrap().size as usize
}
pub fn joined<const N: usize>(p: &[&str]) -> [u8; N] {
    let (pool, spans) = parts(p);
    let mut dst = [0; N];
    assert_eq!(k::gm_joined(&pool, &spans, &mut dst).unwrap().status, 0);
    dst
}
pub const RAMP: &str = include_str!(concat!(env!("O"), "/ramp.wgsl"));
pub const SAMPLING: &str = include_str!(concat!(env!("O"), "/sampling.wgsl"));
pub const TRACK: &str = include_str!(concat!(env!("O"), "/track.wgsl"));

#[macro_export]
macro_rules! shader_text {
    (math::mix::TEXT,sampling::TEXT) => {
        $crate::shader_fns::TRACK
    };
}
