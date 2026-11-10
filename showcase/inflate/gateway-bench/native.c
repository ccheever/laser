// @ref LLP 0010#12-direction-panel--2026-11-09 — incumbent measurement, no decoder implementation.
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <time.h>
#if defined(GATEWAY_PROTO)
#include "../proto/inflate_msg.h"
#elif defined(ZNG)
#include "zlib-ng.h"
#define Stream zng_stream
#define init(s) zng_inflateInit(s)
#define decode(s) zng_inflate(s, Z_SYNC_FLUSH)
#define validate(s, v) zng_inflateValidate(s, v)
#define reset(s) zng_inflateReset(s)
#define finish(s) zng_inflateEnd(s)
#elif !defined(LIBDEFLATE)
#include <zlib.h>
#define Stream z_stream
#define init(s) inflateInit(s)
#define decode(s) inflate(s, Z_SYNC_FLUSH)
#define validate(s, v) inflateValidate(s, v)
#define reset(s) inflateReset(s)
#define finish(s) inflateEnd(s)
#else
#include "libdeflate.h"
#endif

typedef struct { unsigned char *wire, *plain, *out, *diag; size_t n, m, d; uint64_t ns; } Message;
static void fail(const char *why) { fprintf(stderr, "%s\n", why); exit(1); }
static uint64_t now(void) {
    return clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
}
static unsigned char *read_bytes(const char *root, const char *path, size_t *n) {
    char full[4096]; snprintf(full, sizeof full, "%s/%s", root, path);
    FILE *f = fopen(full, "rb"); if (!f) fail(full);
    fseek(f, 0, SEEK_END); *n = ftell(f); rewind(f);
    unsigned char *b = malloc(*n + 64); if (!b) fail("allocation");
    if (fread(b, 1, *n, f) != *n) fail("read"); fclose(f); return b;
}
int main(int argc, char **argv) {
    if (argc != 5) fail("native ROOT plan.tsv repetitions checksum");
    FILE *plan = fopen(argv[2], "r"); if (!plan) fail("plan");
    Message msgs[256] = {0}; int count = 0, reps = atoi(argv[3]), checksum = atoi(argv[4]);
    char wire[1024], plain[1024], diag[1024];
    while (fscanf(plan, "%1023s %1023s %1023s", wire, plain, diag) == 3) {
        if (count == 256) fail("message count");
        Message *m = &msgs[count++];
        m->wire = read_bytes(argv[1], wire, &m->n); m->plain = read_bytes(argv[1], plain, &m->m);
        m->out = malloc(m->m + 64); if (!m->out) fail("out");
        if (strcmp(diag, "-")) m->diag = read_bytes(argv[1], diag, &m->d);
    }
    fclose(plan);
    if (reps < 1 || !count) fail("empty plan/reps");
#if defined(GATEWAY_PROTO)
    GatewayState s; uint32_t tables[GATEWAY_TABLE_BYTES / 4];
#elif defined(LIBDEFLATE)
    struct libdeflate_decompressor *s = libdeflate_alloc_decompressor();
    if (!s) fail("libdeflate allocation");
#else
    Stream s = {0}; if (init(&s) != Z_OK) fail("inflate init");
#endif
    // Warm once; check every byte on every message outside its decoder timer.
    for (int rep = -1; rep < reps; rep++) {
#if defined(GATEWAY_PROTO)
        laser_gateway_reset(&s);
#elif !defined(LIBDEFLATE)
        if (reset(&s) != Z_OK || validate(&s, checksum) != Z_OK) fail("reset/validate");
#endif
        for (int i = 0; i < count; i++) {
            Message *m = &msgs[i]; size_t made;
#if defined(GATEWAY_PROTO)
            uint64_t start = now();
            int64_t status = laser_gateway_message(&s, m->wire, m->n, m->out, m->m + 1, tables, sizeof tables);
            uint64_t elapsed = now() - start;
            if (status < 0) fail("prototype refusal");
            made = (size_t)status;
#elif defined(LIBDEFLATE)
            if (!m->diag) continue;
            size_t used = 0; uint64_t start = now();
            int status = libdeflate_deflate_decompress_ex(s, m->diag, m->d, m->out, m->m + 1, &used, &made);
            uint64_t elapsed = now() - start;
            if (status != LIBDEFLATE_SUCCESS || used != m->d) fail("libdeflate decode");
#else
            s.next_in = m->wire; s.avail_in = (uint32_t)m->n;
            s.next_out = m->out; s.avail_out = (uint32_t)(m->m + 1);
            uint64_t start = now(); int status = decode(&s); uint64_t elapsed = now() - start;
            made = m->m + 1 - s.avail_out;
            if (status != Z_OK || s.avail_in) fail("stream decode/consumption");
#endif
            if (made != m->m || memcmp(m->plain, m->out, made)) fail("output mismatch");
            if (rep >= 0) m->ns += elapsed;
        }
    }
    for (int i = 0; i < count; i++) {
#if defined(LIBDEFLATE)
        if (!msgs[i].diag) continue;
#endif
        printf("{\"index\":%d,\"reps\":%d,\"ns\":%.6f,\"bytes\":%zu}\n", i, reps, (double)msgs[i].ns/reps, msgs[i].m);
    }
#if defined(GATEWAY_PROTO)
    (void)checksum;
#elif defined(LIBDEFLATE)
    libdeflate_free_decompressor(s);
#else
    finish(&s);
#endif
    return 0;
}
