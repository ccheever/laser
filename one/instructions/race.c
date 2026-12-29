// race CHECKS ROUNDS LIBRARY…: first the answers of all are compared, then thread CPU time as CSV, one line for each kernel, size and round.
#include <dlfcn.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef uint8_t u8; typedef uint32_t u32; typedef uint64_t u64;
typedef struct { u32 (*find)(const u8 *, u32), (*count)(const u8 *, u32); u64 (*sum)(const u32 *, u32); void (*blend)(u8 *, u32, const u8 *, u32); u64 (*add)(u64 *, u32, const u64 *, u32); } Side;
static const char *names[] = {"find", "count", "sum", "blend", "add"};
static u64 state = 88172645463325252ull;
static u64 rnd(void) { state ^= state << 13; state ^= state >> 7; return state ^= state << 17; }
enum { N = 1 << 16, CALLS = 1024 };
static u8 in[N + 64], start[N + 64], out[N + 64];
static u32 lens[CALLS], at[CALLS];
static double now(void) { struct timespec t; clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t); return t.tv_sec * 1e9 + t.tv_nsec; }

static u64 one(const Side *s, int k, const u8 *a, u8 *to, u32 n) {
    switch (k) {
        case 0: return s->find(a, n);
        case 1: return s->count(a, n);
        case 2: return s->sum((const u32 *)a, n / 4);
        case 3: s->blend(to, n / 4, a, n / 4); return 0;
        default: return s->add((u64 *)to, n / 8, (const u64 *)a, n / 8);
    }
}
static u64 run(const Side *s, int k, u32 n, u32 times) {
    u64 all = 0;
    for (u32 t = 0; t < times; t++) {
        if (n) all += one(s, k, in, out, n);
        else for (u32 i = 0; i < CALLS; i++) all += one(s, k, in + at[i], out + at[i], lens[i]);
    }
    return all;
}
static void fill(int k, u32 odd) {
    static const u32 edges[] = {0, 1, 0xffffffff, 0x80000000, 0x7fffffff, 0xff, 0xffffff00};
    for (u32 i = 0; i < N; i++) in[i] = rnd(), start[i] = rnd();
    if (k == 0) for (u32 i = 0; i < N; i++) in[i] = odd && rnd() % odd == 0 ? "\"\\\n\1\37"[rnd() % 5] : 32 + rnd() % 200 == '"' ? 'a' : 'a' + rnd() % 26;
    if (k == 1 && odd) for (u32 i = 0; i < N; i++) if (odd == 1 || rnd() % odd == 0) in[i] = '\n';
    if (k > 1 && odd) for (u32 i = 0; i < N / 4; i++) { if (rnd() % 2) ((u32 *)in)[i] = edges[rnd() % 7]; if (rnd() % 2) ((u32 *)start)[i] = edges[rnd() % 7]; }
}

int main(int argc, char **argv) {
    int sides = argc - 3 < 128 ? argc - 3 : 128;
    Side s[128];
    pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0);
    for (int i = 0; i < sides; i++) {
        void *lib = dlopen(argv[3 + i], RTLD_NOW | RTLD_LOCAL), **f = (void **)&s[i];
        if (!lib) return puts(dlerror()), 1;
        for (int k = 0; k < 5; k++) if (!(f[k] = dlsym(lib, names[k]))) return printf("no %s in %s\n", names[k], argv[3 + i]), 1;
    }
    static u8 kept[N + 64];
    for (int k = 0; k < 5; k++) for (int c = atoi(argv[1]); c; c--) {
        u32 n = (c % 8 ? rnd() % 700 : rnd() % N) & (k < 2 ? ~0u : k < 4 ? ~3u : ~7u);
        fill(k, c % 5 ? 1 + rnd() % 200 : c % 2);
        u64 want = 0;
        for (int i = 0; i < sides; i++) {
            memcpy(out, start, sizeof out);
            u64 got = one(&s[i], k, in, out, n);
            if (!i) want = got, memcpy(kept, out, sizeof out);
            else if (got != want || memcmp(kept, out, sizeof out)) return fprintf(stderr, "%s: %s and %s differ for %u bytes\n", names[k], argv[3], argv[3 + i], n), 1;
        }
    }
    int rounds = atoi(argv[2]);
    u64 all = 0;
    for (int k = 0; k < 5 && rounds; k++) for (int size = 0; size < 2; size++) {
        u32 n = size ? 0 : 16384, times = 1;                // one long input, or 1,024 short ones of up to 400 bytes
        fill(k, size && k == 0 ? 197 : k == 1 ? 40 : 0);
        memcpy(out, start, sizeof out);
        for (int i = 0; i < CALLS; i++) lens[i] = rnd() % 401 & (k < 2 ? ~0u : k < 4 ? ~3u : ~7u), at[i] = rnd() % (N - 512) & ~15u;
        for (double t = 0; t < 2e5; times *= 2) { t = now(); all += run(&s[1], k, n, times); t = now() - t; }
        for (int r = 0; r < rounds; r++) {
            double took[128];
            int first = rnd() % sides, way = rnd() % 2 ? 1 : sides - 1;
            for (int j = 0; j < sides; j++) { int i = (first + j * way) % sides; double t = now(); all += run(&s[i], k, n, times); took[i] = (now() - t) / times; }
            printf("%s,%s,%d", names[k], size ? "short" : "16 KB", r);
            for (int i = 0; i < sides; i++) printf(",%.1f", took[i]);
            puts("");
        }
    }
    fprintf(stderr, "all answers are the same (%llu)\n", all & 1);
}
