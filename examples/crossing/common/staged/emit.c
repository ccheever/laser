// @ref LLP 0049.017.014#chunk-contracts
#include "scanner.h"
#include <stdio.h>
#include <stdlib.h>

static int emit(uint32_t mode, uint32_t n) {
    uint32_t words[130], size = 0;
    for (size_t i = 0; i < 130; ++i) words[i] = 0x31415926;
    if (laser_render((LaserMutSliceU32){words + 1, n}, mode, &size)) return 1;
    uint32_t need = mode < 4 ? 117 : mode == 4 ? 114 : 0;
    if (size != (n >= need ? need : 0)) return 1;
    for (size_t i = 0; i < 130; ++i)
        if ((!i || i > size) && words[i] != 0x31415926) return 1;
    if (n == 128 && size && fwrite(words + 1, 4, size, stdout) != size) return 1;
    return 0;
}

int main(void) {
    for (uint32_t mode = 0; mode < 6; ++mode)
        for (uint32_t n = 0; n <= 128; ++n)
            if (emit(mode, n)) return 1;
    return 0;
}
