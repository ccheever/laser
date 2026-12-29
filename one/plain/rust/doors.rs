// What C sees: the only `unsafe` in the measured Rust.
use crate::fault::Fault;
use crate::split::Range;
use std::slice::{from_raw_parts, from_raw_parts_mut};

unsafe fn s<'a, T>(p: *const T, n: u32) -> &'a [T] {
    if n == 0 { &[] } else { unsafe { from_raw_parts(p, n as usize) } }
}
unsafe fn m<'a, T>(p: *mut T, n: u32) -> &'a mut [T] {
    if n == 0 { &mut [] } else { unsafe { from_raw_parts_mut(p, n as usize) } }
}
fn answer<T>(r: Result<usize, Fault>, to: &mut T) -> u32 where T: TryFrom<usize> {
    match r {
        Ok(n) => {
            *to = T::try_from(n).ok().expect("too long");
            0
        }
        Err(why) => why as u32,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sum(xs: *const u32, n: u32) -> u32 {
    crate::sum::sum(unsafe { s(xs, n) })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search(xs: *const u64, n: u32, keys: *const u64, k: u32) -> u64 {
    unsafe { crate::search::search(s(xs, n), s(keys, k)) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hash(bytes: *const u8, n: u32) -> u64 {
    crate::hash::hash(unsafe { s(bytes, n) })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sort(xs: *mut u32, n: u32) {
    crate::sort::sort(unsafe { m(xs, n) })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn varint(bytes: *const u8, n: u32, out: *mut u32, room: u32, count: &mut u32) -> u32 {
    answer(unsafe { crate::varint::varint(s(bytes, n), m(out, room)) }, count)
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn table(keys: *const u64, n: u32, values: *const u64, v: u32, asked: *const u64, a: u32, missing: &mut u32) -> u64 {
    unsafe { crate::table::table(s(keys, n), s(values, v), s(asked, a), missing) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utf8(text: *const u8, n: u32) -> bool {
    crate::utf8::utf8(unsafe { s(text, n) })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn base64(bytes: *const u8, n: u32, out: *mut u8, room: u32, count: &mut u32) -> u32 {
    answer(unsafe { crate::base64::base64(s(bytes, n), m(out, room)) }, count)
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sieve(bits: *mut u64, n: u32, limit: u32) -> u32 {
    crate::sieve::sieve(unsafe { m(bits, n) }, limit)
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tree(parents: *const u32, n: u32, total: &mut u64) -> u32 {
    match crate::tree::tree(unsafe { s(parents, n) }) {
        Ok(t) => {
            *total = t;
            0
        }
        Err(why) => why as u32,
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lz(bytes: *const u8, n: u32, out: *mut u8, room: u32, count: &mut u32) -> u32 {
    answer(unsafe { crate::lz::lz(s(bytes, n), m(out, room)) }, count)
}

// C holds the list by 24 bytes, zeros at first, as with Laser S.
#[repr(C)]
pub struct Fields {
    p: *mut Range,
    len: usize,
    room: usize,
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn end_list_Range(f: &mut Fields) {
    if f.room > 0 {
        drop(unsafe { Vec::from_raw_parts(f.p, f.len, f.room) });
    }
    *f = Fields { p: std::ptr::null_mut(), len: 0, room: 0 };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn split(text: *const u8, n: u32, to: &mut Fields) {
    let mut all = std::mem::ManuallyDrop::new(crate::split::split(unsafe { s(text, n) }));
    unsafe { end_list_Range(to) };
    *to = Fields { p: all.as_mut_ptr(), len: all.len(), room: all.capacity() };
}
#[unsafe(no_mangle)]
pub extern "C" fn split_count(f: &Fields) -> u32 {
    f.len as u32
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn split_copy(f: &Fields, to: *mut Range, n: u32) {
    if f.len > 0 {
        unsafe { m(to, n)[..f.len].copy_from_slice(from_raw_parts(f.p, f.len)) }
    }
}
