// @ref LLP 0049.017.014#chunk-contracts
#include "tally.h"
#include <stdlib.h>

// The P entry loans data exclusively. Return storage is private.
// A K ABI failure has no corresponding P result.
static uint64_t provider(uint32_t *restrict data, uint32_t len, uint32_t cut) {
    uint64_t status;
    if (laser_tally((LaserMutSliceU32){data, len}, cut, &status)) abort();
    return (status >> 32) + (uint32_t)status;
}
