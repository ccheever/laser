// S against Rust with Rayon, on the wall clock. ./race ROUNDS: one line for each round and workload, in random order, with nanoseconds for S, Rust, and a second copy of the Rust.
// The rule, written before the first run: S passes a workload if the median of S / Rust is at most 1.10, and the upper end of its 95% interval as well, with 8 threads each.
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef uint32_t u32; typedef uint64_t u64; typedef uint8_t u8;
static u64 now(void) { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW); }
static u64 rng = 88172645463325252u; static u32 next(void) { rng ^= rng << 13, rng ^= rng >> 7, rng ^= rng << 17; return rng >> 16; }
#define GET(lib, name, type) type name##_##lib = (type)dlsym(lib, #name); if (!name##_##lib) return puts(#name), 1
typedef void Sort(u32 *, u32); typedef u64 Sum(const u32 *, u32); typedef void BlurS(u8 *, u32, const u8 *, u32, u32); typedef void Few(u32 *, u32, u32); typedef void Calls(u32 *, u32);
int main(int c, char **v) {
    int rounds = c > 1 ? atoi(v[1]) : 41;
    void *s = dlopen("./once.dylib", RTLD_NOW), *r = dlopen("./rust1.dylib", RTLD_NOW | RTLD_LOCAL), *q = dlopen("./rust2.dylib", RTLD_NOW | RTLD_LOCAL);
    if (!s || !r || !q) return puts(dlerror()), 1;
    GET(s, sort, Sort *); GET(s, sum, Sum *); GET(s, blur, BlurS *); GET(s, few, Few *); GET(s, few_plain, Few *); GET(s, few_calls, Calls *); GET(s, few_calls_plain, Calls *);
    GET(r, r_sort, Sort *); GET(r, r_sum, Sum *); GET(r, r_blur, BlurS *); GET(q, r_sort, Sort *); GET(q, r_sum, Sum *); GET(q, r_blur, BlurS *); GET(r, r_sort_std, Sort *); GET(r, r_sum_std, Sum *);
    u32 n = 10000000, m = 100000000, wide = 8192, area = wide * wide;
    u32 *base = malloc(n * 4), *work = malloc(n * 4), *good = malloc(n * 4), *many = malloc(m * 4ull); u8 *from = malloc(area), *to = malloc(area), *to2 = malloc(area);
    for (u32 i = 0; i < n; i++) base[i] = next();
    for (u32 i = 0; i < m; i++) many[i] = next();
    for (u32 i = 0; i < area; i++) from[i] = next();
    memcpy(good, base, n * 4); r_sort_std_r(good, n); u64 right = r_sum_std_r(many, m); r_blur_r(to2, area, from, area, wide);
    for (int round = -2; round < rounds; round++) for (int w0 = 0, first = next() % 5; w0 < 5; w0++) {
        int w = (w0 + first) % 5; u64 t[4] = {0}; int a = next() % 3, step = 1 + next() % 2;
        for (int k0 = 0; k0 < 3; k0++) {
            int k = (a + k0 * step) % 3; u64 b = 0;
            if (w == 0) {
                memcpy(work, base, n * 4); b = now(); (k == 0 ? sort_s : k == 1 ? r_sort_r : r_sort_q)(work, n); t[k] = now() - b;
                if (memcmp(work, good, n * 4)) return puts("not sorted"), 1;
            } else if (w == 1) {
                b = now(); u64 x = (k == 0 ? sum_s : k == 1 ? r_sum_r : r_sum_q)(many, m); t[k] = now() - b;
                if (x != right) return puts("wrong sum"), 1;
            } else if (w == 2) {
                memset(to, 0, area); b = now(); (k == 0 ? blur_s : k == 1 ? r_blur_r : r_blur_q)(to, area, from, area, wide); t[k] = now() - b;
                if (memcmp(to, to2, area)) return puts("wrong picture"), 1;
            } else if (w == 3) {
                b = now(); for (int i = 0; i < 2000; i++) (k == 0 ? few_s : few_plain_s)(work, 1000, i); t[k] = now() - b;
            } else {
                b = now(); for (int i = 0; i < 500; i++) (k == 0 ? few_calls_s : few_calls_plain_s)(work, 1000); t[k] = now() - b;
            }
        }
        if (round >= 0) printf("%d %s %llu %llu %llu\n", round, (const char *[]){"sort", "sum", "blur", "few", "few_calls"}[w], t[0], t[1], t[2]), fflush(stdout);
    }
}
