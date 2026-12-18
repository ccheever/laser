//! Four independent inclusive prefix sums. Channel c of (x,y) occupies
//! table[4 * (y * w + x) + c], including the first row and column.
//!
//! # Safety of all external functions
//! Input arrays are valid for shared reads. Write arrays and results are
//! valid for exclusive writes. All are aligned for their element type and
//! non-null even at length zero. Lengths are element counts. No previously
//! initialized value is required in a destination, including on failure.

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

impl Read {
    unsafe fn words(&self) -> &[u32] {
        unsafe { slice::from_raw_parts(self.ptr, self.len as usize) }
    }
}

#[inline]
fn valid_image(w: u32, h: u32, len: u32) -> bool {
    let pixels = u64::from(w) * u64::from(h);
    w != 0 && h != 0 && pixels <= 0x3fff_ffff && 4 * pixels == u64::from(len)
}

#[inline]
fn valid_row(row: Read, prev: Read, dst: &Write) -> bool {
    prev.len == dst.len && 4 * u64::from(row.len) == u64::from(prev.len)
}

// Natural Rust uses one running sum per byte in increasing channel order.
// A first row is the same scan with zero previous sums.
type Pixel = [u32; 4];
type Output = [MaybeUninit<u32>; 4];

#[inline]
fn scan(row: &[u32], prev: impl Iterator<Item = Pixel>, dst: &mut [Output]) {
    let mut acc = [0u32; 4];
    for ((px, above), out) in row.iter().zip(prev).zip(dst) {
        let bytes = px.to_le_bytes();
        for c in 0..4 {
            acc[c] = acc[c].wrapping_add(u32::from(bytes[c]));
            out[c].write(acc[c].wrapping_add(above[c]));
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn natural_extend(
    row: Read,
    prev: Read,
    dst: Write,
    result: *mut u32,
) -> u32 {
    let valid = valid_row(row, prev, &dst);
    unsafe {
        if valid {
            let dst = slice::from_raw_parts_mut(dst.ptr.cast::<Output>(), row.len as usize);
            scan(
                row.words(),
                prev.words().as_chunks::<4>().0.iter().copied(),
                dst,
            );
        }
        result.write(valid.into());
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn natural_construct(
    w: u32,
    h: u32,
    src: Read,
    table: Write,
    result: *mut u32,
) -> u32 {
    let valid = valid_image(w, h, table.len) && src.len == w * h;
    unsafe {
        if valid {
            let width = w as usize;
            let mut above: Option<&[Pixel]> = None;
            let output = slice::from_raw_parts_mut(table.ptr.cast::<Output>(), src.len as usize);
            for (row, dst) in src
                .words()
                .chunks_exact(width)
                .zip(output.chunks_exact_mut(width))
            {
                if let Some(prev) = above {
                    scan(row, prev.iter().copied(), dst);
                } else {
                    scan(row, core::iter::repeat([0; 4]), dst);
                }
                // All width records in this disjoint row were just initialized.
                above = Some(slice::from_raw_parts(dst.as_ptr().cast::<Pixel>(), width));
            }
        }
        result.write(valid.into());
    }
    0
}

// One AArch64 vector holds the four sums for a pixel. Each byte lookup
// expands a packed pixel into little-endian u32 lanes. Index 255 gives
// zero in the high three bytes. No alignment stronger than u32 is needed.
#[inline(always)]
fn expand<const I: u8>(pixels: uint8x16_t) -> uint32x4_t {
    const Z: u8 = 255;
    let offsets = [I, Z, Z, Z, I + 1, Z, Z, Z, I + 2, Z, Z, Z, I + 3, Z, Z, Z];
    unsafe { vreinterpretq_u32_u8(vqtbl1q_u8(pixels, vld1q_u8(offsets.as_ptr()))) }
}

#[inline(always)]
unsafe fn store<const FIRST: bool>(prefix: uint32x4_t, prev: *const u32, dst: *mut u32, i: usize) {
    unsafe {
        let sum = if FIRST {
            prefix
        } else {
            vaddq_u32(prefix, vld1q_u32(prev.add(i)))
        };
        vst1q_u32(dst.add(i), sum);
    }
}

// Add small pixel values in 16-bit lanes. A partial sum of at most
// four zero-extended bytes fits in the low 16 bits of each u32 lane.
#[inline(always)]
fn small(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
    unsafe {
        vreinterpretq_u32_u16(vaddq_u16(
            vreinterpretq_u16_u32(a),
            vreinterpretq_u16_u32(b),
        ))
    }
}

#[inline(always)]
unsafe fn neon<const FIRST: bool>(w: usize, src: *const u32, prev: *const u32, dst: *mut u32) {
    unsafe {
        let mut acc = vdupq_n_u32(0);
        let mut x = 0;
        while x + 4 <= w {
            let pixels = vreinterpretq_u8_u32(vld1q_u32(src.add(x)));
            let a = expand::<0>(pixels);
            let b = expand::<4>(pixels);
            let c = expand::<8>(pixels);
            let d = expand::<12>(pixels);
            let p = vaddq_u32(acc, a);
            // Only the fourth sum carries to the next group. Keep these
            // byte sums narrow so LLVM does not reassemble a serial scan.
            let ab = small(a, b);
            let q = vaddq_u32(acc, ab);
            let r = vaddq_u32(q, c);
            acc = vaddq_u32(acc, small(ab, small(c, d)));
            store::<FIRST>(p, prev, dst, x * 4);
            store::<FIRST>(q, prev, dst, x * 4 + 4);
            store::<FIRST>(r, prev, dst, x * 4 + 8);
            store::<FIRST>(acc, prev, dst, x * 4 + 12);
            x += 4;
        }
        while x < w {
            let pixel = vreinterpretq_u8_u32(vld1q_dup_u32(src.add(x)));
            acc = vaddq_u32(acc, expand::<0>(pixel));
            store::<FIRST>(acc, prev, dst, x * 4);
            x += 1;
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned_extend(row: Read, prev: Read, dst: Write, result: *mut u32) -> u32 {
    let valid = valid_row(row, prev, &dst);
    unsafe {
        if valid {
            neon::<false>(row.len as usize, row.ptr, prev.ptr, dst.ptr);
        }
        result.write(valid.into());
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned_construct(
    w: u32,
    h: u32,
    src: Read,
    table: Write,
    result: *mut u32,
) -> u32 {
    let valid = valid_image(w, h, table.len) && src.len == w * h;
    unsafe {
        if valid {
            let width = w as usize;
            let mut prev = table.ptr;
            neon::<true>(width, src.ptr, core::ptr::null(), prev);
            for y in 1..h as usize {
                let next = prev.add(width * 4);
                neon::<false>(width, src.ptr.add(y * width), prev, next);
                prev = next;
            }
        }
        result.write(valid.into());
    }
    0
}

#[inline]
fn bounds(w: u32, h: u32, table: Read, x0: u32, y0: u32, x1: u32, y1: u32, c: u32) -> bool {
    valid_image(w, h, table.len) && x0 <= x1 && x1 <= w && y0 <= y1 && y1 <= h && c < 4
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn natural_query(
    w: u32,
    h: u32,
    table: Read,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
    c: u32,
    result: *mut u64,
) -> u32 {
    let value = if !bounds(w, h, table, x0, y0, x1, y1, c) {
        u64::MAX
    } else if x0 == x1 || y0 == y1 {
        0
    } else {
        let words = unsafe { table.words() };
        let prefix = |x: u32, y: u32| {
            if x == 0 || y == 0 {
                return 0;
            }
            let i = 4 * ((y - 1) * w + (x - 1)) + c;
            words.get(i as usize).copied().unwrap_or(0)
        };
        u64::from(
            prefix(x1, y1)
                .wrapping_sub(prefix(x0, y1))
                .wrapping_sub(prefix(x1, y0))
                .wrapping_add(prefix(x0, y0)),
        )
    };
    unsafe { result.write(value) };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned_query(
    w: u32,
    h: u32,
    table: Read,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
    c: u32,
    result: *mut u64,
) -> u32 {
    let value = if !bounds(w, h, table, x0, y0, x1, y1, c) {
        u64::MAX
    } else if x0 == x1 || y0 == y1 {
        0
    } else {
        // Every evaluated offset is in the validated table. Reuse the
        // lower-right offset, subtracting horizontal and vertical distances.
        let br = (4 * ((y1 - 1) * w + (x1 - 1)) + c) as usize;
        let dx = (4 * (x1 - x0)) as usize;
        let dy = (4 * w * (y1 - y0)) as usize;
        let at = |i| unsafe { table.ptr.add(i).read() };
        let mut v = at(br);
        if x0 != 0 {
            v = v.wrapping_sub(at(br - dx));
        }
        if y0 != 0 {
            v = v.wrapping_sub(at(br - dy));
            if x0 != 0 {
                v = v.wrapping_add(at(br - dy - dx));
            }
        }
        u64::from(v)
    };
    unsafe { result.write(value) };
    0
}
