// The native ABI can borrow a zero page repeatedly without committing
// four GiB. Only byte zero is needed to compare against the existing key.
#include "checks.h"
#include <sys/mman.h>
#include <stdio.h>
#include <inttypes.h>

int main(void) {
    uint64_t rows[6] = {1, 1, 1, 0, 0, 0};
    uint8_t text[] = {'a'};
    void *zeros = mmap(NULL, UINT32_MAX, PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    if (zeros == MAP_FAILED) { perror("map zero pages"); return 2; }
    int status = 0;
    for (unsigned i = 0; i < 2; ++i) {
        uint64_t result = 0;
        uint32_t length = (UINT32_MAX - 1) + i;
        uint32_t trap = laser_lo_checks_insert((LaserMutSliceU64){rows, 6},
            (LaserMutSliceU8){text, 1}, (LaserSliceU8){zeros, length}, &result);
        uint64_t want = i ? UINT64_MAX : (UINT64_C(1) << 62) | UINT32_MAX;
        if (trap || result != want || rows[0] != 1 || rows[1] != 1 || text[0] != 'a') {
            fprintf(stderr, "capacity at %" PRIu32 " returned %" PRIx64 " trap %u\n", length, result, trap);
            status = 1;
        }
    }
    if (munmap(zeros, UINT32_MAX)) return 2;
    return status;
}
