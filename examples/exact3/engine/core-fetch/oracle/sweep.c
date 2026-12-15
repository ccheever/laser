#include "unit.h"
#include <stdio.h>
#include <stdlib.h>

// Walk the same framed rows as native.rs. Lengths have been checked
// against the committed digest by the Python driver.
static uint32_t words[8000000];
static uint8_t bytes[12000000];
static uint8_t frame[60000000];

int main(void) {
    unsigned count=0;
    for (;;) {
        LaserSliceU8 arg[5];
        uint32_t pos=0, reason=0;
        for (int i=0; i<5; ++i) {
            uint32_t n;
            if (fread(&n,4,1,stdin)!=1)
                return i==0 && feof(stdin) && count ? 0 : 1;
            if (n>sizeof(frame)-pos || fread(frame+pos,1,n,stdin)!=n) return 1;
            arg[i]=(LaserSliceU8){frame+pos,n};
            pos+=n;
        }
        uint32_t status=laser_fetch_replay(arg[0],arg[1],arg[2],arg[3],arg[4],
            (LaserMutSliceU32){words,8000000}, (LaserMutSliceU8){bytes,sizeof bytes}, &reason);
        if (status || reason) {
            fprintf(stderr,"case %u, status %u, check %u\n",count,status,reason);
            return 1;
        }
        ++count;
    }
}
