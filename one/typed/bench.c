/* @ref LLP 0068.036.003#measurements-and-independent-decision-rules — matched native callers. */
#include "store.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef uint64_t (*Read)(const Store *, uint32_t, uint32_t, uint32_t, uint32_t);
static volatile uint64_t sink;

static uint64_t run(const char *work, const char *arm, uint32_t n) {
    Store s;
    uint32_t domain = 1;
    reset(&s, domain);
    uint64_t total = 0;
    uint32_t at = 0;
    Read read = !strcmp(arm, "raw") ? read_raw : !strcmp(arm, "named") ? read_named : read_scalar;
    if (!strcmp(work, "integrated")) {
        for (uint32_t i = 0; i < n; i++) {
            /* No handles survive a domain change. This run cannot exhaust u32 domains. */
            if (i && i % 448 == 0) reset(&s, ++domain);
            uint32_t value = i * 977u + 123u;
            uint64_t h = allocate(&s, 1, value, ~value, 1);
            if (h >> 63) abort();
            uint32_t slot = h >> 32, generation = (uint32_t)h;
            total += read(&s, domain, slot, generation, 1);
            if (update(&s, domain, slot, generation, 1, value ^ 0x12345678u)) abort();
            total += read(&s, domain, slot, generation, 1);
            if (release(&s, domain, slot, generation, 1)) abort();
        }
        return total;
    }
    if (!strcmp(work, "mixing")) {
        uint32_t (*blend)(uint32_t, uint32_t) = !strcmp(arm, "scalar") ? mixing_scalar : mixing;
        for (uint32_t i = 0; i < n; i++) {
            at = blend(at, i);
            total += at;
        }
        return total;
    }
    for (uint32_t i = 0; i < 64; i++) {
        uint64_t h = allocate(&s, 1, i * 977u + 123u, i ^ 0x87654321u, 1);
        if (h != (((uint64_t)i << 32) | 1)) abort();
    }
    if (!strcmp(work, "lookup")) {
        return !strcmp(arm, "raw") ? lookup_raw(&s, 0, n) :
               !strcmp(arm, "named") ? lookup_named(&s, 0, n) : lookup_scalar(&s, 0, n);
    }
    if (strcmp(work, "validated")) abort();
    for (uint32_t i = 0; i < n; i++) {
        uint64_t value = read(&s, 1, at, 1, 1);
        if (value >> 32) abort();
        total += value;
        at = (at + (uint32_t)value + i) & 63;
    }
    return total;
}

static uint64_t nanos(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t)) abort();
    return (uint64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

int main(int argc, char **argv) {
    if (argc != 4) return 2;
    uint32_t n = (uint32_t)strtoul(argv[3], NULL, 10);
    if (!n || n > 10000000) return 2;
    sink = run(argv[1], argv[2], n / 16 + 1);
    uint64_t start = nanos();
    uint64_t result = run(argv[1], argv[2], n);
    uint64_t elapsed = nanos() - start;
    sink = result;
    printf("{\"nanoseconds\":%" PRIu64 ",\"checksum\":%" PRIu64 "}\n", elapsed, result);
    return 0;
}
