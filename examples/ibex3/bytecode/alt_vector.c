// @ref LLP 0047.009#revision — same private disjoint-slice ABI as run.
#include "straight/straight.h"
#include <arm_neon.h>

uint32_t vector_run(LaserSliceU64 d, LaserSliceU64 u, LaserMutSliceU64 x,
                    LaserMutSliceU64 y, uint64_t *out) {
    uint32_t n = d.len;
    if (n % 4 || u.len != n || x.len != n || y.len != n) {
        *out = 0;
        return LASER_OK;
    }
    uint64x2_t p = vdupq_n_u64(0), q = p;
    while (n) {
        n -= 4;
        uint64x2_t a = vbicq_u64(p, vld1q_u64(d.ptr+n));
        uint64x2_t b = vbicq_u64(q, vld1q_u64(d.ptr+n+2));
        p = vorrq_u64(a, vld1q_u64(u.ptr+n));
        q = vorrq_u64(b, vld1q_u64(u.ptr+n+2));
        vst1q_u64(y.ptr+n, a);
        vst1q_u64(y.ptr+n+2, b);
        vst1q_u64(x.ptr+n, p);
        vst1q_u64(x.ptr+n+2, q);
    }
    *out = 1;
    return LASER_OK;
}
