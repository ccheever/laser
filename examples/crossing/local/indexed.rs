//! @ref LLP 0049.006#proposal — safe indexed control with the
//! same public ABI and the same valid input contract as rust_pair.
#![no_std]

#[unsafe(no_mangle)]
pub unsafe extern "C" fn index_pair(data: *mut u64, n: u32, cut: u64) -> u64 {
    if cut > u64::from(n) {
        return 2;
    }
    let words = unsafe { core::slice::from_raw_parts_mut(data, n as usize) };
    let (left, right) = words.split_at_mut(cut as usize);
    let (mut a, mut b) = (3u64, 7u64);
    for i in 0..left.len().min(right.len()) {
        let r = right[i];
        if r == 0 {
            return 0;
        }
        a ^= left[i];
        b = b.wrapping_add(r).wrapping_add(a);
        left[i] = b;
        right[i] = a;
    }
    1
}
