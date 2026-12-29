// What the tool could write for an ordinary `for` loop: 64 turns at a time, on copies. If a check would fail in one of them, or
// if the loop would be left, these 64 never happened, and the loop as it was written goes on from there.
#include "../forms.h"
#define MANY 64
static inline bool hits(u8 c) { return (c == '"') | (c == '\\') | (c < 32); }
u32 find(const u8 *p, u32 n) {
    u32 i = 0;
    for (; i < n && i < 8; i++) if (hits(p[i])) return i;
    for (; n - i >= 16; i += 16) { if (n - i >= MANY && i >= 24) break; u8 bad = 0; for (u32 k = 0; k < 16; k++) bad |= hits(p[i + k]); if (bad) goto rest; }
    for (; n - i >= MANY; i += MANY) { u8 bad = 0; for (u32 k = 0; k < MANY; k++) bad |= hits(p[i + k]); if (bad) goto rest; }
    for (; n - i >= 16; i += 16) { u8 bad = 0; for (u32 k = 0; k < 16; k++) bad |= hits(p[i + k]); if (bad) goto rest; }
rest:
    for (; i < n; i++) if (hits(p[i])) return i;
    return n;
}
u32 count(const u8 *p, u32 n) {
    u32 sum = 0, i = 0;
    for (; n - i >= MANY; i += MANY) { u8 part = 0; for (u32 k = 0; k < MANY; k++) if (p[i + k] == '\n') part += 1; if (__builtin_add_overflow(sum, part, &sum)) abort(); }
    for (; i < n; i++) if (p[i] == '\n') if (__builtin_add_overflow(sum, 1, &sum)) abort();
    return sum;
}
typedef struct { u8 r, g, b, a; } Pixel;
static inline u8 mix(u8 x, u8 y, u8 a, u32 *bad) {
    u32 t = (u32)x * a + (u32)y * (255 - a) + 128, w = (t + (t >> 8)) >> 8;
    *bad |= w > 255;
    return (u8)w;
}
static inline Pixel over(Pixel p, Pixel q, u32 *bad) { return (Pixel){mix(p.r, q.r, p.a, bad), mix(p.g, q.g, p.a, bad), mix(p.b, q.b, p.a, bad), mix(255, q.a, p.a, bad)}; }
void blend(Pixel *to, u32 n, const Pixel *from, u32 m) {
    if (n != m) abort();
    u32 i = 0, bad = 0;
    for (; n - i >= MANY; i += MANY) {
        Pixel out[MANY];
        for (u32 k = 0; k < MANY; k++) out[k] = over(from[i + k], to[i + k], &bad);
        if (bad) break;
        memcpy(to + i, out, sizeof out);
    }
    for (; i < n; i++) { bad = 0; to[i] = over(from[i], to[i], &bad); if (bad) abort(); }
}
u64 total(const u32 *p, u32 n) {
    u64 sum = 0; u32 i = 0;
    for (; n - i >= MANY; i += MANY) { u64 part = 0; for (u32 k = 0; k < MANY; k++) part += p[i + k]; if (__builtin_add_overflow(sum, part, &sum)) abort(); }
    for (; i < n; i++) if (__builtin_add_overflow(sum, p[i], &sum)) abort();
    return sum;
}
void adds(u32 *to, u32 n, const u32 *a, u32 an, const u32 *b, u32 bn) {
    if (n != an || an != bn) abort();
    u32 i = 0;
    for (; n - i >= MANY; i += MANY) {
        u32 out[MANY], bad = 0;
        for (u32 k = 0; k < MANY; k++) { u32 s = a[i + k] + b[i + k]; bad |= s < a[i + k]; out[k] = s; }
        if (bad) break;
        memcpy(to + i, out, sizeof out);
    }
    for (; i < n; i++) if (__builtin_add_overflow(a[i], b[i], &to[i])) abort();
}
