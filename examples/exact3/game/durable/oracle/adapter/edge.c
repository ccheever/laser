// Touch only the header of a zero-filled virtual allocation. A single
// legal row can put its terminal cursor exactly at UINT32_MAX.
#include "gdur.h"
#include <stdlib.h>

int main(void) {
    uint8_t *bytes = calloc(UINT32_MAX, 1);
    if (!bytes) return 2;
    bytes[0] = 1;
    bytes[6] = 'a';
    uint32_t len = UINT32_MAX - 7;
    for (unsigned i = 0; i < 4; ++i) bytes[2+i] = (uint8_t)(len >> (8*i));
    LaserSliceU8 data = {bytes, UINT32_MAX};
    uint32_t row[3] = {0};
    LaserMutSliceU32 fields = {row, 3};
    bool found = false;
    if (laser_gdur_inspect(data, 0, fields, &found) || !found ||
        row[0] != 6 || row[1] != 7 || row[2] != UINT32_MAX) return 3;
    if (laser_gdur_inspect(data, row[2], fields, &found) || found) return 4;
    free(bytes);
    return 0;
}
