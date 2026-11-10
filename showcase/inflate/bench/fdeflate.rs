// @ref LLP 0010#12-direction-panel--2026-11-09 — S0 measures the incumbent; no product change.
#[no_mangle]
pub unsafe extern "C" fn incumbent_decode(
    src: *const u8, n: usize, dst: *mut u8, cap: usize, ignore_adler: bool, chunked: bool,
) -> isize {
    let input = unsafe { std::slice::from_raw_parts(src, n) };
    let output = unsafe { std::slice::from_raw_parts_mut(dst, cap) };
    let mut decoder = fdeflate::Decompressor::new();
    if ignore_adler { decoder.ignore_adler32(); }
    let mut used = 0;
    let mut written = 0;
    loop {
        let input_end = if chunked { n.min(used + 8192) } else { n };
        let output_end = if chunked { cap.min(written + 8192) } else { cap };
        let start = if chunked { written.saturating_sub(32768) } else { 0 };
        match decoder.read(&input[used..input_end], &mut output[start..output_end], written - start, input_end == n) {
            Ok((read, count)) => {
                used += read;
                written += count;
                if decoder.is_done() { return written as isize; }
                if read == 0 && count == 0 { return -1; }
            }
            Err(_) => return -1,
        }
    }
}
