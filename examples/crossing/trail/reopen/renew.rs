//! @ref LLP 0049.017.011#restoring-room-after-a-pop
//! Same absolute window policy and scalar fallback as the new K writers.
#[inline(always)]
pub fn feed(edges: &[u32], trail: &mut [u32], mut n: usize) -> (usize, usize) {
    assert!(n <= trail.len());
    let mut i = 0;
    let mut limit = edges.len().min(trail.len() - n);
    loop {
        // SAFETY: i <= limit <= edges.len() and n + (limit - i) <= trail.len().
        // Two pushes preserve that invariant without changing the limit.
        // All other successful paths recompute it. The initial guard
        // establishes n <= trail.len(). The sizes and their sum fit in
        // usize since each u32 slice occupies at most isize::MAX bytes.
        if i + 2 <= limit {
            unsafe {
                let x = *edges.get_unchecked(i);
                let y = *edges.get_unchecked(i + 1);
                if n != 0 && *trail.get_unchecked(n - 1) == x {
                    n -= 1;
                    i += 1;
                } else {
                    *trail.get_unchecked_mut(n) = x;
                    i += 2;
                    if x != y {
                        *trail.get_unchecked_mut(n + 1) = y;
                        n += 2;
                        continue;
                    }
                }
            }
        } else {
            let Some(&x) = edges.get(i) else { break };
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
        limit = edges.len().min(i + (trail.len() - n));
    }
    (i, n)
}
