//! @ref LLP 0049.017.013.005#how-to-decide
//! Give Rust the same permission for unconditional accesses as authored K.
#![crate_type = "lib"]
#[repr(C)]
pub struct View {
    ptr: *mut u32,
    len: u32,
}

#[inline(always)]
fn visit(src: &[u32], dst: &mut [u32], seed: u32, mask: u32) -> u32 {
    if src.len() > dst.len() {
        return seed;
    }
    let mut sum = 0u32;
    for (&x, y) in src.iter().zip(dst) {
        let next = (x ^ mask).wrapping_add(*y);
        let add = if x == 0 { 0 } else { next };
        *y = if x == 0 { *y } else { next };
        sum = sum.wrapping_add(add);
    }
    sum.wrapping_add(seed)
}

/// # Safety
/// Both buffers must be initialized, valid and disjoint. The second
/// buffer is exclusive and the separate output must be writable.
#[cfg_attr(scalar, unsafe(export_name = "simple_repair"))]
#[cfg_attr(not(scalar), unsafe(no_mangle))]
pub unsafe extern "C" fn select_repair(
    a: View,
    b: View,
    seed: u32,
    mask: u32,
    out: *mut u32,
) -> u32 {
    unsafe {
        out.write(visit(
            std::slice::from_raw_parts(a.ptr, a.len as usize),
            std::slice::from_raw_parts_mut(b.ptr, b.len as usize),
            seed,
            mask,
        ))
    }
    0
}
