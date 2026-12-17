//! @ref LLP 0048.002#revision-before-timing — separately compiled Rust controls.
use std::arch::aarch64::*;

// Safe Rust candidate. The output slice sets the maximum iteration count.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn chunks(top: &[u8], bottom: &[u8], out: &mut [u8]) {
    assert_eq!(top.len(), 2 * out.len());
    assert_eq!(top.len(), bottom.len());
    for ((a, b), d) in top.chunks_exact(2).zip(bottom.chunks_exact(2)).zip(out) {
        *d = ((u16::from(a[0]) + u16::from(a[1]) + u16::from(b[0]) + u16::from(b[1]) + 2) >> 2)
            as u8;
    }
}

// Explicit intrinsics ceiling. Full-width array references cover each
// vector access. AArch64 Darwin includes Advanced SIMD.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn intrinsics(top: &[u8], bottom: &[u8], out: &mut [u8]) {
    assert_eq!(top.len(), 2 * out.len());
    assert_eq!(top.len(), bottom.len());
    let (a, ar) = top.as_chunks::<32>();
    let (b, br) = bottom.as_chunks::<32>();
    let (d, dr) = out.as_chunks_mut::<16>();
    for ((t, u), dst) in a.iter().zip(b).zip(d) {
        unsafe {
            let half = |i| {
                let x = vld1q_u8(t.as_ptr().add(i));
                let y = vld1q_u8(u.as_ptr().add(i));
                vrshrn_n_u16::<2>(vpadalq_u8(vpaddlq_u8(x), y))
            };
            vst1q_u8(dst.as_mut_ptr(), vcombine_u8(half(0), half(16)));
        }
    }
    if !dr.is_empty() {
        for ((a, b), d) in ar.chunks_exact(2).zip(br.chunks_exact(2)).zip(dr) {
            *d = ((u16::from(a[0]) + u16::from(a[1]) + u16::from(b[0]) + u16::from(b[1]) + 2) >> 2)
                as u8;
        }
    }
}
