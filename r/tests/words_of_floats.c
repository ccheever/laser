// A float that is a word, and one that isn't: the short way (`try_`) says what the long one (`each_`) says. Each f32, and f64 at the edges and anywhere. cut.c [1 for all]
#define SHIP 1
static const char *const kinds[1], *const files[1];
#include "rt.h"
static u64 s = 88172645463325252u; static u64 next(void) { s ^= s << 13; s ^= s >> 7; s ^= s << 17; return s * 0x9e3779b97f4a7c15u; }
static u64 bad;
#define ONE(t, from, a) { t x = 0, y = 0; bool p = each_##t##_##from(a, &x), q = try_##t##_##from(a, &y); if (p != q || (p && x != y)) { if (!bad++) printf(#t " " #from " %a\n", (f64)a); } }
#define ALL(from, a) { from a_ = a; __asm__("" : "+m"(a_)); ONE(u8, from, a_) ONE(u16, from, a_) ONE(u32, from, a_) ONE(u64, from, a_) ONE(i8, from, a_) ONE(i16, from, a_) ONE(i32, from, a_) ONE(i64, from, a_) }
// The same in a function that has more variables than registers. With `asm goto` in rt.h, Clang 21 and 22 lose one here where they make vectors of code without a loop, but not if these are static. If test.py says that
// nobody finds this any more, Clang may have been repaired.
__attribute__((noinline)) i32 other(i32 a, i32 b) { __asm__("" : "+r"(a)); return a * 3 + b; }
#define V(m) m(0) m(1) m(2) m(3) m(4) m(5) m(6) m(7) m(8) m(9) m(10) m(11) m(12) m(13) m(14) m(15) m(16) m(17) m(18) m(19) m(20) m(21) m(22) m(23) m(24) m(25) m(27)
#define GET(k) i32 v##k = v[k];
#define PUT(k) out[k] = v##k;
#define CROWD(name, T) __attribute__((noinline)) void name(f64 *x, i32 *v, int n, i32 *out) { static void *const tab[] = {&&L0, &&L1, &&no}; u32 i = 0; V(GET) i32 r; \
  L0: if (--n < 0) goto out; if (--n < 0) goto out; \
    if (!T(x[i++ % 64], &r)) goto no; v2 -= r; \
    if (!T(x[i++ % 64], &r)) goto L0; v13 -= r; \
    v8 = v15 * 31 + v17; v5 = other(v6, v18); \
  L1: if (--n < 0) goto out; \
    if (T(x[i++ % 64], &r)) v15 += r; else v22 ^= v11; \
    v24 = v8 * 31 + v6; v4 = T(x[i++ % 64], &r) ? r : v13; goto *tab[(u32)v0 % 3]; \
  no: if (--n < 0) goto out; goto *tab[(u32)v2 % 2]; \
  out: V(PUT) }
CROWD(short_way, try_i32_f64) CROWD(long_way, each_i32_f64)
static void crowd(void) {
    static f64 x[64]; static i32 v[64], a[28], b[28];
    for (u32 k = 0; k < 200; k++) { for (int i = 0; i < 64; i++) { u64 r = next(); v[i] = (i32)(r >> 32) % 100000; x[i] = (f64)(r % 4096) + (r >> 12 & 1) * 0.5; }
        for (int n = 1; n < 40; n++) { short_way(x, v, n, a); long_way(x, v, n, b); if (memcmp(a, b, sizeof a) && !bad++) puts("another variable is lost"); } }
}
int main(int n, char **v) {
    crowd();
    u64 step = n > 1 ? 1 : 4099, most = n > 1 ? 1000000000 : 3000000;
    for (u64 i = 0; i < 1ull << 32; i += step) ALL(f32, of_bits_u32((u32)i))
    for (int k = 0; k < 66; k++) for (int j = -300; j <= 300; j++) for (int h = -2; h <= 2; h++) for (int m = 0; m < 2; m++) {     // near each power of two, whole, half, and the floats next to them
        f64 a = (f64)(k == 65 ? 0 : k == 64 ? 0x1p64 : (f64)(1ull << k)) + j * 0.5; ALL(f64, of_bits_u64(raw_f64(m ? -a : a) + (u64)(i64)h)) ALL(f32, (f32)(m ? -a : a)) }
    for (u64 i = 0; i < most; i++) { u64 r = next(); ALL(f64, of_bits_u64(r)) ALL(f64, (f64)(i64)(r >> (r & 63)) * (r >> 6 & 1 ? 1 : -0.5)) }
    printf("%llu wrong\n", (unsigned long long)bad); return bad != 0;
}
