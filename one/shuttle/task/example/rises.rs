#![no_std]

// Count strict rises and falls. Return rises in the low 32 bits,
// falls in the high 32 bits. Equal neighbors count neither way.
#[forbid(unsafe_code)]
fn tally(samples: &[u8]) -> u64 {
    let mut up = 0_u32;
    let mut down = 0_u32;
    let Some((&first, rest)) = samples.split_first() else {
        return 0;
    };
    let mut prev = first;
    for &next in rest {
        up = up.wrapping_add(u32::from(next > prev));
        down = down.wrapping_add(u32::from(next < prev));
        prev = next;
    }
    (u64::from(down) << 32) | u64::from(up)
}

/// # Safety
/// For n > 0, p points to n initialized, readable, stable bytes
/// in one allocation for this call. For n == 0 it may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rises(p: *const u8, n: u32) -> u64 {
    if n == 0 {
        return 0;
    }
    tally(unsafe { core::slice::from_raw_parts(p, n as usize) })
}
