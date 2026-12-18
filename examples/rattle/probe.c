// @ref LLP 0050.001.007#four-questions-on-the-same-link
#include "carry.h"
#include <assert.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    assert(argc == 2);
    unsigned n = (unsigned)atoi(argv[1]);
    assert(n == 0 || n == 3 || n == 4 || n == 8);
    uint64_t d[8] = {1, 2, 4, 8}, u[8] = {9, 8, 7, 6, 3, 6, 12, 9};
    uint64_t x[8], y[8], reply;
    for (int i = 0; i < 8; i++)
        x[i] = y[i] = 99;
    assert(laser_run((LaserSliceU64){d, n}, (LaserSliceU64){u, n},
                     (LaserMutSliceU64){x, n}, (LaserMutSliceU64){y, n}, &reply) == 0);
    assert(reply == (n != 3));
    for (unsigned i = 0; i < 8; i++) {
        if (n == 3 || i >= n)
            assert(x[i] == 99 && y[i] == 99);
        else {
            uint64_t following = i + 4 < n ? u[i + 4] : 0;
            assert(y[i] == (following & ~d[i]) && x[i] == (y[i] | u[i]));
        }
    }
}
