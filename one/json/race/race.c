// race S.dylib RUST.dylib COPY.dylib TEXTS ROUNDS [WHAT WHICH]: prints round, work, and the nanoseconds of each. With WHAT and WHICH it reads one text once and prints how much memory that took at most.
#include <dlfcn.h>
#include <libproc.h>
#include <unistd.h>

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <time.h>
typedef uint32_t u32; typedef uint8_t u8; typedef struct { _Alignas(16) u8 b[256]; } Box;
typedef struct {
    u32 (*parse)(Box *, const u8 *, u32), (*root)(const Box *), (*len)(const Box *, u32), (*item)(const Box *, u32, u32), (*find)(const Box *, u32, const u8 *, u32),
        (*set)(Box *, u32, const u8 *, u32, const u8 *, u32), (*remove)(Box *, u32, const u8 *, u32), (*write)(const Box *, u32, Box *), (*copy)(const Box *, u8 *, u32);
    void (*end)(Box *), (*end_out)(Box *);
} Lib;
static Lib load(const char *p) {
    void *h = dlopen(p, RTLD_NOW | RTLD_LOCAL); if (!h) { puts(dlerror()); exit(1); }
    Lib l; 
#define F(x) if (!(l.x = dlsym(h, "json_" #x))) { puts("no " #x); exit(1); }
    F(parse) F(root) F(len) F(item) F(find) F(set) F(remove) F(write) F(copy) F(end) F(end_out)
    return l;
}
static u8 *text[8]; static u32 len[8]; static const char *NAMES[] = {"numbers", "posts", "rows", "prose", "small", "wide", "edits", "out"};

static uint64_t now(void) { return clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID); }
static u8 *big; static u32 bigs;
static uint64_t work(const Lib *l, int w, uint64_t *sum) {
    Box d = {0}, o = {0}; uint64_t t = 0, x = 0; char name[32], v[32];
#define NO(e) if (e) { printf("%s failed\n", NAMES[w]); exit(1); }
    if (w < 4) { t = now(); NO(l->parse(&d, text[w], len[w])) t = now() - t; x = l->len(&d, l->root(&d)); }
    else if (w == 4) { t = now(); for (int i = 0; i < 2000; i++) { NO(l->parse(&d, text[4], len[4])) x += l->root(&d); } t = now() - t; x = 0; }
    else if (w == 5) {
        NO(l->parse(&d, text[5], len[5])) u32 r = l->root(&d);
        t = now(); for (int i = 0; i < 10000; i++) { u32 n = sprintf(name, "member number %d", i * 13 % 10007); u32 f = l->find(&d, r, (u8 *)name, n); x += f != ~0u; } t = now() - t;
    } else if (w == 6) {
        NO(l->parse(&d, text[5], len[5])) u32 r = l->root(&d);
        t = now();
        for (int i = 0; i < 1000; i++) { u32 n = sprintf(name, "member number %d", i * 7919 % 10007), m = sprintf(v, "[%d,{\"a\":true}]", i); NO(l->set(&d, r, (u8 *)name, n, (u8 *)v, m)) }
        for (int i = 0; i < 1000; i++) { u32 n = sprintf(name, "new %d", i), m = sprintf(v, "\"%d\"", i); NO(l->set(&d, r, (u8 *)name, n, (u8 *)v, m)) }
        for (int i = 0; i < 100; i++) { u32 n = sprintf(name, "member number %d", (i + 2000) * 7919 % 10007); NO(l->remove(&d, r, (u8 *)name, n)) }
        t = now() - t; x = l->len(&d, r);
    } else { NO(l->parse(&d, text[1], len[1])) t = now(); u32 n = l->write(&d, l->root(&d), &o); t = now() - t; x = n; }
    if (w != 4) { u32 n = l->write(&d, l->root(&d), &o); if (n > bigs) big = realloc(big, bigs = n * 2); l->copy(&o, big, n); for (u32 i = 0; i < n; i++) x = (x ^ big[i]) * 0x100000001b3; }
    l->end(&d); l->end_out(&o); *sum = x;
    return t;
}
static uint64_t foot(void) { struct rusage_info_v4 i; proc_pid_rusage(getpid(), RUSAGE_INFO_V4, (rusage_info_t *)&i); return i.ri_lifetime_max_phys_footprint; }
int main(int argc, char **argv) {
    for (int i = 0; i < 6; i++) { char p[999]; sprintf(p, "%s/%s", argv[4], NAMES[i]); FILE *f = fopen(p, "rb"); fseek(f, 0, 2); len[i] = ftell(f); rewind(f); text[i] = malloc(len[i]); fread(text[i], 1, len[i], f); fclose(f); }
    if (argc > 7) {
        Lib l = load(argv[1 + atoi(argv[7])]); int w = atoi(argv[6]); Box d = {0};
        l.parse(&d, (u8 *)"1", 1); uint64_t a = foot(); l.parse(&d, text[w], len[w]); printf("%s %s %llu\n", NAMES[w], argv[7], foot() - a); return 0;
    }
    Lib l[3] = {load(argv[1]), load(argv[2]), load(argv[3])}; int rounds = atoi(argv[5]); uint64_t rng = 88172645463325252;
#define R(n) (rng ^= rng << 13, rng ^= rng >> 7, rng ^= rng << 17, (int)(rng % (n)))
    for (int k = -3; k < rounds; k++) for (int w = 0; w < 8; w++) {
        uint64_t t[3], x[3]; int o[3] = {0, 1, 2}; for (int i = 2; i > 0; i--) { int j = R(i + 1), s = o[i]; o[i] = o[j]; o[j] = s; }
        for (int i = 0; i < 3; i++) t[o[i]] = work(&l[o[i]], w, &x[o[i]]);
        if (x[0] != x[1] || x[0] != x[2]) { printf("%s: other answers\n", NAMES[w]); return 1; }
        if (k >= 0) printf("%d %s %llu %llu %llu\n", k, NAMES[w], t[0], t[1], t[2]);
    }
}
