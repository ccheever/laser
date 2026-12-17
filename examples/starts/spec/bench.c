// Time identical meanings and inputs in one process. References are independent C.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <assert.h>
#include <string.h>
extern uint64_t unfold(uint64_t*,uint32_t);
extern uint64_t carry(const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
__attribute__((noinline)) uint64_t c_unfold(uint64_t *d,uint32_t n) {
    for(uint32_t i=1;i<n;i++){ if(!d[i]) return 0; d[i]^=d[i-1]; } return 1;
}
__attribute__((noinline)) uint64_t c_carry(const uint64_t*d,uint32_t n,const uint64_t*u,uint32_t un,uint64_t*in,uint32_t ni,uint64_t*a,uint32_t na){
    if(n!=un||n!=ni||n!=na||n%4) return 0;
    uint64_t c[4]={0}; for(uint32_t row=n;row;){ row-=4; for(unsigned j=0;j<4;j++){a[row+j]=c[j]&~d[row+j]; c[j]=a[row+j]|u[row+j]; in[row+j]=c[j];}} return 1;
}
#ifdef RUST_REFERENCE
extern uint64_t rust_unfold(uint64_t*,uint32_t);
extern uint64_t rust_carry(const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
#define BASE_UNFOLD rust_unfold
#define BASE_CARRY rust_carry
#else
#define BASE_UNFOLD c_unfold
#define BASE_CARRY c_carry
#endif
static double now(void){struct timespec t; clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+1e-9*t.tv_nsec;}
static volatile uint64_t sink;
int main(void){
    enum{N=4096,REPS=3000};
    uint64_t *d=malloc(N*8),*u=malloc(N*8),*a=malloc(N*8),*in=malloc(N*8);
    uint64_t *ra=malloc(N*8),*ri=malloc(N*8);
    for(int i=0;i<N;i++){d[i]=0x9e3779b97f4a7c15ULL*(i+1);u[i]=i+123;}
    assert(carry(d,N,u,N,in,N,a,N)==BASE_CARRY(d,N,u,N,ri,N,ra,N));
    assert(!memcmp(in,ri,N*8)&&!memcmp(a,ra,N*8));
    for(int i=0;i<N;i++)in[i]=ri[i]=i+1;
    assert(unfold(in,N)==BASE_UNFOLD(ri,N)&&!memcmp(in,ri,N*8));
    free(ra);free(ri);
    for(int trial=0;trial<7;trial++){
        for(int i=0;i<N;i++){d[i]=0x9e3779b97f4a7c15ULL*(i+1);u[i]=i+123;}
        double t=now();for(int r=0;r<REPS;r++)sink+=carry(d,N,u,N,in,N,a,N);double rc=now()-t;
        t=now();for(int r=0;r<REPS;r++)sink+=BASE_CARRY(d,N,u,N,in,N,a,N);double cc=now()-t;
        // Refresh outside each call; equal reset cost is included and disclosed.
        t=now();for(int r=0;r<REPS;r++){for(int i=0;i<N;i++)in[i]=i+1;sink+=unfold(in,N);}double ru=now()-t;
        t=now();for(int r=0;r<REPS;r++){for(int i=0;i<N;i++)in[i]=i+1;sink+=BASE_UNFOLD(in,N);}double cu=now()-t;
        printf("trial %d carry rill %.3f reference %.3f ns/word; unfold rill %.3f reference %.3f ns/word\n",trial,rc*1e9/N/REPS,cc*1e9/N/REPS,ru*1e9/N/REPS,cu*1e9/N/REPS);
    }
    free(d);free(u);free(a);free(in);
}
