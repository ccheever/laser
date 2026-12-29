// ./race S.dylib RUST.dylib COPY.dylib ROUNDS [WORD]: thread CPU time of the same work in all three, one after the other, in an order that changes each round.
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef uint64_t u64; typedef uint32_t u32; typedef uint8_t u8;
static u64 seed = 88172645463325252ull;
static u64 next(void) { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return seed * 0x2545f4914f6cdd1dull; }
static u64 now(void) { return clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID); }
enum { MOST = 1000000 };
static u64 keys[MOST], asked[MOST], work[MOST], pure[MOST];
static u8 text[MOST * 24], text2[MOST * 24], out[3][MOST * 32];
static u32 ends[MOST], ends2[MOST];
static double reals[MOST];
static struct Lib { void *h; void *numbers[8], *texts[8]; } libs[3];
#define F(l, name, gives, ...) ((gives (*)(__VA_ARGS__))dlsym(libs[l].h, name))

static u32 names(u8 *to, u32 *end, const u64 *from, u32 n) {
    u32 at = 0;
    for (u32 i = 0; i < n; i++) at += sprintf((char *)to + at, "k%llx", (unsigned long long)(from[i] >> (from[i] % 40))), end[i] = at;
    return at;
}
static u64 job(int what, int l, u32 n, u64 *gave) {         // time for about a million things
    u32 times = 200000 / n + 1;
    u64 t, all = 0, r = 0;
    switch (what) {
    case 0: for (t = now(); times--;) F(l, "numbers_in", void, void *, const u64 *, u32)(libs[l].numbers, keys, n); all = now() - t; break;
    case 1: for (t = now(); times--;) r += F(l, "numbers_out", u64, void *, const u64 *, u32)(libs[l].numbers, asked, n); all = now() - t; break;
    case 2: for (t = now(); times--;) F(l, "texts_in", void, void *, const u8 *, u32, const u32 *, u32)(libs[l].texts, text, ends[n - 1], ends, n); all = now() - t; break;
    case 3: for (t = now(); times--;) r += F(l, "texts_out", u64, void *, const u8 *, u32, const u32 *, u32)(libs[l].texts, text2, ends2[n - 1], ends2, n); all = now() - t; break;
    case 4:                                                 // others each time, or the processor learns them by heart
        times = MOST / n, memcpy(work, pure, sizeof work), t = now();
        for (u32 i = 0; i < times; i++) F(l, "sort_numbers", void, u64 *, u32)(work + i * n, n);
        all = now() - t;
        for (u32 i = 0; i < MOST; i++) r = r * 31 + work[i];
        break;
    case 5: t = now(); r = F(l, "write_numbers", u32, const u64 *, u32, u8 *, u32)(asked, n, out[l], sizeof out[l]); all = now() - t; break;
    case 6: t = now(); r = F(l, "write_reals", u32, const double *, u32, u8 *, u32)(reals, n, out[l], sizeof out[l]); all = now() - t; break;
    }
    *gave = r;
    return all;
}
int main(int c, char **v) {
    static const char *what[] = {"map_u64_in", "map_u64_out", "map_text_in", "map_text_out", "sort_u64", "u64_text", "f64_text"};
    for (int l = 0; l < 3; l++) if (!(libs[l].h = dlopen(v[l + 1], RTLD_NOW | RTLD_LOCAL))) return puts(dlerror()), 1;
    int rounds = atoi(v[4]);
    for (int w = 0; w < 7; w++) for (int size = 0; size < 3; size++) {
        static const u32 sizes[] = {1000, 30000, 1000000}, few[] = {100, 10000, 1000000};
        u32 n = w == 4 ? few[size] : sizes[size];
        if (w >= 5 && size != 1 || c > 5 && !strstr(what[w], v[5])) continue;
        for (u32 i = 0; i < n; i++) keys[i] = asked[i] = next();
        for (u32 i = 0; i < MOST; i++) pure[i] = next();
        for (u32 i = n - 1; i; i--) { u32 j = next() % (i + 1); u64 x = asked[i]; asked[i] = asked[j], asked[j] = x; }
        names(text, ends, keys, n), names(text2, ends2, asked, n);
        if (w >= 5) for (u32 i = 0; i < n; i++) asked[i] >>= next() % 64, reals[i] = i % 4 ? (double)(int64_t)(next() % 2000000000) / 1000 - 5e5 : (double)next() / 3e7;
        u64 r[3], ignore;
        if (w == 1 || w == 3) for (int l = 0; l < 3; l++) job(w - 1, l, n, &ignore);
        for (int i = 0; i < rounds; i++) {
            u64 t[3];
            for (int k = 0; k < 3; k++) { int l = (i + k) % 3; t[l] = job(w, l, n, &r[l]); }
            // For the length only: of two that are equally near, Rust writes the larger one, and we the even one, as JavaScript and Python do.
            if (r[0] != r[1]) return printf("%s %u: not the same: %llu, %llu\n", what[w], n, (unsigned long long)r[0], (unsigned long long)r[1]), 1;
            printf("%d %s_%u %llu %llu %llu\n", i, what[w], n, (unsigned long long)t[0], (unsigned long long)t[1], (unsigned long long)t[2]);
        }
    }
}
