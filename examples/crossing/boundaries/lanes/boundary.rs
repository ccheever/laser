//! @ref LLP 0049.012.001#second-schedule — copy exactly the inlined
//! schedules behind K's checked wrapper and a separate object boundary.
#![no_std]
use core::arch::aarch64::*;
type Row = [u64; 4];
include!("controls.rs");

#[repr(C)]
pub struct Slice {
    ptr: *const u64,
    len: u32,
}
#[repr(C)]
pub struct Pair {
    status: u64,
    value: u64,
}

macro_rules! entry {
    ($name:ident, $work:expr) => {
        /// # Safety
        /// The generated shared-slice wrapper supplies live, aligned
        /// storage including a non-null pointer at length zero.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(input: Slice) -> Pair {
            if input.len % 4 != 0 {
                return Pair {
                    status: 4,
                    value: 0,
                };
            }
            let rows = unsafe {
                core::slice::from_raw_parts(input.ptr.cast::<Row>(), input.len as usize / 4)
            };
            Pair {
                status: 0,
                value: $work(rows),
            }
        }
    };
}
entry!(edge_value_run, split::<false>);
entry!(edge_value_pair, pair30);
