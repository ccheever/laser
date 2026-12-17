#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <assert.h>
#define M UINT64_MAX
#define A UINT32_MAX
uint64_t carry(const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
uint64_t unfold(uint64_t*,uint32_t);
uint64_t compose(const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
uint64_t solve(const uint32_t*,uint32_t,const uint32_t*,uint32_t,const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t);
uint64_t split(uint64_t*,uint32_t,uint64_t);
uint64_t bounded(const uint64_t*,uint32_t,uint64_t);
uint64_t wrap(uint64_t);
uint64_t scalar(uint64_t*,uint32_t,const uint64_t*,uint32_t,const uint64_t*,uint32_t);
uint64_t vector(uint64_t*,uint32_t,const uint64_t*,uint32_t,const uint64_t*,uint32_t);
uint64_t flagtest(uint64_t,uint64_t);
uint64_t pinned_call(uint64_t);
uint64_t recover(uint64_t*,uint32_t,uint64_t);
uint64_t dynamic_overlap(uint64_t*,uint32_t,uint64_t);
static uint64_t rng=0x5b9387ae5291ULL;
static uint64_t rand64(void){rng^=rng<<13;rng^=rng>>7;rng^=rng<<17;return rng;}
static uint64_t refcarry(const uint64_t*d,uint32_t nd,const uint64_t*u,uint32_t nu,uint64_t*i,uint32_t ni,uint64_t*a,uint32_t na){
    if(nd!=nu||nd!=ni||nd!=na||(nd&3))return 0;
    uint64_t c[4]={0};
    for(uint32_t r=nd;r;){r-=4;for(int k=0;k<4;k++){uint64_t m=c[k]&~d[r+k];a[r+k]=m;i[r+k]=c[k]=m|u[r+k];}}
    return 1;
}
static uint64_t refunfold(uint64_t*d,uint32_t n){
    for(uint32_t i=1;i<n;i++){if(!d[i])return 0;d[i]^=d[i-1];}return 1;
}
static uint64_t refcompose(const uint64_t*s,uint32_t n,uint64_t*i,uint32_t ni,uint64_t*a,uint32_t na){
    if(!n||!refcarry(s,n-1,s+1,n-1,i,ni,a,na))return 2;return refunfold(i,ni);
}
static int target(uint32_t v,uint32_t n){return !(v&3)&&v<n;}
static uint64_t refsolve(const uint32_t*g,uint32_t ng,const uint32_t*e,uint32_t ne,const uint64_t*d,uint32_t nd,const uint64_t*u,uint32_t nu,uint64_t*in,uint32_t ni,uint64_t*out,uint32_t no,uint64_t limit){
    if((ng&3)||(ne&1)||nd!=ng||nu!=ng||ni!=ng||no!=ng||limit==M)return M;
    for(uint32_t j=0;j<ng;j++)if(in[j]||out[j])return M;
    uint32_t end=0;
    for(uint32_t r=0;r<ng;r+=4){
        if((g[r]!=A&&!target(g[r],ng))||(g[r+1]!=A&&!target(g[r+1],ng)))return M;
        if(g[r+2]!=end||g[r+3]<end||g[r+3]>ne||(g[r+3]&1))return M;
        end=g[r+3];
    }
    if(end!=ne)return M;
    for(uint32_t j=0;j<ne;j+=2)if(!target(e[j],ng))return M;
    for(uint64_t p=1;p<=limit;p++){
        int change=0;
        for(uint32_t r=ng;r;){
            r-=4;uint64_t v[4]={0};
            for(int s=0;s<2;s++)if(g[r+s]!=A)for(int k=0;k<4;k++)v[k]|=in[g[r+s]+k];
            for(int k=0;k<4;k++)v[k]&=~d[r+k];
            for(uint32_t j=g[r+2];j<g[r+3];j+=2){
                uint64_t w[4];memcpy(w,in+e[j],sizeof w);
                if(e[j+1]<256)w[e[j+1]/64]&=~(1ULL<<(e[j+1]%64));
                for(int k=0;k<4;k++)v[k]|=w[k];
            }
            for(int k=0;k<4;k++){uint64_t x=v[k]|u[r+k];if(out[r+k]!=v[k]||in[r+k]!=x)change=1;out[r+k]=v[k];in[r+k]=x;}
        }
        if(!change)return p;
    }return 0;
}
static void same(const uint64_t*a,const uint64_t*b,size_t n){assert(!memcmp(a,b,n*8));}
static void simple(void){
    assert(flagtest(1,2)==11);assert(flagtest(7,7)==22);assert(flagtest(M,0)==33);
    uint64_t d[128],u[128],i[128],a[128],ri[128],ra[128];
    for(int test=0;test<1500;test++){
        uint32_t n=rand64()%100,nu=n,ni=n,na=n;
        if(test%7==0)nu=rand64()%100;
        for(int k=0;k<128;k++){d[k]=rand64();u[k]=rand64();i[k]=ri[k]=rand64();a[k]=ra[k]=rand64();}
        assert(carry(d,n,u,nu,i,ni,a,na)==refcarry(d,n,u,nu,ri,ni,ra,na));same(i,ri,128);same(a,ra,128);
        for(int k=0;k<128;k++)i[k]=ri[k]=rand64()%6;
        assert(unfold(i,n)==refunfold(ri,n));same(i,ri,128);
        n=rand64()%100;ni=na=n?n-1:0;
        for(int k=0;k<128;k++){d[k]=rand64()%8;i[k]=ri[k]=rand64();a[k]=ra[k]=rand64();}
        assert(compose(d,n,i,ni,a,na)==refcompose(d,n,ri,ni,ra,na));same(i,ri,128);same(a,ra,128);
    }
    uint64_t x[20]={0};
    assert(pinned_call(0x123456789abcdefULL)==(0x123456789abcdefULL^6));
    assert(recover(x,20,7)==0);assert(x[0]==9&&x[19]==77);
    memset(x,0,sizeof x);assert(dynamic_overlap(x,20,1)==M);
    for(int k=0;k<20;k++)assert(x[k]==0);
    assert(dynamic_overlap(x,20,3)==1);memset(x,0,sizeof x);
    assert(split(x,20,7)==1);
    for(int k=0;k<20;k++){uint64_t j=k<7?k:k-7;assert(x[k]==j*(j+1)/2+(k<7?10:20));}
    assert(split(x,20,21)==M);assert(bounded(x,20,20)==M);assert(bounded(x,20,3)==16);
    assert(wrap(M)==M);assert(wrap(123)==(124^123));
    for(int k=0;k<128;k++){d[k]=rand64();u[k]=rand64();}
    assert(scalar(i,128,d,128,u,128)==1);assert(vector(a,128,d,128,u,128)==1);same(i,a,4);
    assert(vector(a,3,d,128,u,128)==0);
}
static void graphs(void){
    uint32_t g[64],e[256];uint64_t d[64],u[64],i[64],a[64],ri[64],ra[64];
    for(int test=0;test<2500;test++){
        uint32_t rows=rand64()%16,n=rows*4,ne=0;
        for(uint32_t r=0;r<n;r+=4){
            g[r]=rand64()%3==0?A:(uint32_t)(rand64()%rows)*4;
            g[r+1]=rand64()%3==0?A:(uint32_t)(rand64()%rows)*4;
            g[r+2]=ne;int count=rand64()%5;
            while(count--){e[ne++]=(uint32_t)(rand64()%rows)*4;e[ne++]=rand64()%320;}
            g[r+3]=ne;
        }
        for(int k=0;k<64;k++){d[k]=rand64();u[k]=rand64();i[k]=a[k]=ri[k]=ra[k]=0;}
        uint64_t limit=rand64()%12;
        // Malformed geometry, starting edits, count mismatches, forbidden limit.
        uint32_t nd=n,ng=n;
        switch(test%13){
            case 0:if(n)g[0]=3;break;
            case 1:if(n)g[2]=2;break;
            case 2:if(n)g[3]=ne+2;break;
            case 3:if(ne)e[0]=A;break;
            case 4:if(n)i[n-1]=ri[n-1]=1;break;
            case 5:if(n)a[0]=ra[0]=1;break;
            case 6:limit=M;break;
            case 7:nd=n+1;break;
            case 8:ng=n+1;break;
            default:break;
        }
        uint64_t got=solve(g,ng,e,ne,d,nd,u,n,i,n,a,n,limit);
        uint64_t want=refsolve(g,ng,e,ne,d,nd,u,n,ri,n,ra,n,limit);
        if(got!=want){fprintf(stderr,"solve case %d got %llu expected %llu\n",test,(unsigned long long)got,(unsigned long long)want);abort();}
        same(i,ri,64);same(a,ra,64);
    }
}
static double now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+t.tv_nsec*1e-9;}
static volatile uint64_t sink;
static void bench(void){
    enum {N=4096,R=500};static uint64_t d[N],u[N],i[N],a[N];
    for(int j=0;j<N;j++){d[j]=rand64();u[j]=rand64()|1;}
    double native[5],base[5];
    for(int k=0;k<5;k++){
        double t=now();for(int r=0;r<R;r++){sink+=carry(d,N,u,N,i,N,a,N);sink+=i[r%N];}native[k]=now()-t;
        t=now();for(int r=0;r<R;r++){sink+=refcarry(d,N,u,N,i,N,a,N);sink+=i[r%N];}base[k]=now()-t;
    }
    printf("carry 4096 words x500; Loom ms / clang -O3 C reference ms (paired):\n");
    for(int k=0;k<5;k++)printf("  %.3f / %.3f\n",native[k]*1000,base[k]*1000);
    printf("checksum %llu\n",(unsigned long long)sink);
}
int main(void){simple();graphs();puts("native: 1500 carry/unfold/compose cases, 2500 solve cases, reuse and SIMD passed");bench();return 0;}
