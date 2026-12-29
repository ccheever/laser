// many S COPY ARENA TEXTS ROUNDS: many documents, each new and ended, as a server would do. Prints round, work, and the nanoseconds of each.
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef uint32_t u32; typedef uint8_t u8; typedef struct { _Alignas(16) u8 b[256]; } Box;
typedef struct { u32 (*parse)(Box *, const u8 *, u32), (*root)(const Box *), (*write)(const Box *, u32, Box *); void (*end)(Box *), (*end_out)(Box *), (*reset)(void); } Lib;
static Lib load(const char *p) { void *h = dlopen(p, RTLD_NOW | RTLD_LOCAL); if (!h) exit(puts(dlerror())); return (Lib){dlsym(h, "json_parse"), dlsym(h, "json_root"), dlsym(h, "json_write"), dlsym(h, "json_end"), dlsym(h, "json_end_out"), dlsym(h, "arena_reset")}; }
static uint64_t now(void) { return clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID); }
static u8 *text[400]; static u32 len[400]; static int texts;
int main(int argc, char **v) {
    Lib l[3] = {load(v[1]), load(v[2]), load(v[3])}; int rounds = atoi(v[5]); uint64_t rng = 88172645463325252, sums[3] = {0};
    char p[999]; sprintf(p, "%s/small", v[4]); FILE *f = fopen(p, "rb"); static u8 small[9999]; u32 sn = fread(small, 1, 9999, f); fclose(f);
    sprintf(p, "%s/posts", v[4]); f = fopen(p, "rb"); static u8 posts[4000000]; u32 pn = fread(posts, 1, 4000000, f); fclose(f);
    for (u8 *at = posts + 2, *end; texts < 400 && (end = memchr(at, '\n', posts + pn - at)); at = end + 1) { text[texts] = at, len[texts] = end - at; while (len[texts] && text[texts][len[texts] - 1] != '}') len[texts]--; if (len[texts]) texts++; }
    static const char *names[] = {"small", "small_back", "posts", "posts_back"};
    for (int k = -3; k < rounds; k++) for (int w = 0; w < 4; w++) {
        uint64_t t[3]; int o[3] = {0, 1, 2}; for (int i = 2; i > 0; i--) { rng ^= rng << 13, rng ^= rng >> 7, rng ^= rng << 17; int j = rng % (i + 1), s = o[i]; o[i] = o[j]; o[j] = s; }
        for (int i = 0; i < 3; i++) { const Lib *x = &l[o[i]]; uint64_t s = now(), sum = 0;
            for (int n = 0; n < 4000; n++) { Box d = {0}, out = {0}; const u8 *a = w < 2 ? small : text[n % texts]; u32 m = w < 2 ? sn : len[n % texts];
                if (x->parse(&d, a, m)) exit(puts("no")); sum += x->root(&d); if (w & 1) sum += x->write(&d, x->root(&d), &out), x->end_out(&out); x->end(&d); if (x->reset) x->reset(); }
            t[o[i]] = now() - s; if (k == -3) sums[o[i]] += sum; }
        if (k >= 0) printf("%d %s %llu %llu %llu\n", k, names[w], t[0], t[1], t[2]);
    }
    if (sums[0] != sums[1] || sums[0] != sums[2]) return puts("the answers differ");
    return 0;
}
