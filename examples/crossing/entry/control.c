// @ref LLP 0049.019.001#cost — one caller with a runtime-selected target.
#include "one/deposit.h"
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include "control_words.h"

typedef uint32_t (*Entry)(LaserMutSliceU32, uint32_t, uint32_t *);
extern uint32_t rust_deposit(LaserMutSliceU32, uint32_t, uint32_t *);
extern uint32_t copy_deposit(LaserMutSliceU32, uint32_t, uint32_t *);
extern uint32_t seven_deposit(LaserMutSliceU32, uint32_t, uint32_t *);

static Entry volatile choices[] = {
    rust_deposit, laser_deposit, copy_deposit, seven_deposit,
};

__attribute__((noinline)) static uint32_t batch(Entry call, int mixed) {
    uint32_t a[] = {5,9};
    uint32_t b = 12345;
    for (uint32_t i = 0; i < 2000000; i++) {
        LaserMutSliceU32 view = {a, (mixed && i%4 == 1) ? 0 : 2};
        uint32_t v = 0;
        assert(call(view, b, &v) == 0);
        b = v + i;
    }
    assert(a[1] == 9);
    return b ^ a[0];
}

int main(void) {
    const uint32_t *expected[] = {NULL, one, copy, seven};
    assert(sizeof(one) == sizeof(copy) && memcmp(one, copy, sizeof(one)) == 0);
    for (int i = 0; i < 4; i++) {
        Entry call = choices[i];
        assert((uintptr_t)call % 32 == 0);
        if (i) assert(memcmp((const void *)call, expected[i],
                            i == 3 ? sizeof(seven) : sizeof(one)) == 0);
        for (uint32_t n = 0; n <= 2; n++) {
            for (uint32_t v = 0; v < 256; v++) {
                uint32_t a[] = {7, 0x72345678}, out = ~v;
                assert(call((LaserMutSliceU32){a,n},v,&out) == 0);
                assert(out == (n ? 7 ^ v : v));
                assert(a[0] == (n ? out : 7) && a[1] == 0x72345678);
            }
        }
    }
    for (int mixed = 0; mixed <= 1; mixed++) {
        for (int trial = 0; trial <= 32; trial++) {
            uint32_t check = 0;
            for (int slot = 0; slot < 4; slot++) {
                int mode = (slot + trial) % 4;
                Entry call = choices[mode];
                uint64_t a = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW);
                uint32_t r = batch(call, mixed);
                uint64_t elapsed = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW) - a;
                if (slot == 0) check = r;
                assert(check == r);
                if (trial) printf("%d,%d,%d,%llu,%u\n", mixed,trial,mode,
                                  (unsigned long long)elapsed,r);
            }
        }
    }
}
