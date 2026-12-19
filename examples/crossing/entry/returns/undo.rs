// @ref LLP 0049.017.013.009#revision-for-implementation
#[inline(always)]
fn inverse(x: &mut [u32], y: &mut [u32], mut s: u32) -> u32 {
    for (now, change) in x.iter_mut().zip(y) {
        let old = now.wrapping_sub(*change);
        *change = *now;
        *now = old;
        s = s.wrapping_add(old);
    }
    s
}

#[inline(always)]
fn recover<const V: usize, const TREE: bool>(x: &mut [u32], y: &mut [u32], s: u32) -> u32 {
    let n = x.len() / (4 * V) * (4 * V);
    // The shared adapter passes equal disjoint initialized spans.
    // Only full blocks run here, with V positive and TREE used for V=4.
    let total = unsafe {
        let zero = vdupq_n_u32(0);
        let mut sums = [zero; V];
        for i in (0..n).step_by(4 * V) {
            let mut chunk = |j: usize| {
                let p = x.as_mut_ptr().add(i + 4 * j);
                let q = y.as_mut_ptr().add(i + 4 * j);
                let now = vld1q_u32(p);
                let old = vsubq_u32(now, vld1q_u32(q));
                vst1q_u32(q, now);
                vst1q_u32(p, old);
                old
            };
            if TREE {
                let lo = vaddq_u32(chunk(0), chunk(1));
                let hi = vaddq_u32(chunk(2), chunk(3));
                sums[0] = vaddq_u32(sums[0], vaddq_u32(lo, hi));
            } else {
                for (j, sum) in sums.iter_mut().enumerate() {
                    *sum = vaddq_u32(*sum, chunk(j));
                }
            }
        }
        let sum = sums.into_iter().fold(zero, |a, b| vaddq_u32(a, b));
        s.wrapping_add(vaddvq_u32(sum))
    };
    inverse(&mut x[n..], &mut y[n..], total)
}
adapter!(iterator_undo, inverse);
adapter!(four_undo, recover::<1, false>);
adapter!(eight_undo, recover::<2, false>);
adapter!(sixteen_undo, recover::<4, false>);
adapter!(thirtytwo_undo, recover::<8, false>);
adapter!(matched_undo, recover::<4, true>);
