use std::arch::aarch64::*;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Slice {
    pub ptr: *const u64,
    pub len: u32,
}

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Pair {
    pub status: u64,
    pub value: u64,
}

const INVALID: Pair = Pair {
    status: 4,
    value: 0,
};

fn distance(a: &[u64], b: &[u64]) -> Pair {
    if a.len() != b.len() || a.len() % 4 != 0 {
        return INVALID;
    }
    let value = a
        .iter()
        .zip(b)
        .map(|(&x, &y)| (x ^ y).count_ones() as u64)
        .sum();
    Pair { status: 0, value }
}

/// # Safety
/// Both slices must describe valid shared arrays of u64 for this call,
/// including non-null, aligned pointers for zero-length arrays.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn natural(a: Slice, b: Slice) -> Pair {
    // SAFETY: Caller provides the shared slices. Overlap is allowed.
    unsafe {
        distance(
            std::slice::from_raw_parts(a.ptr, a.len as usize),
            std::slice::from_raw_parts(b.ptr, b.len as usize),
        )
    }
}

/// # Safety
/// Same preconditions as natural.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned(a: Slice, b: Slice) -> Pair {
    if a.len != b.len || a.len % 4 != 0 {
        return INVALID;
    }
    // SAFETY: Each input consists of complete 32-byte rows. Each iteration
    // reads only the current rows, and vld1q_u8 needs no extra alignment.
    // NEON is available on the target. All loads may alias freely.
    unsafe {
        let mut p = a.ptr.cast::<u8>();
        let mut q = b.ptr.cast::<u8>();
        let mut rows = a.len as usize / 4;
        let count = |p: *const u8, q: *const u8, i: usize| {
            vcntq_u8(veorq_u8(vld1q_u8(p.add(i)), vld1q_u8(q.add(i))))
        };
        if rows == 1 {
            // The sum can be 256. Widen before the horizontal addition.
            return Pair {
                status: 0,
                value: vaddlvq_u8(vaddq_u8(count(p, q, 0), count(p, q, 16))) as u64,
            };
        }
        let mut value = 0u64;
        while rows >= 4 {
            // Each inner step adds at most 2 * 2 * 2 * 8 = 64 to each
            // u16 lane. Fold after at most 1023 steps, before overflow.
            let mut steps = (rows / 4).min(1023);
            rows -= 4 * steps;
            let mut x = vdupq_n_u16(0);
            let mut y = vdupq_n_u16(0);
            loop {
                x = vpadalq_u8(x, vaddq_u8(count(p, q, 0), count(p, q, 16)));
                y = vpadalq_u8(y, vaddq_u8(count(p, q, 32), count(p, q, 48)));
                x = vpadalq_u8(x, vaddq_u8(count(p, q, 64), count(p, q, 80)));
                y = vpadalq_u8(y, vaddq_u8(count(p, q, 96), count(p, q, 112)));
                p = p.add(128);
                q = q.add(128);
                steps -= 1;
                if steps == 0 {
                    break;
                }
            }
            value += vaddvq_u32(vpadalq_u16(vpaddlq_u16(x), y)) as u64;
        }
        while rows > 0 {
            value += vaddlvq_u8(vaddq_u8(count(p, q, 0), count(p, q, 16))) as u64;
            p = p.add(32);
            q = q.add(32);
            rows -= 1;
        }
        Pair { status: 0, value }
    }
}
