// @ref LLP 0002.003#34-producers — prototype words share the benchmark's padded input contract.
use crate::Outcome;

unsafe extern "C" {
    fn utf8_validate(src: *const u8, n: usize) -> bool;
}

/// # Safety
/// [inferred] The caller must satisfy `crate::Validator`'s readable-buffer contract.
pub unsafe fn validate(src: *const u8, n: usize) -> Outcome {
    Outcome {
        valid: unsafe { utf8_validate(src, n) },
        bytes_consumed: n,
    }
}
