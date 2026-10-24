// @ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — identical emitted C at two optimization levels
use crate::Outcome;
unsafe extern "C" {
    fn utf8_laser_o3(src: *const u8, n: usize) -> bool;
    fn utf8_laser_o0(src: *const u8, n: usize) -> bool;
}

/// # Safety
/// [inferred] The caller must satisfy `crate::Validator`'s readable-buffer contract.
pub unsafe fn validate_o3(src: *const u8, n: usize) -> Outcome {
    Outcome {
        valid: unsafe { utf8_laser_o3(src, n) },
        bytes_consumed: n,
    }
}

/// # Safety
/// [inferred] The caller must satisfy `crate::Validator`'s readable-buffer contract.
pub unsafe fn validate_o0(src: *const u8, n: usize) -> Outcome {
    Outcome {
        valid: unsafe { utf8_laser_o0(src, n) },
        bytes_consumed: n,
    }
}
