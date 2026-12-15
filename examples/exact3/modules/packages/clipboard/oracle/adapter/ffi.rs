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
        let variant = match e {
            PayloadTooLarge { .. } => 0,
            InvalidPngSignature => 1,
            TruncatedChunk => 2,
            InvalidChunkType { .. } => 3,
            BadChunkCrc { .. } => 4,
            MissingIhdr => 5,
            MissingIend => 6,
            UnknownCriticalChunk { .. } => 7,
        };
        Self::ALL[clip_status(variant).unwrap() as usize]
    }
    pub fn code(self) -> &'static str {
        code(self as i32).to_str().unwrap()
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
unsafe fn run(input: *const u8, len: usize, out: *mut ExactClipboardBuffer, png: bool) -> i32 {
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
    let (action, data) = dispatch(bytes, false, png);
    match action >> 32 {
        4 => {
            let v = data.unwrap();
            out.write(ExactClipboardBuffer {
                len: v.len(),
                ptr: Box::into_raw(v.into_boxed_slice()).cast(),
            });
            0
        }
        7 => action as i32,
        _ => unreachable!(),
    }
}

fn dispatch(bytes: &[u8], java: bool, png: bool) -> (u64, Option<Vec<u8>>) {
    let action = clip_bridge(java as u32, java, png, 0).unwrap();
    let result = match action >> 32 {
        2 => sanitize_html_bytes(bytes),
        3 => sanitize_png_bytes(bytes),
        _ => unreachable!(),
    };
    let status = result.as_ref().err().map_or(0, |e| *e as u32);
    (clip_bridge(2, java, png, status).unwrap(), result.ok())
}
#[no_mangle]
pub unsafe extern "C" fn exact_clipboard_sanitize_html(
    input: *const u8,
    len: usize,
    out: *mut ExactClipboardBuffer,
) -> i32 {
    run(input, len, out, false)
}
#[no_mangle]
pub unsafe extern "C" fn exact_clipboard_sanitize_png(
    input: *const u8,
    len: usize,
    out: *mut ExactClipboardBuffer,
) -> i32 {
    run(input, len, out, true)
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

#[cfg(any(target_os = "android", feature = "jni"))]
fn exception_class() -> String {
    let mut b = [0u8; 64];
    let n = clip_exception(&mut b).unwrap() as usize;
    String::from_utf8(b[..n].to_vec()).unwrap()
}

#[cfg(any(target_os = "android", feature = "jni"))]
mod jni_entries {
    use super::*;
    use jni::{
        errors::{Result, ThrowRuntimeExAndDefault},
        objects::{JByteArray, JClass},
        strings::JNIString,
        sys::jbyteArray,
        Env, EnvUnowned,
    };

    fn drive(env: &mut Env<'_>, input: &JByteArray<'_>, png: bool) -> Result<jbyteArray> {
        assert_eq!(clip_bridge(0, true, png, 0).unwrap() >> 32, 1);
        let bytes = match env.convert_byte_array(input) {
            Ok(v) => v,
            Err(e) => {
                assert_eq!(clip_bridge(1, true, png, 1).unwrap() >> 32, 8);
                return Err(e);
            }
        };
        let (action, data) = dispatch(&bytes, true, png);
        match action >> 32 {
            5 => Ok(env.byte_array_from_slice(&data.unwrap())?.into_raw()),
            6 => {
                let class = JNIString::from(exception_class());
                let msg = JNIString::from(code(action as i32).to_str().unwrap());
                Err(env.throw((class.as_ref(), msg)).unwrap_err())
            }
            _ => unreachable!(),
        }
    }

    #[no_mangle]
    pub unsafe extern "system" fn Java_exact_modules_exact_1clipboard_ExactClipboardSanitizer_sanitizeHtml<
        'f,
    >(
        mut env: EnvUnowned<'f>,
        _: JClass<'f>,
        input: JByteArray<'f>,
    ) -> jbyteArray {
        env.with_env(|e| drive(e, &input, false))
            .resolve::<ThrowRuntimeExAndDefault>()
    }
    #[no_mangle]
    pub unsafe extern "system" fn Java_exact_modules_exact_1clipboard_ExactClipboardSanitizer_sanitizePng<
        'f,
    >(
        mut env: EnvUnowned<'f>,
        _: JClass<'f>,
        input: JByteArray<'f>,
    ) -> jbyteArray {
        env.with_env(|e| drive(e, &input, true))
            .resolve::<ThrowRuntimeExAndDefault>()
    }
}
