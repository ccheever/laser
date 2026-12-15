#include "table.h"
#include <stdio.h>

int main(int argc, char **argv) {
    uint8_t input[8193], output[131584], abi[131584];
    size_t size = fread(input, 1, sizeof input, stdin);
    if (argc != 2 || !feof(stdin) || ferror(stdin)) return 1;
    uint32_t lengths[2];
    bool ok = false;
    if (laser_op_schema((LaserSliceU8){input, size},
                        (LaserMutSliceU8){output, sizeof output},
                        (LaserMutSliceU8){abi, sizeof abi},
                        (LaserMutSliceU32){lengths, 2}, &ok) || !ok)
        return 2;
    FILE *types = fopen(argv[1], "wb");
    if (!types || fwrite(abi, 1, lengths[1], types) != lengths[1] || fclose(types))
        return 3;
    return fwrite(output, 1, lengths[0], stdout) != lengths[0];
}
