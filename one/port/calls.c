// @ref LLP 0068.036.000#different-question — use the same caller, checks and bodies in every arm.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <time.h>
typedef unsigned (*route_fn)(unsigned, unsigned);
unsigned route(unsigned, unsigned), table(unsigned, unsigned), copy(unsigned, unsigned), rust_route(unsigned, unsigned);
static const route_fn arms[] = {route, table, copy, rust_route};
enum {COUNT = 1 << 17, ROUNDS = 12};
static unsigned index_at[COUNT];
static uint64_t ns(void) {
    struct timespec now;
    int ok = clock_gettime(CLOCK_MONOTONIC, &now);
    assert(ok == 0);
    return now.tv_sec * 1000000000ull + now.tv_nsec;
}
static unsigned expected(unsigned i, unsigned x) {
    return i < N ? ((x ^ i) * 33u) | 1u : 0;
}
static double sample(route_fn f, unsigned oracle) {
    unsigned x = 5;
    uint64_t start = ns();
    for (unsigned i = 0; i < COUNT; ++i) x = f(index_at[i], x);
    uint64_t elapsed = ns() - start;
    assert(x == oracle);
    return (double)elapsed / COUNT;
}
int main(void) {
    for (int a = 0; a < 4; ++a) {
        for (unsigned i = 0; i <= N; ++i) assert(arms[a](i, UINT32_MAX) == expected(i, UINT32_MAX));
        assert(arms[a](UINT32_MAX, 42) == 0);
    }
    for (int mode = 0; mode < 2; ++mode) {
        unsigned random = 91, oracle = 5;
        for (unsigned j = 0; j < COUNT; ++j) {
            random = random * 1664525u + 1013904223u;
            index_at[j] = mode ? random % N : 7;
            oracle = expected(index_at[j], oracle);
        }
        printf("%s\"%s\":[", mode ? "," : "{", mode ? "mixed" : "predictable");
        for (int a = 0; a < 4; ++a) sample(arms[a], oracle);
        for (int r = 0; r < ROUNDS; ++r) {
            double t[4];
            for (int j = 0; j < 4; ++j) {
                int a = (j + r) % 4;
                t[a] = sample(arms[a], oracle);
            }
            printf("%s{\"laser\":%.4f,\"c\":%.4f,\"c_copy\":%.4f,\"rust\":%.4f}", r ? "," : "",t[0],t[1],t[2],t[3]);
        }
        printf("]");
    }
    puts("}");
}
