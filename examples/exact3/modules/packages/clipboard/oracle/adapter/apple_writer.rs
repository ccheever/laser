#![allow(unsafe_code)]
use crate::{kernel::*, writer::*};
fn apple_target(macos: bool) -> Target {
    [Target::Ios, Target::Macos][clip_apple_target(macos).unwrap() as usize]
}
#[no_mangle]
pub extern "C" fn exact_clipboard_writer_open(
    session: u64,
    generation: u64,
    granted: bool,
) -> *mut ClipboardWriter {
    let target = apple_target(cfg!(target_os = "macos"));
    ClipboardWriter::open(session, generation, target, granted)
        .map_or(std::ptr::null_mut(), |w| Box::into_raw(Box::new(w)))
}
#[no_mangle]
pub unsafe extern "C" fn exact_clipboard_writer_begin(
    w: *mut ClipboardWriter,
    text: *const u8,
    len: usize,
    foreground: bool,
    request: *mut u64,
) -> bool {
    if !clip_apple(
        !w.is_null(),
        !request.is_null(),
        !text.is_null(),
        len as u64,
    )
    .unwrap()
    {
        return false;
    }
    let input = if len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(text, len)
    };
    let Some(id) = (*w).bytes(input, foreground) else {
        return false;
    };
    *request = id;
    true
}
#[no_mangle]
pub unsafe extern "C" fn exact_clipboard_writer_finish(
    w: *mut ClipboardWriter,
    request: u64,
    succeeded: bool,
) -> bool {
    w.as_mut().is_some_and(|w| w.finish(request, succeeded))
}
#[no_mangle]
pub unsafe extern "C" fn exact_clipboard_writer_close(w: *mut ClipboardWriter) {
    if !w.is_null() {
        drop(Box::from_raw(w))
    }
}
