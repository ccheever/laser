// What the tool could write for an ordinary `for` loop: the checks are gathered, a sum is exact because it is kept in a
// wider word, and Clang is left to find the vectors.
#include "../forms.h"
static inline bool hits(u8 c) { return (c == '"') | (c == '\\') | (c < 32); }
u32 find(const u8 *p, u32 n) {
    u32 i = 0;
    for (; n - i >= 64; i += 64) { u8 bad = 0; for (u32 k = 0; k < 64; k++) bad |= hits(p[i + k]); if (bad) break; }
    for (; n - i >= 16; i += 16) { u8 bad = 0; for (u32 k = 0; k < 16; k++) bad |= hits(p[i + k]); if (bad) break; }
    for (; i < n; i++) if (hits(p[i])) return i;
    return n;
}
u32 count(const u8 *p, u32 n) { u64 sum = 0; for (u32 i = 0; i < n; i++) sum += p[i] == '\n'; if (sum >> 32) abort(); return (u32)sum; }
static inline u8 mix(u8 x, u8 y, u8 a, u32 *bad) {
    u32 t, u, v, w;
    *bad |= __builtin_mul_overflow((u32)x, (u32)a, &t) | __builtin_mul_overflow((u32)y, (u32)(255 - a), &u);
    *bad |= __builtin_add_overflow(t, u, &v), *bad |= __builtin_add_overflow(v, 128u, &v), *bad |= __builtin_add_overflow(v, v >> 8, &w);
    *bad |= (w >> 8) >> 8;
    return (u8)(w >> 8);
}
void blend(u8 *to, u32 n, const u8 *from, u32 m) {
    if (n != m) abort();
    u32 bad = 0;
    for (u32 i = 0; i < n; i++) {
        const u8 *p = from + 4 * (u64)i; u8 *q = to + 4 * (u64)i, a = p[3];
        u8 r = mix(p[0], q[0], a, &bad), g = mix(p[1], q[1], a, &bad), b = mix(p[2], q[2], a, &bad), o = mix(255, q[3], a, &bad);
        q[0] = r, q[1] = g, q[2] = b, q[3] = o;
    }
    if (bad) abort();
}
u64 total(const u32 *p, u32 n) { u64 sum = 0; for (u32 i = 0; i < n; i++) sum += p[i]; return sum; }  // fewer than 2^32 numbers below 2^32
void adds(u32 *to, u32 n, const u32 *a, u32 an, const u32 *b, u32 bn) {
    if (n != an || an != bn) abort();
    u32 bad = 0;
    for (u32 i = 0; i < n; i++) { u32 s = a[i] + b[i]; bad |= s < a[i]; to[i] = s; }
    if (bad) abort();
}
