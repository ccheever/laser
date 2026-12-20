// @ref LLP 0049.017.014#common-frozen-challenges
#[repr(C)]
pub struct Bytes {
    ptr: *const u8,
    len: u32,
}

// Same slice, result slot, stop rule and return status as the K entry.
// The caller supplies a live nonnull slice and a separate writable word.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn laser_scan(data: Bytes, out: *mut u32) -> u32 {
    let bytes = unsafe { core::slice::from_raw_parts(data.ptr, data.len as usize) };
    let mut flag = 1u32 << 31;
    let mut n = 0;
    for &b in bytes {
        if b < 32 || b == 34 || b == 92 {
            break;
        }
        if b >= 128 {
            flag = 0;
        }
        n += 1;
    }
    unsafe {
        out.write(n | flag);
    }
    0
}
