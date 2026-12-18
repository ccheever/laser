//! @ref LLP 0050.001.008#review-of-the-linked-trial
#![allow(dead_code)]
#[path = "decode.rs"]
mod k;
mod record_slots;
use k::{LaserMutSlice, LaserSlice};
use record_slots::{Place, Tagged, scan};

// Same register ABI, exposed table and out-slot as the two private
// entries. Keep this boundary in the measured path.
#[inline(always)]
unsafe extern "C" fn matched<T: Place>(
    code: LaserSlice<u8>,
    slots: LaserMutSlice<T>,
    sizes: LaserSlice<u8>,
    out: *mut u64,
) -> u32 {
    // SAFETY: caller holds the three disjoint loans and the result slot.
    let (src, rows, widths) = unsafe {
        (
            std::slice::from_raw_parts(code.ptr, code.len as usize),
            std::slice::from_raw_parts_mut(slots.ptr, slots.len as usize),
            std::slice::from_raw_parts(sizes.ptr, sizes.len as usize),
        )
    };
    let answer = if widths.len() == 256 {
        scan(src, rows, widths)
    } else {
        1 << 32
    };
    // SAFETY: the caller's return slot is valid and unique.
    unsafe { out.write(answer) };
    0
}

macro_rules! entry {
    ($name:ident, $slot:ty) => {
        #[unsafe(no_mangle)]
        unsafe extern "C" fn $name(
            code: LaserSlice<u8>,
            slots: LaserMutSlice<$slot>,
            sizes: LaserSlice<u8>,
            out: *mut u64,
        ) -> u32 {
            // SAFETY: these two private imports have the same preconditions.
            unsafe { matched(code, slots, sizes, out) }
        }
    };
}
entry!(dense_control, u32);
entry!(tagged_control, Tagged);
