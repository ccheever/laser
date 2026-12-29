//! A JSON reader with a C interface.
//!
//! `json_parse` reads a text into a `Doc`; its values then go by numbers, which stay good until
//! the next `json_parse`. This file is the C boundary and holds all `unsafe` there is. The work
//! is done in [`document`].

#![allow(
    clippy::missing_safety_doc,
    reason = "the C functions share one contract, given at json_parse"
)]

mod document;
mod object;
mod parse;
#[cfg(test)]
mod tests;
mod write;

use std::marker::PhantomData;
use std::{ptr, slice};

use document::{Document, Reason, Value, ValueId};

/// Stands for "no such value".
pub const NONE: u32 = u32::MAX;

/// 256 bytes of the caller, all zeros at first. The first of them hold a pointer to a `Box<T>`,
/// or null; the others stay zero. The caller owes us no alignment.
#[repr(C)]
pub struct Slot<T> {
    bytes: [u8; 256],
    holds: PhantomData<T>,
}

pub type Doc = Slot<Document>;
pub type Out = Slot<Vec<u8>>;

impl<T> Slot<T> {
    /// # Safety
    /// `slot` points to 256 bytes that are zero or were last written by [`Slot::put`], and
    /// nobody changes the content while the reference lives. The same goes for `get_mut`,
    /// where nobody else may look at it either.
    unsafe fn get<'a>(slot: *const Self) -> Option<&'a T> {
        unsafe { slot.cast::<*const T>().read_unaligned().as_ref() }
    }

    unsafe fn get_mut<'a>(slot: *mut Self) -> Option<&'a mut T> {
        unsafe { slot.cast::<*mut T>().read_unaligned().as_mut() }
    }

    /// Frees what was there and puts `content` in its place.
    ///
    /// # Safety
    /// As for [`Slot::get_mut`].
    unsafe fn put(slot: *mut Self, content: Option<T>) {
        let place = slot.cast::<*mut T>();
        let new = content.map_or(ptr::null_mut(), |content| Box::into_raw(Box::new(content)));
        unsafe {
            let old = place.read_unaligned();
            place.write_unaligned(new);
            if !old.is_null() {
                drop(Box::from_raw(old));
            }
        }
    }
}

/// The caller's `len` bytes at `start`, where null is as good as empty.
///
/// # Safety
/// Unless `start` is null, `len` bytes can be read there as long as the slice lives.
unsafe fn bytes<'a>(start: *const u8, len: u32) -> &'a [u8] {
    if start.is_null() {
        &[]
    } else {
        unsafe { slice::from_raw_parts(start, len as usize) }
    }
}

fn code(result: Result<(), Reason>) -> u32 {
    match result {
        Ok(()) => 0,
        Err(reason) => reason as u32,
    }
}

/// Reads `text`. Gives 0, or the number of a [`Reason`]; then the document is empty.
///
/// # Safety
/// Here and below: `d` and `out` point to 256 bytes each that were zero before the first call and
/// that only this library has written to since, and every other pointer to as many bytes as the
/// number behind it says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_parse(d: *mut Doc, text: *const u8, n: u32) -> u32 {
    // The old document goes first, so that the two are never in memory together.
    unsafe { Slot::put(d, None) };
    let parsed = Document::parse(unsafe { bytes(text, n) });
    code(parsed.map(|document| unsafe { Slot::put(d, Some(document)) }))
}

/// The outermost value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_root(d: *const Doc) -> ValueId {
    unsafe { Slot::get(d) }.map_or(NONE, Document::root)
}

/// 0 null, 1 false, 2 true, 3 number, 4 string, 5 array, 6 object.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_kind(d: *const Doc, v: ValueId) -> u32 {
    match unsafe { Slot::get(d) }.and_then(|document| document.value(v)) {
        None => NONE,
        Some(Value::Null) => 0,
        Some(Value::False) => 1,
        Some(Value::True) => 2,
        Some(Value::Number(_)) => 3,
        Some(Value::String(_)) => 4,
        Some(Value::Array(_)) => 5,
        Some(Value::Object(_)) => 6,
    }
}

/// How many items, members, or bytes of a string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_len(d: *const Doc, v: ValueId) -> u32 {
    unsafe { Slot::get(d) }.map_or(0, |document| document.len(v))
}

/// Item `i` of an array, or the value of member `i` of an object.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_item(d: *const Doc, v: ValueId, i: u32) -> ValueId {
    unsafe { Slot::get(d) }
        .and_then(|document| document.item(v, i))
        .unwrap_or(NONE)
}

/// The value of the member with that name.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_find(d: *const Doc, v: ValueId, name: *const u8, n: u32) -> ValueId {
    let name = unsafe { bytes(name, n) };
    unsafe { Slot::get(d) }
        .and_then(|document| document.find(v, name))
        .unwrap_or(NONE)
}

/// Gives the member that value, read from `text`. If the answer isn't 0, nothing has changed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_set(
    d: *mut Doc,
    v: ValueId,
    name: *const u8,
    n: u32,
    text: *const u8,
    m: u32,
) -> u32 {
    let (name, text) = unsafe { (bytes(name, n), bytes(text, m)) };
    let document = unsafe { Slot::get_mut(d) }.ok_or(Reason::NotAnObject);
    code(document.and_then(|document| document.set(v, name, text)))
}

/// Takes the member out. 0 if it was there.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_remove(d: *mut Doc, v: ValueId, name: *const u8, n: u32) -> u32 {
    let name = unsafe { bytes(name, n) };
    let document = unsafe { Slot::get_mut(d) }.ok_or(Reason::NotAnObject);
    code(document.and_then(|document| document.remove(v, name)))
}

/// Writes the value into `out` and gives the length. If there is no such value, or if it would
/// have 4 GB or more, `out` is empty afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_write(d: *const Doc, v: ValueId, out: *mut Out) -> u32 {
    // The buffer of the last time serves again.
    let mut text = unsafe { Slot::get_mut(out) }
        .map(std::mem::take)
        .unwrap_or_default();
    text.clear();
    if let Some(document) = unsafe { Slot::get(d) } {
        document.write(v, &mut text);
    }
    let len = u32::try_from(text.len()).unwrap_or(0);
    unsafe { Slot::put(out, (len > 0).then_some(text)) };
    len
}

/// Copies the start of what `json_write` wrote, up to `room` bytes. Gives how many.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_copy(out: *const Out, to: *mut u8, room: u32) -> u32 {
    let Some(text) = (unsafe { Slot::get(out) }) else {
        return 0;
    };
    let len = text.len().min(room as usize);
    unsafe { ptr::copy_nonoverlapping(text.as_ptr(), to, len) };
    len as u32
}

/// Gives all memory back and leaves zeros.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_end(d: *mut Doc) {
    unsafe { Slot::put(d, None) }
}

/// Gives all memory back and leaves zeros.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_end_out(out: *mut Out) {
    unsafe { Slot::put(out, None) }
}
