#![no_std]
//! @ref LLP 0049.017.011#following-the-outer-call
//! One entry per strategy. Rust may inline both loops and elide the
//! packet and receipt. The tuned strategy promises final cells only.
use core::slice;

#[allow(unused_attributes)]
#[path = "../rust/gale.rs"]
mod gale;

// @ref LLP 0049.017.011#replacing-the-writer
// @ref LLP 0049.017.011#restoring-room-after-a-pop
#[cfg(compare_reopen)]
#[path = "../reopen/renew.rs"]
mod renew;

#[cfg(all(compare_batch, not(compare_step)))]
#[path = "../batch/matched.rs"]
mod matched;

// @ref LLP 0049.017.011#carrying-state-through-blocks
#[cfg(compare_wide)]
#[path = "../wide/four.rs"]
mod four;

#[inline(always)]
fn scalar(edges: &[u32], trail: &mut [u32], used: u32, cached: bool) -> u64 {
    let mut n = used as usize;
    let mut top = if cached && n > 0 { trail[n - 1] } else { 0 };
    for &x in edges {
        if n != 0 && x == (if cached { top } else { trail[n - 1] }) {
            n -= 1;
            if cached && n > 0 {
                top = trail[n - 1];
            }
        } else if n < trail.len() {
            trail[n] = x;
            top = x;
            n += 1;
        } else {
            break;
        }
    }
    let mut total = 0u32;
    for &x in &trail[..n] {
        total += (x & 255) + 1;
    }
    (u64::from(total) << 32) | n as u64
}

// SAFETY: the test provides aligned, initialized disjoint views, including
// all vacated cells, and an independent aligned u64 result slot.
#[inline(always)]
unsafe fn run<const TUNED: bool>(
    r: gale::Read,
    t: gale::Edit,
    used: u32,
    flag: u32,
    out: *mut u64,
) -> u32 {
    let y = if t.len > 1_048_576 || used > t.len {
        u64::MAX
    } else {
        let edges = if r.len == 0 {
            &[]
        } else {
            slice::from_raw_parts(r.ptr, r.len as usize)
        };
        let buf = if t.len == 0 {
            &mut []
        } else {
            slice::from_raw_parts_mut(t.ptr, t.len as usize)
        };
        if TUNED {
            let n = gale::feed(edges, buf, used) as u32;
            (u64::from(gale::fare(buf, n)) << 32) | u64::from(n)
        } else if flag == 0 {
            scalar(edges, buf, used, false)
        } else {
            scalar(edges, buf, used, true)
        }
    };
    out.write(y);
    0
}

#[no_mangle]
pub unsafe extern "C" fn scalar_settle(
    r: gale::Read,
    t: gale::Edit,
    used: u32,
    flag: u32,
    out: *mut u64,
) -> u32 {
    run::<false>(r, t, used, flag, out)
}

#[no_mangle]
pub unsafe extern "C" fn tuned_settle(
    r: gale::Read,
    t: gale::Edit,
    used: u32,
    flag: u32,
    out: *mut u64,
) -> u32 {
    run::<true>(r, t, used, flag, out)
}

// Keep Rust's bounds checks. A panic invalidates the whole run.
#[panic_handler]
fn fail(_: &core::panic::PanicInfo<'_>) -> ! {
    unsafe extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}
