// Independent test driver only. Prefix values are computed by scalar addition.
#include "elm.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

typedef uint32_t U;
typedef uint64_t W;
typedef LaserSliceU32 Read;
typedef LaserMutSliceU32 Edit;
enum { CAP=1048576 };
static U seed=42, fits, hits;
static U draw(void) {
    seed ^= seed<<13;
    seed ^= seed>>17;
    seed ^= seed<<5;
    return seed;
}
static void check_hit(const U *dst, U cap, U used, U x, U answer) {
    U actual=~answer;
    assert(elm_hit((Read){dst,cap},used,x,&actual)==0);
    assert(actual==answer);
    hits++;
}
static void check_fit(const U *src,U n,U *dst,U cap,U used,U limit,W answer) {
    W actual=~answer;
    assert(elm_fit((Read){src,n},(Edit){dst,cap},used,limit,&actual)==0);
    assert(actual==answer);
    fits++;
}
static void random_walk(void) {
    U in[288], before[288], out[288], model[288];
    for (int i=0;i<4000;i++) {
        U d=draw()%8+1, s=draw()%8+1, cap=draw()%257;
        for(int j=0;j<288;j++) out[j]=model[j]=draw();
        U committed=0;
        for(int k=0;k<40;k++) {
            U n=draw()%270, used=draw()%3 ? committed : draw()%(committed+1);
            for (int j=0;j<288;j++) {
                U pick=draw()%24;
                in[j]=before[j]=pick<8 ? 0 : pick==8 ? UINT32_MAX :
                    pick==9 ? draw() : draw()%32;
            }
            W width=used?model[d+used-1]:0;
            U limits[]={UINT32_MAX,0,(U)width,(U)width-1,draw()%512,draw()};
            U limit=limits[draw()%6];
            U count=used;
            for (U j=0;j<n && count<cap && width+in[s+j]<=limit;j++) {
                width+=in[s+j];
                model[d+count++]=(U)width;
            }
            check_fit(in+s,n,out+d,cap,used,limit,((W)count<<32)|width);
            assert(memcmp(in,before,sizeof in)==0);
            assert(memcmp(out,model,sizeof out)==0);
            committed=count;
            U tie=count?model[d+draw()%count]:0;
            U xs[]={0,UINT32_MAX,tie,tie-1,tie+1,draw(),draw()%1024};
            for(U j=0;j<7;j++) {
                U len=j==6?draw()%(count+1):count;
                U answer=0;
                for(U p=0;p<len;p++) answer+=(model[d+p]<=xs[j]);
                check_hit(out+d,cap,len,xs[j],answer);
            }
            if ((k&7)==0) {
                U invalid=draw()%2?UINT32_MAX:cap+1;
                check_fit(in+s,n,out+d,cap,invalid,limit,UINT64_MAX);
                check_hit(out+d,cap,invalid,draw(),UINT32_MAX);
            }
            assert(memcmp(out,model,sizeof out)==0);
        }
    }
}
static U *pages(size_t page) {
    void *p=mmap(NULL,3*page,PROT_NONE,MAP_PRIVATE|MAP_ANON,-1,0);
    assert(p!=MAP_FAILED);
    U *middle=(U*)((unsigned char *)p+page);
    assert(!mprotect(middle,page,PROT_READ|PROT_WRITE));
    return middle;
}
static void guarded(void) {
    size_t page=getpagesize();
    U *a=pages(page), *b=pages(page);
    for (U n=0;n<96;n++) {
        for(U side=0;side<2;side++) {
            U *src=a+(side?page/4-n:0), *dst=b+(side?page/4-n:0);
            for(U i=0;i<n;i++) src[i]=1;
            for(U stop=0;stop<=n;stop++) {
                for(U i=0;i<n;i++) dst[i]=UINT32_MAX;
                check_fit(src,n,dst,n,0,stop,((W)stop<<32)|stop);
                check_hit(dst,n,stop,stop/2,stop/2);
                for(U i=0;i<n;i++) assert(dst[i]==(i<stop?i+1:UINT32_MAX));
            }
        }
    }
    assert(!munmap((unsigned char *)a-page,3*page));
    assert(!munmap((unsigned char *)b-page,3*page));
}
static void huge(void) {
    U *input=calloc(CAP+1,sizeof(U)), *output=calloc(CAP+1,sizeof(U));
    assert(input && output);
    input[0]=UINT32_MAX;
    check_fit(input,CAP+1,output,CAP+1,0,UINT32_MAX,UINT64_MAX);
    check_hit(output,CAP+1,0,UINT32_MAX,UINT32_MAX);
    for (U i=0;i<=CAP;i++) assert(output[i]==0);
    check_fit(input,CAP+1,output,CAP,0,UINT32_MAX,((W)CAP<<32)|UINT32_MAX);
    check_fit(input,1,output,CAP,CAP-1,UINT32_MAX,((W)(CAP-1)<<32)|UINT32_MAX);
    check_fit(NULL,0,output,CAP,CAP,0,((W)CAP<<32)|UINT32_MAX);
    check_hit(output,CAP,CAP,UINT32_MAX-1,0);
    check_hit(output,CAP,CAP,UINT32_MAX,CAP);
    for (U i=0;i<CAP;i++) assert(output[i]==UINT32_MAX);
    assert(output[CAP]==0);
    input[0]=0;
    check_fit(input,CAP,output,CAP,0,0,(W)CAP<<32);
    check_hit(output,CAP,CAP,0,CAP);
    free(input);
    free(output);
}
static void extended(void) {
    U a[4096], line[4096], ends[4096];
    for (U n=17;n<=4096;n=(n==17?257:n==257?4096:4097)) {
        U sum=0;
        for (U j=0;j<n;j++) {
            a[j]=(draw()%3==0)?0:draw()%65536;
            ends[j]=sum+=a[j];
            line[j]=0xabcdef01;
        }
        U cut=n/3;
        check_fit(a,cut,line,n,0,ends[cut-1],((W)cut<<32)|ends[cut-1]);
        check_fit(a+cut,n-cut,line,n,cut,sum,((W)n<<32)|sum);
        for(U j=0;j<n;j++) {
            U tie=j+1;
            while(tie<n && ends[tie]==ends[j]) tie++;
            check_hit(line,n,n,ends[j],tie);
        }
        assert(memcmp(line,ends,n*sizeof(U))==0);
    }
    for(U reject=0;reject<32;reject++) {
        for (U j=0;j<32;j++) {
            a[j]=j==reject?UINT32_MAX:1;
            line[j]=0x11223344;
        }
        U limit=UINT32_MAX-(reject==0);
        check_fit(a,32,line,32,0,limit,((W)reject<<32)|reject);
        for (U j=0;j<32;j++) assert(line[j]==(j<reject?j+1:0x11223344));
    }
}
int main(void) {
    check_fit(NULL,0,NULL,0,0,0,0);
    check_hit(NULL,0,0,0,0);
    check_fit(NULL,0,NULL,0,1,0,UINT64_MAX);
    check_hit(NULL,0,1,0,UINT32_MAX);
    U a[]={3,0,4,1}, b[]={2,0}, line[5]={123,567,999,999,999};
    check_fit(a,4,line,5,0,6,((W)2<<32)|3);
    check_hit(line,5,2,2,0);
    check_hit(line,5,2,3,2);
    check_fit(a+2,2,line,5,2,7,((W)3<<32)|7);
    check_fit(b,2,line,5,1,5,((W)3<<32)|5);
    random_walk();
    guarded();
    huge();
    extended();
    printf("PASS %u fit, %u hit\n",fits,hits);
}
