#include "replay.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uint32_t word(uint8_t *p) {
    uint32_t x;
    memcpy(&x,p,4);
    return x;
}

int main(void) {
    uint32_t bytes, count = 0;
    while (fread(&bytes,4,1,stdin)==1) {
        uint8_t *data = malloc(bytes);
        if (!data || bytes < 88 || fread(data,1,bytes,stdin)!=bytes) return 2;
        uint32_t n=word(data+8), k=word(data+12), d=word(data+16);
        if (88ull + 8ull*n + 4ull*k + 4ull*d != bytes) return 3;
        uint32_t *buf=calloc(k+1,4), *dst=calloc(d+1,4);
        uint64_t *input=calloc(n+1,8), *request=calloc(k+14,8);
        if (!buf || !request || !dst || !input) return 4;
        uint32_t verdict=0;
        uint32_t trap=laser_dash_replay((LaserSliceU8){data,bytes},
            (LaserMutSliceU32){buf,k},(LaserMutSliceU64){input,n},
            (LaserMutSliceU64){request,k+14},
            (LaserMutSliceU32){dst,d},&verdict);
        free(buf);
        free(input);
        free(request);
        free(dst);
        free(data);
        if (trap || verdict) {
            fprintf(stderr,"frame %u trap %u mismatch %u\n", count,trap,verdict);
            return 1;
        }
        count++;
    }
    printf("%u frames\n",count);
    return !count || !feof(stdin);
}
