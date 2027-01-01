// Calls the functions of same.lsr, with numbers like those in safe.rs, and says how often they are wrong. It is built without optimization.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "same.h"
static uint64_t s = 88172645463325252u;
static uint64_t next(void) { s ^= s << 13; s ^= s >> 7; s ^= s << 17; return s >> 20; }
int main(void) {
    int bad[6] = {0}, n = 2000; volatile uint32_t zero = 0;
    for (int t = 0; t < n; t++) {
        uint8_t xs[64]; for (int i = 0; i < 64; i++) xs[i] = next() % 9;
        uint32_t last = 1; for (int i = 0; i < 64; i++) { if (xs[i] == 0) last = 4227858432u - (uint32_t)i * 67108864u; __asm__ volatile(""); }
        bad[0] += falling(xs, 64) != last;
        bad[1] += falling_bytes(xs, 64) != (uint8_t)(last == 1 ? 1 : last >> 24);
        uint32_t any[4] = {0x7fa00000, 0x3f800000, 0xbf800000, 0}, a = any[next() % 4], b = any[next() % 4], c = any[next() % 4]; float fa, fb, fc;
        memcpy(&fa, &a, 4); memcpy(&fb, &b, 4); memcpy(&fc, &c, 4);
        volatile int one = fa < fc; volatile int two = fb < fc;
        bad[2] += either(a, b, c) != (one + two > 0);
        uint32_t h[64], k[64]; for (int i = 0; i < 64; i++) h[i] = k[i] = next();
        moved(h); for (int i = 0; i < 20; i++) k[i] = i + 12 < 25 ? zero : k[i + 12]; for (int i = 20; i < 25; i++) k[i] = zero;
        int d = 0; for (int i = 0; i < 64; i++) { d |= h[i] != k[i]; __asm__ volatile(""); } bad[3] += d;
        uint8_t go[256], nx[256]; for (int i = 0; i < 256; i++) go[i] = i < 200 && next() % 90 > 0; for (int i = 0; i < 256; i++) nx[i] = next() % 2;
        uint32_t m[64], w[64]; for (int i = 0; i < 64; i++) m[i] = w[i] = 9;
        uint32_t got = marks(m, go, nx), i = 0, q = 0, want = 0;
        for (;;) { uint32_t j = i & 63; i++; w[j] = zero; for (;;) { uint32_t hh = q & 255; if (!go[hh]) { want = i; goto out; } int leave = nx[hh]; q++; *(volatile uint32_t *)&w[j] = 1; if (leave) break; } }
        out: d = got != want; for (int x = 0; x < 64; x++) { d |= m[x] != w[x]; __asm__ volatile(""); } bad[4] += d;
    }
    uint8_t *a = calloc(1, 0x20000002), *b = calloc(1, 0x20000002); b[1000] = 1;
    bad[5] = same((void *)a, (void *)b);
    printf("falling %d, falling_bytes %d, either %d, moved %d, marks %d of %d wrong, same %d of 1\n", bad[0], bad[1], bad[2], bad[3], bad[4], n, bad[5]);
}
