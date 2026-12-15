#include "probe.h"
#include <stdlib.h>
#include <assert.h>
#include <stdio.h>

int main(int argc, char **argv) {
    assert(argc == 7);
    bool ok;
    uint32_t result = 0;
    /*PRIVATE*/
    for (unsigned i = 100; i < 156; ++i) {
        if (i != 138) assert(!laser_lc_reject_case(i, &result) && result == i);
    }
    FILE *f = fopen(argv[3], "r");
    unsigned a,n,flags,b,t,left,spent;
    unsigned rows = 0;
    while (fscanf(f,"%u%u%u%u%u%u%u",&a,&n,&flags,&b,&t,&left,&spent)==7) {
        uint32_t v[4]={a,0,b,0};
        assert(!laser_lc_intrinsic_step((LaserMutSliceU32){v,4},n,flags,&result));
        assert(result==t && v[2]==left && v[3]==spent);
        rows++;
    }
    assert(rows==strtoul(argv[5], NULL, 10));
    fclose(f);
    f = fopen(argv[1], "rb");
    static uint8_t bytes[1024*1024];
    unsigned frames = 0;
    while (fread(&n,4,1,f)) {
        assert(n <= sizeof bytes && fread(bytes,1,n,f)==n);
        if (laser_lc_replay((LaserSliceU8){bytes,n},&result) || result) {
            fprintf(stderr, "replay frame %u failed with %u\n", frames, result);
            return 1;
        }
        frames++;
    }
    assert(frames==strtoul(argv[4], NULL, 10));
    fclose(f);
    f = fopen(argv[2], "rb");
    unsigned start = 0;
    while ((n=fread(bytes,24,1024,f))) {
        assert(!laser_lc_gaps((LaserSliceU8){bytes,n*24},start,&result) && !result);
        start+=n;
    }
    assert(start==strtoul(argv[6], NULL, 10));
    fclose(f);
}
