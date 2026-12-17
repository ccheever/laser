// Call each public entry through the same pointer/count ABI.
#ifdef TIME_COUNTS
#include <stdint.h>
#else
#include "pair.h"
#endif
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <string.h>

typedef uint64_t W;
typedef W Pair(W *, uint32_t, W);
extern Pair rust_pair, called_pair;

#ifndef TIME_COUNTS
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

#ifdef WITH_PREFIX
W one_clip(W *x, uint32_t n, W k) {
    W r;
    if (laser_prefix((LaserMutSliceU64){x,n}, k, &r)) abort();
    return r;
}
#endif

#endif

#ifdef TIME_PAIRS
#ifdef TIME_COUNTS
extern Pair two_counts, one_count, index_pair, tail_count, flat_count;
static Pair *const arm[]={two_counts,one_count,rust_pair,called_pair,index_pair,one_count,tail_count,flat_count};
#else
static Pair *const arm[]={siblings, rust_pair, called_pair, siblings, manual, trimmed,
#ifdef WITH_PREFIX
    one_clip,
#endif
};
#endif
enum { SIZE=1024, ARMS=sizeof arm/sizeof arm[0] };
static const unsigned cuts[]={491,
#if defined(WITH_PREFIX) || defined(TIME_COUNTS)
    533,512,31,993,
#endif
};
enum { N_CUTS=sizeof cuts/sizeof cuts[0] };

static W now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC_RAW,&t)) abort();
    return (W)t.tv_sec*1000000000u+t.tv_nsec;
}

static W batch(int p, int early, unsigned cut, W *x) {
    for (int i=0;i<SIZE;i++) x[i]=(i+1)*UINT64_C(0x9e3779b97f4a7c15);
    if (early) x[cut+7]=0;
    int calls=early ? 48000 : 1024;
    W t=now(), result=0;
    for (int i=0;i<calls;i++) result+=arm[p](x,SIZE,cut);
    t=now()-t;
    if (result!=(early ? 0 : (W)calls)) abort();
    return t;
}

#ifdef TIME_COUNTS
// The same linked functions run both the Rust fixture and the timed trials.
static W read_word(void) {
    W n;
    if (fread(&n,sizeof n,1,stdin)!=1) abort();
    return n;
}

static int check(void) {
    W cases=read_word();
    for (W j=0;j<cases;j++) {
        W n=read_word(), cut=read_word(), answer=read_word();
        if (n>64) abort();
        W before[66]={0}, after[66]={0}, data[66];
        for (W i=1;i<=n;i++) before[i]=read_word();
        for (W i=1;i<=n;i++) after[i]=read_word();
        before[0]=after[0]=0xfeed;
        before[n+1]=after[n+1]=0xbeef;
        for (int i=0;i<ARMS;i++) {
            memcpy(data,before,sizeof data);
            if (arm[i](data+1,(uint32_t)n,cut)!=answer || memcmp(data,after,sizeof data)) abort();
        }
    }
    if (getchar()!=EOF || ferror(stdin)) abort();
    printf("%llu\n",cases);
    return 0;
}
#endif

int main(int argc,char **argv) {
#ifdef TIME_COUNTS
    if (argc==1) return check();
#endif
    if (argc!=2) abort();
    int seed=atoi(argv[1]);
    for (int test=0;test<2*N_CUTS;test++) {
        unsigned cut=cuts[(test/2+seed)%N_CUTS];
        int early=test%2;
        W want[SIZE], data[SIZE], times[ARMS]={0};
        batch(1,early,cut,want);
        for (int r=0;r<=ARMS;r++) {
            for (int j=0;j<ARMS;j++) {
                int p=(seed+r+(seed%2 ? ARMS-1-j : j))%ARMS;
                W elapsed=batch(p,early,cut,data);
                if (memcmp(want,data,sizeof data)) abort();
                if (r) times[p]+=elapsed;
            }
        }
        printf("%s",early ? "short" : "full");
        if (N_CUTS>1) printf("-%03u",cut);
        for (int p=0;p<ARMS;p++) printf(",%llu",(unsigned long long)times[p]);
        puts("");
    }
    return 0;
}
#endif
