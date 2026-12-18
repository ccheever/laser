//! @ref LLP 0050.001.008#second-review
//! Safe Rust substitution control. Retaining a call is an optional demand.
use std::hint::black_box;

#[cfg_attr(retained, inline(never))]
#[unsafe(no_mangle)]
pub fn second_limit(value: u32, limit: u32) -> u32 {
    #[cfg(countdown)]
    {
        let mut n = value;
        while n > limit {
            n -= 1;
        }
        n
    }
    #[cfg(not(countdown))]
    value.min(limit)
}

#[inline(never)]
#[unsafe(no_mangle)]
pub fn consume(a: u32, b: u32, cells: &mut [u32; 3], c: u32) {
    cells[0] = a.min(b);
    #[cfg(not(bypass))]
    let y = second_limit(cells[0], c);
    #[cfg(bypass)]
    let y = cells[0].min(c);
    cells[1] = y;
    cells[2] = y & 1;
}

fn main() {
    // Keep the worker present even for the bypass.
    black_box(second_limit as fn(u32, u32) -> u32);
    let values = [0, 1, 2, 5, 6, 7, 8, 9, 31, 255, 0x80000000, u32::MAX];
    for a in values {
        for b in values {
            for c in values {
                if cfg!(countdown) && a.min(b) > 255 && a.min(b) > c {
                    continue;
                }
                let mut out = [51, 52, 53, 54, 55];
                consume(a, b, (&mut out[1..4]).try_into().unwrap(), c);
                let x = if a < b { a } else { b };
                let y = if x < c { x } else { c };
                assert_eq!(out, [51, x, y, y % 2, 55]);
            }
        }
    }
}
