//! @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
//! Same absolute window policy and scalar fallback as the new K writers.
#[inline(always)]
pub fn feed(edges: &[u32], trail: &mut [u32], mut n: usize) -> (usize, usize) {
    assert!(n <= trail.len());
    let mut i = 0;
    let mut limit = edges.len().min(trail.len() - n);
    loop {
        // SAFETY: n <= trail.len(), i <= edges.len(), and
        // limit = min(edges.len(), i + (trail.len() - n)). Two inputs
        // and slots fit below this end. Even a scalar push needs i < limit.
        // Pushes preserve it. Pops and cancellations add two before clipping.
        // Each u32 slice occupies at most isize::MAX bytes, so the sums fit.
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
                i += 1;
                continue;
            } else {
                break;
            }
            i += 1;
        }
        limit = edges.len().min(limit + 2);
    }
    (i, n)
}
