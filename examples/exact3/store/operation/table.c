#include "table.h"
#include <stdio.h>

static int save(const char *path, const uint8_t *bytes, uint32_t size) {
    FILE *file = fopen(path, "wb");
    if (!file) return 1;
    size_t written = fwrite(bytes, 1, size, file);
    return fclose(file) || written != size;
}

int main(int argc, char **argv) {
    uint8_t input[8193], output[131584], abi[131584], source[131584];
    size_t size = fread(input, 1, sizeof input, stdin);
    if (argc != 3 || !feof(stdin) || ferror(stdin)) return 1;
    uint32_t lengths[3];
    bool ok = false;
    if (laser_op_codegen((LaserSliceU8){input, size},
                         (LaserMutSliceU8){output, sizeof output},
                         (LaserMutSliceU8){abi, sizeof abi},
                         (LaserMutSliceU8){source, sizeof source},
                         (LaserMutSliceU32){lengths, 3}, &ok) || !ok)
        return 2;
    if (save(argv[1], abi, lengths[1]) || save(argv[2], source, lengths[2]))
        return 3;
    return fwrite(output, 1, lengths[0], stdout) != lengths[0];
}
