#include <stdint.h>
typedef double f64; typedef uint32_t u32; typedef uint64_t u64;
f64 nondet_f(void); u32 nondet_u(void);
void whole(void) { f64 x = nondet_f(); __CPROVER_assume(x >= 0 && x < 4294967296.0); u64 y = (u64)x; __CPROVER_assert(y <= 0xffffffffu, "fits"); }
void nan_in(void) { f64 x = nondet_f(); __CPROVER_assert(!(x >= 0 && x < 1) || x == x, "no nan"); }
void share(void) { f64 w = nondet_f(), g = nondet_f(); u32 n = nondet_u(); __CPROVER_assume(w >= 0 && w <= 1e6 && g >= 0 && g <= 1000 && n >= 1 && n <= 10000);
  f64 free = w - g * (n - 1); if (free < 0) free = 0; f64 each = free / n; __CPROVER_assert(each >= 0 && each <= 1e6, "each is in range"); }
void clamp(void) { f64 x = nondet_f(), lo = nondet_f(), hi = nondet_f(); __CPROVER_assume(lo <= hi && x == x); f64 y = x < lo ? lo : x > hi ? hi : x; __CPROVER_assert(y >= lo && y <= hi, "between"); }
void add(void) { f64 a = nondet_f(), b = nondet_f(); __CPROVER_assume(a >= 0 && a <= 1e9 && b >= 0 && b <= 1e9); f64 s = a + b; __CPROVER_assert(s >= a && s >= b, "no less"); }
void lost(void) { f64 a = nondet_f(), b = nondet_f(); __CPROVER_assume(a >= 0 && a <= 1e9 && b >= 0 && b <= 1e9); __CPROVER_assert((a + b) - b == a, "FALSE on purpose"); }
#define GIVEN f64 w = nondet_f(), g = nondet_f(); u32 n = nondet_u(); __CPROVER_assume(w >= 0 && w <= 1e6 && g >= 0 && g <= 1000 && n >= 1 && n <= 10000); f64 free = w - g * (n - 1); if (free < 0) free = 0; f64 each = free / n;
void reached(void) { GIVEN __CPROVER_assert(0, "FALSE on purpose: this is reached"); }
void lower(void) { GIVEN __CPROVER_assert(each <= 9e5, "FALSE on purpose: 1e6 is possible"); }
void parts(void) { GIVEN __CPROVER_assert(each * n <= w + 1e-3, "the parts are no more than the whole"); }
void mono(void) { GIVEN f64 w2 = nondet_f(); __CPROVER_assume(w2 >= w && w2 <= 1e6); f64 f2 = w2 - g * (n - 1); if (f2 < 0) f2 = 0; __CPROVER_assert(f2 / n >= each, "more room, no less each"); }
void step(void) { f64 at = nondet_f(), x = nondet_f(), g = nondet_f(); __CPROVER_assume(at >= 0 && at <= 1e12 && x >= 0 && x <= 1e6 && g >= 0 && g <= 1000); f64 to = at + x + g; __CPROVER_assert(to >= at, "forward"); }
void nonan(void) { f64 a = nondet_f(), b = nondet_f(); __CPROVER_assume(a - a == 0 && b - b == 0); f64 c = a * b; __CPROVER_assert(c == c, "finite times finite is no nan"); }
void nonan2(void) { f64 a = nondet_f(), b = nondet_f(), d = nondet_f(); __CPROVER_assume(a - a == 0 && b - b == 0 && d - d == 0); f64 c = a * b - d; __CPROVER_assert(c == c, "still no nan"); }
