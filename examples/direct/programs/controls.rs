//! @ref LLP 0048.004#revision — independent non-inlined Rust controls.
//! Callers give disjoint borrows. All SIMD accesses have complete chunks.
#[cfg(stereo)]
#[path = "../stereo/controls.rs"]
mod audio;

#[cfg(stereo)]
pub use audio::{neon, safe};

#[cfg(stereo)]
#[inline(never)]
#[unsafe(no_mangle)]
pub fn alternate(src: &[u32], dst: &mut [u32], mode: u32) -> u32 {
    if mode > 1 || src.len() != dst.len() {
        return 0;
    }
    if mode == 0 {
        audio::wide::<false>(src, dst)
    } else {
        audio::wide::<true>(src, dst)
    }
    1
}

#[cfg(stereo)]
#[inline(never)]
#[unsafe(no_mangle)]
pub fn arithmetic(src: &[u32], dst: &mut [u32], mode: u32) -> u32 {
    if mode > 1 || src.len() != dst.len() {
        return 0;
    }
    let half = |x: i32, y: i32| (x + ((if mode == 0 { x + y } else { x - y }) >> 1)) >> 1;
    for (&p, d) in src.iter().zip(dst) {
        let (l, r) = (p as i16 as i32, (p >> 16) as i16 as i32);
        *d = (half(l, r) as u32 & 65535) | ((half(r, l) as u32) << 16);
    }
    1
}

#[cfg(not(stereo))]
mod tiles {
    use std::arch::aarch64::*;
    #[inline(always)]
    fn run<const METHOD: usize>(src: &[u32], dst: &mut [u32]) -> u32 {
        if src.len() != dst.len() || src.len() % 16 != 0 {
            return 0;
        }
        for (a, d) in src
            .as_chunks::<16>()
            .0
            .iter()
            .zip(dst.as_chunks_mut::<16>().0)
        {
            if METHOD == 0 {
                for i in 0..4 {
                    for j in 0..4 {
                        d[4 * j + i] = a[4 * i + j];
                    }
                }
                continue;
            }
            // Four complete rows in a, exclusive complete tile in d.
            unsafe {
                let s = a.as_ptr();
                let out = d.as_mut_ptr();
                if METHOD == 1 {
                    let uint32x4x4_t(x, y, z, w) = vld4q_u32(s);
                    vst1q_u32(out, x);
                    vst1q_u32(out.add(4), y);
                    vst1q_u32(out.add(8), z);
                    vst1q_u32(out.add(12), w);
                    continue;
                }
                let x = vld1q_u32(s);
                let y = vld1q_u32(s.add(4));
                let z = vld1q_u32(s.add(8));
                let w = vld1q_u32(s.add(12));
                let bits = |x| vreinterpretq_u64_u32(x);
                if METHOD == 2 {
                    let lo = uint64x2x2_t(bits(vzip1q_u32(x, y)), bits(vzip1q_u32(z, w)));
                    let hi = uint64x2x2_t(bits(vzip2q_u32(x, y)), bits(vzip2q_u32(z, w)));
                    vst2q_u64(out.cast(), lo);
                    vst2q_u64(out.add(8).cast(), hi);
                } else {
                    let l = bits(vtrn1q_u32(x, y));
                    let r = bits(vtrn2q_u32(x, y));
                    let m = bits(vtrn1q_u32(z, w));
                    let n = bits(vtrn2q_u32(z, w));
                    vst1q_u64(out.cast(), vzip1q_u64(l, m));
                    vst1q_u64(out.add(4).cast(), vzip1q_u64(r, n));
                    vst1q_u64(out.add(8).cast(), vzip2q_u64(l, m));
                    vst1q_u64(out.add(12).cast(), vzip2q_u64(r, n));
                }
            }
        }
        1
    }
    macro_rules! arm {
        ($name:ident, $n:literal) => {
            #[inline(never)]
            #[unsafe(no_mangle)]
            pub fn $name(a: &[u32], d: &mut [u32], _: u32) -> u32 {
                run::<$n>(a, d)
            }
        };
    }
    arm!(safe, 0);
    arm!(neon, 1);
    arm!(alternate, 2);
    arm!(arithmetic, 3);
}
#[cfg(not(stereo))]
pub use tiles::*;
