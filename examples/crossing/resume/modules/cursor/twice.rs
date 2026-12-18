//! @ref LLP 0049.017.010.002#passing-exits-to-machine-helpers
#![allow(dead_code)]
#[path = "decode.rs"]
mod k;

// Here the caller checks capacity before every store and knows pc is
// inside code. Keep the bounds checks in ordinary safe Rust too.
#[inline(always)]
fn advance(code: &[u8], sizes: &[u8], pcs: &mut [u32], i: usize, pc: &mut u32) -> Option<u32> {
    let old = *pc;
    let width = u32::from(sizes[*code.get(old as usize)? as usize]);
    if width == 0 || width > code.len() as u32 - old {
        return None;
    }
    *pcs.get_mut(i)? = old;
    *pc += width;
    Some(width)
}

#[inline(always)]
fn both(code: &[u8], sizes: &[u8], pcs: &mut [u32]) -> Option<u32> {
    if sizes.len() != 256 {
        return None;
    }
    let limit = pcs.len().min(code.len());
    let mut pc = 0;
    let mut i = 0;
    while i < limit {
        let width = advance(code, sizes, pcs, i, &mut pc)?;
        if pc >= code.len() as u32 {
            return Some(pc - width);
        }
        i += 1;
        if i == limit {
            break;
        }
        let width = advance(code, sizes, pcs, i, &mut pc)?;
        if pc >= code.len() as u32 {
            return Some(pc - width);
        }
        i += 1;
    }
    None
}

#[unsafe(no_mangle)]
#[inline(never)]
unsafe extern "C" fn twice_u32(
    src: k::LaserSlice<u8>,
    dst: k::LaserMutSlice<u32>,
    idx: k::LaserSlice<u8>,
    answer: *mut u64,
) -> u32 {
    // SAFETY: the same input and exclusive output loans as matched_walk.
    let last = unsafe {
        both(
            std::slice::from_raw_parts(src.ptr, src.len as usize),
            std::slice::from_raw_parts(idx.ptr, idx.len as usize),
            std::slice::from_raw_parts_mut(dst.ptr, dst.len as usize),
        )
    };
    // SAFETY: the output slot is separate from the scratch and inputs.
    unsafe { answer.write(last.map(u64::from).unwrap_or(1 << 32)) };
    0
}
