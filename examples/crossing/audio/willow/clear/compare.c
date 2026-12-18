// @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
// @ref LLP 0049.019.004#carry-a-proof-across-schedules
// A paired local experiment. Only the implementation of clear varies.
#include "history.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

typedef uint32_t Clear(LaserMutSliceU32, uint32_t *);
extern Clear tile_clear, natural_clear, tuned_clear, local_clear;
extern Clear split_clear, ahead_clear, single_clear, route_clear, values_clear;
enum { cap = 65536, variants = 10 };
static Clear *const entries[variants] = {
    tile_clear, willow_clear, natural_clear, tuned_clear, local_clear,
    split_clear, ahead_clear, single_clear, route_clear, values_clear
};
static _Alignas(64) uint32_t data[cap + 48], want[cap + 48], input[32];

static void compare(uint32_t n, unsigned offset) {
    uint32_t *base = data + offset;
    int ok = n && n <= cap && n % 32 == 0;
    memset(want, 0xa5, sizeof want);
    if (ok) memset(want + offset, 0, 4*n);
    for (int i = 0; i < variants; ++i) {
        memset(data, 0xa5, sizeof data);
        uint32_t result = 11;
        assert(entries[i]((LaserMutSliceU32){base, n}, &result) == 0);
        assert(result == (ok ? 0 : UINT32_MAX));
        assert(!memcmp(data, want, sizeof want));
    }
}

static uint64_t now(void) {
    struct timespec t;
    assert(!clock_gettime(CLOCK_MONOTONIC_RAW, &t));
    return (uint64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

__attribute__((noinline))
static double measure(Clear *clear, uint32_t n, unsigned integrated, uint32_t *base) {
    const unsigned rounds = (1u << 22) / n;
    LaserMutSliceU32 history = {base, n};
    uint32_t cursor = UINT32_MAX, status = 0;
    uint64_t value = 0, sum = 0;
    uint64_t start = now();
    for (unsigned i = 0; i < rounds; ++i) {
        status |= clear(history, &cursor);
        if (integrated) {
            status |= willow_push((LaserSliceU32){input, 32}, history, cursor, 100, &cursor);
            status |= willow_peek((LaserSliceU32){base, n}, cursor, 0, &value);
            sum += value;
        }
    }
    uint64_t elapsed = now() - start;
    assert(!status && cursor == (integrated ? 32 % n : 0));
    assert(sum == (integrated ? 100 * rounds : 0));
    return (double)elapsed / rounds;
}

static void series(unsigned offset) {
    const unsigned sizes[] = {32,512,4096,65536};
    for (unsigned mode = 0; mode < 2; ++mode) {
        for (unsigned i = 0; i < sizeof sizes / sizeof *sizes; ++i) {
            for (unsigned r = 0; r < 5*variants; ++r) {
                double ns[variants];
                for (unsigned j = 0; j < variants; ++j) {
                    unsigned k = (r + (r/variants % 2 ? variants - j : j)) % variants;
                    ns[k] = measure(entries[k], sizes[i], mode, data + offset);
                }
                if (r < variants) continue;
                printf("%u,%u,%u,%u,%u", offset, mode, sizes[i], r, r%variants);
                for (unsigned j = 0; j < variants; ++j) printf(",%.5f", ns[j]);
                putchar('\n');
            }
        }
    }
}

int main(int argc, char **argv) {
    for (unsigned i = 0; i < 32; ++i) input[i] = i * 10;
    for (unsigned i = 1; i <= cap/32; ++i) compare(32*i, 1+i%4);
    const uint32_t invalid[] = {0,1,31,33,63,65,65535,65537,65568};
    for (unsigned i = 0; i < sizeof invalid / sizeof *invalid; ++i)
        compare(invalid[i], 1+i%4);
    puts("offset,integrated,words,round,first,tile,willow,natural,tuned,local,split,ahead,single,route,values");
    const unsigned first = argc == 2 && !strcmp(argv[1], "--reverse");
    series(first);
    series(1-first);
}
