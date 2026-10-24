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

pub fn validate(src: &[u8], n: usize) -> Outcome {
    assert!(src.len() >= n && src.len() - n >= 64);
    Outcome {
        valid: unsafe { utf8_simdutf(src.as_ptr(), n) },
        bytes_consumed: n,
    }
}

pub fn validate_errors(src: &[u8], n: usize) -> Outcome {
    assert!(src.len() >= n && src.len() - n >= 64);
    let mut bytes_consumed = 0;
    let valid = unsafe { utf8_simdutf_errors(src.as_ptr(), n, &mut bytes_consumed) };
    Outcome {
        valid,
        bytes_consumed,
    }
}
