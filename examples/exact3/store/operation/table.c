#include "table.h"
#include <stdio.h>

int main(void) {
    uint8_t input[65536], output[2048];
    size_t size = fread(input, 1, sizeof input, stdin);
    if (!feof(stdin) || ferror(stdin)) return 1;
    uint32_t n = 0;
    if (laser_op_schema((LaserSliceU8){input, size},
                        (LaserMutSliceU8){output, sizeof output}, &n) || !n)
        return 2;
    return fwrite(output, 1, n, stdout) != n;
}
