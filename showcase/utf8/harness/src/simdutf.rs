// @ref LLP 0002.003#36-benchmark-discipline — boolean and error-reporting APIs measured separately
use crate::Outcome;
use std::ffi::{CStr, c_char};
unsafe extern "C" {
    fn utf8_simdutf(src: *const u8, n: usize) -> bool;
    fn utf8_simdutf_errors(src: *const u8, n: usize, consumed: *mut usize) -> bool;
    fn utf8_simdutf_implementation() -> *const c_char;
}

pub fn implementation() -> &'static str {
    // [observed] The bridge returns the selected static implementation's name.
    unsafe {
        CStr::from_ptr(utf8_simdutf_implementation())
            .to_str()
            .unwrap()
    }
}

/// # Safety
/// [inferred] The caller must satisfy `crate::Validator`'s readable-buffer contract.
pub unsafe fn validate(src: *const u8, n: usize) -> Outcome {
    Outcome {
        valid: unsafe { utf8_simdutf(src, n) },
        bytes_consumed: n,
    }
}

/// # Safety
/// [inferred] The caller must satisfy `crate::Validator`'s readable-buffer contract.
pub unsafe fn validate_errors(src: *const u8, n: usize) -> Outcome {
    let mut bytes_consumed = 0;
    let valid = unsafe { utf8_simdutf_errors(src, n, &mut bytes_consumed) };
    Outcome {
        valid,
        bytes_consumed,
    }
}
