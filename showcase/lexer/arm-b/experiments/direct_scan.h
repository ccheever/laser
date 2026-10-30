/* [inferred] Local, unproved direct scans for copies of emitted C, never a
 * mask prepass. Same 64-byte LF padding and span ABI as the Rust scans.
 * @ref LLP 0002.003#36-benchmark-discipline — change scans within arm-c's walker
 */
#include <arm_neon.h>

static inline uint64_t attr_mask(uint8x16_t v) {
    return vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(v), 4)), 0);
}
static inline uint8x16_t attr_letters(uint8x16_t v) {
    return vcltq_u8(vsubq_u8(vorrq_u8(v, vdupq_n_u8(32)), vdupq_n_u8('a')), vdupq_n_u8(26));
}
static inline int attr_letter(uint8_t b) {
    return (uint8_t)((b | 32) - 'a') < 26;
}
static inline uint64_t attr_ident(const uint8_t *src, uint64_t p, uint64_t limit) {
#if ATTR_SCALAR
    while (attr_letter(src[p]) || (uint8_t)(src[p] - '0') < 10 || src[p] == '_'
           || (src[p] == '-' && attr_letter(src[p + 1]))) ++p;
#else
    for (;;) {
        uint8x16_t v = vld1q_u8(src + p);
        uint8x16_t ordinary = vorrq_u8(vorrq_u8(attr_letters(v),
            vcltq_u8(vsubq_u8(v, vdupq_n_u8('0')), vdupq_n_u8(10))), vceqq_u8(v, vdupq_n_u8('_')));
        uint8x16_t hyphen = vandq_u8(vceqq_u8(v, vdupq_n_u8('-')), attr_letters(vld1q_u8(src + p + 1)));
        uint64_t stop = ~attr_mask(vorrq_u8(ordinary, hyphen));
        if (stop) { p += __builtin_ctzll(stop) / 4; break; }
        p += 16;
    }
#endif
    return p < limit ? p : limit;
}
static inline uint64_t attr_newline(const uint8_t *src, uint64_t p, uint64_t limit) {
#if ATTR_SCALAR
    while (src[p] != '\n') ++p;
#else
    for (;;) {
        uint64_t hits = attr_mask(vceqq_u8(vld1q_u8(src + p), vdupq_n_u8('\n')));
        if (hits) { p += __builtin_ctzll(hits) / 4; break; }
        p += 16;
    }
#endif
    return p < limit ? p : limit;
}
/* [inferred] The cursor is after the opening quote; ids match the contract. */
static inline uint32_t attr_quoted(const uint8_t *src, uint64_t *cursor, uint64_t end) {
    uint64_t p = *cursor;
    for (;;) {
#if ATTR_SCALAR
        while (p < end && src[p] != '"' && src[p] != '\\') ++p;
#else
        uint8x16_t v = vld1q_u8(src + p);
        uint64_t hits = attr_mask(vorrq_u8(vceqq_u8(v, vdupq_n_u8('"')),
            vorrq_u8(vceqq_u8(v, vdupq_n_u8('\\')), vceqq_u8(v, vdupq_n_u8('\n')))));
        if (!hits) { p += 16; if (p < end) continue; }
        else p += __builtin_ctzll(hits) / 4;
#endif
        if (p >= end) return 5;
        if (src[p] == '"') { *cursor = p + 1; return 0; }
        ++p;
        if (p >= end) return 4;
        uint8_t c = src[p++];
        if (c != 'n' && c != 't' && c != '"' && c != '\\' && c != '`' && c != '$') return 4;
    }
}
