// Rust comparison for the same two sets, inlined into compute_liveness.
#[inline(always)]
fn vectors(n: &[u64; 4], d: &[u64; 4], e: &[u64; 4], u: &[u64; 4]) -> [[u64; 4]; 2] {
    use std::arch::aarch64::*;
    let mut out = [[0u64; 4]; 2];
    for i in [0, 2] {
        // Each pointer covers two initialized elements in a four-word row.
        // Results are written into a distinct local pair of rows.
        unsafe {
            let a = vbicq_u64(vld1q_u64(n.as_ptr().add(i)), vld1q_u64(d.as_ptr().add(i)));
            let b = vorrq_u64(a, vld1q_u64(e.as_ptr().add(i)));
            vst1q_u64(out[0].as_mut_ptr().add(i), b);
            vst1q_u64(
                out[1].as_mut_ptr().add(i),
                vorrq_u64(b, vld1q_u64(u.as_ptr().add(i))),
            );
        }
    }
    out
}
