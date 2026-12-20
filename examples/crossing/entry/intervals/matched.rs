// @ref LLP 0049.017.013.012#work-and-evidence
// Mirror the assembly's partition and overlapping reads. LLVM is
// free to choose instructions, branches, unrolling and registers.

/// # Safety
/// Both arrays have equal length and disjoint exclusive storage.
#[inline(always)]
unsafe fn schedule<const SHIFT: bool>(x: &mut [u32], y: &mut [u32], mut s: u32) -> u32 {
    let mut n = x.len();
    // Invariant: p and q each address n remaining pairs.
    let (mut p, mut q) = (x.as_mut_ptr(), y.as_mut_ptr());
    unsafe {
        if n >= 24 {
            let mut sums = [vdupq_n_u32(0); 4];
            sums[0] = vsetq_lane_u32::<0>(s, sums[0]);
            let mut block = || {
                for (j, sum) in sums.iter_mut().enumerate() {
                    let a = p.add(4 * j);
                    let b = q.add(4 * j);
                    let l = vld1q_u32(a);
                    let r = vld1q_u32(b);
                    *sum = vaddq_u32(*sum, l);
                    vst1q_u32(a, vaddq_u32(l, r));
                    vst1q_u32(b, vsubq_u32(l, r));
                }
                p = p.add(16);
                q = q.add(16);
            };
            while n >= 32 {
                block();
                block();
                n -= 32;
            }
            if n >= 16 {
                block();
                n -= 16;
            }
            s = vaddvq_u32(vaddq_u32(
                vaddq_u32(sums[0], sums[1]),
                vaddq_u32(sums[2], sums[3]),
            ));
            if n == 1 {
                let (a, b) = (*p, *q);
                *p = a.wrapping_add(b);
                *q = a.wrapping_sub(b);
                return s.wrapping_add(a);
            }
        }
        // Capture both inputs to every intersecting range before
        // the first store. Duplicate stores have identical values.
        let load = |i| (vld1q_u32(p.add(i)), vld1q_u32(q.add(i)));
        let save = |i, (a, b)| {
            vst1q_u32(p.add(i), vaddq_u32(a, b));
            vst1q_u32(q.add(i), vsubq_u32(a, b));
        };
        if n >= 8 {
            // 8..23. First eight, optional second eight, final eight.
            let j = if n >= 16 { 8 } else { 0 };
            let k = n - 8;
            let pos = [0, 4, j, j + 4, k, k + 4];
            let pairs = pos.map(load);
            let mut sum = vaddq_u32(pairs[0].0, pairs[1].0);
            let take = vdupq_n_u32(0u32.wrapping_sub((n >= 16) as u32));
            sum = vaddq_u32(sum, vandq_u32(take, vaddq_u32(pairs[2].0, pairs[3].0)));
            if SHIFT {
                let bits = vdup_n_u64(u64::MAX.wrapping_shr(8 * n as u32));
                let halves = vmovl_s8(vreinterpret_s8_u64(bits));
                let lo = vreinterpretq_u32_s32(vmovl_s16(vget_low_s16(halves)));
                let hi = vreinterpretq_u32_s32(vmovl_s16(vget_high_s16(halves)));
                sum = vaddq_u32(sum, vbicq_u32(pairs[4].0, lo));
                sum = vaddq_u32(sum, vbicq_u32(pairs[5].0, hi));
            } else {
                let skip = vdupq_n_u32(8 - (n as u32 & 7));
                for t in 0..2 {
                    let base = vld1q_u32([0, 1, 2, 3].as_ptr());
                    let idx = vaddq_u32(base, vdupq_n_u32(4 * t as u32));
                    sum = vaddq_u32(sum, vandq_u32(vcgeq_u32(idx, skip), pairs[4 + t].0));
                }
            }
            for (i, pair) in pos.into_iter().zip(pairs) {
                save(i, pair);
            }
            return s.wrapping_add(vaddvq_u32(sum));
        }
        if n >= 4 {
            let k = n - 4;
            let (a, b) = (load(0), load(k));
            let tail = if SHIFT {
                let bits = vdup_n_u64(u64::MAX.wrapping_shr(16 * n as u32));
                vbicq_u32(
                    b.0,
                    vreinterpretq_u32_s32(vmovl_s16(vreinterpret_s16_u64(bits))),
                )
            } else {
                let lane = vld1q_u32([0, 1, 2, 3].as_ptr());
                vandq_u32(b.0, vcgeq_u32(lane, vdupq_n_u32(4 - k as u32)))
            };
            let sum = vaddq_u32(a.0, tail);
            save(0, a);
            save(k, b);
            return s.wrapping_add(vaddvq_u32(sum));
        }
        if n != 0 {
            let pos = [0, n - 1, (n - 1) / 2];
            let pairs = pos.map(|i| (*p.add(i), *q.add(i)));
            for (t, (i, (a, b))) in pos.into_iter().zip(pairs).enumerate() {
                if t < n {
                    s = s.wrapping_add(a);
                }
                *p.add(i) = a.wrapping_add(b);
                *q.add(i) = a.wrapping_sub(b);
            }
        }
        s
    }
}
adapter!(schedule_twist, schedule::<false>);
adapter!(shift_twist, schedule::<true>);

// Identical partition in safe Rust. Keep bounds checks wherever
// the compiler cannot recover the equal-length invariant.
#[inline(always)]
fn safe_schedule(x: &mut [u32], y: &mut [u32], mut s: u32) -> u32 {
    let (mut x, mut y) = (x, y);
    if x.len() >= 24 {
        let (a, r) = x.as_chunks_mut::<16>();
        let (b, t) = y.as_chunks_mut::<16>();
        let mut sums = [0u32; 16];
        sums[0] = s;
        let mut block = |l: &mut [u32; 16], h: &mut [u32; 16]| {
            for i in 0..16 {
                let (u, v) = (l[i], h[i]);
                sums[i] = sums[i].wrapping_add(u);
                l[i] = u.wrapping_add(v);
                h[i] = u.wrapping_sub(v);
            }
        };
        let (left, last) = a.as_chunks_mut::<2>();
        let (right, end) = b.as_chunks_mut::<2>();
        for (l, h) in left.iter_mut().zip(right) {
            block(&mut l[0], &mut h[0]);
            block(&mut l[1], &mut h[1]);
        }
        if let ([l], [h]) = (last, end) {
            block(l, h);
        }
        s = sums.into_iter().fold(0u32, u32::wrapping_add);
        (x, y) = (r, t);
    }
    let n = x.len();
    if n == 0 {
        return s;
    }
    if n == 1 {
        return twist_impl(x, y, s);
    }
    #[inline(always)]
    fn tail<const N: usize>(x: &mut [u32], y: &mut [u32], mut s: u32, idx: [usize; N]) -> u32 {
        let n = x.len();
        let samples = idx.map(|i| (x[i], y[i]));
        for (slot, (i, (l, h))) in idx.into_iter().zip(samples).enumerate() {
            let keep = match N {
                24 => slot < 8 || (slot < 16 && n >= 16) || slot >= 24 - n % 8,
                8 => slot < 4 || slot >= 12 - n,
                _ => slot < n,
            };
            if keep {
                s = s.wrapping_add(l);
            }
            x[i] = l.wrapping_add(h);
            y[i] = l.wrapping_sub(h);
        }
        s
    }
    if n >= 8 {
        let middle = if n >= 16 { 8 } else { 0 };
        let pos = std::array::from_fn(|j| [0, middle, n - 8][j / 8] + j % 8);
        tail::<24>(x, y, s, pos)
    } else if n >= 4 {
        tail::<8>(x, y, s, [0, 1, 2, 3, n - 4, n - 3, n - 2, n - 1])
    } else {
        tail(x, y, s, [0, n - 1, (n - 1) / 2])
    }
}
adapter!(safe_twist, safe_schedule);
