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
    let mut state = k::GMStream::default();
    for pos in (0..s.len()).step_by(WINDOW) {
        let end = (pos + WINDOW).min(s.len());
        let last = end == s.len();
        let bytes = &s.as_bytes()[pos..end + usize::from(!last)];
        let used = state.total as usize;
        let limit = (used + WINDOW).min(dst.len());
        let target = if write {
            &mut dst[used..limit]
        } else {
            &mut [][..]
        };
        state = k::gm_stream(&state, bytes, last, write, target).unwrap();
        accepted(state.cursor.status, dst.len());
    }
    state.total as usize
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

// Lend a prefix plus one byte of lookahead. K chooses the next input
// boundary and owns the output cursor, including across part boundaries.
fn parts(p: &[&str], write: bool, dst: &mut [u8]) -> usize {
    let mut total = 0;
    for piece in p {
        let mut bytes = piece.as_bytes();
        loop {
            let prefix = &bytes[..bytes.len().min(WINDOW + 1)];
            let start = total as usize;
            let limit = (start + WINDOW).min(dst.len());
            let target = if write {
                &mut dst[start..limit]
            } else {
                &mut [][..]
            };
            let result = k::gm_part(total, prefix, write, target).unwrap();
            accepted(result.status, dst.len());
            total = result.size;
            bytes = &bytes[result.at as usize..];
            if bytes.is_empty() {
                break;
            }
        }
    }
    total as usize
}
pub fn length(p: &[&str]) -> usize {
    parts(p, false, &mut [])
}
pub fn joined<const N: usize>(p: &[&str]) -> [u8; N] {
    let mut dst = [0; N];
    parts(p, true, &mut dst);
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
