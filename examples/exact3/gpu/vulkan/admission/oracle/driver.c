#include "unit.h"
#include <stdio.h>
#include <string.h>
typedef uint32_t (*check)(LaserMutSliceU64,uint32_t*);
#include "dispatch.h"

int main(int argc, char **argv) {
    uint64_t q[WORDS], expected[WORDS];
    uint32_t h[3], answer;
    (void)argv;
    if (argc==1 && guards()) return 2;
    for (;;) {
        if (fread(h,4,3,stdin)!=3) return feof(stdin) ? 0 : 3;
        uint32_t n=h[1];
        if (n>WORDS || h[0]>=sizeof(entries)/sizeof(*entries)) return 3;
        if (fread(q,8,n,stdin)!=n || fread(expected,8,n,stdin)!=n) return 4;
        if (entries[h[0]]((LaserMutSliceU64){q,n},&answer) ||
            answer!=h[2] || memcmp(q,expected,n*8)) return 1;
    }
}
