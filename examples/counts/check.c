// @ref LLP 0041.003#width-mismatch — compare one portable size and two consumers.
#include "counts.h"
#include <stddef.h>
#include <stdint.h>

static int host_length(uint64_t n, size_t *out) {
    if (n > SIZE_MAX) return 0;
    *out = (size_t)n;
    return 1;
}

int check_counts(void) {
    uint64_t n = 17;
    uint32_t small = 17;
    size_t host = 17;
    if (laser_byte_count(UINT32_MAX, 1, &n) || n != UINT64_C(4294967296)) return 1;
    if (!laser_length32(n, &small) || small != 17) return 2;
    if (host_length(n, &host) != (SIZE_MAX > UINT32_MAX)) return 3;
    if (host != (SIZE_MAX > UINT32_MAX ? n : 17)) return 4;
    if (laser_length32(n - 1, &small) || small != UINT32_MAX) return 5;
    if (!host_length(n - 1, &host) || host != UINT32_MAX) return 6;
    if (laser_length32(0, &small) || small != 0) return 7;
    if (!laser_length32(UINT64_MAX, &small) || small != 0) return 8;
    n = 17;
    if (!laser_byte_count(UINT64_MAX, 1, &n) || n != 17) return 9;
    return 0;
}

#ifndef __wasm__
int main(void) { return check_counts(); }
#endif
