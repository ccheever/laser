// The same eight kernels in C, with Arm intrinsics and without checks. Each function takes what the one in kernels.lsrr takes.
#include <arm_acle.h>
#include <arm_neon.h>
#include <stdbool.h>
#include <stdint.h>
#include <string.h>
typedef uint8_t u8; typedef uint32_t u32; typedef uint64_t u64; typedef int16_t i16; typedef int32_t i32;

static const u32 K[64] = {
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2};

void sha(u32 *state, const u8 *blocks, u32 n) {
    uint32x4_t top = vld1q_u32(state), low = vld1q_u32(state + 4);
    for (u32 b = 0; b < n; b++, blocks += 64) {
        uint32x4_t old0 = top, old1 = low, w[4];
        for (int i = 0; i < 4; i++) w[i] = vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(blocks + 16 * i)));
        for (int i = 0; i < 16; i++) {
            uint32x4_t k = vaddq_u32(w[0], vld1q_u32(K + 4 * i)), t = vsha256hq_u32(top, low, k);
            uint32x4_t next = vsha256su1q_u32(vsha256su0q_u32(w[0], w[1]), w[2], w[3]);
            low = vsha256h2q_u32(low, top, k);
            top = t;
            w[0] = w[1], w[1] = w[2], w[2] = w[3], w[3] = next;
        }
        top = vaddq_u32(top, old0), low = vaddq_u32(low, old1);
    }
    vst1q_u32(state, top), vst1q_u32(state + 4, low);
}

u32 crc(const u8 *bytes, u32 n) {
    u32 r = ~0u, i = 0;
    for (; n - i >= 8; i += 8) { u64 w; memcpy(&w, bytes + i, 8); r = __crc32d(r, w); }
    for (; i < n; i++) r = __crc32b(r, bytes[i]);
    return ~r;
}

static inline u32 scan_first(uint8x16_t v) {
    uint8x16_t odd = vorrq_u8(vorrq_u8(vceqq_u8(v, vdupq_n_u8('"')), vceqq_u8(v, vdupq_n_u8('\\'))), vcltq_u8(v, vdupq_n_u8(32)));
    u64 m = vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(odd), 4)), 0);
    return m ? __builtin_ctzll(m) / 4 : 16;
}
u32 scan(const u8 *text, u32 n) {
    u32 i = 0;
    for (; n - i >= 16; i += 16) { u32 k = scan_first(vld1q_u8(text + i)); if (k < 16) return i + k; }
    if (i == n) return n;
    if (n >= 16) return n - 16 + scan_first(vld1q_u8(text + n - 16));
    if (n >= 8) {                                           // the first eight and the last eight in one vector
        u32 k = scan_first(vcombine_u8(vld1_u8(text), vld1_u8(text + n - 8)));
        return k < 8 ? k : k < 16 ? n - 16 + k : n;
    }
    for (; i < n; i++) if (text[i] == '"' || text[i] == '\\' || text[i] < 32) return i;
    return n;
}

float dot(const float *xs, u32 n, const float *ys, u32 m) {
    float32x4_t a = vdupq_n_f32(0), b = a, c = a, d = a;
    u32 i = 0;
    for (; n - i >= 16; i += 16) {
        a = vfmaq_f32(a, vld1q_f32(xs + i), vld1q_f32(ys + i));
        b = vfmaq_f32(b, vld1q_f32(xs + i + 4), vld1q_f32(ys + i + 4));
        c = vfmaq_f32(c, vld1q_f32(xs + i + 8), vld1q_f32(ys + i + 8));
        d = vfmaq_f32(d, vld1q_f32(xs + i + 12), vld1q_f32(ys + i + 12));
    }
    float32x4_t s = vaddq_f32(vaddq_f32(a, b), vaddq_f32(c, d));
    float sum = vaddvq_f32(s);
    for (; i < n; i++) sum = __builtin_fmaf(xs[i], ys[i], sum);
    return sum;
}

void mix(i16 *to, u32 n, const i16 *a, u32 na, const i16 *b, u32 nb, i16 ga, i16 gb) {
    u32 i = 0;
    for (; n - i >= 8; i += 8) {
        int16x8_t x = vld1q_s16(a + i), y = vld1q_s16(b + i);
        int32x4_t l = vmlal_n_s16(vmull_n_s16(vget_low_s16(x), ga), vget_low_s16(y), gb), h = vmlal_high_n_s16(vmull_high_n_s16(x, ga), y, gb);
        vst1q_s16(to + i, vqshrn_high_n_s32(vqshrn_n_s32(l, 15), h, 15));
    }
    for (; i < n; i++) { i32 v = (i32)((u32)(a[i] * ga) + (u32)(b[i] * gb)) >> 15; to[i] = v > 32767 ? 32767 : v < -32768 ? -32768 : v; }
}

void hex(u8 *to, u32 m, const u8 *bytes, u32 n) {
    static const u8 digits[16] = "0123456789abcdef";
    uint8x16_t t = vld1q_u8(digits);
    u32 i = 0;
    for (; n - i >= 16; i += 16) {
        uint8x16_t x = vld1q_u8(bytes + i);
        uint8x16x2_t two = {{vqtbl1q_u8(t, vshrq_n_u8(x, 4)), vqtbl1q_u8(t, vandq_u8(x, vdupq_n_u8(15)))}};
        vst2q_u8(to + 2 * i, two);
    }
    for (; i < n; i++) to[2 * i] = digits[bytes[i] >> 4], to[2 * i + 1] = digits[bytes[i] & 15];
}

u32 lines(const u8 *text, u32 len) {
    u32 n = 0, i = 0;
    uint8x16_t nl = vdupq_n_u8('\n');
    while (len - i >= 64) {
        u32 turns = (len - i) / 64;
        uint8x16_t a = vdupq_n_u8(0), b = a, c = a, d = a;
        if (turns > 255) turns = 255;
        for (; turns; turns--, i += 64) {
            a = vsubq_u8(a, vceqq_u8(vld1q_u8(text + i), nl)), b = vsubq_u8(b, vceqq_u8(vld1q_u8(text + i + 16), nl));
            c = vsubq_u8(c, vceqq_u8(vld1q_u8(text + i + 32), nl)), d = vsubq_u8(d, vceqq_u8(vld1q_u8(text + i + 48), nl));
        }
        n += vaddlvq_u8(a) + vaddlvq_u8(b) + vaddlvq_u8(c) + vaddlvq_u8(d);
    }
    for (; len - i >= 16; i += 16) n += vaddvq_u8(vandq_u8(vceqq_u8(vld1q_u8(text + i), nl), vdupq_n_u8(1)));
    for (; i < len; i++) n += text[i] == '\n';
    return n;
}

void mul4(float *restrict to, u32 m, const float *restrict a, const float *restrict xs, u32 n) {
    float32x4_t a0 = vld1q_f32(a), a1 = vld1q_f32(a + 4), a2 = vld1q_f32(a + 8), a3 = vld1q_f32(a + 12);
    for (u32 i = 0; i < n; i++, xs += 16, to += 16)
        for (u32 k = 0; k < 4; k++) {
            float32x4_t v = vld1q_f32(xs + 4 * k);
            vst1q_f32(to + 4 * k, vfmaq_laneq_f32(vfmaq_laneq_f32(vfmaq_laneq_f32(vmulq_laneq_f32(a0, v, 0), a1, v, 1), a2, v, 2), a3, v, 3));
        }
}
