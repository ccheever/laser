// The programs of r/tests/instructions.lsrr in C with Arm intrinsics and without checks, in several forms. FORM says which. The race takes the best one for each.
#include <arm_neon.h>
#include <stdint.h>
#include <string.h>
typedef uint8_t u8; typedef uint32_t u32; typedef uint64_t u64;
#ifndef FORM
#define FORM 0
#endif

static inline u32 rest(const u8 *text, u32 i, u32 n) {
    for (; n - i >= 16; i += 16) {
        uint8x16_t v = vld1q_u8(text + i);
        uint8x16_t odd = vorrq_u8(vorrq_u8(vceqq_u8(v, vdupq_n_u8('"')), vceqq_u8(v, vdupq_n_u8('\\'))), vcltq_u8(v, vdupq_n_u8(32)));
        u64 m = vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(odd), 4)), 0);
        if (m) return i + __builtin_ctzll(m) / 4;
    }
    for (; i < n; i++) if (text[i] == '"' || text[i] == '\\' || text[i] < 32) return i;
    return n;
}
#if FORM == 0                                               // as the instructions do it
u32 find(const u8 *text, u32 n) {
    u32 i = 0;
    const uint8x16_t m = vdupq_n_u8(63), d = vdupq_n_u8(29), c = vdupq_n_u8(32);
    for (; n - i >= 64; i += 64) {
        uint8x16_t a0 = vld1q_u8(text + i), a1 = vld1q_u8(text + i + 16), a2 = vld1q_u8(text + i + 32), a3 = vld1q_u8(text + i + 48);
        uint8x16_t v0 = vceqq_u8(vabdq_u8(a0, m), d), v1 = vceqq_u8(vabdq_u8(a1, m), d), v2 = vceqq_u8(vabdq_u8(a2, m), d), v3 = vceqq_u8(vabdq_u8(a3, m), d);
        uint8x16_t low = vcltq_u8(vminq_u8(vminq_u8(a0, a1), vminq_u8(a2, a3)), c), any = vorrq_u8(vorrq_u8(vorrq_u8(v0, v1), vorrq_u8(v2, v3)), low);
        if (vgetq_lane_u64(vreinterpretq_u64_u8(vpmaxq_u8(any, any)), 0)) {
            const uint8x16_t bits = vreinterpretq_u8_u64(vdupq_n_u64(0x8040201008040201));
            v0 = vandq_u8(vorrq_u8(v0, vcltq_u8(a0, c)), bits), v1 = vandq_u8(vorrq_u8(v1, vcltq_u8(a1, c)), bits);
            v2 = vandq_u8(vorrq_u8(v2, vcltq_u8(a2, c)), bits), v3 = vandq_u8(vorrq_u8(v3, vcltq_u8(a3, c)), bits);
            uint8x16_t s = vpaddq_u8(vpaddq_u8(v0, v1), vpaddq_u8(v2, v3));
            return i + __builtin_ctzll(vgetq_lane_u64(vreinterpretq_u64_u8(vpaddq_u8(s, s)), 0));
        }
    }
    return rest(text, i, n);
}
#elif FORM == 1                                             // 64 at a time with four questions for each byte
u32 find(const u8 *text, u32 n) {
    u32 i = 0;
    const uint8x16_t q = vdupq_n_u8('"'), b = vdupq_n_u8('\\'), c = vdupq_n_u8(32);
#define ODD(v) vorrq_u8(vorrq_u8(vceqq_u8(v, q), vceqq_u8(v, b)), vcltq_u8(v, c))
    for (; n - i >= 64; i += 64) {
        uint8x16_t v0 = ODD(vld1q_u8(text + i)), v1 = ODD(vld1q_u8(text + i + 16)), v2 = ODD(vld1q_u8(text + i + 32)), v3 = ODD(vld1q_u8(text + i + 48));
        if (vmaxvq_u8(vorrq_u8(vorrq_u8(v0, v1), vorrq_u8(v2, v3)))) {
            const uint8x16_t bits = vreinterpretq_u8_u64(vdupq_n_u64(0x8040201008040201));
            uint8x16_t s = vpaddq_u8(vpaddq_u8(vandq_u8(v0, bits), vandq_u8(v1, bits)), vpaddq_u8(vandq_u8(v2, bits), vandq_u8(v3, bits)));
            return i + __builtin_ctzll(vgetq_lane_u64(vreinterpretq_u64_u8(vpaddq_u8(s, s)), 0));
        }
    }
    return rest(text, i, n);
}
#else
u32 find(const u8 *text, u32 n) { return rest(text, 0, n); }
#endif

#define VECTORS (FORM == 1 ? 8 : 4)
u32 count(const u8 *text, u32 len) {
    u32 n = 0, i = 0;
    const uint8x16_t nl = vdupq_n_u8('\n');
    while (len - i >= 16 * VECTORS) {
        u32 turns = (len - i) / (16 * VECTORS);
        uint8x16_t s[8] = {0};
        if (turns > 255) turns = 255;
        for (; turns; turns--, i += 16 * VECTORS)
            for (int k = 0; k < VECTORS; k++) s[k] = vsubq_u8(s[k], vceqq_u8(vld1q_u8(text + i + 16 * k), nl));
        for (int k = 0; k < VECTORS; k++) n += vaddlvq_u8(s[k]);
    }
    for (; len - i >= 16; i += 16) n += vaddvq_u8(vandq_u8(vceqq_u8(vld1q_u8(text + i), nl), vdupq_n_u8(1)));
    for (; i < len; i++) n += text[i] == '\n';
    return n;
}

#if FORM == 2                                               // what Clang makes of the plain loop
u64 sum(const u32 *xs, u32 n) { u64 t = 0; for (u32 i = 0; i < n; i++) t += xs[i]; return t; }
#else
#define WIDE (FORM == 1 ? 16 : 4)
u64 sum(const u32 *xs, u32 n) {
    uint64x2_t s[16] = {0};
    u32 i = 0;
    for (; n - i >= 4 * WIDE; i += 4 * WIDE)
        for (int k = 0; k < WIDE; k++) s[k] = vpadalq_u32(s[k], vld1q_u32(xs + i + 4 * k));
    for (int k = 1; k < WIDE; k++) s[0] = vaddq_u64(s[0], s[k]);
    u64 t = vaddvq_u64(s[0]);
    for (; i < n; i++) t += xs[i];
    return t;
}
#endif

static inline u8 one(u8 x, u8 y, u8 a) { u32 t = x * a + y * (255 - a) + 128; return (t + (t >> 8)) >> 8; }
#if FORM == 0                                               // four pixels as they lie, as the instructions do it
void blend(u8 *restrict to, u32 n, const u8 *restrict from, u32 m) {
    static const u8 fourth[16] = {3, 3, 3, 3, 7, 7, 7, 7, 11, 11, 11, 11, 15, 15, 15, 15};
    const uint8x16_t pick = vld1q_u8(fourth), full = vreinterpretq_u8_u32(vdupq_n_u32(0xff000000));
    u32 i = 0;
    for (; n - i >= 4; i += 4) {
        uint8x16_t x = vld1q_u8(from + 4 * i), y = vld1q_u8(to + 4 * i), a = vqtbl1q_u8(x, pick), b = vmvnq_u8(a);
        x = vorrq_u8(x, full);
        uint16x8_t l = vmlal_u8(vmull_u8(vget_low_u8(x), vget_low_u8(a)), vget_low_u8(y), vget_low_u8(b)), h = vmlal_high_u8(vmull_high_u8(x, a), y, b);
        vst1q_u8(to + 4 * i, vrshrn_high_n_u16(vrshrn_n_u16(vrsraq_n_u16(l, l, 8), 8), vrsraq_n_u16(h, h, 8), 8));
    }
#elif FORM == 1                                             // the same, sixteen at a time
void blend(u8 *restrict to, u32 n, const u8 *restrict from, u32 m) {
    static const u8 fourth[16] = {3, 3, 3, 3, 7, 7, 7, 7, 11, 11, 11, 11, 15, 15, 15, 15};
    const uint8x16_t pick = vld1q_u8(fourth), full = vreinterpretq_u8_u32(vdupq_n_u32(0xff000000));
    u32 i = 0;
    for (; n - i >= 16; i += 16) for (int k = 0; k < 4; k++) {
        uint8x16_t x = vld1q_u8(from + 4 * i + 16 * k), y = vld1q_u8(to + 4 * i + 16 * k), a = vqtbl1q_u8(x, pick), b = vmvnq_u8(a);
        x = vorrq_u8(x, full);
        uint16x8_t l = vmlal_u8(vmull_u8(vget_low_u8(x), vget_low_u8(a)), vget_low_u8(y), vget_low_u8(b)), h = vmlal_high_u8(vmull_high_u8(x, a), y, b);
        vst1q_u8(to + 4 * i + 16 * k, vrshrn_high_n_u16(vrshrn_n_u16(vrsraq_n_u16(l, l, 8), 8), vrsraq_n_u16(h, h, 8), 8));
    }
#else                                                       // sixteen, and each colour in a vector of its own
void blend(u8 *restrict to, u32 n, const u8 *restrict from, u32 m) {
    u32 i = 0;
    for (; n - i >= 16; i += 16) {
        uint8x16x4_t x = vld4q_u8(from + 4 * i), y = vld4q_u8(to + 4 * i);
        uint8x16_t a = x.val[3], b = vmvnq_u8(a);
        x.val[3] = vdupq_n_u8(255);
        for (int k = 0; k < 4; k++) {
            uint16x8_t l = vmlal_u8(vmull_u8(vget_low_u8(x.val[k]), vget_low_u8(a)), vget_low_u8(y.val[k]), vget_low_u8(b)), h = vmlal_high_u8(vmull_high_u8(x.val[k], a), y.val[k], b);
            y.val[k] = vrshrn_high_n_u16(vrshrn_n_u16(vrsraq_n_u16(l, l, 8), 8), vrsraq_n_u16(h, h, 8), 8);
        }
        vst4q_u8(to + 4 * i, y);
    }
#endif
    for (; i < n; i++) {
        const u8 *x = from + 4 * i, a = x[3];
        u8 *y = to + 4 * i;
        y[0] = one(x[0], y[0], a), y[1] = one(x[1], y[1], a), y[2] = one(x[2], y[2], a), y[3] = one(255, y[3], a);
    }
}

#define LIMBS (FORM == 0 ? 8 : FORM == 1 ? 32 : 1)
u64 add(u64 *restrict to, u32 n, const u64 *restrict from, u32 m) {
    unsigned long long c = 0;
    u32 i = 0;
    for (; n - i >= LIMBS; i += LIMBS)
        for (int k = 0; k < LIMBS; k++) to[i + k] = __builtin_addcll(to[i + k], from[i + k], c, &c);
    for (; i < n; i++) to[i] = __builtin_addcll(to[i], from[i], c, &c);
    return c;
}
