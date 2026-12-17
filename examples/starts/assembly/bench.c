#include <stdint.h>
#include <stdio.h>
#include <time.h>
#include <string.h>
#include <assert.h>
#define DECL(n) uint64_t n(const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t)
DECL(carry);DECL(rust_carry);DECL(rust_lanes);
uint64_t unfold(uint64_t*,uint32_t);uint64_t rust_unfold(uint64_t*,uint32_t);
static volatile uint64_t sink;
static double now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+t.tv_nsec*1e-9;}
int main(void){
 enum {N=4096,R=2000};static uint64_t d[N],u[N],inc[N],out[N],ri[N],ra[N],seed[N];
 for(int i=0;i<N;i++){d[i]=0x4a893cd23ae90ULL*(i+1);u[i]=0x98b34c7301ULL*(i+7);seed[i]=i+1;}
 assert(carry(d,N,u,N,inc,N,out,N)==rust_carry(d,N,u,N,ri,N,ra,N));assert(!memcmp(inc,ri,sizeof inc)&&!memcmp(out,ra,sizeof out));
 assert(rust_lanes(d,N,u,N,ri,N,ra,N)==1);assert(!memcmp(inc,ri,sizeof inc)&&!memcmp(out,ra,sizeof out));
 memcpy(inc,seed,sizeof seed);memcpy(ri,seed,sizeof seed);assert(unfold(inc,N)==rust_unfold(ri,N));assert(!memcmp(inc,ri,sizeof inc));
 puts("Paired native ms, 4096 words x2000; order alternates; unfold includes identical memcpy reset");
 puts("carry Loom / Rust rows / Rust lanes; unfold Loom / Rust");
 for(int p=0;p<7;p++){
   double tm[5]={0};
   for(int j=0;j<5;j++){
     int k=p&1?4-j:j;double t=now();
     for(int r=0;r<R;r++){
       if(k==0)sink+=carry(d,N,u,N,inc,N,out,N);
       if(k==1)sink+=rust_carry(d,N,u,N,inc,N,out,N);
       if(k==2)sink+=rust_lanes(d,N,u,N,inc,N,out,N);
       if(k==3){memcpy(inc,seed,sizeof seed);sink+=unfold(inc,N);}
       if(k==4){memcpy(inc,seed,sizeof seed);sink+=rust_unfold(inc,N);}
       sink+=inc[r%N];
     }
     tm[k]=(now()-t)*1000;
   }
   printf("%.3f / %.3f / %.3f; %.3f / %.3f\n",tm[0],tm[1],tm[2],tm[3],tm[4]);
 }
 printf("checksum %llu\n",(unsigned long long)sink);
}
