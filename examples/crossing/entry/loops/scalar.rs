//! @ref LLP 0049.017.012.000#selecting-values-across-decisions
//! A separate scalar control. Keep the optimized Rust builds as well.
mod grouped;

#[repr(C)]
pub struct View {
    ptr: *const u32,
    len: u32,
}

// Same input contract as the reader. Each word is initialized and the
// caller supplies a separate result slot, including on the empty case.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scalar_score(view: View, bias: u32, out: *mut u32) -> u32 {
    let cells = unsafe { std::slice::from_raw_parts(view.ptr, view.len as usize) };
    let mut total = bias;
    for (i, &v) in cells.iter().enumerate() {
        let term = if v == 0 { 0 } else { v ^ i as u32 };
        total = total.wrapping_add(term);
    }
    unsafe { *out = total };
    0
}
