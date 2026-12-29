// What the tool could write for an expression over all elements: vector types, four registers at a time, then one, then the
// rest by itself. Each word of the source keeps its size, so `blend` works on 32 bits, as it says.
#include "../forms.h"
static inline u8x16 hits(u8x16 c) { return (u8x16)(c == '"') | (u8x16)(c == '\\') | (u8x16)(c < 32); }
static inline bool hit(u8 c) { return (c == '"') | (c == '\\') | (c < 32); }
u32 find(const u8 *p, u32 n) {
    u32 i = 0;
    for (; n - i >= 64; i += 64)
        if (any(hits(LOAD(u8x16, p + i)) | hits(LOAD(u8x16, p + i + 16)) | hits(LOAD(u8x16, p + i + 32)) | hits(LOAD(u8x16, p + i + 48)))) break;
    for (; n - i >= 16; i += 16) {
        u8x16 h = hits(LOAD(u8x16, p + i));
        if (any(h)) {                                       // four bits for each byte, in order
            u64 bits = (u64)__builtin_convertvector(((u16x8)h >> 4), u8x8);
            return i + __builtin_ctzll(bits) / 4;
        }
    }
    if (i == n) return n;
    if (n >= 16) {                                          // the last sixteen again
        u8x16 h = hits(LOAD(u8x16, p + n - 16));
        u64 bits = (u64)__builtin_convertvector(((u16x8)h >> 4), u8x8);
        return bits ? n - 16 + __builtin_ctzll(bits) / 4 : n;
    }
    for (; i < n; i++) if (hit(p[i])) return i;
    return n;
}
u32 count(const u8 *p, u32 n) {
    u64 sum = 0; u32 i = 0;
    while (n - i >= 64) {                                   // a byte can count 255 turns
        u8x16 s[4] = {0};
        for (u32 turns = (n - i) / 64 < 255 ? (n - i) / 64 : 255; turns--; i += 64)
            for (u32 k = 0; k < 4; k++) s[k] -= (u8x16)(LOAD(u8x16, p + i + 16 * k) == '\n');
        for (u32 k = 0; k < 4; k++) for (u32 j = 0; j < 16; j++) sum += s[k][j];
    }
    for (; n - i >= 16; i += 16) { u8x16 s = -(u8x16)(LOAD(u8x16, p + i) == '\n'); sum += (u8)__builtin_reduce_add(s); }
    for (; i < n; i++) sum += p[i] == '\n';
    if (sum >> 32) abort();
    return (u32)sum;
}
#define WIDE(v, k) __builtin_convertvector(__builtin_shufflevector(v, v, 4 * k, 4 * k + 1, 4 * k + 2, 4 * k + 3), u32x4)
static inline u32x4 mix(u32x4 x, u32x4 y, u32x4 a, u32x4 *bad) {
    u32x4 t = x * a + y * (255 - a) + 128;                  // the ranges of the types say that this fits
    u32x4 w = (t + (t >> 8)) >> 8;
    *bad |= w >> 8;
    return w;
}
static inline void blend4(u8 *to, const u8 *from, u32x4 *bad) {
    u32x4 p = LOAD(u32x4, from), q = LOAD(u32x4, to), a = p >> 24;
    u32x4 r = mix(p & 255, q & 255, a, bad), g = mix(p >> 8 & 255, q >> 8 & 255, a, bad), b = mix(p >> 16 & 255, q >> 16 & 255, a, bad);
    u32x4 o = mix((u32x4){255, 255, 255, 255}, q >> 24, a, bad);
    STORE(to, r | g << 8 | b << 16 | o << 24);
}
void blend(u8 *to, u32 n, const u8 *from, u32 m) {
    if (n != m) abort();
    u32 i = 0; u32x4 bad = {0};
    for (; n - i >= 16; i += 16) for (u32 k = 0; k < 4; k++) blend4(to + 4 * (u64)(i + 4 * k), from + 4 * (u64)(i + 4 * k), &bad);
    for (; n - i >= 4; i += 4) blend4(to + 4 * (u64)i, from + 4 * (u64)i, &bad);
    if (i < n) {                                            // the rest, in a full register
        u8 x[16] = {0}, y[16] = {0};
        memcpy(x, from + 4 * (u64)i, 4 * (n - i)), memcpy(y, to + 4 * (u64)i, 4 * (n - i));
        blend4(y, x, &bad), memcpy(to + 4 * (u64)i, y, 4 * (n - i));
    }
    if (__builtin_reduce_max(bad)) abort();
}
u64 total(const u32 *p, u32 n) {
    u64x2 s[4] = {0}; u32 i = 0;
    for (; n - i >= 16; i += 16) for (u32 k = 0; k < 4; k++) {
        u32x4 v = LOAD(u32x4, p + i + 4 * k);
        s[k] += ((u64x2)v & 0xffffffff) + ((u64x2)v >> 32);
    }
    u64x2 t = s[0] + s[1] + s[2] + s[3]; u64 sum = t[0] + t[1];
    for (; i < n; i++) sum += p[i];
    return sum;
}
void adds(u32 *to, u32 n, const u32 *a, u32 an, const u32 *b, u32 bn) {
    if (n != an || an != bn) abort();
    u32x4 bad = {0}; u32 i = 0;
    for (; n - i >= 16; i += 16) for (u32 k = 0; k < 4; k++) {
        u32x4 x = LOAD(u32x4, a + i + 4 * k), s = x + LOAD(u32x4, b + i + 4 * k);
        bad |= (u32x4)(s < x), STORE(to + i + 4 * k, s);
    }
    u32 more = __builtin_reduce_or(bad);
    for (; i < n; i++) { u32 s = a[i] + b[i]; more |= s < a[i], to[i] = s; }
    if (more) abort();
}
