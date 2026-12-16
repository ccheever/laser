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
// Keep all ABI lengths representable, including the one-byte lookahead.
const WINDOW: usize = 4096;

fn accepted(status: u32, capacity: usize) {
    match status {
        0 => (),
        2 => panic!("a literal in a shader definition has no `_`: WGSL reads none"),
        3 => panic!("a literal in a shader definition carries its type (`1u32`, `1i32`, `1.0f32`): WGSL evaluates an untyped one at another precision"),
        4 => panic!("index out of bounds: the len is {capacity} but the index is {capacity}"),
        6 => panic!("attempt to subtract with overflow"),
        _ => panic!("unexpected text status {status}"),
    }
}

fn windows(s: &str, write: bool, dst: &mut [u8]) -> usize {
    let mut state = k::GMWindow::default();
    let mut used = 0;
    for pos in (0..s.len()).step_by(WINDOW) {
        let end = (pos + WINDOW).min(s.len());
        let last = end == s.len();
        let bytes = &s.as_bytes()[pos..end + usize::from(!last)];
        let limit = (used + WINDOW).min(dst.len());
        let target = if write {
            &mut dst[used..limit]
        } else {
            &mut [][..]
        };
        state = k::gm_window(&state, bytes, last, write, target).unwrap();
        accepted(state.status, dst.len());
        used += state.used as usize;
    }
    used
}

pub fn typed_length(s: &str) -> usize {
    if s.len() > WINDOW {
        return windows(s, false, &mut []);
    }
    let r = k::gm_typed_length(s.as_bytes()).unwrap();
    accepted(r.status, 0);
    r.size as usize
}
pub fn typed<const N: usize>(s: &str) -> [u8; N] {
    let mut dst = [0; N];
    if s.len() > WINDOW {
        windows(s, true, &mut dst);
    } else {
        let r = k::gm_typed(s.as_bytes(), &mut dst[..N.min(WINDOW)]).unwrap();
        accepted(r.status, N);
    }
    dst
}

// gm_length and gm_joined validate each span as UTF-8. Never split a code
// point, and never require a single pool or span table for the whole list.
fn parts(p: &[&str], mut visit: impl FnMut(&[u8], &[u32])) {
    for &piece in p {
        let mut part = piece;
        loop {
            let mut n = part.len().min(WINDOW);
            while !part.is_char_boundary(n) {
                n -= 1;
            }
            let (chunk, rest) = part.split_at(n);
            visit(chunk.as_bytes(), &[0, n as u32]);
            if rest.is_empty() {
                break;
            }
            part = rest;
        }
    }
}
pub fn length(p: &[&str]) -> usize {
    let mut total = 0;
    parts(p, |bytes, spans| {
        let r = k::gm_length(bytes, spans).unwrap();
        accepted(r.status, 0);
        total += r.size as usize;
    });
    total
}
pub fn joined<const N: usize>(p: &[&str]) -> [u8; N] {
    let mut dst = [0; N];
    let mut used = 0;
    parts(p, |bytes, spans| {
        let limit = (used + WINDOW).min(N);
        let r = k::gm_joined(bytes, spans, &mut dst[used..limit]).unwrap();
        accepted(r.status, N);
        used += r.size as usize;
    });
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
