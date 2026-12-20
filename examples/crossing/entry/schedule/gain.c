// @ref LLP 0049.017.013.015#checked-arithmetic
#include "gain.h"
#include <assert.h>
#include <string.h>

int main(void) {
    const uint32_t gains[] = {0, 1, 2, 3, 0x80000000u, 0x7fffffffu, 0xffffffffu};
    for (uint32_t n = 0; n <= 65; n++)
    for (uint32_t m = n ? n-1 : 0; m <= n+1; m++)
    for (unsigned j = 0; j < sizeof gains/sizeof gains[0]; j++) {
        uint32_t a[70], b[70], old[70], want[70], k = gains[j], out = ~k;
        for (unsigned i = 0; i < 70; i++) {
            a[i] = want[i] = i * 0xebb805d5u + 71;
            b[i] = old[i] = i * 0xfc442991u + k;
        }
        if (m >= n)
            for (unsigned i = 0; i < n; i++)
                want[i+1] += (uint32_t)((uint64_t)old[i+2] * k);
        uint32_t status = laser_k_groups__laser_gain(
            (LaserMutSliceU32){a+1,n},(LaserSliceU32){b+2,m},k,&out);
        assert(!status && out == k);
        assert(!memcmp(a, want, sizeof a));
        assert(!memcmp(b, old, sizeof b));
    }
    return 0;
}
