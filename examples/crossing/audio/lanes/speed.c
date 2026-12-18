// @ref LLP 0049.016.002#revision-before-blind-edits
#define _DARWIN_C_SOURCE
#include "entry.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

typedef uint32_t Fn(LaserSliceU64,LaserMutSliceU64,uint64_t,uint64_t,uint32_t *);
extern Fn base_apply, swap_apply, restore_apply, edit_apply, safe_apply,
          simd_apply, hand_apply, fused_apply, twice_apply;
#ifdef ADD_QUAD
extern Fn quad_apply;
#endif
Fn *const routes[] = {
#ifdef REDIRECT
    restore_apply,
#else
    base_apply,
#endif
    swap_apply, restore_apply, edit_apply,
#ifdef ADD_QUAD
    quad_apply,
#endif
    safe_apply,
    simd_apply, hand_apply, fused_apply, twice_apply, base_apply
};
enum { COUNT=sizeof routes/sizeof *routes, FULL=262144 };
static _Alignas(64) uint64_t src[FULL+16], dst[FULL+16];
#ifndef AUDIT
static const uint64_t bias=0xfedcba98ab876543ULL, mask=0x3141592610246801ULL;
#endif

static void sample(Fn *f, unsigned n, unsigned m, unsigned off, unsigned reps, int log) {
    uint32_t count=1;
#ifdef AUDIT
    uint64_t *x=src+4+(off&3), *y=dst+4+((off>>2)&3);
    uint64_t bias=0xfedcba98ab876543ULL+0x103050708090a0b1ULL*off;
    uint64_t mask=0x3141592610246801ULL^((uint64_t)n<<32)^off;
    unsigned limit=n>m?n:m;
    y[-1]=0xabcd;
    for(unsigned i=0;i<=limit;++i) y[i]=i+1;
#else
    uint64_t *x=src+off,*y=dst+(7-off);
    for(unsigned i=0;i<=n;++i) y[i]=i+1;
#endif
    LaserSliceU64 in={x,n};
    LaserMutSliceU64 out={y,m};
    uint32_t status=0;
    uint64_t begin=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
    for(unsigned i=0;i<reps;++i) status|=f(in,out,bias,mask,&count);
    uint64_t dt=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-begin;
    assert(!status && count==((n==m && n%2==0)?n:0));
#ifdef AUDIT
    assert(y[-1]==0xabcd);
    for(unsigned i=0;i<=limit+1;++i) {
        size_t j=(size_t)(x-src)-1+i;
        assert(src[j]==UINT64_MAX-j*0x15c90a356af7b37dULL);
    }
    for(unsigned i=0;i<=limit;++i) {
#else
    for(unsigned i=0;i<=n;++i) {
#endif
        uint32_t lo=(uint32_t)x[i]+(uint32_t)bias;
        uint32_t hi=(uint32_t)(x[i]>>32)+(uint32_t)(bias>>32);
        uint64_t expected=(((uint64_t)hi<<32)|lo)^mask;
        assert(y[i]==(i<count?expected:i+1));
    }
    if(log) printf("%u,%llu\n",reps,(unsigned long long)dt);
}

int main(int argc,char **argv) {
    for(unsigned i=0;i<FULL+16;++i) src[i]=UINT64_MAX-i*0x15c90a356af7b37dULL;
    if(argc==1) {
        for(unsigned a=0;a<COUNT;++a) {
            for(unsigned n=0;n<=256;++n) sample(routes[a],n,n,n%8,1,0);
#ifdef AUDIT
            for(unsigned k=0;k<16;++k) {
                for(unsigned n=0;n<=18;++n) sample(routes[a],n,n,k,1,0);
                sample(routes[a],4,6,k,1,0);
                sample(routes[a],6,4,k,1,0);
            }
#endif
            sample(routes[a],4,3,0,1,0);
            sample(routes[a],FULL,FULL,0,1,0);
        }
        return 0;
    }
    unsigned t=atoi(argv[1]);
#ifdef AUDIT
    const unsigned sizes[]={32,34,2048,2050,FULL,FULL+2};
    const unsigned off=t;
#else
    const unsigned sizes[]={32,2048,FULL};
    const unsigned off=t%8;
#endif
    const unsigned len=sizeof sizes/sizeof *sizes;
    for(unsigned j=0;j<len;++j) {
        unsigned n=sizes[(j+t)%len];
        for(unsigned p=0;p<2;++p) for(unsigned i=0;i<COUNT;++i) {
            unsigned a=(t+(p?COUNT-1-i:i))%COUNT;
            sample(routes[a],n,n,off,1,0);
            printf("%u,%u,%u,",n,p,a);
            sample(routes[a],n,n,off,(n>=FULL?4194304u:16777216u)/n,1);
        }
    }
}
