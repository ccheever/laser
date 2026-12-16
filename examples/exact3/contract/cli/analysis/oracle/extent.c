// The immutable loans span the u32 boundary. Even at the largest valid
// extent the first preserved ID exhausts the zero-length output.
#include <sys/mman.h>
#include <stdio.h>
#include "placement.h"

int main(void) {
    const size_t bytes = UINT32_MAX;
    void *p = mmap(NULL, bytes, PROT_READ, MAP_PRIVATE | MAP_ANON, -1, 0);
    if (p == MAP_FAILED) {
        perror("mmap");
        return 2;
    }
    uint8_t keep = 1;
    uint32_t sentinel = 17;
    LaserSliceU8 old = { &keep, 1 };
    LaserMutSliceU32 ids = { &sentinel, 0 };
    int result = 0;
    for (uint32_t extra = 0; extra < 2; ++extra) {
        LaserSliceU8 retry = { p, UINT32_MAX - 1 + extra };
        int64_t count = 0;
        uint32_t status = laser_cli_termination_gather(1, old, retry, ids, &count);
        if (status || sentinel != 17 || count != (extra ? -3 : -1)) {
            fprintf(stderr, "bad extent %u: status %u count %lld\n",
                    extra, status, (long long)count);
            result = 1;
        }
    }
    if (munmap(p, bytes)) return 2;
    return result;
}
