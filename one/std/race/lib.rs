// The same work with Rust's standard library. A caller gives good pointers.
use std::collections::HashMap;
use std::slice::from_raw_parts;

fn text<'a>(p: *const u8, from: u32, to: u32) -> &'a str { unsafe { std::str::from_utf8_unchecked(from_raw_parts(p.add(from as usize), (to - from) as usize)) } }

#[no_mangle] pub unsafe extern "C" fn numbers_in(m: *mut *mut HashMap<u64, u32>, keys: *const u64, n: u32) {
    if !(*m).is_null() { drop(Box::from_raw(*m)); }
    let mut new = HashMap::new();
    for (i, k) in from_raw_parts(keys, n as usize).iter().enumerate() { new.insert(*k, i as u32); }
    *m = Box::into_raw(Box::new(new));
}
#[no_mangle] pub unsafe extern "C" fn numbers_out(m: *const *const HashMap<u64, u32>, keys: *const u64, n: u32) -> u64 {
    let m = &**m;
    from_raw_parts(keys, n as usize).iter().filter_map(|k| m.get(k)).map(|v| *v as u64).sum()
}
#[no_mangle] pub unsafe extern "C" fn texts_in(m: *mut *mut HashMap<String, u32>, p: *const u8, _: u32, ends: *const u32, n: u32) {
    if !(*m).is_null() { drop(Box::from_raw(*m)); }
    let (mut new, mut from) = (HashMap::new(), 0);
    for (i, to) in from_raw_parts(ends, n as usize).iter().enumerate() { new.insert(text(p, from, *to).to_string(), i as u32); from = *to; }
    *m = Box::into_raw(Box::new(new));
}
#[no_mangle] pub unsafe extern "C" fn texts_out(m: *const *const HashMap<String, u32>, p: *const u8, _: u32, ends: *const u32, n: u32) -> u64 {
    let (m, mut from, mut sum) = (&**m, 0, 0);
    for to in from_raw_parts(ends, n as usize) { if let Some(v) = m.get(text(p, from, *to)) { sum += *v as u64; } from = *to; }
    sum
}
#[no_mangle] pub unsafe extern "C" fn sort_numbers(xs: *mut u64, n: u32) { std::slice::from_raw_parts_mut(xs, n as usize).sort(); }
fn write<T: std::fmt::Display>(xs: &[T], to: *mut u8, room: u32) -> u32 {
    use std::fmt::Write;
    let mut out = String::new();
    for x in xs { write!(out, "{x}").unwrap(); }
    unsafe { std::slice::from_raw_parts_mut(to, room as usize)[..out.len()].copy_from_slice(out.as_bytes()); }
    out.len() as u32
}
#[no_mangle] pub unsafe extern "C" fn write_numbers(xs: *const u64, n: u32, to: *mut u8, room: u32) -> u32 { write(from_raw_parts(xs, n as usize), to, room) }
#[no_mangle] pub unsafe extern "C" fn write_reals(xs: *const f64, n: u32, to: *mut u8, room: u32) -> u32 { write(from_raw_parts(xs, n as usize), to, room) }
