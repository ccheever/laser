//! @ref LLP 0049.017.012.002#independent-edits-under-a-single-loan
use super::*;

#[inline(always)]
pub(super) fn adjust(x: &mut [u32], fused: bool) -> u32 {
    let bias = x.iter().copied().fold(0u32, u32::wrapping_add);
    let mut value = bias;
    for (i, item) in x.iter_mut().enumerate() {
        *item ^= bias;
        if fused {
            value = value.wrapping_add(*item ^ i as u32);
        }
    }
    if !fused {
        for (i, item) in x.iter().enumerate() {
            value = value.wrapping_add(*item ^ i as u32);
        }
    }
    value
}

#[cfg_attr(external_control, unsafe(export_name = "external3"))]
#[inline(never)]
pub(super) unsafe extern "C" fn three(x: Edit, out: *mut u32) -> u32 {
    let cells = unsafe { std::slice::from_raw_parts_mut(x.ptr, x.len as usize) };
    unsafe { out.write(adjust(cells, false)) };
    0
}

#[inline(always)]
pub(super) fn scalar(x: &mut [u32], f: unsafe extern "C" fn(Edit, *mut u32) -> u32) -> (u32, u32) {
    let mut y = 0;
    assert_eq!(unsafe { f(edit(x), &mut y) }, 0);
    (0, y)
}
