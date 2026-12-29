#define _GNU_SOURCE
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <time.h>
typedef uint64_t u64; typedef uint32_t u32;
static u64 now(void) { struct timespec t; clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t); return t.tv_sec * 1000000000ull + t.tv_nsec; }
// 256 MB: made and filled, read in no order, and in order. With small pages, with small pages again, and with the advice that pieces.h gives. For Linux: glibc 2.43 gives this advice by itself, so small pages are asked for here.
int main(int c, char **v) {
    enum { N = 64 << 20 }; u64 rng = 88172645463325252, sink = 0; static const char *names[] = {"fill", "no_order", "in_order"};
    for (int k = 0; k < 31; k++) { u64 t[3][3]; int o[3] = {0, 1, 2}; for (int i = 2; i > 0; i--) { rng ^= rng << 13, rng ^= rng >> 7, rng ^= rng << 17; int j = rng % (i + 1), s = o[i]; o[i] = o[j]; o[j] = s; }
        for (int i = 0; i < 3; i++) { u64 a = now(); u32 *p = realloc(0, N * 4ul); { u64 at = ((u64)p + 4095) & ~4095ull; madvise((void *)at, ((u64)p + N * 4ul - at) & ~4095ull, o[i] == 2 ? MADV_HUGEPAGE : MADV_NOHUGEPAGE); }
            for (u32 j = 0; j < N; j++) p[j] = j * 2654435761u; t[0][o[i]] = now() - a;
            a = now(); u32 x = 1; for (u32 j = 0; j < 4000000; j++) { x = x * 1664525u + 1013904223u; sink += p[x >> 6]; } t[1][o[i]] = now() - a;
            a = now(); for (u32 j = 0; j < N; j++) sink += p[j]; t[2][o[i]] = now() - a; free(p); }
        for (int w = 0; w < 3; w++) printf("%d %s %llu %llu %llu\n", k, names[w], (unsigned long long)t[w][0], (unsigned long long)t[w][1], (unsigned long long)t[w][2]); }
    return sink == 1;
}
