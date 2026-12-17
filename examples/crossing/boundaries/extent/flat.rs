//! @ref LLP 0049.012.005#one-call-per-vector — same flat view,
//! precondition, status and ABI as the checked K loop.
#![no_std]

#[repr(C)]
pub struct Slice {
    ptr: *const u64,
    len: u32,
}
#[repr(C)]
pub struct Pair {
    status: u64,
    value: u64,
}

/// # Safety
/// Invoked through the same generated shared-slice adapter as K.
/// The buffer remains initialized, aligned and immutable for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flat_value_tally(xs: Slice) -> Pair {
    if xs.len % 4 != 0 {
        return Pair {
            status: 4,
            value: 0,
        };
    }
    // On this 64-bit target even u32::MAX words fit in isize.
    // The wrapper supplies as_ptr() even for empty input.
    let data = unsafe { core::slice::from_raw_parts(xs.ptr, xs.len as usize) };
    let value = data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|r| u64::from(((r[0] | r[1]) | (r[2] | r[3])) == 0))
        .sum();
    Pair { status: 0, value }
}
