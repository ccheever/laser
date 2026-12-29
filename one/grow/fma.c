#include <stdio.h>
#include <string.h>
#include <stdint.h>
typedef double f64; typedef uint64_t u64;
__attribute__((noinline)) f64 mix(f64 a, f64 b, f64 c) { return a * b + c; }
__attribute__((noinline)) f64 sum(const f64 *x, unsigned n) { f64 s = 0; for (unsigned i = 0; i < n; i++) s += x[i]; return s; }
__attribute__((noinline)) f64 none(f64 a, f64 b) { return a - b; }
int main(void) { f64 x[1000]; for (int i = 0; i < 1000; i++) x[i] = 1.0 / (i + 1); f64 inf = 1e308 * 10; volatile f64 v = inf;
  f64 r[4] = { mix(0.1, 10, -1), sum(x, 1000), none(v, v), mix(1e308, 10, -v) }; for (int i = 0; i < 4; i++) { u64 b; memcpy(&b, r + i, 8); printf("%016llx ", (unsigned long long)b); } puts(""); }
