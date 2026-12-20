#include "sample.h"
#include <stdint.h>

int main(void) {
    for (uint32_t k = 0; k <= 14; ++k) {
        uint32_t out[130] = {0}, n = 1;
        if (laser_sample((LaserMutSliceU32){out+1, 128}, k, &n)) return 1;
        if (n != (k == 14 ? 128 : 0)) return 2;
        if (out[0] || out[129]) return 3;
        for (uint32_t i = 1; i <= 128; ++i) {
            uint32_t word = i == 1 ? 0x1400007f : i == 128 ? 0xb5fff021 : 0xd65f03c0;
            if (out[i] != (n ? word : 0)) return 4;
        }
    }
    return 0;
}
