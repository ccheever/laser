#![no_std]
// Optimized raw-pointer baseline, same ABI and exact partial-update behavior.
// Trusted host promises are identical to the language's entry boundary.
#[no_mangle]
pub unsafe extern "C" fn rust_unfold(data: *mut u64, n: u32) -> u64 {
    if n < 2 { return 1; }
    let mut prev = *data;
    let mut i = 1usize;
    while i < n as usize {
        let word = *data.add(i);
        if word == 0 { return 0; }
        prev ^= word;
        *data.add(i) = prev;
        i += 1;
    }
    1
}
