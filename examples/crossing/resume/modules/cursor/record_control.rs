//! @ref LLP 0050.001.008#review-of-the-linked-trial
#![allow(dead_code)]
#[path = "decode.rs"]
mod k;
mod record_slots;
use k::{LaserMutSlice, LaserSlice};
use record_slots::{Last, Middle, Place, Tagged, Triple, scan, twice};

// Same register ABI, exposed table and out-slot as the private
// entries. Keep this boundary in the measured path.
#[inline(always)]
unsafe extern "C" fn matched<T: Place, const PAIR: bool>(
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
        if PAIR {
            twice(src, rows, widths)
        } else {
            scan(src, rows, widths)
        }
    } else {
        1 << 32
    };
    // SAFETY: the caller's return slot is valid and unique.
    unsafe { out.write(answer) };
    0
}

macro_rules! entry {
    ($name:ident, $slot:ty,$pair:literal) => {
        #[unsafe(no_mangle)]
        unsafe extern "C" fn $name(
            code: LaserSlice<u8>,
            slots: LaserMutSlice<$slot>,
            sizes: LaserSlice<u8>,
            out: *mut u64,
        ) -> u32 {
            // SAFETY: these private imports have the same preconditions.
            unsafe { matched::<$slot, $pair>(code, slots, sizes, out) }
        }
    };
}
entry!(dense_control, u32, false);
entry!(dense_pair, u32, true);
entry!(tagged_control, Tagged, false);
entry!(tagged_pair, Tagged, true);
entry!(triple_control, Triple, false);
entry!(triple_pair, Triple, true);
entry!(middle_control, Middle, false);
entry!(middle_pair, Middle, true);
entry!(last_control, Last, false);
entry!(last_pair, Last, true);
