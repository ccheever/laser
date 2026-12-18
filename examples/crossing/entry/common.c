// @ref LLP 0049.019.002#comparison — route each pair through the
// same indirect call instruction. The caller always checks status.
#include "one/deposit.h"
#include "three/mix.h"
#include "expected.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

typedef uint32_t Deposit(LaserMutSliceU32, uint32_t, uint32_t *);
typedef uint32_t Mix(uint32_t, LaserSliceU32, LaserMutSliceU32, uint32_t *);
extern Deposit rust_deposit;
extern Mix rust_mix;

static Deposit *volatile deposit[] = { rust_deposit, laser_deposit };
static Mix *volatile mix[] = { rust_mix, laser_mix };

__attribute__((noinline))
static uint32_t batch(Deposit *d, Mix *m, int varied) {
    uint32_t a[] = {5, 9}, src[] = {17, 23}, b = 12345;
    for (uint32_t i = 0; i < 2000000; i++) {
        LaserMutSliceU32 dst = {a, varied && i%4 == 1 ? 0 : 2};
        LaserSliceU32 input = {src, varied && i%8 == 0 ? 0 : 2};
        uint32_t v = 0;
        uint32_t status = m ? m(b, input, dst, &v) : d(dst, b, &v);
        assert(status == 0);
        b = v + i;
    }
    assert(a[1] == 9);
    return b ^ a[0];
}
int main(void) {
    for (int i = 0; i < 2; i++) {
        assert((uintptr_t)deposit[i] % 32 == 0 && (uintptr_t)mix[i] % 32 == 0);
        assert(memcmp((const void *)deposit[i], one, sizeof(one)) == 0);
        assert(memcmp((const void *)mix[i], three, sizeof(three)) == 0);
    }
    for (int round = 0; round <= 32; round++) {
        for (int row = 0; row < 4; row++) {
            int task = (row + round) % 4, varied = task % 2;
            uint32_t check = 0;
            uint64_t time[2];
            for (int slot = 0; slot < 2; slot++) {
                int k = (round + slot) % 2;
                Deposit *d = deposit[k];
                Mix *m = task >= 2 ? mix[k] : NULL;
                uint64_t start = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW);
                uint32_t r = batch(d, m, varied);
                time[k] = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW) - start;
                if (slot == 0) check = r;
                assert(check == r);
            }
            if (round) printf("%d,%d,%d,%llu,%llu,%u\n", task/2, varied, round,
                              (unsigned long long)time[0], (unsigned long long)time[1], check);
        }
    }
}
