//! @ref LLP 0048.003#comparison-plan — independent packed-stereo controls.
use std::arch::aarch64::*;

// Full signed numerators fit i32. Specialize the mode outside both loops.
#[inline(always)]
fn scalar<const CENTER: bool>(src: &[u32], dst: &mut [u32]) {
    for (&x, out) in src.iter().zip(dst) {
        let a = i32::from(x as i16);
        let b = i32::from((x >> 16) as i16);
        let (l, r) = if CENTER {
            (3 * a - b, 3 * b - a)
        } else {
            (3 * a + b, 3 * b + a)
        };
        *out = (l >> 2) as u32 & 65535 | ((r >> 2) as u32) << 16;
    }
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn safe(src: &[u32], dst: &mut [u32], mode: u32) -> u32 {
    if mode > 1 || src.len() != dst.len() {
        return 0;
    }
    if mode == 0 {
        scalar::<false>(src, dst)
    } else {
        scalar::<true>(src, dst)
    }
    1
}

// @ref LLP 0048.003#assessment — post-review control. Pair each
// sample with its neighbor without rearranging the buffer. The signed
// difference is halved before it is truncated to lane width.
#[cfg(halves)]
#[inline(always)]
fn simd<const CENTER: bool>(src: &[u32], dst: &mut [u32]) {
    let (src, rest) = src.as_chunks::<4>();
    let (dst, tail) = dst.as_chunks_mut::<4>();
    for (s, d) in src.iter().zip(dst) {
        // Each disjoint four-frame array covers exactly one 16-byte access.
        unsafe {
            let x = vld1q_s16(s.as_ptr().cast());
            let y = vrev32q_s16(x);
            let h = if CENTER {
                vhsubq_s16(x, y)
            } else {
                vhaddq_s16(x, y)
            };
            vst1q_s16(d.as_mut_ptr().cast(), vhaddq_s16(x, h));
        }
    }
    scalar::<CENTER>(rest, tail);
}

#[cfg(not(halves))]
use wide as simd;

#[cfg(any(not(halves), compare))]
// Native-endian packed L,R samples. Each load and store has two
// 8x16-bit vectors within a complete 32-byte chunk.
#[inline(always)]
pub(crate) fn wide<const CENTER: bool>(src: &[u32], dst: &mut [u32]) {
    let (src, rest) = src.as_chunks::<8>();
    let (dst, tail) = dst.as_chunks_mut::<8>();
    for (s, d) in src.iter().zip(dst) {
        unsafe {
            let int16x8x2_t(a, b) = vld2q_s16(s.as_ptr().cast());
            let half = |x, y| {
                let three = vmull_n_s16(x, 3);
                let sum = if CENTER {
                    vsubw_s16(three, y)
                } else {
                    vaddw_s16(three, y)
                };
                vshrn_n_s32::<2>(sum)
            };
            let mix = |x, y| {
                vcombine_s16(
                    half(vget_low_s16(x), vget_low_s16(y)),
                    half(vget_high_s16(x), vget_high_s16(y)),
                )
            };
            vst2q_s16(d.as_mut_ptr().cast(), int16x8x2_t(mix(a, b), mix(b, a)));
        }
    }
    scalar::<CENTER>(rest, tail);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn neon(src: &[u32], dst: &mut [u32], mode: u32) -> u32 {
    if mode > 1 || src.len() != dst.len() {
        return 0;
    }
    if mode == 0 {
        simd::<false>(src, dst)
    } else {
        simd::<true>(src, dst)
    }
    1
}
