#include "txn.h"
#include <stdio.h>
int main(int argc, char **argv) {
    uint64_t result = 0;
    uint32_t extra[3] = {0};
#if defined(SEED)
    uint32_t status = laser_la_txn_seeded_leaf_storage(argc, (LaserMutSliceU32){extra,3}, &result);
#elif defined(LEAF)
    uint32_t status = laser_la_txn_with_leaf(&result);
#else
    uint32_t status = laser_la_txn_no_leaf(&result);
#endif
    if (status || !result) return 1;
    if (extra[0]) printf("Ok([LayoutUnit(%u), LayoutUnit(%u)])\n",extra[1],extra[2]);
    printf("%g × %g px\n", (int32_t)(result>>32)/64.0, (int32_t)result/64.0);
    return 0;
}
