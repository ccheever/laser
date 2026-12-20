// @ref LLP 0049.017.014#frozen-counter-trial
// Private K author tests plus boundary cases after panel review.
#include "tally.h"
#include <assert.h>
#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <sys/mman.h>
#include <unistd.h>

enum {MAX=32768, PAD=16};
static uint32_t mem[MAX+2*PAD], expected[MAX+2*PAD];
// Dirty the high bits at the machine call boundary without changing the
// declared ABI. The tail branch preserves the caller's return address.
extern uint32_t test_dirty(LaserMutSliceU32, uint32_t, uint64_t *);
__asm__(".text\n.p2align 2\n_test_dirty:\n"
        "movk x1,#0x4321,lsl #48\nmovk x1,#0x7654,lsl #32\n"
        "movk x2,#0xfeed,lsl #48\nmovk x2,#0xfade,lsl #32\n"
        "b _laser_tally\n");
static uint64_t calls;
static uint32_t state=0x10293847;
static uint32_t next(void) {
    state^=state<<13; state^=state>>17; state^=state<<5; return state;
}

static void one(uint32_t n, uint32_t k, int invalid, int mode) {
    unsigned off=1+next()%PAD;
    uint32_t *p=mem+off;
    uint32_t b=k<n ? n-k : 0;
    for(unsigned i=0;i<n+2*PAD;i++) mem[i]=next();
    for(unsigned i=0;i<k && i<n;i++) {
        if (!b) p[i]=0;
        else if (mode==1) p[i]=0;
        else if (mode==2) p[i]=b-1;
        else if (mode>2 && b>=4) p[i]=b-4+next()%(mode-1);
        else p[i]=next()%b;
    }
    if (b) p[k]=p[n-1]=UINT32_MAX;
    if (invalid>=0 && (unsigned)invalid<k && k<=n) {
        p[invalid]=b;
        p[k-1]=UINT32_MAX;
    }
    size_t bytes=(n+2*PAD)*sizeof(uint32_t);
    memcpy(expected,mem,bytes);
    uint64_t wanted=0;
    if(k>n) wanted=UINT64_C(1)<<32;
    else if (k && !b) wanted=UINT64_C(2)<<32;
    else if(invalid>=0 && (unsigned)invalid<k) wanted=(UINT64_C(2)<<32)|invalid;
    for(int rep=1;rep<=3;rep++) {
        uint64_t got=UINT64_MAX;
        if (!wanted) {
            for (unsigned i=0;i<k;i++) expected[off+k+p[i]]++;
        }
        uint32_t status=(rep==2?test_dirty:laser_tally)((LaserMutSliceU32){n?p:NULL,n},k,&got);
        if (status || wanted!=got || memcmp(expected,mem,bytes)) {
            fprintf(stderr,"n %u k %u bad %d status %u want %llu got %llu\n",n,k,invalid,status,wanted,got);
            exit(1);
        }
        calls++;
    }
}

static void check(void) {
    for(unsigned n=0;n<=75;n++) {
        for(unsigned k=0;k<=n+1;k++) {
            for(int m=0;m<3;m++) one(n,k,-1,m);
            for(unsigned i=0;i<k;i++) one(n,k,i,0);
        }
        one(n,UINT32_MAX,-1,0);
    }
    for(unsigned k=257;k<=4096;k+=(4096-257)) {
        for(unsigned b=1;b<=16384;b*=2) {
            for(int m=0;m<3;m++) one(k+b,k,-1,m);
            one(k+b,k,0,0); one(k+b,k,1,0);
            one(k+b,k,k/2,0); one(k+b,k,k-1,0);
        }
    }
    for (unsigned k=31;k<=1025;k++) {
        for(int m=3;m<=5;m++) one(k+73,k,-1,m);
        one(k+288,k,k-1,0);
        one(k+288,k,next()%k,0);
        one(k+288,k,-1,0);
    }
    size_t page=getpagesize();
    uint32_t *base=mmap(0,page*3,PROT_NONE,MAP_PRIVATE|MAP_ANON,-1,0);
    assert(base!=MAP_FAILED);
    uint32_t *s=base+page/4; uint32_t len=(uint32_t)(page/4);
    assert(mprotect(s,page,PROT_READ|PROT_WRITE)==0);
    memset(s,0,page);
    s[len-2]=1;
    assert(mprotect(s,page,PROT_READ)==0);
    uint64_t out;
    assert(!laser_tally((LaserMutSliceU32){s,len},len-1,&out));
    assert(out==((UINT64_C(2)<<32)|(len-2)));
    assert(!laser_tally((LaserMutSliceU32){s,len},len+1,&out));
    assert(out==(UINT64_C(1)<<32));
    assert(!laser_tally((LaserMutSliceU32){base,0},0,&out) && !out);
    assert(munmap(base,page*3)==0);
    printf("%llu repeated calls and 3 protected-page cases passed\n",calls);
    // Sparse zero-initialized VM. Access only the first/last pages.
    size_t maxbytes=(size_t)UINT32_MAX*4;
    uint32_t *huge=mmap(0,maxbytes,PROT_READ|PROT_WRITE,MAP_PRIVATE|MAP_ANON,-1,0);
    if(huge==MAP_FAILED) { puts("large sparse cases skipped"); return; }
    for (unsigned k=1;k<=257;k+=128) {
        for(unsigned i=0;i<k;i++) huge[i]=UINT32_MAX-k-1;
        huge[UINT32_MAX-1]=UINT32_MAX;
        assert(!test_dirty((LaserMutSliceU32){huge,UINT32_MAX},k,&out));
        assert(!out && huge[UINT32_MAX-1]==k-1);
        huge[k-1]++;
        assert(!test_dirty((LaserMutSliceU32){huge,UINT32_MAX},k,&out));
        assert(out==((UINT64_C(2)<<32)|(k-1)) && huge[UINT32_MAX-1]==k-1);
    }
    assert(!test_dirty((LaserMutSliceU32){huge,UINT32_MAX},UINT32_MAX,&out));
    assert(out==(UINT64_C(2)<<32));
    assert(!munmap(huge,maxbytes));
    puts("7 sparse maximum-length cases passed");
}
int main(void) {
    check();
    uint64_t prior = calls;
    uint32_t lengths[] = {63,64,65,127,128,129,255,256,257};
    for (size_t i=0; i<sizeof lengths/sizeof *lengths; ++i) {
        uint32_t n=lengths[i];
        for (int mode=0; mode<=5; ++mode)
            for (int pos=-1; pos<(int)n; ++pos) one(n+8,n,pos,mode);
    }
    printf("%llu additional block-boundary calls passed\n",calls-prior);
    // With a valid read-only prefix, updating the suffix must still work.
    size_t bytes=getpagesize();
    uint32_t n=(uint32_t)(bytes/4);
    uint32_t *p=mmap(0,2*bytes,PROT_READ|PROT_WRITE,MAP_PRIVATE|MAP_ANON,-1,0);
    assert(p!=MAP_FAILED);
    for (uint32_t i=0; i<n; ++i) p[i]=i%4;
    assert(!mprotect(p,bytes,PROT_READ));
    uint64_t out=1;
    assert(!test_dirty((LaserMutSliceU32){p,n+4},n,&out) && !out);
    for (uint32_t i=0; i<4; ++i) assert(p[n+i]==n/4);
    assert(!munmap(p,2*bytes));
    puts("read-only key prefix passed");
}
