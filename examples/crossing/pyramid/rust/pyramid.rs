//! Retain the four reduced images consecutively, level 1 first. Each is a
//! tightly packed row-major array of u32. The lengths are 64, 16, 4 and 1
//! times w*h/256 words. Both implementations use exactly this layout.
//!
//! # Safety of the C exports
//! The caller supplies ABI-valid slices (aligned, readable initialized
//! input, exclusive writable output, lengths in u32 words) and a separate
//! writable result. The output needs no prior initialization. Shape, lengths
//! and read coordinates are checked here before any array access.

#![no_std]

use core::{arch::aarch64::*, mem::MaybeUninit, slice};

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Read {
    pub ptr: *const u32,
    pub len: u32,
}

#[repr(C)]
pub struct Write {
    pub ptr: *mut u32,
    pub len: u32,
}

#[inline]
fn pixels(w: u32, h: u32, len: u32) -> Option<u32> {
    let n = w.checked_mul(h)?;
    ((w | h) & 15 == 0 && n != 0 && (n >> 8) * 85 == len).then_some(n)
}

type Pixel = [u8; 4];

#[inline]
fn reduce(a: &[Pixel; 2], b: &[Pixel; 2]) -> Pixel {
    core::array::from_fn(|c| {
        let top = u16::from(a[0][c]) + u16::from(a[1][c]);
        let bottom = u16::from(b[0][c]) + u16::from(b[1][c]);
        ((top + bottom + 2) / 4) as u8
    })
}

// Requires validated dimensions and lengths so every chunk is complete.
#[inline]
unsafe fn scalar<'a>(
    mut width: usize,
    mut src: &'a [Pixel],
    mut dst: &'a mut [MaybeUninit<Pixel>],
) -> bool {
    for _ in 0..4 {
        if width < 2 {
            return false;
        }
        let Some((level, rest)) = dst.split_at_mut_checked(src.len() / 4) else {
            return false;
        };
        for (rows, output) in src
            .chunks_exact(2 * width)
            .zip(level.chunks_exact_mut(width / 2))
        {
            let Some((top, bottom)) = rows.split_at_checked(width) else {
                return false;
            };
            let pairs = top.as_chunks::<2>().0.iter().zip(bottom.as_chunks::<2>().0);
            for ((a, b), word) in pairs.zip(output) {
                word.write(reduce(a, b));
            }
        }
        // At the start of each pass w,h are both even. Thus the loops
        // wrote every word in level. Only the disjoint suffix is writable.
        src = unsafe { level.assume_init_ref() };
        dst = rest;
        width /= 2;
    }
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn natural_make(
    w: u32,
    h: u32,
    src: Read,
    store: Write,
    result: *mut u32,
) -> u32 {
    let mut ok = pixels(w, h, store.len) == Some(src.len);
    unsafe {
        if ok {
            let input = slice::from_raw_parts(src.ptr.cast(), src.len as usize);
            let output = slice::from_raw_parts_mut(store.ptr.cast(), store.len as usize);
            ok = scalar(w as usize, input, output);
        }
        result.write(ok.into());
    }
    0
}

// Each row supplies four pixels. Put bytes of the same channel of
// adjacent pixels next to one another. Widening pairwise sum followed by
// pairwise accumulation gives eight independent u16 sums, at most 1020.
#[inline(always)]
unsafe fn table_pair(a: *const u32, b: *const u32) -> uint16x8_t {
    unsafe {
        let k = vld1q_u8([0, 4, 1, 5, 2, 6, 3, 7, 8, 12, 9, 13, 10, 14, 11, 15].as_ptr());
        let x = vqtbl1q_u8(vld1q_u8(a.cast()), k);
        let y = vqtbl1q_u8(vld1q_u8(b.cast()), k);
        vpadalq_u8(vpaddlq_u8(x), y)
    }
}

#[inline(always)]
unsafe fn quad(a: *const u32, b: *const u32) -> uint32x4_t {
    unsafe {
        let lo = table_pair(a, b);
        let hi = table_pair(a.add(4), b.add(4));
        // Round once per level with (sum + 2) >> 2, always at most 255.
        vreinterpretq_u32_u8(vrshrn_high_n_u16::<2>(vrshrn_n_u16::<2>(lo), hi))
    }
}

#[inline(always)]
unsafe fn tail(mut a: *const u32, mut b: *const u32, mut dst: *mut u32, n: usize) {
    unsafe {
        if n & 4 != 0 {
            let r = table_pair(a, b);
            vst1_u32(dst, vreinterpret_u32_u8(vrshrn_n_u16::<2>(r)));
            a = a.add(4);
            b = b.add(4);
            dst = dst.add(2);
        }
        if n & 2 != 0 {
            // Exactly two pixels left in each row. Sum vertically, then add
            // the two four-channel halves. Only the low pixel is stored.
            let p = vreinterpret_u8_u32(vld1_u32(a));
            let q = vreinterpret_u8_u32(vld1_u32(b));
            let r = vaddl_u8(p, q);
            let r = vaddq_u16(r, vextq_u16::<4>(r, r));
            let r = vreinterpret_u32_u8(vrshrn_n_u16::<2>(r));
            dst.write(vget_lane_u32::<0>(r));
        }
    }
}

// The caller checks all lengths. At every pass both dimensions are
// even. Consume two rows at a time. Each group of eight words per row
// yields four results, followed by a possible 4 and 2 word remainder.
// dst advances by exactly w*h/4. This freshly initialized level becomes
// the next source, separated from the remaining writable suffix.
#[inline(always)]
unsafe fn neon(mut w: usize, mut h: usize, mut src: *const u32, mut dst: *mut u32) {
    unsafe {
        for _ in 0..4 {
            let mut a = src;
            src = dst;
            for _ in 0..h / 2 {
                let b = a.add(w);
                let mut i = 0;

                while i < (w & !7) {
                    vst1q_u32(dst, quad(a.add(i), b.add(i)));
                    i += 8;
                    dst = dst.add(4);
                }
                tail(a.add(i), b.add(i), dst, w);
                dst = dst.add((w & 7) / 2);
                a = b.add(w);
            }
            w /= 2;
            h /= 2;
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned_make(
    w: u32,
    h: u32,
    src: Read,
    store: Write,
    result: *mut u32,
) -> u32 {
    let ok = pixels(w, h, store.len) == Some(src.len);
    unsafe {
        if ok {
            neon(w as usize, h as usize, src.ptr, store.ptr);
        }
        result.write(ok.into());
    }
    0
}

#[inline]
fn index(w: u32, h: u32, len: u32, level: u32, x: u32, y: u32) -> Option<usize> {
    let n = pixels(w, h, len)?;
    if !(1..=4).contains(&level) || x >= w >> level || y >= h >> level {
        return None;
    }
    // Suffix sizes starting at levels 1..4 are 85, 21, 5 and 1
    // units of w*h/256, obtained by shifting 340 by 2*level.
    let offset = len - ((340 >> (2 * level)) * (n >> 8));
    Some((offset + y * (w >> level) + x) as usize)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn natural_read(
    w: u32,
    h: u32,
    store: Read,
    level: u32,
    x: u32,
    y: u32,
    result: *mut u64,
) -> u32 {
    let pixel = index(w, h, store.len, level, x, y).and_then(|i| {
        let words = unsafe { slice::from_raw_parts(store.ptr, store.len as usize) };
        words.get(i).copied()
    });
    unsafe { result.write(pixel.map_or(u64::MAX, u64::from)) };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned_read(
    w: u32,
    h: u32,
    store: Read,
    level: u32,
    x: u32,
    y: u32,
    result: *mut u64,
) -> u32 {
    let pixel = index(w, h, store.len, level, x, y).map_or(u64::MAX, |i| {
        // In-bounds row-major index in the validated level.
        u64::from(unsafe { store.ptr.add(i).read() })
    });
    unsafe { result.write(pixel) };
    0
}
