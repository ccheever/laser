// S against Rust with Rayon, on the wall clock: ./race ROUNDS. One line for each round and workload, in random order, with nanoseconds for S, Rust, and a second copy of the Rust.
// The rule, written before the first run: the median of S / Rust and the upper end of its 95% interval are at most 1.05, with 8 threads each.
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef uint32_t u32; typedef uint64_t u64; typedef uint8_t u8;
static u64 now(void) { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW); }
static u64 rng = 88172645463325252u; static u32 next(void) { rng ^= rng << 13, rng ^= rng >> 7, rng ^= rng << 17; return rng >> 16; }
typedef void Hist(u32 *, u32, const u8 *, u32); typedef u64 Sum(const void *, u32); typedef u32 Most(const u32 *, u32); typedef u32 Find(const u8 *, u32, u8);
enum { N = 100000000 };
int main(int c, char **v) {
    int rounds = c > 1 ? atoi(v[1]) : 41;
    void *lib[3] = { dlopen("./share.dylib", RTLD_NOW | RTLD_LOCAL), dlopen("./rust1.dylib", RTLD_NOW | RTLD_LOCAL), dlopen("./rust2.dylib", RTLD_NOW | RTLD_LOCAL) };
    u8 *bytes = malloc(N), *hay = malloc(N); u32 *words = malloc(N * 4ull); u64 *wide = malloc(N / 2 * 8ull);
    for (u32 i = 0; i < N; i++) bytes[i] = next(), hay[i] = 1 + next() % 255, words[i] = next();
    for (u32 i = 0; i < N / 2; i++) wide[i] = next();
    // name in S, in Rust, and what it takes: a histogram, a sum, a maximum, a search
    static const struct { const char *name, *s, *r; int kind; } W[] = { {"histogram", "histogram", "r_histogram", 0}, {"sum", "sum", "r_sum", 1}, {"sum_checked", "sum", "r_sum_checked", 1}, {"sum_words", "sum_words", "r_sum_words", 2},
        {"max", "highest", "r_highest", 3}, {"find", "find", "r_find", 4}, {"find_parts", "find", "r_find_parts", 4}, {"find_fast", "find_fast", "r_find_fast", 4}, {"few", "few", "few_plain", 5} };
    enum { WS = sizeof W / sizeof *W };
    for (int round = -2; round < rounds; round++) for (int w0 = 0, first = next() % WS; w0 < WS; w0++) {
        int w = (w0 + first) % WS, a = next() % 3, step = 1 + next() % 2; u64 t[3], got[3] = {0};
        u32 where = N / 2 + next() % (N / 2); hay[where] = 0;
        for (int k0 = 0; k0 < 3; k0++) {
            int k = (a + k0 * step) % 3, few = W[w].kind == 5; void *f = dlsym(lib[few ? 0 : k], k ? W[w].r : W[w].s);
            if (!f) return puts(W[w].name), 1;
            u32 counts[256] = {0}; u64 b = now();
            switch (W[w].kind) {
            case 0: ((Hist *)f)(counts, 256, bytes, N); break;
            case 1: got[k] = ((Sum *)f)(words, N); break;
            case 2: got[k] = ((Sum *)f)(wide, N / 2); break;
            case 3: got[k] = ((Most *)f)(words, N); break;
            case 4: got[k] = ((Find *)f)(hay, N, 0); break;
            case 5: for (int i = 0; i < 500; i++) ((Hist *)f)(counts, 256, bytes, 1000); break;
            }
            t[k] = now() - b;
            for (int i = 0; i < 256; i++) got[k] = got[k] * 31 + counts[i];
        }
        hay[where] = 1;
        if (got[0] != got[1] || got[0] != got[2]) return printf("%s: %llu %llu %llu\n", W[w].name, got[0], got[1], got[2]), 1;
        if (round >= 0) printf("%d %s %llu %llu %llu\n", round, W[w].name, t[0], t[1], t[2]), fflush(stdout);
    }
}
