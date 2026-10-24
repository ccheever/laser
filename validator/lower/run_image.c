// @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] hardware differential evidence only.
#include <assert.h>
#include <errno.h>
#include <inttypes.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <libkern/OSCacheControl.h>
#include "sc_lower_image.h"

static uint64_t rng = 0x51cafe;
static uint32_t random32(void) {
    rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17;
    return (uint32_t)rng;
}
static int letter(unsigned c) { return (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z'); }
static int first(unsigned c) { return letter(c) || c == '_'; }
static int space(unsigned c) { return c == ' ' || c == '\t'; }
static int cont(unsigned c, unsigned next) {
    return first(c) || (c >= '0' && c <= '9') || (c == '-' && letter(next));
}
static void spec(const uint8_t *src, size_t n, uint64_t *p, uint64_t *flag,
                 uint32_t line, uint64_t line_start, uint8_t out[16]) {
    while (*p < n && space(src[*p])) ++*p;
    *flag = first(src[*p]);
    if (!*flag) return;
    uint64_t start = *p;
    while (*p < n && cont(src[*p], src[*p+1])) ++*p;
    uint64_t lo = (*p << 32) | start;
    uint64_t hi = ((start - line_start + 1) << 40) | line | (UINT64_C(1) << 32);
    memcpy(out, &lo, 8); memcpy(out+8, &hi, 8);
}
// [observed] Image writes: x1, x5..x12, v0..v6, v8..v15, v24, NZCV, output.
// First image additionally writes x24; variant additionally writes v7 (assembly twins).
// BLR writes x30; clang preserves the host ABI from these exact clobbers.
static void invoke(void *image, const uint8_t *src, uint64_t *p, uint64_t *flag,
                   uint8_t out[16], uint32_t line, uint64_t line_start) {
    register uint64_t r0 __asm("x0") = (uintptr_t)src;
    register uint64_t r1 __asm("x1") = *p;
    register uint64_t r2 __asm("x2") = (uintptr_t)out;
    register uint64_t r3 __asm("x3") = line;
    register uint64_t r4 __asm("x4") = line_start;
    register uint64_t r9 __asm("x9");
    register void *target __asm("x16") = image;
    __asm volatile("blr x16" : "+r"(r1), "=r"(r9)
                   : "r"(r0), "r"(r2), "r"(r3), "r"(r4), "r"(target)
                   : "x5", "x6", "x7", "x8", "x10", "x11", "x12", "x30",
#if !SC_LOWER_VARIANT
                     "x24",
#endif
                     "v0", "v1", "v2", "v3", "v4", "v5", "v6",
#if SC_LOWER_VARIANT
                     "v7",
#endif
                     "v8", "v9", "v10",
                     "v11", "v12", "v13", "v14", "v15", "v24", "cc", "memory");
    *p = r1; *flag = r9;
}
int main(int argc, char **argv) {
    void *image = mmap(NULL, 4096, PROT_READ | PROT_WRITE | PROT_EXEC,
                       MAP_PRIVATE | MAP_ANON | MAP_JIT, -1, 0);
    if (image == MAP_FAILED) { perror("MAP_JIT"); return 77; }
    pthread_jit_write_protect_np(0);
    memcpy(image, image_words, sizeof image_words);
    pthread_jit_write_protect_np(1);
    sys_icache_invalidate(image, sizeof image_words);
    FILE *samples = argc > 1 ? fopen(argv[1], "w") : NULL;
    if (argc > 1 && !samples) { perror("samples"); return 1; }
    uint8_t src[2112], before[2112], out[48], want[48];
    unsigned count = 0, sampled = 0;
    const char alphabet[] = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_0123456789- \t\n!";
    for (unsigned c = 0; c < 30000; ++c) {
        size_t n = 1 + random32() % 2048;
        if (c < 256) n = 32;
        for (size_t j = 0; j < n; ++j) {
            src[j] = c < 256 ? (uint8_t)c : c % 4 == 0 ? (uint8_t)random32() :
                     c % 4 == 1 ? ' ' : c % 4 == 2 ? 'a' : alphabet[random32() % (sizeof alphabet-1)];
        }
        if (c % 7 == 0 && n > 32) { src[15] = '-'; src[16] = 'b'; src[31] = '-'; src[32] = '!'; }
        memset(src+n, '\n', 64); memcpy(before, src, n+64);
        uint64_t p = c < 256 ? 0 : random32() % n, cursor = p, expected = p;
        uint64_t ls = random32() % (p+1), flag = 99, expected_flag = 99;
        uint32_t line = random32();
        for (size_t j = 0; j < sizeof out; ++j) out[j] = want[j] = (uint8_t)random32();
        uint8_t initial[16]; memcpy(initial, out+16, 16);
        spec(src, n, &expected, &expected_flag, line, ls, want+16);
        invoke(image, src, &cursor, &flag, out+16, line, ls);
        if (cursor != expected || flag != expected_flag || memcmp(out, want, sizeof out) || memcmp(src, before, n+64)) {
            fprintf(stderr, "FAIL case %u n=%zu p=%" PRIu64 " cursor=%" PRIu64 "/%" PRIu64 " flag=%" PRIu64 "/%" PRIu64 "\n",
                    c,n,p,cursor,expected,flag,expected_flag); return 1;
        }
        if (samples && (c < 256 || c % 251 == 0)) {
            fprintf(samples, "%zu %" PRIu64 " %u %" PRIu64 " ", n,p,line,ls);
            for (size_t j = 0; j < n; ++j) fprintf(samples, "%02x",src[j]);
            fputc(' ', samples);
            for (size_t j = 0; j < 16; ++j) fprintf(samples, "%02x",initial[j]);
            fprintf(samples, " %" PRIu64 " %" PRIu64 " ",cursor,flag);
            for (size_t j = 0; j < 16; ++j) fprintf(samples, "%02x",out[16+j]);
            fputc('\n', samples); ++sampled;
        }
        ++count;
    }
    if (samples) fclose(samples);
    munmap(image,4096);
    printf("PASS: %u native/spec cases; %u shared model samples; source+padding and output guards preserved\n", count,sampled);
    return 0;
}
