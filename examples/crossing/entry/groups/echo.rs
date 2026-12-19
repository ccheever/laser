//! @ref LLP 0049.017.013.006#evidence-before-any-speed-claim
#![crate_type = "lib"]
#[repr(C)]
pub struct View {
    ptr: *mut u32,
    len: u32,
}

/// # Safety
/// Initialized disjoint exclusive views and separate writable result.
#[cfg_attr(scalar, unsafe(export_name = "scalar_echo"))]
#[cfg_attr(not(scalar), unsafe(export_name = "fast_echo"))]
pub unsafe extern "C" fn echo(a: View, b: View, mut state: u32, mask: u32, out: *mut u32) -> u32 {
    if a.len <= b.len {
        let left = unsafe { std::slice::from_raw_parts_mut(a.ptr, a.len as usize) };
        let right = unsafe { std::slice::from_raw_parts_mut(b.ptr, a.len as usize) };
        for (x, y) in left.iter_mut().zip(right) {
            let (l, r) = (*x, *y);
            let tap = state & mask;
            state = (state ^ l.wrapping_sub(r)).wrapping_add(l.wrapping_add(r));
            *x = l.wrapping_add(tap);
            *y = r.wrapping_sub(tap);
        }
    }
    unsafe { out.write(state) };
    0
}
