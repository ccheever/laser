// What `total` and `count` cost when every field of every object is looked at first, as copying does, also those that the function
// never reads. Written by hand in C, to know the price before a compiler does it. `-DONCE` does both in one pass.
//     clang -O3 -shared -o obj/eager.dylib eager.c && target/release/js obj/eager.dylib
#include <stdint.h>
typedef uint32_t u32; typedef uint64_t u64;
enum { YES = 39, NO = 31 };
#define PARAMS const u32 *cage, u32 words, u32 at, u32 n, u32 shape, u32 a, u32 b, u32 c, u32 d, u64 *out, u32 room
static inline int number(u32 v) { return (v & 0x80000007) == 4; }
static inline int fine(const u32 *cage, u32 words, u32 v, u32 shape, u32 a, u32 b, u32 c, u32 d) {
    u32 o = v >> 2;
    if (v & 7 || o >= words || words - o < 36) return 0;
    const u32 *p = cage + o;
    u32 on = p[4 + d];
    return (p[0] & 255) == 2 && p[1] == shape && number(p[4 + a]) && number(p[4 + b]) && number(p[4 + c]) && (on == YES || on == NO);
}
static inline int door(u32 words, u32 at, u32 n, u32 a, u32 b, u32 c, u32 d) { return at <= words && n <= words - at && a < 32 && b < 32 && c < 32 && d < 32; }
#define LOOP(WHAT) for (u32 i = 0; i < n; i++) { const u32 *p = cage + (cage[at + i] >> 2) + 4; if (p[d] == YES) sum += WHAT; }
#define ALL for (u32 i = 0; i < n; i++) if (!fine(cage, words, cage[at + i], shape, a, b, c, d)) return 1;
#define BOTH(WHAT) for (u32 i = 0; i < n; i++) { if (!fine(cage, words, cage[at + i], shape, a, b, c, d)) return 1; const u32 *p = cage + (cage[at + i] >> 2) + 4; if (p[d] == YES) sum += WHAT; }
// `-DPACK` writes the fields into flat records while it looks at them, and then runs the ordinary function on those.
typedef struct { u32 id, price, qty; unsigned char active; } Row;
static Row flat[1 << 20];
static u64 __attribute__((noinline)) native_total(const Row *r, u32 n) { u64 sum = 0; for (u32 i = 0; i < n; i++) if (r[i].active) sum += (u64)r[i].price * r[i].qty; return sum; }
static u64 __attribute__((noinline)) native_count(const Row *r, u32 n) { u64 sum = 0; for (u32 i = 0; i < n; i++) if (r[i].active) sum += r[i].qty; return sum; }
static int __attribute__((noinline)) pack(const u32 *cage, u32 words, u32 at, u32 n, u32 shape, u32 a, u32 b, u32 c, u32 d) {
    if (n > 1 << 20) return 0;
    u32 bad = 0;
    for (u32 i = 0; i < n; i++) {
        u32 v = cage[at + i], o = v >> 2;
        if (v & 7 || o >= words || words - o < 36) return 0;
        const u32 *p = cage + o; u32 x = p[4 + a], y = p[4 + b], z = p[4 + c], on = p[4 + d];
        bad |= ((p[0] & 255) ^ 2) | (p[1] ^ shape) | ((x & 0x80000007) ^ 4) | ((y & 0x80000007) ^ 4) | ((z & 0x80000007) ^ 4) | (on != YES && on != NO);
        flat[i] = (Row){ x >> 3, y >> 3, z >> 3, on == YES };
    }
    return !bad;
}
#ifdef PACK
u32 total(PARAMS) { if (!door(words, at, n, a, b, c, d) || !pack(cage, words, at, n, shape, a, b, c, d)) return 1; *out = native_total(flat, n); return 0; }
u32 count(PARAMS) { if (!door(words, at, n, a, b, c, d) || !pack(cage, words, at, n, shape, a, b, c, d)) return 1; *out = native_count(flat, n); return 0; }
#else
#ifdef ONCE
#define BODY(WHAT) BOTH(WHAT)
#else
#define BODY(WHAT) ALL LOOP(WHAT)
#endif
u32 total(PARAMS) { u64 sum = 0; if (!door(words, at, n, a, b, c, d)) return 1; BODY((u64)(p[b] >> 3) * (p[c] >> 3)) *out = sum; return 0; }
u32 count(PARAMS) { u64 sum = 0; if (!door(words, at, n, a, b, c, d)) return 1; BODY((u64)(p[c] >> 3)) *out = sum; return 0; }
#endif
