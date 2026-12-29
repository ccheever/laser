#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef uint64_t u64; typedef uint32_t u32; typedef uint16_t u16;
static u64 now(void) { return clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID); }
int main(int c, char **v) {
    void *l = dlopen(v[1], RTLD_NOW); float (*half)(const u16 *, u32, const float *, u32) = dlsym(l, "dot"), (*full)(const float *, u32, const float *, u32) = dlsym(l, "dot_full");
    enum { D = 768, V = 40000 }; float *big = malloc(D * V * 4ul), q[D]; u16 *h = malloc(D * V * 2ul); u64 rng = 88172645463325252; double sums[3] = {0};
    for (u64 i = 0; i < D * V; i++) { rng ^= rng << 13, rng ^= rng >> 7, rng ^= rng << 17; __fp16 x = (float)((int)(rng % 2001) - 1000) / 1000; big[i] = x; memcpy(h + i, &x, 2); } memcpy(q, big, sizeof q);
    static const char *names[] = {"cached", "large"};
    for (int k = -2; k < 101; k++) for (int w = 0; w < 2; w++) { u64 t[3]; int o[3] = {0, 1, 2}; for (int i = 2; i > 0; i--) { rng ^= rng << 13, rng ^= rng >> 7, rng ^= rng << 17; int j = rng % (i + 1), s = o[i]; o[i] = o[j]; o[j] = s; }
        for (int i = 0; i < 3; i++) { double s = 0; u64 a = now(); for (int r = 0; r < (w ? 1 : 200); r++) for (int j = 0; j < (w ? V : 40); j++) s += o[i] == 2 ? half(h + j * D, D, q, D) : full(big + j * D, D, q, D); t[o[i]] = now() - a; sums[o[i]] += s; }
        if (k >= 0) printf("%d %s %llu %llu %llu\n", k, names[w], t[0], t[1], t[2]); }
    if (sums[0] != sums[2]) return puts("they differ"), 1;
}
