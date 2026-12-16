// The probe's view of the K library. While `ON` is set, each answer K
// gives the adapter is changed after K returns it, so an adapter entry
// that hands back K's answer differs from Rust. An entry that answers
// without K's answer (the controls `CONTROL` selects) does not, and the
// check fails on it. Outside the probe the adapter calls `laser_forma`.
pub use laser_forma::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub static ON: AtomicBool = AtomicBool::new(false);
fn on() -> bool {
    ON.load(Relaxed)
}
type R<T> = Result<T, LaserError>;

pub fn forma_edit_size(size: u64, err: &mut [u8]) -> R<u32> {
    laser_forma::forma_edit_size(size, err).map(|n| if on() { 0 } else { n })
}
pub fn forma_edit_role_done(roles: &[u8], size: u64, state: &[u8]) -> R<u32> {
    laser_forma::forma_edit_role_done(roles, size, state).map(|r| if on() { r.wrapping_add(1) } else { r })
}
pub fn forma_edit_lookup_done(names: &[u8], roles: &[u8], head: &[u8], size: u64, role: u32, state: &[u8], err: &mut [u8]) -> R<u64> {
    laser_forma::forma_edit_lookup_done(names, roles, head, size, role, state, err).map(|x| match (on(), x >> 32) {
        (true, 0) => x + 1,
        (true, 1) => 0,
        _ => x,
    })
}
pub fn forma_edit_meta_piece(part: &[u8], step: u32, bare: bool, dst: &mut [u8]) -> R<u32> {
    let n = laser_forma::forma_edit_meta_piece(part, step, bare, dst)?;
    if on() && step == 1 && n != u32::MAX {
        dst[0] = b':';
    }
    Ok(n)
}
pub fn forma_edit_valid(p: &[u8], i: u32, words: &mut [u32], tmp: &mut [u8], err: &mut [u8]) -> R<u32> {
    laser_forma::forma_edit_valid(p, i, words, tmp, err).map(|e| if on() { 0 } else { e })
}
pub fn forma_edit_is_dial(kind: u32) -> R<bool> {
    laser_forma::forma_edit_is_dial(kind).map(|b| b != on())
}
pub fn forma_edit_declare(name: &[u8], head: &[u8], size: u64, kind: u32, ranged: u32, err: &mut [u8]) -> R<u32> {
    laser_forma::forma_edit_declare(name, head, size, kind, ranged, err).map(|n| match (on(), n) {
        (true, 0) => 1,
        (true, 1) => 0,
        _ => n,
    })
}
pub fn forma_parse(src: &[u8], lines: &mut [u32], words: &mut [u32], tmp: &mut [u8], dst: &mut [u8]) -> R<u64> {
    laser_forma::forma_parse(src, lines, words, tmp, dst).map(|x| if on() && x >> 32 == 0 { 1 << 32 } else { x })
}
fn chosen(x: u64) -> u64 {
    if on() && x >> 32 == 0 {
        1 << 32
    } else {
        x
    }
}
pub fn forma_edit_resolve(t: &[u8], roles: &[u8], name: &[u8], heads: &[u32], rows: &[u32], err: &mut [u8]) -> R<u64> {
    laser_forma::forma_edit_resolve(t, roles, name, heads, rows, err).map(chosen)
}
pub fn forma_edit_resolve_done(t: &[u8], roles: &[u8], head: &[u8], size: u64, rows: &[u32], flags: &[u8], state: &[u8], err: &mut [u8]) -> R<u64> {
    laser_forma::forma_edit_resolve_done(t, roles, head, size, rows, flags, state, err).map(chosen)
}
fn shorter(status: u32, result: &mut [u64]) -> u32 {
    if on() && status == 0 && result[2] > 0 {
        result[2] -= 1;
    }
    status
}
#[allow(clippy::too_many_arguments)]
pub fn forma_apply_all_with(src: &[u8], p: &[u8], roles: &[u8], start: u32, mode: u32, single: bool, scan: &mut [u32], words: &mut [u32], tmp: &mut [u8], tape: &mut [u8], buf: &mut [u8], dst: &mut [u8], inverse: &mut [u8], err: &mut [u8], result: &mut [u64]) -> R<u32> {
    let s = laser_forma::forma_apply_all_with(src, p, roles, start, mode, single, scan, words, tmp, tape, buf, dst, inverse, err, result)?;
    Ok(shorter(s, result))
}
#[allow(clippy::too_many_arguments)]
pub fn forma_undo(src: &[u8], p: &[u8], roles: &[u8], start: u32, scan: &mut [u32], words: &mut [u32], tmp: &mut [u8], tape: &mut [u8], buf: &mut [u8], dst: &mut [u8], inverse: &mut [u8], err: &mut [u8], result: &mut [u64]) -> R<u32> {
    let s = laser_forma::forma_undo(src, p, roles, start, scan, words, tmp, tape, buf, dst, inverse, err, result)?;
    Ok(shorter(s, result))
}

/// Run `f` with the K answers changed or not; a panic is a difference.
pub fn during<T>(poisoned: bool, f: impl FnOnce() -> T) -> Option<T> {
    ON.store(poisoned, Relaxed);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok();
    ON.store(false, Relaxed);
    r
}
/// A control: the entry numbered `i` answers with K's answers unchanged.
pub struct Suspend(bool);
impl Suspend {
    pub fn new(i: usize) -> Self {
        let was = ON.load(Relaxed);
        if crate::control(i) {
            ON.store(false, Relaxed);
        }
        Suspend(was)
    }
}
impl Drop for Suspend {
    fn drop(&mut self) {
        ON.store(self.0, Relaxed);
    }
}
