// race CHECKS ROUNDS s.dylib c.dylib c2.dylib: first the answers, then thread CPU time as CSV, one line for each kernel and round.
#include <dlfcn.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef uint8_t u8; typedef uint32_t u32; typedef uint64_t u64; typedef int16_t i16;
typedef struct {
    void (*sha)(u32 *, const u8 *, u32); u32 (*crc)(const u8 *, u32), (*scan)(const u8 *, u32); float (*dot)(const float *, u32, const float *, u32);
    void (*mix)(i16 *, u32, const i16 *, u32, const i16 *, u32, i16, i16), (*hex)(u8 *, u32, const u8 *, u32); u32 (*lines)(const u8 *, u32); void (*mul4)(float *, u32, const float *, const float *, u32);
} Side;
static const char *names[] = {"sha", "crc", "scan", "dot", "mix", "hex", "lines", "mul4"};
static u64 state = 88172645463325252ull;
static u64 rnd(void) { state ^= state << 13; state ^= state >> 7; return state ^= state << 17; }
enum { N = 1 << 16 };
static u8 in[N + 64], other[N + 64], out[3][4 * N + 64];
static u32 lens[4096];
static double now(void) { struct timespec t; clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t); return t.tv_sec * 1e9 + t.tv_nsec; }

static u64 run(const Side *s, int k, u32 n, u8 *to, u32 times) {
    u64 sum = 0;
    for (u32 t = 0; t < times; t++) switch (k) {
        case 0: { u32 st[8] = {1, 2, 3, 4, 5, 6, 7, 8}; s->sha(st, in, n / 64); for (int i = 0; i < 8; i++) sum = sum * 31 + st[i]; break; }
        case 1: sum += s->crc(in, n); break;
        case 2: for (u32 i = 0; i < 4096; i++) sum += s->scan(other + i * 8 % (N - 64), lens[i]); break;
        case 3: { float x = s->dot((float *)in, n / 4, (float *)other, n / 4); u32 b; memcpy(&b, &x, 4); sum += x != x ? 7 : b; break; }
        case 4: s->mix((i16 *)to, n / 2, (i16 *)in, n / 2, (i16 *)other, n / 2, (i16)n, -20000); break;
        case 5: s->hex(to, 2 * n, in, n); break;
        case 6: sum += s->lines(in, n); break;
        case 7: s->mul4((float *)to, n / 64, (float *)other, (float *)in, n / 64); break;
    }
    return sum;
}

static void fill(int k, u32 n, bool race) {
    for (u32 i = 0; i < N; i++) in[i] = k == 6 && rnd() % 40 == 0 ? '\n' : rnd(), other[i] = rnd();
    if (k == 3 || k == 7) for (u32 i = 0; i < N / 4; i++) ((float *)in)[i] = (int)(rnd() % 2000 - 1000) / 8.0f, ((float *)other)[i] = (int)(rnd() % 2000 - 1000) / 16.0f;
    if (k == 2) { for (u32 i = 0; i < N; i++) other[i] = rnd() % (race ? 97 : 23) == 0 ? "\"\\\n\1"[rnd() % 4] : 'a' + rnd() % 26; for (u32 i = 0; i < 4096; i++) lens[i] = rnd() % 65; }
}

int main(int argc, char **argv) {
    Side s[3];
    for (int i = 0; i < 3; i++) {
        void *lib = dlopen(argv[3 + i], RTLD_NOW);
        if (!lib) return puts(dlerror()), 1;
        void **f = (void **)&s[i];
        for (int k = 0; k < 8; k++) if (!(f[k] = dlsym(lib, names[k]))) return printf("no %s in %s\n", names[k], argv[3 + i]), 1;
    }
    for (int k = 0; k < 8; k++) for (int c = atoi(argv[1]); c; c--) {
        u32 n = c % 4 ? rnd() % 300 : rnd() % 20000;
        fill(k, n, false);
        if (k == 0 || k == 7) n &= ~63u; if (k == 3) n &= ~3u; if (k == 4) n &= ~1u;
        memset(out, 0, sizeof out);
        u64 a = run(&s[0], k, n, out[0], 1), b = run(&s[1], k, n, out[1], 1);
        if (a != b || memcmp(out[0], out[1], sizeof out[0])) return printf("%s differs for %u bytes\n", names[k], n), 1;
    }
    int rounds = atoi(argv[2]);
    u64 all = 0;
    for (int k = 0; k < 8 && rounds; k++) {
        u32 n = k == 2 ? 0 : 16384, times = 1;
        fill(k, n, true);
        for (double t = 0; t < 3e5; times *= 2) { t = now(); all += run(&s[1], k, n, out[1], times); t = now() - t; }
        for (int r = 0; r < rounds; r++) {
            double took[3];
            int first = rnd() % 3, way = rnd() % 2 ? 1 : 2;
            for (int j = 0; j < 3; j++) { int i = (first + j * way) % 3; double t = now(); all += run(&s[i], k, n, out[1], times); took[i] = (now() - t) / times; }
            printf("%s,%d,%.1f,%.1f,%.1f\n", names[k], r, took[0], took[1], took[2]);
        }
    }
    fprintf(stderr, "all answers are the same (%llu)\n", all & 1);
}
