// Call each public entry through the same pointer/count ABI.
#include "pair.h"
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <string.h>

typedef uint64_t W;
typedef W Pair(W *, uint32_t, W);
extern Pair rust_pair, called_pair;

W siblings(W *x, uint32_t n, W k) {
    W r;
    if (laser_paired((LaserMutSliceU64){x,n}, k, &r)) abort();
    return r;
}

W manual(W *x, uint32_t n, W k) {
    W r;
    if (laser_indexed((LaserMutSliceU64){x,n}, k, &r)) abort();
    return r;
}

W trimmed(W *x, uint32_t n, W k) {
    W r;
    if (laser_clipped((LaserMutSliceU64){x,n}, k, &r)) abort();
    return r;
}

#ifdef TIME_PAIRS
enum { SIZE=1024, CUT=491, ARMS=6 };
static Pair *const arm[ARMS]={siblings, rust_pair, called_pair, siblings, manual, trimmed};

static W now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC_RAW,&t)) abort();
    return (W)t.tv_sec*1000000000u+t.tv_nsec;
}

static W batch(int p, int early, W *x) {
    for (int i=0;i<SIZE;i++) x[i]=(i+1)*UINT64_C(0x9e3779b97f4a7c15);
    if (early) x[CUT+7]=0;
    int calls=early ? 48000 : 1024;
    W t=now(), result=0;
    for (int i=0;i<calls;i++) result+=arm[p](x,SIZE,CUT);
    t=now()-t;
    if (result!=(early ? 0 : (W)calls)) abort();
    return t;
}

int main(int argc,char **argv) {
    if (argc!=2) abort();
    int seed=atoi(argv[1]);
    for (int early=0;early<2;early++) {
        W want[SIZE], data[SIZE], times[ARMS]={0};
        batch(1,early,want);
        for (int r=0;r<=ARMS;r++) {
            for (int j=0;j<ARMS;j++) {
                int p=(seed+r+(seed%2 ? ARMS-1-j : j))%ARMS;
                W elapsed=batch(p,early,data);
                if (memcmp(want,data,sizeof data)) abort();
                if (r) times[p]+=elapsed;
            }
        }
        printf("%s",early ? "short" : "full");
        for (int p=0;p<ARMS;p++) printf(",%llu",(unsigned long long)times[p]);
        puts("");
    }
    return 0;
}
#endif
