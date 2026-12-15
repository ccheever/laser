#define _POSIX_C_SOURCE 200809L
#include <inttypes.h>
#include <stdio.h>
#include <time.h>
#include "reading.h"

int main(void) {
    uint64_t hash;
    if (laser_fx_digest(&hash)) return 1;
    printf("digest %016" PRIx64 "\n", hash);
    const uint32_t slots[] = {2880, 16384};
    for (unsigned i = 0; i < 2; ++i) {
        uint32_t n = slots[i];
        struct timespec start, end;
        for (int j = 0; j < 10; ++j)
            if (laser_fx_frame_report(n, &hash)) return 1;
        if (clock_gettime(CLOCK_MONOTONIC, &start)) return 1;
        for (int j = 0; j < 100; ++j)
            if (laser_fx_frame_report(n, &hash)) return 1;
        if (clock_gettime(CLOCK_MONOTONIC, &end)) return 1;
        double us = (end.tv_sec - start.tv_sec) * 1e6 + (end.tv_nsec - start.tv_nsec) / 1e3;
        printf("native %" PRIu32 " %.3f us/frame %" PRIu32 " bytes/frame\n", n, us / 100, n * 64);
    }
    return 0;
}
