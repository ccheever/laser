//! @ref LLP 0049.017.013.005#how-to-decide
#![crate_type = "lib"]
#[repr(C)]
pub struct View {
    ptr: *mut u32,
    len: u32,
}

/// # Safety
/// Use disjoint, initialized and exclusively owned views plus separate output.
#[cfg_attr(scalar, unsafe(export_name = "scalar_ribbon"))]
#[cfg_attr(not(scalar), unsafe(export_name = "fast_ribbon"))]
pub unsafe extern "C" fn ribbon(
    a: View,
    b: View,
    mut prev: u32,
    mut slope: u32,
    out: *mut u32,
) -> u32 {
    if a.len <= b.len {
        let evens = unsafe { std::slice::from_raw_parts_mut(a.ptr, a.len as usize) };
        let odds = unsafe { std::slice::from_raw_parts_mut(b.ptr, b.len as usize) };
        for (x, y) in evens.iter_mut().zip(odds) {
            let da = x.wrapping_sub(prev);
            let db = y.wrapping_sub(*x);
            prev = *y;
            *x = da.wrapping_sub(slope);
            *y = db.wrapping_sub(da);
            slope = db;
        }
    }
    unsafe { out.write(prev) };
    0
}
