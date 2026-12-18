#include <assert.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <unistd.h>

typedef struct { const uint32_t *ptr; uint32_t len; } Slice;
typedef struct { uint64_t status, value; } Pair;
Pair coral_plain(Slice,Slice), coral_score(Slice,Slice), coral_tuned(Slice,Slice);

static void check(Slice a, Slice b) {
    const uint64_t err=(a.len!=b.len || a.len%3)?4:0;
    uint64_t dot=0, weighted=0;
    if (!err) for(uint32_t i=0; i<a.len; ++i) {
        uint64_t p=(uint64_t)a.ptr[i]*b.ptr[i];
        dot+=p;
        weighted+=(i<3?4:1)*p;
    }
    Pair pairs[]={coral_plain(a,b),coral_score(a,b),
        coral_tuned(a,b)
    };
    for(unsigned j=0;j<sizeof(pairs)/sizeof(*pairs);++j) {
        const uint64_t want=j?weighted:dot;
        if(pairs[j].status!=err || pairs[j].value!=want) {
            fprintf(stderr, "function %u lengths %u %u got {%"PRIu64",%"PRIu64"} expected {%"PRIu64",%"PRIu64"}\n", j,a.len,b.len,pairs[j].status,pairs[j].value,err,want);
            exit(1);
        }
    }
}

int main(void){
    size_t page=getpagesize(), bytes=page*((3*32768*4+page)/page);
    uint32_t *buf[2];
    uint32_t seed=13579;
    for(unsigned j=0;j<2;j++) {
        char *map=mmap(NULL,bytes+2*page,PROT_NONE,MAP_ANON|MAP_PRIVATE,-1,0);
        assert(map!=MAP_FAILED);
        uint32_t *p=(void *)(map+page);
        assert(!mprotect(p,bytes,PROT_READ|PROT_WRITE));
        for(size_t k=0;k<bytes/4;k++) {
            seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;
            p[k]= k%13==0 ? UINT32_MAX : k%17==0 ? 0 : seed;
        }
        assert(!mprotect(p,bytes,PROT_READ));
        buf[j]=p;
    }
    check((Slice){0},(Slice){0});
    check((Slice){0},(Slice){buf[0],3});
    for(uint32_t n=1;n<=4100 || n==12288 || n==98304; n=(n==4100?12288:n==12288?98304:n+1)) {
        const uint32_t *x=buf[0]+bytes/4-n,*y=buf[1]+bytes/4-n;
        check((Slice){x,n},(Slice){y,n});
        check((Slice){x,n},(Slice){x,n});
        check((Slice){x,n},(Slice){x-1,n});
        check((Slice){buf[0],n},(Slice){buf[1]+n%11,n});
        check((Slice){buf[0]+n%7,n},(Slice){buf[1],n});
        check((Slice){x,n},(Slice){y,n-1});
    }
    uint32_t ones[300];
    for(unsigned j=0;j<300;j++) ones[j]=UINT32_MAX;
    for(unsigned n=0;n<=300;n+=3) check((Slice){ones,n},(Slice){ones,n});
    for(unsigned j=0;j<2;j++) assert(!munmap((char *)buf[j]-page,bytes+2*page));
    puts("coral checks passed");
}
