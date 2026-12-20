// @ref LLP 0049.017.014#chunk-contracts
// Independent register allocation. Exercise little-endian SHRN, FMOV
// and the two signedness choices. No caller, tail or hit processing.
#include <stdint.h>
#include <stdio.h>

static void probe(const uint8_t *bytes) {
    uint64_t mixed, delegate;
    __asm__ volatile(
        "ldr q4, [%2]\n"
        "movi v5.16b, #32\n"
        "movi v6.16b, #34\n"
        "movi v7.16b, #92\n"
        "cmhi v0.16b, v5.16b, v4.16b\n"
        "cmgt v1.16b, v5.16b, v4.16b\n"
        "cmeq v2.16b, v4.16b, v6.16b\n"
        "cmeq v3.16b, v4.16b, v7.16b\n"
        "orr v2.16b, v2.16b, v3.16b\n"
        "orr v0.16b, v0.16b, v2.16b\n"
        "orr v1.16b, v1.16b, v2.16b\n"
        "shrn v0.8b, v0.8h, #4\n"
        "shrn v1.8b, v1.8h, #4\n"
        "fmov %0, d0\n"
        "fmov %1, d1\n"
        : "=r"(mixed), "=r"(delegate)
        : "r"(bytes)
        : "v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "memory");
    printf("%llu %llu\n", (unsigned long long)mixed, (unsigned long long)delegate);
}

static uint8_t input(unsigned lane, unsigned b, unsigned j) {
    switch (b) {
        case 256: return 65;
        case 257: return 34;
        case 258: return j == lane ? 92 : 65;
        case 259: return j == lane ? 128 : 65;
        case 260: return j == lane ? 0 : 65;
        case 261: return j == lane ? 34 : j == (lane + 1)%16 ? 255 : 65;
        case 262: return j == lane ? 255 : j == (lane + 1)%16 ? 34 : 65;
        case 263: return 255;
        default: return (uint8_t)(j == lane ? b : b*17 + j*23);
    }
}

int main(void) {
    _Alignas(16) uint8_t storage[31];
    for (unsigned lane = 0; lane < 16; ++lane) {
        for (unsigned b = 0; b < 264; ++b) {
            for (unsigned offset = 0; offset < 16; ++offset) {
                uint8_t *bytes = storage + offset;
                for (unsigned j = 0; j < 16; ++j)
                    bytes[j] = input(lane, b, j);
                probe(bytes);
            }
        }
    }
    return 0;
}
