//! @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
#![allow(dead_code)]
#[path = "decode.rs"]
mod k;

// Use the same slice layout, length guard, trip cap, return slot and
// call boundary as walk. Keep this object's caller invisible to LLVM.
#[unsafe(no_mangle)]
#[inline(never)]
unsafe extern "C" fn matched_walk(
    src: k::LaserSlice<u8>,
    dst: k::LaserMutSlice<u32>,
    idx: k::LaserSlice<u8>,
    answer: *mut u64,
) -> u32 {
    // SAFETY: the wrapper holds shared input slices and two exclusive outputs.
    let (code, pcs, sizes) = unsafe {
        (
            std::slice::from_raw_parts(src.ptr, src.len as usize),
            std::slice::from_raw_parts_mut(dst.ptr, dst.len as usize),
            std::slice::from_raw_parts(idx.ptr, idx.len as usize),
        )
    };
    let result = (|| {
        let mut saved = 1 << 32;
        if sizes.len() != 256 {
            return saved;
        }
        let mut pc = 0;
        for i in 0..code.len().min(pcs.len()) {
            if pc >= code.len() {
                return saved;
            }
            let n = sizes[code[pc] as usize] as usize;
            if n == 0 || n > code.len() - pc {
                return 1 << 32;
            }
            pcs[i] = pc as u32;
            saved = pc as u64;
            pc += n;
        }
        if pc == code.len() { saved } else { 1 << 32 }
    })();
    // SAFETY: the private u64 answer is live across this call.
    unsafe { answer.write(result) };
    0
}
