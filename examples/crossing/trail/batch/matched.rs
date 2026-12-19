//! @ref LLP 0049.017.011#replacing-the-writer
//! Same two-input window and scalar fallback. As for Gale, permit the
//! optimizer to combine stores. Nothing observes the intermediate edits.
use super::gale::{fare, Edit, Read};
use core::slice;

// @ref LLP 0049.017.011#restoring-room-after-a-pop
#[cfg(compare_reopen)]
use super::renew::feed;

#[cfg(not(compare_reopen))]
#[inline(always)]
fn feed(edges: &[u32], trail: &mut [u32], mut n: usize) -> (usize, usize) {
    let mut i = 0;
    let limit = edges.len().min(trail.len() - n);
    // SAFETY: i <= limit and n + (limit - i) <= trail.len(). Each
    // iteration consumes at least as many inputs as it appends. Both
    // words fit before either load or store. Only read a nonempty top.
    while i + 2 <= limit {
        unsafe {
            let x = *edges.get_unchecked(i);
            let y = *edges.get_unchecked(i + 1);
            if n != 0 && *trail.get_unchecked(n - 1) == x {
                n -= 1;
                i += 1;
                continue;
            }
            *trail.get_unchecked_mut(n) = x;
            if x != y {
                *trail.get_unchecked_mut(n + 1) = y;
                n += 2;
            }
            i += 2;
        }
    }
    for &x in &edges[i..] {
        if n != 0 && trail[n - 1] == x {
            n -= 1;
        } else if n < trail.len() {
            trail[n] = x;
            n += 1;
        } else {
            break;
        }
        i += 1;
    }
    (i, n)
}

// SAFETY: the same initialized, disjoint views and result as paired.rs.
// The checks precede slice construction. A null empty view is legal.
#[inline(always)]
unsafe fn run<const FULL: bool>(r: Read, t: Edit, used: u32, out: *mut u64) -> u32 {
    let result = if t.len > 1_048_576 || used > t.len {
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
        let (i, n) = feed(edges, buf, used as usize);
        let hi = if FULL { fare(buf, n as u32) } else { i as u32 };
        (u64::from(hi) << 32) | n as u64
    };
    out.write(result);
    0
}

#[no_mangle]
pub unsafe extern "C" fn matched_feed(r: Read, t: Edit, used: u32, out: *mut u64) -> u32 {
    run::<false>(r, t, used, out)
}

#[no_mangle]
pub unsafe extern "C" fn matched_settle(
    r: Read,
    t: Edit,
    used: u32,
    _flag: u32,
    out: *mut u64,
) -> u32 {
    run::<true>(r, t, used, out)
}
