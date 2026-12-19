//! @ref LLP 0049.017.011#carrying-state-through-blocks
//! The matched writer and Gale with both writes on double cancellation.
use super::gale::{fare, Edit, Read};
use core::slice;

include!(env!("TRAIL_RETAINED"));

#[inline(always)]
fn feed<const STEP: bool>(edges: &[u32], trail: &mut [u32], mut n: usize) -> (usize, usize) {
    let limit = edges.len().min(trail.len() - n);
    let mut i = 0;
    let mut top = if n == 0 { 0 } else { trail[n - 1] };
    let p = trail.as_mut_ptr();
    // SAFETY: i <= limit and n + (limit - i) <= trail.len(). Every
    // iteration consumes at least as many inputs as it appends. Read
    // the prior top only after establishing a nonempty live prefix.
    while i + 4 <= limit {
        unsafe {
            let x = *edges.get_unchecked(i);
            let y = *edges.get_unchecked(i + 1);
            let z = *edges.get_unchecked(i + 2);
            let r = *edges.get_unchecked(i + 3);
            if n != 0 && top == x {
                n -= 1;
                i += 1;
                if n != 0 {
                    top = *p.add(n - 1);
                }
            } else if x == y {
                p.add(n).write(x);
                i += 2;
                if z == r && (n == 0 || top != z) {
                    p.add(n).write(z);
                    i += 2;
                }
            } else {
                p.add(n).write(x);
                p.add(n + 1).write(y);
                n += 2;
                i += 2;
                top = y;
                // @ref LLP 0049.017.011#forwarding-facts-through-edits
                if STEP && y == z {
                    i += 1;
                    n -= 1;
                    top = x;
                } else if y != z && z != r {
                    p.add(n).write(z);
                    p.add(n + 1).write(r);
                    n += 2;
                    i += 2;
                    top = r;
                }
            }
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

// SAFETY: identical C ABI to the other Rust controls, with disjoint
// initialized storage. Construct no slices from a null pointer.
#[inline(always)]
unsafe fn run<const FULL: bool, const RETAINED: bool, const STEP: bool>(
    r: Read,
    t: Edit,
    used: u32,
    out: *mut u64,
) -> u32 {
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
        let (i, n) = if RETAINED {
            let packet = feed_inner(edges, buf, used as usize);
            ((packet >> 32) as usize, packet as u32 as usize)
        } else {
            feed::<STEP>(edges, buf, used as usize)
        };
        let hi = if FULL { fare(buf, n as u32) } else { i as u32 };
        (u64::from(hi) << 32) | n as u64
    };
    out.write(result);
    0
}

macro_rules! export {
    ($writer:ident, $client:ident, $retained:literal, $step:literal) => {
        #[no_mangle]
        pub unsafe extern "C" fn $writer(r: Read, t: Edit, used: u32, out: *mut u64) -> u32 {
            run::<false, $retained, $step>(r, t, used, out)
        }

        #[no_mangle]
        pub unsafe extern "C" fn $client(
            r: Read,
            t: Edit,
            used: u32,
            _: u32,
            out: *mut u64,
        ) -> u32 {
            run::<true, $retained, $step>(r, t, used, out)
        }
    };
}
export!(four_feed, four_settle, false, false);
export!(retained_feed, retained_settle, true, false);
#[cfg(compare_step)]
export!(matched_feed, matched_settle, false, true);
