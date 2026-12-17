#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
typedef uint64_t U;typedef uint32_t W;
extern U carry(const U*,W,const U*,W,U*,W,U*,W),rust_carry(const U*,W,const U*,W,U*,W,U*,W);
extern U unfold(U*,W),rust_unfold(U*,W);
extern U rust_simd_carry(const U*,W,const U*,W,U*,W,U*,W);
static double now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+t.tv_nsec*1e-9;}
int main(void){U d[4096],u[4096],a[4096],b[4096],x[4096],y[4096];volatile U sink=0;
for(W i=0;i<4096;i++){d[i]=(U)i*1234567819+17;u[i]=~d[i];}
for(W n=64;n<=4096;n*=8){
if(carry(d,n,u,n,x,n,a,n)!=rust_carry(d,n,u,n,y,n,b,n)||memcmp(x,y,n*8)||memcmp(a,b,n*8)){puts("baseline carry mismatch");return 1;}
if(rust_simd_carry(d,n,u,n,y,n,b,n)!=1||memcmp(x,y,n*8)||memcmp(a,b,n*8)){puts("SIMD baseline mismatch");return 1;}
for(W sample=0;sample<9;sample++){
 double t=now();for(W j=0;j<50000;j++)sink+=carry(d,n,u,n,x,n,a,n);double relation=(now()-t)*1e9/50000;
 t=now();for(W j=0;j<50000;j++)sink+=rust_carry(d,n,u,n,y,n,b,n);double rust=(now()-t)*1e9/50000;
 t=now();for(W j=0;j<50000;j++)sink+=rust_simd_carry(d,n,u,n,y,n,b,n);double simd=(now()-t)*1e9/50000;
 printf("carry n=%u pair=%u relation=%.2f rust=%.2f rustSIMD=%.2f ns\n",n,sample,relation,rust,simd);}
}
for(W sample=0;sample<9;sample++){
 // Restore source each call so repeated decoding never changes the workload.
 double t=now();for(W j=0;j<20000;j++){memcpy(x,d,sizeof d);sink+=unfold(x,4096);}double relation=(now()-t)*1e9/20000;
 t=now();for(W j=0;j<20000;j++){memcpy(y,d,sizeof d);sink+=rust_unfold(y,4096);}double rust=(now()-t)*1e9/20000;
 if(memcmp(x,y,sizeof x)){puts("baseline unfold mismatch");return 1;}
 printf("unfold n=4096 pair=%u relation=%.2f rust=%.2f ns (includes copy)\n",sample,relation,rust);
}return sink==1234567;
}
