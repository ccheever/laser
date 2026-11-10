#define _POSIX_C_SOURCE 200809L
#include "libdeflate.h"
#include <inttypes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#include <zlib.h>

// @ref LLP 0010#12-direction-panel--2026-11-09 — unmodified libdeflate is the named denominator.
extern intptr_t incumbent_decode(const uint8_t *, size_t, uint8_t *, size_t, bool, bool);
static const char *const names[] = {
    "libdeflate-zlib", "fdeflate-png", "fdeflate-adler", "zlib", "libdeflate-raw", "libdeflate-fresh", "fdeflate-row8k"
};
enum { ARM_COUNT = sizeof(names) / sizeof(names[0]) };
struct input { uint8_t *data; size_t size; };
struct decoder { struct libdeflate_decompressor *ld; z_stream zs; };

static void die(const char *s) { perror(s); exit(1); }
static uint64_t now_ns(void) {
    struct timespec ts;
    if (clock_gettime(CLOCK_MONOTONIC, &ts)) die("clock_gettime");
    return (uint64_t)ts.tv_sec * 1000000000 + (uint64_t)ts.tv_nsec;
}
static struct input load(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f || fseek(f, 0, SEEK_END)) die(path);
    long n = ftell(f);
    if (n < 0 || n > (1L << 30) || fseek(f, 0, SEEK_SET)) die("file length");
    uint8_t *p = malloc((size_t)n + 1);
    if (!p || fread(p, 1, (size_t)n, f) != (size_t)n) die("read");
    fclose(f);
    return (struct input){p, (size_t)n};
}
static intptr_t decode(struct decoder *d, unsigned arm, struct input in, uint8_t *out, size_t cap) {
    size_t written = 0, consumed = 0;
    if (arm == 1 || arm == 2 || arm == 6)
        return incumbent_decode(in.data, in.size, out, cap, arm != 2, arm == 6);
    if (arm == 3) {
        if (inflateReset(&d->zs) != Z_OK) return -1;
        d->zs.next_in = in.data; d->zs.avail_in = (uInt)in.size;
        d->zs.next_out = out; d->zs.avail_out = (uInt)cap;
        if (inflate(&d->zs, Z_FINISH) != Z_STREAM_END) return -1;
        return (intptr_t)d->zs.total_out;
    }
    if (arm == 4) {
        if (in.size < 6) return -1;
        int rc = libdeflate_deflate_decompress_ex(d->ld, in.data + 2, in.size - 6, out, cap, &consumed, &written);
        return rc == LIBDEFLATE_SUCCESS && consumed == in.size - 6 ? (intptr_t)written : -1;
    }
    struct libdeflate_decompressor *ld = arm == 5 ? libdeflate_alloc_decompressor() : d->ld;
    if (!ld) return -1;
    int rc = libdeflate_zlib_decompress_ex(ld, in.data, in.size, out, cap, &consumed, &written);
    if (arm == 5) libdeflate_free_decompressor(ld);
    return rc == LIBDEFLATE_SUCCESS && consumed == in.size ? (intptr_t)written : -1;
}
static void load_average(char *buf, size_t n) {
    FILE *p = popen("uptime", "r");
    if (!p || !fgets(buf, (int)n, p)) die("uptime");
    pclose(p);
    buf[strcspn(buf, "\r\n")] = 0;
}
static uint64_t batch(struct decoder *d, unsigned arm, struct input in, uint8_t *out, size_t cap, size_t count) {
    uint64_t begin = now_ns();
    for (size_t i = 0; i < count; ++i) {
        intptr_t result = decode(d, arm, in, out, cap);
        if (result != (intptr_t)cap) { fprintf(stderr, "decode failure %s %td\n", names[arm], result); exit(2); }
        __asm__ volatile("" : : "r"(result), "r"(out) : "memory");
    }
    return now_ns() - begin;
}
int main(int argc, char **argv) {
    if (argc == 2 && strcmp(argv[1], "--version") == 0) {
        printf("{\"libdeflate\":\"%s\",\"zlib_runtime\":\"%s\",\"zlib_header\":\"%s\",\"fdeflate\":\"0.3.7\"}\n",
               LIBDEFLATE_VERSION_STRING, zlibVersion(), ZLIB_VERSION);
        return 0;
    }
    bool profile = argc > 1 && strcmp(argv[1], "--profile") == 0;
    bool witness = argc > 1 && strcmp(argv[1], "--witness") == 0;
    int base = profile || witness ? 2 : 1;
    if (argc < base + 2) { fprintf(stderr, "usage: inflate-bench [--profile|--witness] zlib expected [arm seconds]\n"); return 1; }
    struct input in = load(argv[base]), expected = load(argv[base + 1]);
    uint8_t *out = malloc(expected.size + 64);
    if (!out) die("malloc");
    struct decoder d = { .ld = libdeflate_alloc_decompressor(), .zs = {0} };
    if (!d.ld || inflateInit(&d.zs) != Z_OK) die("decoder init");
    if (witness) {
        for (unsigned arm = 0; arm < ARM_COUNT; ++arm) {
            memset(out, 0xA5, expected.size + 64);
            intptr_t result = decode(&d, arm, in, out, expected.size);
            bool canary = true;
            for (size_t i = expected.size; i < expected.size + 64; ++i) canary &= out[i] == 0xA5;
            printf("{\"arm\":\"%s\",\"result\":%td,\"matches\":%s,\"canary\":%s}\n", names[arm], result,
                   result == (intptr_t)expected.size && memcmp(out, expected.data, expected.size) == 0 ? "true" : "false",
                   canary ? "true" : "false");
        }
        return 0;
    }
    for (unsigned arm = 0; arm < ARM_COUNT; ++arm) {
        memset(out, 0xA5, expected.size + 64);
        intptr_t result = decode(&d, arm, in, out, expected.size);
        if (result != (intptr_t)expected.size || memcmp(out, expected.data, expected.size)) {
            fprintf(stderr, "output mismatch: %s result=%td expected=%zu\n", names[arm], result, expected.size); return 2;
        }
        for (size_t i = expected.size; i < expected.size + 64; ++i) if (out[i] != 0xA5) die("output canary");
    }
    if (profile) {
        if (argc != 6) return 1;
        unsigned arm = (unsigned)strtoul(argv[4], NULL, 10);
        double seconds = strtod(argv[5], NULL);
        if (arm >= ARM_COUNT || seconds <= 0) return 1;
        uint64_t end = now_ns() + (uint64_t)(seconds * 1e9);
        while (now_ns() < end) batch(&d, arm, in, out, expected.size, 128);
    } else {
        size_t counts[ARM_COUNT];
        for (unsigned arm = 0; arm < ARM_COUNT; ++arm) {
            size_t count = 1;
            while (batch(&d, arm, in, out, expected.size, count) < 3000000 && count < (1u << 20)) count *= 2;
            counts[arm] = count;
        }
        uint32_t rng = 0x19511950;
        for (unsigned round = 0; round < 9; ++round) {
            unsigned order[ARM_COUNT];
            for (unsigned i = 0; i < ARM_COUNT; ++i) order[i] = i;
            for (unsigned i = ARM_COUNT - 1; i > 0; --i) {
                rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5;
                unsigned j = rng % (i + 1), tmp = order[i]; order[i] = order[j]; order[j] = tmp;
            }
            for (unsigned i = 0; i < ARM_COUNT; ++i) {
                unsigned arm = order[i];
                char loadbuf[512]; load_average(loadbuf, sizeof(loadbuf));
                uint64_t elapsed = batch(&d, arm, in, out, expected.size, counts[arm]);
                if (memcmp(out, expected.data, expected.size)) die("post-timing comparison");
                printf("{\"arm\":\"%s\",\"round\":%u,\"calls\":%zu,\"ns\":%" PRIu64 ",\"ns_per_call\":%.9f,\"bytes\":%zu,\"uptime\":\"%s\"}\n",
                       names[arm], round, counts[arm], elapsed, (double)elapsed/counts[arm], expected.size, loadbuf);
            }
        }
    }
    inflateEnd(&d.zs); libdeflate_free_decompressor(d.ld);
    free(in.data); free(expected.data); free(out);
    return 0;
}
