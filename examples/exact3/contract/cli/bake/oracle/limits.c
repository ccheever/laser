// The input fits one native loan. It cannot coexist with descriptors
// in the 32-bit Wasm address space. Read-only zero pages back the text.
#include "bake.h"
#include <inttypes.h>
#include <stdio.h>
#include <sys/mman.h>

static int check_finish(uint64_t length, uint32_t capacity, int64_t expected) {
    int64_t answer = 0;
    uint32_t status = laser_cli_audit_finish(length, capacity, &answer);
    return status == 0 && answer == expected;
}

int main(int argc, char **argv) {
    if (!check_finish(UINT32_MAX, UINT32_MAX, UINT32_MAX) ||
        !check_finish(UINT32_MAX, UINT32_MAX-1, -1) ||
        !check_finish((uint64_t)UINT32_MAX+1, UINT32_MAX, -3)) {
        fprintf(stderr, "incorrect output-length limit\n");
        return 1;
    }
    uint8_t *input = mmap(NULL, (size_t)UINT32_MAX, PROT_READ | PROT_WRITE,
                          MAP_PRIVATE | MAP_ANON, -1, 0);
    if (input == MAP_FAILED) {
        perror("map resource input");
        return 2;
    }
    input[0] = 9;
    input[4] = 1;
    // Empty code and message followed by an all-NUL reason string.
    // Output length is input length plus five bytes.
    uint8_t dst[2] = {0};
    // 12 + 40 * 107374182 is the last representable whole ancestor
    // loan. The checked count must reach the short-scratch refusal.
    uint64_t nodes[1];
    uint32_t rows[1];
    int64_t answer = 0;
    uint32_t len = UINT32_MAX-3;
    uint32_t status = laser_cli_layout_computed((LaserSliceU8){input, len},
        (LaserMutSliceU8){dst, 2}, (LaserMutSliceU64){nodes, 1},
        (LaserMutSliceU32){rows, 1}, &answer);
    printf("%" PRIu32 " %" PRIu32 " %" PRId64 "\n", len, status, answer);
    if (argc>1) return munmap(input, (size_t)UINT32_MAX) == 0 ? 0 : 2;
    for (uint32_t extra = 0; extra <= 1; extra++) {
        uint32_t len = UINT32_MAX - 5 + extra;
        uint32_t reason = len - 17;
        for (int i = 0; i < 4; i++) input[13 + i] = reason >> (8 * i);
        int64_t result = 0;
        uint32_t status = laser_cli_bake_read((LaserSliceU8){input, len},
                                             (LaserMutSliceU8){dst, 2}, &result);
        printf("%" PRIu32 " %" PRIu32 " %" PRId64 "\n", len, status, result);
    }
    return munmap(input, (size_t)UINT32_MAX) == 0 ? 0 : 2;
}
