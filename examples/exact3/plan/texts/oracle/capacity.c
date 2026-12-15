// Compile an additional copy of the emitted module. Refuse one append
// at a time, without changing the installed runtime or the tested library.
#include "laser_rt.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static size_t pushes, refuse, pieces;
#define laser_arena_push_sized(...) (++pushes != refuse && laser_arena_push_sized(__VA_ARGS__))
#define laser_arena_push_u8(...) (++pushes != refuse && laser_arena_push_u8(__VA_ARGS__))
#include "observed.c"

static uint32_t word(FILE *f) {
    uint32_t n = 0;
    for (int i = 0; i < 4; i++) {
        int x = fgetc(f);
        assert(x != EOF);
        n |= (uint32_t)x << (8 * i);
    }
    return n;
}

// One scan across all callback requests, even for adjacent placeholders.
static void cursor(void) {
    enum { count = 20000 };
    uint8_t *pattern = malloc(3 * count);
    assert(pattern);
    for (size_t i = 0; i < count; i++) memcpy(pattern + 3*i, "{x}", 3);
    uint64_t state[5] = {0, count, 0, 0, 0};
    for (size_t i = 0; i <= count; i++) {
        uint32_t tag = 0;
        assert(laser_plan_texts_next((LaserSliceU8){pattern, 3 * count},
                                     i ? 1 : UINT64_MAX, (LaserMutSliceU64){state, 5}, &tag) == 0);
        if (i == count) {
            assert(tag == 1 && state[1] == 0 && pieces == count);
        } else {
            assert(tag == 2 && state[3] == 3*i + 1 && state[4] == 1);
            assert(state[0] == 3*i + 3 && state[1] == count-i && state[2] == 3);
            assert(pieces == i+1);
        }
    }
    assert(pushes == 0);
    free(pattern);
}

int main(int argc, char **argv) {
    assert(argc == 2);
    cursor();
    FILE *f = fopen(argv[1], "rb");
    assert(f);
    uint32_t maximum = 0;
    assert(laser_plan_texts_max_string(&maximum) == 0 && maximum == (1u << 26));
    int op;
    size_t cases = 0, refusals = 0;
    while ((op = fgetc(f)) != EOF) {
        uint32_t n = word(f);
        uint8_t *x = malloc((size_t)n + 1);
        assert(x && fread(x, 1, n, f) == n);
        uint32_t m = word(f);
        uint8_t *y = malloc((size_t)m + 1), *buf = malloc((size_t)m + 1);
        assert(y && buf && fread(y, 1, m, f) == m);
        size_t count = 0;
        // Exact capacity, all possible single failures, then a clean retry.
        for (size_t i = 0; i <= count + 1; i++) {
            refuse = i;
            pushes = 0;
            memset(buf, 99, (size_t)m + 1);
            uint32_t len = 0;
            uint32_t trap = laser_plan_texts_call(op, (LaserSliceU8){x,n},
                                                (LaserMutSliceU8){buf,m}, &len);
            if (i == 0) count = pushes;
            if (trap) {
                fprintf(stderr, "trap %u at vector %zu op %d push %zu\n", trap,cases,op,i);
                return 1;
            }
            assert(buf[m] == 99);
            if (i && i <= count) {
                if (len != UINT32_MAX) {
                    fprintf(stderr, "published %u bytes at vector %zu op %d push %zu\n", len,cases,op,i);
                    return 1;
                }
                for (size_t k = 0; k < m; k++) assert(buf[k] == 99);
                refusals++;
            } else {
                assert(len == m && memcmp(y,buf,m) == 0);
            }
        }
        free(buf);
        free(y);
        free(x);
        cases++;
    }
    assert(!ferror(f) && cases && refusals);
    fclose(f);
    printf("%zu cases, %zu append refusals, %zu functions\n", cases, refusals, sizeof visited);
    for (size_t i = 0; i < sizeof visited; i++) {
        if (!visited[i]) {
            fprintf(stderr, "unvisited %s\n", functions[i]);
            return 1;
        }
    }
#ifdef K_SUITE
    refuse = 0;
    uint32_t failed = 0;
    assert(laser_plan_texts_suite(&failed) == 0 && failed == 0);
#endif
    return 0;
}
