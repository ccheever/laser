//! @ref LLP 0049.012.008#revision — the selected four instructions,
//! the same slice and status ABI, and six Rust loop organizations.
#![no_std]
use core::arch::asm;
type Row = [u64; 4];

#[inline(always)]
fn empty(r: &Row) -> u64 {
    let value: u64;
    // The pointer addresses one initialized, immutable 32-byte row.
    unsafe {
        asm!("ldp q0, q1, [x0]", "orr v2.16b, v0.16b, v1.16b",
             "uaddlv h2, v2.16b", "umov w0, v2.h[0]",
             inout("x0") r.as_ptr() => value,
             out("v0") _, out("v1") _, out("v2") _,
             options(nostack, preserves_flags, readonly));
    }
    u64::from(value == 0)
}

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

#[inline(always)]
fn grouped<const WIDTH: usize, const SPLIT: bool>(rows: &[Row]) -> u64 {
    let (main, tail) = rows.as_chunks::<WIDTH>();
    let mut sums = [0; WIDTH];
    for group in main {
        for i in 0..WIDTH {
            sums[if SPLIT { i } else { 0 }] += empty(&group[i]);
        }
    }
    sums.iter().sum::<u64>() + tail.iter().map(empty).sum::<u64>()
}

fn rotating(rows: &[Row]) -> u64 {
    let (mut a, mut b, mut c, mut d) = (0, 0, 0, 0);
    for r in rows {
        (a, b, c, d) = (b, c, d, a + empty(r));
    }
    (a + b) + (c + d)
}

macro_rules! tally {
    ($name:ident, $body:expr) => {
        /// # Safety
        /// The generated wrapper supplies a live, nonnull, immutable
        /// slice even when empty. The row count fits in u32 on Arm64.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(xs: Slice) -> Pair {
            if xs.len % 4 != 0 {
                return Pair {
                    status: 4,
                    value: 0,
                };
            }
            let data = unsafe { core::slice::from_raw_parts(xs.ptr, xs.len as usize) };
            let value = ($body)(data.as_chunks::<4>().0);
            Pair { status: 0, value }
        }
    };
}

tally!(r1_value_tally, |rows: &[Row]| rows.iter().map(empty).sum());
tally!(r4_value_tally, grouped::<4, false>);
tally!(r4p_value_tally, grouped::<4, true>);
tally!(r8_value_tally, grouped::<8, false>);
tally!(r8p_value_tally, grouped::<8, true>);
tally!(rot_value_tally, rotating);
