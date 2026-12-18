// @ref LLP 0049.016.005#assessment — test the caller's framing and
// arithmetic as well as both halves of every transformed payload word.
#include "entry.h"
#include <assert.h>

int main(void) {
    uint64_t src[259], dst[260];
    for (unsigned n=0; n<=258; ++n) {
        for (unsigned i=0; i<259; ++i)
            src[i]=(UINT64_MAX-UINT64_C(0x15c90a356af7b37d)*i)^((uint64_t)n<<29);
        unsigned payload=n<2 ? 0 : n-2;
        for (unsigned m=0; m<=257; ++m) {
            for (unsigned j=0; j<260; ++j) dst[j]=123+j;
            uint32_t consumed=42;
            assert(!frame_unpack((LaserSliceU64){src,n}, (LaserMutSliceU64){dst+1,m}, &consumed));
            int ok=payload && !(payload&1) && m==payload;
            assert(consumed==(ok ? n : 0));
            for (unsigned j=0; j<260; ++j) {
                uint64_t expected=123+j;
                if (ok && j && j<=payload) {
                    uint64_t x=src[j+1], bias=src[0];
                    uint32_t lo=(uint32_t)x+(uint32_t)bias;
                    uint32_t hi=(uint32_t)(x>>32)+(uint32_t)(bias>>32);
                    expected=(((uint64_t)hi<<32)|lo)^src[1];
                }
                assert(dst[j]==expected);
            }
            for (unsigned i=0; i<259; ++i)
                assert(src[i]==((UINT64_MAX-UINT64_C(0x15c90a356af7b37d)*i)^((uint64_t)n<<29)));
        }
    }
}
