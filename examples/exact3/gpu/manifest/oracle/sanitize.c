// Additional unsplit replay, including the million-byte call.
#include "gm.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
int main(void) {
    uint32_t h[6], count = 0;
    while (fread(h, sizeof(h), 1, stdin)) {
        uint32_t n = h[2], m = h[4], k = h[5];
        uint8_t *src = malloc(n + m + k + 1), *dst = malloc(m + 1024);
        assert(src && dst);
        assert(fread(src, 1, n + m + k, stdin) == n + m + k);
        uint64_t result;
        assert(!laser_gm_call(h[0], h[1], (LaserSliceU8){src, n},
                              (LaserMutSliceU8){dst, m + 1024}, &result));
        assert(result == (((uint64_t)h[3] << 32) | m));
        assert(!memcmp(src + n, dst, m));
        free(src);
        free(dst);
        count++;
    }
    printf("%u forced-check vectors matched\n", count);
}
