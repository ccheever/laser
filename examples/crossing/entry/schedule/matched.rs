// @ref LLP 0049.017.013.015#revised-trial
// Compiled after layout/controls.rs, with the same checked view adapter.
export!(matched_flowline, matched);

#[inline(always)]
unsafe fn matched(a: &mut [u32], b: &mut [u32], pos: u32) -> u32 {
    // Both views are exclusive, initialized and of the same length.
    // Every vector iteration consumes eight complete words.
    unsafe {
        let n = a.len();
        let mut i = 0;
        let x = a.as_mut_ptr();
        let y = b.as_mut_ptr();
        let mut result = pos;
        if n >= 8 {
            let mut base = vdupq_n_u32(pos);
            let zero = vdupq_n_u32(0);
            let ones = vdupq_n_u32(1);
            let last = vextq_u32::<1>(zero, ones);
            let two = vextq_u32::<2>(zero, ones);
            let three = vextq_u32::<3>(zero, ones);
            let prefix = |w| {
                let w = vmlaq_laneq_u32::<2>(w, last, w);
                let w = vmlaq_laneq_u32::<1>(w, two, w);
                vmlaq_laneq_u32::<0>(w, three, w)
            };
            while n - i >= 8 {
                let p = x.add(i);
                let q = y.add(i);
                let lo = vaddq_u32(vld1q_u32(p), vld1q_u32(q));
                let hi = vaddq_u32(vld1q_u32(p.add(4)), vld1q_u32(q.add(4)));
                vst1q_u32(p, lo);
                vst1q_u32(p.add(4), hi);
                let left = prefix(lo);
                let right = vmlaq_laneq_u32::<3>(prefix(hi), ones, left);
                vst1q_u32(q, vaddq_u32(base, left));
                vst1q_u32(q.add(4), vaddq_u32(base, right));
                base = vmlaq_laneq_u32::<3>(base, ones, right);
                i += 8;
            }
            result = vgetq_lane_u32::<3>(base);
        }
        while i < n {
            let w = x.add(i).read().wrapping_add(y.add(i).read());
            x.add(i).write(w);
            result = result.wrapping_add(w);
            y.add(i).write(result);
            i += 1;
        }
        result
    }
}
