// @ref LLP 0049.017.002#revision — check both portions after the call.
#include "partial.h"
#include <stdio.h>

int main(void) {
    unsigned cases=0;
    for (uint32_t size=0;size<=48;size++) {
        for (uint32_t cut=0;cut<=size+1;cut++) {
            for (uint32_t limit=0;limit<=size+1;limit++) {
                uint64_t data[49], expected[49], value=0;
                uint32_t n = cut>size ? 0 : (cut<limit ? cut : limit);
                for (uint32_t j=0;j<49;j++) {
                    data[j]=UINT64_MAX-j;
                    expected[j]=data[j]+(j<n);
                }
                if (laser_attempt((LaserMutSliceU64){data,size},cut,limit,&value)) return 1;
                for (uint32_t j=0;j<49;j++) if (data[j]!=expected[j]) return 2;
                uint64_t answer = cut>size ? 0 : n + (cut<size ? expected[cut] : 0)
                    + (size ? expected[0] : 0);
                if (value!=answer) return 3;
                cases++;
            }
        }
    }
    printf("%u partial edits agree\n",cases);
    return 0;
}
