#define _DEFAULT_SOURCE
#include "ancestry.h"
#include <stdint.h>
#include <stdio.h>
#include <sys/mman.h>

// Reserve address space only. A full-length u32 array cannot fit in
// wasm32 memory. Native K only reads the first and last rows here.
int main(void) {
    size_t n = UINT32_MAX;
    uint32_t *parents = mmap(NULL, n * sizeof(*parents), PROT_READ | PROT_WRITE,
                            MAP_PRIVATE | MAP_ANON, -1, 0);
    uint8_t *arms = mmap(NULL, n, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
    if (parents == MAP_FAILED || arms == MAP_FAILED) return 2;
    parents[0] = UINT32_MAX;
    for (int armed = 0; armed <= 1; ++armed) {
        arms[0] = armed;
        for (uint32_t len = UINT32_MAX - 1; ; ++len) {
            bool out = false;
            uint32_t status = laser_web_control_unconditional(
                (LaserSliceU32){parents, len}, (LaserSliceU8){arms, len}, 0, 0, &out);
            if (status) return 3;
            printf("%u %d %d\n", len, armed, out);
            if (len == UINT32_MAX) break;
        }
    }
    munmap(arms, n);
    munmap(parents, n * sizeof(*parents));
    return 0;
}
