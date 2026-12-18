//! @ref LLP 0049.017.010.003#following-values-across-register-choices
#![allow(dead_code)]
#[path = "decode.rs"]
mod k;

// Same caller, status, bounds, table and failure publication as matched_walk.
// Keep the last width live instead of saving a separate pre-advance cursor.
macro_rules! control {
    ($name:ident, $index:ty) => {
        #[unsafe(no_mangle)]
        #[inline(never)]
        unsafe extern "C" fn $name(
            src: k::LaserSlice<u8>,
            dst: k::LaserMutSlice<u32>,
            idx: k::LaserSlice<u8>,
            answer: *mut u64,
        ) -> u32 {
            // SAFETY: the measured client holds both inputs and exclusive outputs.
            let (code, pcs, sizes) = unsafe {
                (
                    std::slice::from_raw_parts(src.ptr, src.len as usize),
                    std::slice::from_raw_parts_mut(dst.ptr, dst.len as usize),
                    std::slice::from_raw_parts(idx.ptr, idx.len as usize),
                )
            };
            let result = (|| {
                let limit = src.len as $index;
                let mut pc: $index = 0;
                let mut width: $index = 0;
                if sizes.len() != 256 || limit == 0 {
                    return 1 << 32;
                }
                for i in 0..code.len().min(pcs.len()) {
                    if pc >= limit {
                        break;
                    }
                    let byte = code[pc as usize];
                    let remaining = limit - pc;
                    width = sizes[byte as usize] as $index;
                    if width == 0 || width > remaining {
                        return 1 << 32;
                    }
                    pcs[i] = pc as u32;
                    pc += width;
                }
                if pc == limit { (pc - width) as u64 } else { 1 << 32 }
            })();
            // SAFETY: the result slot is separate from the scratch and inputs.
            unsafe { answer.write(result) };
            0
        }
    };
}

// Split the native builds so their loop positions can vary independently.
#[cfg(not(only_usize))]
control!(recover_u32, u32);
#[cfg(not(only_u32))]
control!(recover_usize, usize);
