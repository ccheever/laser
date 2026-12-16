// Each probe returns a transport status and a result. Both must be zero.
#include "replay.h"
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    FILE *f = fopen("oracle/packets.bin", "rb");
    if (!f || fseek(f, 0, SEEK_END)) return 2;
    long len = ftell(f);
    if (len <= 0 || len > UINT32_MAX) return 2;
    rewind(f);
    uint8_t *bytes = malloc(len);
    if (!bytes || fread(bytes, 1, len, f) != (size_t)len) return 2;
    fclose(f);
    uint32_t result = UINT32_MAX;
    uint32_t status = laser_vm_batch((LaserSliceU8){bytes, (uint32_t)len}, &result);
    free(bytes);
    if (status || result) return 1;
    result = UINT32_MAX;
    if (laser_vm_private(&result) || result) return 1;
    result = UINT32_MAX;
    if (laser_test_vm_opcode(&result) || result) return 1;
    return 0;
}
