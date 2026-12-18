// @ref LLP 0049.013.000#revision — same 64-byte step, dependency chains,
// widening, flush and tail as wide.lsrk.in. Use the same ABI as tuned Rust.
include!("../rust.rs");

/// # Safety
/// Both arrays must be valid shared u64 slices throughout the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matched(a: Slice, b: Slice) -> Pair {
    if a.len != b.len || a.len % 4 != 0 {
        return INVALID;
    }
    // SAFETY: NEON on Arm64. The two inputs may alias. A full step has
    // 64 available bytes and the tail reads exactly one complete row.
    unsafe {
        let mut p = a.ptr.cast::<u8>();
        let mut q = b.ptr.cast::<u8>();
        let mut rows = a.len as usize / 4;
        let count = |p: *const u8, q: *const u8, i: usize| {
            vcntq_u8(veorq_u8(vld1q_u8(p.add(i)), vld1q_u8(q.add(i))))
        };
        let row = |p, q| vaddlvq_u8(vaddq_u8(count(p, q, 0), count(p, q, 16))) as u64;
        if rows == 1 {
            return Pair {
                status: 0,
                value: row(p, q),
            };
        }
        let mut value = 0u64;
        while rows >= 2 {
            let mut steps = (rows / 2).min(2047);
            rows -= 2 * steps;
            let mut x = vdupq_n_u16(0);
            let mut y = vdupq_n_u16(0);
            loop {
                x = vpadalq_u8(x, count(p, q, 0));
                y = vpadalq_u8(y, count(p, q, 16));
                x = vpadalq_u8(x, count(p, q, 32));
                y = vpadalq_u8(y, count(p, q, 48));
                p = p.add(64);
                q = q.add(64);
                steps -= 1;
                if steps == 0 {
                    break;
                }
            }
            value += vaddlvq_u16(x) as u64 + vaddlvq_u16(y) as u64;
        }
        if rows > 0 {
            value += row(p, q);
        }
        Pair { status: 0, value }
    }
}
