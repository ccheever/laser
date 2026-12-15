// Limit the allocator only in this test translation unit. Each successful
// allocation must be dropped even when the following fill fails.
#include <assert.h>
#include <stdlib.h>
#include <stdio.h>
static int attempts, live, deny;
static void *allocate(size_t n) {
    if (++attempts == deny) return NULL;
    void *p = malloc(n);
    assert(p);
    ++live;
    return p;
}
static void release(void *p) {
    if (p) --live;
    free(p);
}
#define malloc allocate
#define free release
#include "lib.c"
#undef malloc
#undef free

int main(void) {
    // Exceed inline storage in both the i32 and u8 arenas.
    enum { N = 4096 };
    int32_t a[N] = {0}, b[N], output[N];
    float w[N];
    for (int i = 0; i < N; ++i) {
        b[i] = 9;
        w[i] = 1;
    }
    LaserSliceI32 zero = {a, N}, upper = {b, N};
    LaserSliceF32 weights = {w, N};
    LaserMutSliceI32 dst = {output, N};
    for (int failure = 1; failure <= 3; ++failure) {
        for (int i = 0; i < N; ++i) output[i] = 17;
        for (int retry = 0; retry < 2; ++retry) {
            attempts = 0;
            deny = retry ? 0 : failure == 3 ? 2 : 1;
            uint32_t status = 99;
            uint32_t trap = failure == 1
                ? laser_lu_distribute(N, weights, true, dst, &status)
                : laser_lu_flex(N, zero, zero, upper, weights, weights, true, dst, &status);
            assert(trap == 0 && live == 0);
            if (retry) {
                assert(status == 0);
                for (int i = 0; i < N; ++i) assert(output[i] == 1);
            } else {
                assert(attempts == deny && status == 8);
                for (int i = 0; i < N; ++i) assert(output[i] == 17);
            }
        }
    }
    puts("3 allocation failures released storage, preserved output and allowed retry");
}
