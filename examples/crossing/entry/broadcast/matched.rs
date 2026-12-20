// @ref LLP 0049.017.013.014#review-before-timing
// Included after the four frozen Rust controls. Match the local scans
// and their carry dependency. LLVM chooses the instructions.
export!(matched_flowline, matched);

#[inline(always)]
unsafe fn matched(a: &mut [u32], b: &mut [u32], pos: u32) -> u32 {
    let mut i = 0;
    let n = a.len();
    let x = a.as_mut_ptr();
    let y = b.as_mut_ptr();
    // The adapter supplies two disjoint initialized prefixes of length
    // n. Snapshot every input for an overlapping tail before its stores.
    unsafe {
        let mut s = pos;
        if n >= 64 {
            let mut base = vdupq_n_u32(pos);
            #[cfg(tree_trial)]
            while n - i >= 16 {
                let p = x.add(i);
                let q = y.add(i);
                let block = |j| vaddq_u32(vld1q_u32(p.add(j)), vld1q_u32(q.add(j)));
                let (a, b, c, d) = (block(0), block(4), block(8), block(12));
                vst1q_u32(p, a);
                vst1q_u32(p.add(4), b);
                vst1q_u32(p.add(8), c);
                vst1q_u32(p.add(12), d);
                let (a, b, c, d) = (scan(a), scan(b), scan(c), scan(d));
                let last = |x| vdupq_laneq_u32::<3>(x);
                let left = vaddq_u32(last(a), last(b));
                let right = vaddq_u32(last(c), last(d));
                let mid = vaddq_u32(base, left);
                vst1q_u32(q, vaddq_u32(base, a));
                vst1q_u32(q.add(4), vaddq_u32(base, vaddq_u32(last(a), b)));
                vst1q_u32(q.add(8), vaddq_u32(mid, c));
                vst1q_u32(q.add(12), vaddq_u32(mid, vaddq_u32(last(c), d)));
                base = vaddq_u32(base, vaddq_u32(left, right));
                i += 16;
            }
            #[cfg(not(tree_trial))]
            while n - i >= 8 {
                let p = x.add(i);
                let q = y.add(i);
                let lo = vaddq_u32(vld1q_u32(p), vld1q_u32(q));
                let hi = vaddq_u32(vld1q_u32(p.add(4)), vld1q_u32(q.add(4)));
                vst1q_u32(p, lo);
                vst1q_u32(p.add(4), hi);
                let left = scan(lo);
                let right = vaddq_u32(scan(hi), vdupq_laneq_u32::<3>(left));
                vst1q_u32(q, vaddq_u32(left, base));
                vst1q_u32(q.add(4), vaddq_u32(right, base));
                base = vaddq_u32(base, vdupq_laneq_u32::<3>(right));
                i += 8;
            }
            s = vgetq_lane_u32::<3>(base);
        }
        while n - i >= 8 {
            let w = vaddq_u32(vld1q_u32(x.add(i)), vld1q_u32(y.add(i)));
            vst1q_u32(x.add(i), w);
            let prefix = scan(w);
            vst1q_u32(y.add(i), vaddq_u32(prefix, vdupq_n_u32(s)));
            s = s.wrapping_add(vgetq_lane_u32::<3>(prefix));
            i += 4;
        }
        if n - i < 4 {
            for j in i..n {
                let value = x.add(j).read().wrapping_add(y.add(j).read());
                x.add(j).write(value);
                s = s.wrapping_add(value);
                y.add(j).write(s);
            }
            return s;
        }
        let w = vaddq_u32(vld1q_u32(x.add(n - 4)), vld1q_u32(y.add(n - 4)));
        let mut first = [0u32; 3];
        for j in 0..3 {
            first[j] = x.add(i + j).read().wrapping_add(y.add(i + j).read());
        }
        let mut sums = [s; 4];
        for j in 0..3 {
            sums[j + 1] = sums[j].wrapping_add(first[j]);
            x.add(i + j).write(first[j]);
            y.add(i + j).write(sums[j + 1]);
        }
        // The last four start after zero through three scalar widths.
        let first_pair = if n - i < 5 { s } else { sums[1] };
        let last_pair = if n - i < 7 { sums[2] } else { sums[3] };
        let before = if n - i < 6 { first_pair } else { last_pair };
        let end = vaddq_u32(scan(w), vdupq_n_u32(before));
        vst1q_u32(x.add(n - 4), w);
        vst1q_u32(y.add(n - 4), end);
        vgetq_lane_u32::<3>(end)
    }
}
