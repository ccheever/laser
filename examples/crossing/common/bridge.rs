// @ref LLP 0049.017.014#common-frozen-challenges
#[repr(C)]
pub struct Bytes {
    pub ptr: *const u8,
    pub len: u32,
}
unsafe extern "C" {
    fn laser_scan(data: Bytes, out: *mut u32) -> u32;
}

#[inline]
pub fn scan(bytes: &[u8]) -> (usize, bool) {
    if bytes.len() >= 1 << 31 {
        return crate::json::scan_json_string_ascii(bytes);
    }
    let data = Bytes {
        ptr: bytes.as_ptr(),
        len: bytes.len() as u32,
    };
    let mut out = 0;
    // The slice outlives this synchronous immutable call. The scalar
    // result is disjoint. Neither provider retains its arguments.
    assert_eq!(unsafe { laser_scan(data, &mut out) }, 0);
    ((out & 0x7fff_ffff) as usize, out >> 31 == 1)
}
