// @ref LLP 0049.016.000#revision — distinguish the two halves and
// carry the same bias and mask through many destructive updates.
#include "entry.h"
#include <assert.h>

static uint64_t step(uint64_t x, uint64_t bias, uint64_t mask) {
    uint32_t lo = (uint32_t)x + (uint32_t)bias;
    uint32_t hi = (uint32_t)(x >> 32) + (uint32_t)(bias >> 32);
#ifdef SHUFFLE
    mask ^= bias;
#endif
    return (((uint64_t)hi << 32) | lo) ^ mask;
}

int main(void) {
    uint64_t in[257], out[257];
    for (unsigned i=0; i<257; ++i)
        in[i] = UINT64_MAX - UINT64_C(0x15c90a356af7b37d) * i;
    for (unsigned n=0; n<=256; ++n) {
        uint64_t bias = UINT64_C(0x900300013a5038c1) + n;
        uint64_t mask = UINT64_C(0x54db1291afb39511) - n;
        uint32_t count = 42;
        for (unsigned i=0; i<257; ++i) out[i] = 123;
        assert(!laser_apply((LaserSliceU64){in,n},(LaserMutSliceU64){out,n},
                            bias,mask,&count));
        assert(count == (n%2 ? 0 : n));
        for (unsigned i=0; i<257; ++i)
            assert(out[i] == (i<count ? step(in[i],bias,mask) : 123));
    }
    uint32_t count=42;
    assert(!laser_apply((LaserSliceU64){in,4},(LaserMutSliceU64){out,3},1,2,&count));
    assert(count==0);
}
