//! @ref LLP 0049.019.001#revision — same C boundary in a separate
//! optimization unit. Valid, aligned, disjoint views and a unique result.
#![crate_type = "lib"]
#[repr(C)]
pub struct View {
    ptr: *mut u32,
    len: u32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_deposit(cells: View, v: u32, out: *mut u32) -> u32 {
    unsafe {
        *out = if cells.len == 0 {
            v
        } else {
            *cells.ptr ^= v;
            *cells.ptr
        };
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_mix(bias: u32, src: View, dst: View, out: *mut u32) -> u32 {
    unsafe {
        *out = if src.len == 0 {
            bias
        } else if dst.len == 0 {
            *src.ptr
        } else {
            let next = (*src.ptr ^ bias).wrapping_add(*dst.ptr);
            *dst.ptr = next;
            next
        };
    }
    0
}
