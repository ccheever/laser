// Test-only differential oracle for the Rust object. C source arrays are
// represented as separate ABI-compatible slices for reads and writes.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct { const uint32_t *ptr; uint32_t len; } Read;
typedef struct { uint32_t *ptr; uint32_t len; } Write;
typedef uint32_t Make(uint32_t,uint32_t,Read,Write,uint32_t*);
typedef uint32_t Query(uint32_t,uint32_t,Read,uint32_t,uint32_t,uint32_t,uint64_t*);
extern Make natural_make, tuned_make;
extern Query natural_read, tuned_read;

static void query(Query *read, uint32_t w, uint32_t h, Read store,
                  uint32_t l,uint32_t x,uint32_t y,uint64_t want) {
    uint64_t result = ~want;
    assert(read(w,h,store,l,x,y,&result) == 0);
    assert(result == want);
}

static void invalid(Make *make, Query *read) {
    static const uint32_t cases[][4] = {
        {0,0,0,0}, {0,16,0,0}, {16,0,0,0}, {8,32,256,85}, {32,8,256,85},
        {16,16,255,85}, {16,16,257,85}, {16,16,256,84}, {16,16,256,86},
        {65536,65536,0,0}, {0x10000010,16,256,85}, {16,0x10000010,256,85},
        {UINT32_MAX,UINT32_MAX,1,0}, {0xfffffff0,0xfffffff0,256,85},
    };
    uint32_t a[257]={0}, b[86]={0};
    for(size_t i=0;i<sizeof(cases)/sizeof(*cases);i++){
        const uint32_t *p=cases[i];
        uint32_t ok=99;
        assert(make(p[0],p[1],(Read){a,p[2]},(Write){b,p[3]},&ok)==0 && ok==0);
        for(size_t j=0;j<86;j++) assert(b[j]==0);
        if(p[0]==16 && p[1]==16 && p[3]==85) continue;
        query(read,p[0],p[1],(Read){b,p[3]},1,0,0,UINT64_MAX);
    }
}

static uint32_t reference(const uint32_t *a, unsigned stride) {
    uint32_t answer=0;
    for(unsigned shift=0;shift<32;shift+=8){
        uint32_t sum=2;
        for(unsigned dy=0;dy<2;dy++) for(unsigned dx=0;dx<2;dx++)
            sum += a[stride*dy+dx]>>shift & 255;
        answer |= (sum/4)<<shift;
    }
    return answer;
}

static void check(Make *make, Query *read, unsigned w,unsigned h,unsigned skip) {
    const unsigned n=w*h, len=n/256*85;
    uint32_t *in=malloc((n+skip)*4),*out=malloc((len+skip+2)*4),*ref=malloc(len*4);
    uint32_t *source=in+skip,*dst=out+1+skip;
    uint32_t rng=0x735abc36;
    for(unsigned i=0;i<n;i++){
        rng ^= rng<<13; rng ^= rng>>17; rng ^= rng<<5;
        source[i]=skip==0?UINT32_MAX:skip==1?0:skip==2?rng:i*0x01030507u;
    }
    const uint32_t *image=source;
    uint32_t *next=ref;
    for(unsigned l=1;l<=4;l++) {
        unsigned stride=w>>(l-1);
        uint32_t *base=next;
        for(unsigned y=0;y<(h>>l);y++)for(unsigned x=0;x<(w>>l);x++)
            *next++=reference(image+2*(stride*y+x),stride);
        image=base;
    }
    assert(next==ref+len);
    for(int trial=0;trial<2;trial++){
        uint32_t status=0;
        dst[-1]=dst[len]=0xa3b4c5d6;
        if(trial)memset(dst,0x5b,len*4);
        assert(make(w,h,(Read){source,n},(Write){dst,len},&status)==0 && status==1);
        assert(dst[-1]==0xa3b4c5d6 && dst[len]==0xa3b4c5d6);
        assert(memcmp(ref,dst,len*4)==0);
    }
    free(in);
    Read store={dst,len};
    unsigned i=0;
    for(unsigned l=1;l<=4;l++){
        for(unsigned y=0;y<(h>>l);y++)for(unsigned x=0;x<(w>>l);x++)
            query(read,w,h,store,l,x,y,ref[i++]);
        query(read,w,h,store,l,w>>l,0,UINT64_MAX);
        query(read,w,h,store,l,0,h>>l,UINT64_MAX);
        query(read,w,h,store,l,UINT32_MAX,UINT32_MAX,UINT64_MAX);
    }
    query(read,w,h,store,0,0,0,UINT64_MAX);
    query(read,w,h,store,5,0,0,UINT64_MAX);
    query(read,w,h,store,UINT32_MAX,0,0,UINT64_MAX);
    free(ref);
    free(out);
}

int main(void){
    Make *make[2]={natural_make,tuned_make};
    Query *read[2]={natural_read,tuned_read};
    for(int abi=0;abi<2;abi++){
        invalid(make[abi],read[abi]);
        for(unsigned skip=0;skip<4;skip++) {
            for(unsigned w=16;w<=160;w+=16)
                for(unsigned h=16;h<=112;h+=16)
                    check(make[abi],read[abi],w,h,skip);
            check(make[abi],read[abi],640,384,skip);
            check(make[abi],read[abi],1920,1088,skip);
        }
    }
    puts("Both Rust implementations passed");
    return 0;
}
