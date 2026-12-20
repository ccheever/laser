// @ref LLP 0049.017.013.011#experiment
// Match the four-word body and overlapping final windows, and try
// the opposite order with the variable prefix before the full groups.
/// # Safety
/// Called only by adapter! with two disjoint views of equal length.
#[inline(always)]
unsafe fn overlapping<const FRONT: bool, const LANES: usize>(
    x: &mut [u32],
    y: &mut [u32],
    mut s: u32,
) -> u32 {
    let n = x.len();
    if n < 4 {
        return scalar::<false>(x, y, s);
    }
    let k = (n - 4) % 4;
    let start = if FRONT { 0 } else { n - 4 - k };
    // The adapter supplies disjoint mutable slices of equal length.
    // start+k+4 <= n. Read both copies before writing either, even
    // for k=0. Only the first k lanes contribute from the first load.
    unsafe {
        let a = x.as_mut_ptr();
        let b = y.as_mut_ptr();
        let one = vdupq_n_u32(1);
        let zero = vdupq_n_u32(0);
        let mut acc = [zero; LANES];
        let chunk = |j| {
            let old = vld1q_u32(a.add(j));
            let live = vld1q_u32(b.add(j));
            let d = vsubq_u32(live, old);
            vst1q_u32(a.add(j), live);
            vst1q_u32(b.add(j), d);
            vbicq_u32(one, vceqq_u32(d, zero))
        };
        let mut i = 0;
        // start is a multiple of four. For LANES=0 match Window
        // with one horizontal reduction per quad before the tail.
        if LANES > 0 {
            while start - i >= LANES * 4 {
                for count in &mut acc {
                    *count = vaddq_u32(*count, chunk(i));
                    i += 4;
                }
            }
        }
        while i < start {
            let v = chunk(i);
            if let Some(slot) = acc.first_mut() {
                *slot = vaddq_u32(*slot, v);
            } else {
                s = s.wrapping_add(vaddvq_u32(v));
            }
            i += 4;
        }
        let old = vld1q_u32(a.add(start));
        let prior = vld1q_u32(a.add(start + k));
        let live = vld1q_u32(b.add(start));
        let next = vld1q_u32(b.add(start + k));
        let x0 = vsubq_u32(live, old);
        let x1 = vsubq_u32(next, prior);
        vst1q_u32(a.add(start), live);
        vst1q_u32(b.add(start), x0);
        vst1q_u32(a.add(start + k), next);
        vst1q_u32(b.add(start + k), x1);
        let ids = vld1q_u32([0, 1, 2, 3].as_ptr());
        let only = vandq_u32(one, vcgtq_u32(vdupq_n_u32(k as u32), ids));
        let counts = vaddq_u32(
            vbicq_u32(only, vceqq_u32(x0, zero)),
            vbicq_u32(one, vceqq_u32(x1, zero)),
        );
        let total = acc.into_iter().fold(counts, |l, r| vaddq_u32(l, r));
        s = s.wrapping_add(vaddvq_u32(total));
    }
    if FRONT {
        // n >= 4 and k = (n - 4) mod 4, so 4+k <= n in both views.
        unsafe {
            vectors::<4>(
                x.get_unchecked_mut(4 + k..),
                y.get_unchecked_mut(4 + k..),
                s,
            )
        }
    } else {
        s
    }
}
adapter!(overlap_delta, overlapping::<false, 0>);
adapter!(deferred_delta, overlapping::<false, 1>);
adapter!(parallel_delta, overlapping::<false, 4>);
adapter!(front_delta, overlapping::<true, 0>);

#[inline(always)]
fn twist_impl(x: &mut [u32], y: &mut [u32], mut sum: u32) -> u32 {
    for (a, b) in x.iter_mut().zip(y) {
        let old = *a;
        *a = old.wrapping_add(*b);
        *b = old.wrapping_sub(*b);
        sum = sum.wrapping_add(old);
    }
    sum
}
adapter!(rust_twist, twist_impl);

/// Match Twist's four elements followed by two overlapping pairs.
///
/// # Safety
/// Called only by adapter! with disjoint views of equal length.
#[inline(always)]
unsafe fn pairs(x: &mut [u32], y: &mut [u32], mut sum: u32) -> u32 {
    let n = x.len();
    let mut i = 0;
    while n - i >= 5 {
        // The loop test leaves room for all four in both views.
        sum = unsafe {
            twist_impl(
                x.get_unchecked_mut(i..i + 4),
                y.get_unchecked_mut(i..i + 4),
                sum,
            )
        };
        i += 4;
    }
    if n - i < 2 {
        // i never exceeds n and the adapter supplies equal lengths.
        return unsafe { twist_impl(x.get_unchecked_mut(i..), y.get_unchecked_mut(i..), sum) };
    }
    let j = n - 2;
    // Both i and j have at least two elements remaining. Snapshot
    // all four values on both sides before either pair is changed.
    let indices = [i, i + 1, j, j + 1];
    let a = indices.map(|p| unsafe { *x.get_unchecked(p) });
    let b = indices.map(|p| unsafe { *y.get_unchecked(p) });
    for (k, pos) in indices.into_iter().enumerate() {
        unsafe {
            *x.get_unchecked_mut(pos) = a[k].wrapping_add(b[k]);
            *y.get_unchecked_mut(pos) = a[k].wrapping_sub(b[k]);
        }
    }
    sum = sum.wrapping_add(a[0].wrapping_add(a[1]));
    if n - i == 4 {
        sum = sum.wrapping_add(a[2]);
    }
    if n - i > 2 {
        sum = sum.wrapping_add(a[3]);
    }
    sum
}

/// # Safety
/// Both views have the same length, as provided by adapter!.
#[inline(always)]
unsafe fn simd_twist(x: &mut [u32], y: &mut [u32], sum: u32) -> u32 {
    let n = x.len() / 16 * 16;
    // Every group contains four complete vectors from each array.
    let s = unsafe {
        let zero = vdupq_n_u32(0);
        let mut lanes = [zero; 4];
        for i in (0..n).step_by(16) {
            for (q, part) in lanes.iter_mut().enumerate() {
                let a = x.as_mut_ptr().add(i + 4 * q);
                let b = y.as_mut_ptr().add(i + 4 * q);
                let l = vld1q_u32(a);
                let r = vld1q_u32(b);
                *part = vaddq_u32(*part, l);
                vst1q_u32(a, vaddq_u32(l, r));
                vst1q_u32(b, vsubq_u32(l, r));
            }
        }
        let total = lanes.into_iter().fold(zero, |l, r| vaddq_u32(l, r));
        sum.wrapping_add(vaddvq_u32(total))
    };
    twist_impl(&mut x[n..], &mut y[n..], s)
}

adapter!(pairs_twist, pairs);
adapter!(vector_twist, simd_twist);

core::arch::global_asm!(concat!(
    ".text\n.p2align 6\n.globl _expert_twist\n.no_dead_strip _expert_twist\n_expert_twist:\n",
    include_str!("expert.s")
));
