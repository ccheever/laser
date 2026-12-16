#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include "field_game.h"

#ifdef OBSERVE
#include "field.h"
#include "presentation.h"
static uint64_t calls, allocated, samples[120];
static uint32_t turns;

void *frames_alloc(size_t bytes) {
    ++calls;
    return malloc(bytes);
}

void *frames_resize(void *ptr, size_t bytes) {
    ++calls;
    return realloc(ptr, bytes);
}

static uint64_t now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) abort();
    return (uint64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

extern __typeof__(laser_gc_calls_present) fixed_call;
uint32_t laser_gc_calls_present(const GcGameCalls *game, LaserArena *rows, GcFieldFrame *frame,
        LaserArena *seen, uint32_t *result) {
    uint64_t before = calls;
    uint64_t start = now();
    uint32_t status = fixed_call(game, rows, frame, seen, result);
    if (turns >= 120) abort();
    samples[turns++] = now() - start;
    allocated = calls - before;
    return status;
}

static void report(uint32_t count) {
    if (turns != count) abort();
    printf(" %" PRIu64, allocated);
    if (count == 120) {
        for (uint32_t i = 20; i < count; ++i) printf(" %" PRIu64, samples[i]);
    }
    turns = 0;
}

extern __typeof__(laser_gc_frames_cost_turn) measured;
uint32_t laser_gc_frames_cost_turn(GcLookPool *pool, LaserArena *rows, LaserArena *slots,
        LaserArena *bank, LaserArena *trace, LaserArena *values,
        uint32_t step, uint32_t seed, uint64_t *result) {
    uint64_t before = calls;
    uint64_t start = now();
    uint32_t status = measured(pool, rows, slots, bank, trace, values, step, seed, result);
    if (turns >= 120 || step != turns + 1) abort();
    samples[turns++] = now() - start;
    allocated = calls - before;
    return status;
}
#endif

int main(void) {
    for (uint32_t n = 1000; n <= 64000; n *= 64) {
        for (uint32_t seed = 0; seed <= (n == 64000 ? 4u : 3u); ++seed) {
            uint32_t count = seed == 4 ? 120 : 9;
            uint64_t answer;
            if (laser_gc_frames_field(n, count, seed == 4 ? 0 : seed, &answer)) return 1;
            printf("%u %u %" PRIu64, n, seed, answer);
#ifdef OBSERVE
            report(count);
#endif
            if (seed == 0 || seed == 4) {
                uint64_t fixed;
                if (laser_gc_frames_fixed(n, count, &fixed) || fixed != answer) return 2;
#ifdef OBSERVE
                report(count);
#endif
            }
            puts("");
        }
    }
    return 0;
}
