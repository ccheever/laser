//! A safe, call-free inner loop. The ABI wrapper requires the same
//! disjoint live buffers as the original Rust controls.
#[repr(C)]
pub struct Write {
    ptr: *mut u32,
    len: u32,
}

fn clear(words: &mut [u32]) {
    let mut chunks = words.chunks_exact_mut(32);
    while let Some(chunk) = chunks.next() {
        chunk.fill(0);
        if let Some(last) = chunks.next_back() {
            last.fill(0);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn tiles_clear(history: Write, out: *mut u32) -> u32 {
    let n = history.len;
    let result = if n == 0 || n > 65536 || n & 31 != 0 {
        u32::MAX
    } else {
        clear(unsafe { core::slice::from_raw_parts_mut(history.ptr, n as usize) });
        0
    };
    unsafe { out.write(result) };
    0
}
