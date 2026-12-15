#![allow(unsafe_code)]
use crate::{kernel::*, sanitize, SanitizeError};
use std::ffi::{c_char, CStr};
use std::ptr;
#[repr(C)]
#[derive(Debug)]
pub struct ExactClipboardBuffer {
    pub ptr: *mut u8,
    pub len: usize,
}
impl ExactClipboardBuffer {
    const EMPTY: Self = Self {
        ptr: ptr::null_mut(),
        len: 0,
    };
}
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExactClipboardStatus {
    Ok,
    PayloadTooLarge,
    InvalidPngSignature,
    TruncatedChunk,
    InvalidChunkType,
    BadChunkCrc,
    MissingIhdr,
    MissingIend,
    UnknownCriticalChunk,
    InvalidUtf8,
    NullArgument,
}
impl ExactClipboardStatus {
    pub const ALL: [Self; 11] = [
        Self::Ok,
        Self::PayloadTooLarge,
        Self::InvalidPngSignature,
        Self::TruncatedChunk,
        Self::InvalidChunkType,
        Self::BadChunkCrc,
        Self::MissingIhdr,
        Self::MissingIend,
        Self::UnknownCriticalChunk,
        Self::InvalidUtf8,
        Self::NullArgument,
    ];
    pub fn of(e: &SanitizeError) -> Self {
        use SanitizeError::*;
        match e {
            PayloadTooLarge { .. } => Self::PayloadTooLarge,
            InvalidPngSignature => Self::InvalidPngSignature,
            TruncatedChunk => Self::TruncatedChunk,
            InvalidChunkType { .. } => Self::InvalidChunkType,
            BadChunkCrc { .. } => Self::BadChunkCrc,
            MissingIhdr => Self::MissingIhdr,
            MissingIend => Self::MissingIend,
            UnknownCriticalChunk { .. } => Self::UnknownCriticalChunk,
        }
    }
    pub fn code(&self) -> &'static str {
        code(*self as i32).to_str().unwrap()
    }
}
fn code(status: i32) -> &'static CStr {
    let mut bytes = [0u8; 64];
    let n = clip_code(status as u32, &mut bytes).unwrap() as usize;
    sanitize::CODES
        .iter()
        .copied()
        .find(|s| s.to_bytes() == &bytes[..n])
        .unwrap()
}
pub fn sanitize_html_bytes(s: &[u8]) -> Result<Vec<u8>, ExactClipboardStatus> {
    sanitize::html(s)
}
pub fn sanitize_png_bytes(s: &[u8]) -> Result<Vec<u8>, ExactClipboardStatus> {
    sanitize::sanitize_png(s).map_err(|e| ExactClipboardStatus::of(&e))
}
unsafe fn run(
    input: *const u8,
    len: usize,
    out: *mut ExactClipboardBuffer,
    sanitize: fn(&[u8]) -> Result<Vec<u8>, ExactClipboardStatus>,
) -> i32 {
    let request = clip_buffer(false, !out.is_null(), !input.is_null(), len as u64).unwrap();
    if request != 0 {
        out.write(ExactClipboardBuffer::EMPTY)
    }
    if request != 2 {
        return ExactClipboardStatus::NullArgument as i32;
    }
    let bytes = if len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(input, len)
    };
    match sanitize(bytes) {
        Ok(v) => {
            let len = v.len();
            out.write(ExactClipboardBuffer {
                ptr: Box::into_raw(v.into_boxed_slice()).cast(),
                len,
            });
            0
        }
        Err(e) => e as i32,
    }
}
#[no_mangle]
pub unsafe extern "C" fn exact_clipboard_sanitize_html(
    input: *const u8,
    len: usize,
    out: *mut ExactClipboardBuffer,
) -> i32 {
    run(input, len, out, sanitize_html_bytes)
}
#[no_mangle]
pub unsafe extern "C" fn exact_clipboard_sanitize_png(
    input: *const u8,
    len: usize,
    out: *mut ExactClipboardBuffer,
) -> i32 {
    run(input, len, out, sanitize_png_bytes)
}
#[no_mangle]
pub unsafe extern "C" fn exact_clipboard_buffer_free(buffer: *mut ExactClipboardBuffer) {
    let Some(b) = buffer.as_mut() else { return };
    if clip_buffer(true, true, !b.ptr.is_null(), b.len as u64).unwrap() == 4 {
        drop(Box::from_raw(ptr::slice_from_raw_parts_mut(b.ptr, b.len)))
    }
    *b = ExactClipboardBuffer::EMPTY;
}
#[no_mangle]
pub extern "C" fn exact_clipboard_status_code(status: i32) -> *const c_char {
    code(status).as_ptr()
}
