// @ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — identical emitted C at two optimization levels
use crate::Outcome;
unsafe extern "C" {
    fn utf8_laser_o3(src: *const u8, n: usize) -> bool;
    fn utf8_laser_o0(src: *const u8, n: usize) -> bool;
}

pub fn validate_o3(src: &[u8], n: usize) -> Outcome {
    assert!(src.len() >= n && src.len() - n >= 64);
    Outcome {
        valid: unsafe { utf8_laser_o3(src.as_ptr(), n) },
        bytes_consumed: n,
    }
}

pub fn validate_o0(src: &[u8], n: usize) -> Outcome {
    assert!(src.len() >= n && src.len() - n >= 64);
    Outcome {
        valid: unsafe { utf8_laser_o0(src.as_ptr(), n) },
        bytes_consumed: n,
    }
}
