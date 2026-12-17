#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>
#include <time.h>
#define U UINT64_MAX
#define X UINT32_MAX
extern uint64_t carry(const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
extern uint64_t unfold(uint64_t*,uint32_t);
extern uint64_t compose(const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
extern uint64_t solve(const uint32_t*,uint32_t,const uint32_t*,uint32_t,const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t);
extern uint64_t partition(uint64_t*,uint32_t,uint64_t);
extern uint64_t vector_or(uint64_t*,uint32_t,const uint64_t*,uint32_t,const uint64_t*,uint32_t);
extern uint64_t arithmetic(uint64_t,uint64_t);
#ifdef RUST_BASELINE
extern uint64_t rust_carry(const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
extern uint64_t rust_unfold(uint64_t*,uint32_t);
extern uint64_t rust_solve(const uint32_t*,uint32_t,const uint32_t*,uint32_t,const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t);
#endif
extern uint64_t step32(uint32_t*,uint32_t,uint64_t);
extern uint64_t order(uint64_t*,uint32_t);
extern uint64_t bounds(uint64_t*,uint32_t);
static uint64_t rng=0x51ea47c015;
static uint64_t random64(void) { rng^=rng<<13; rng^=rng>>7; rng^=rng<<17; return rng; }
uint64_t ref_carry(const uint64_t*d,uint32_t nd,const uint64_t*u,uint32_t nu,uint64_t*i,uint32_t ni,uint64_t*a,uint32_t na) {
 if(nd!=nu||nd!=ni||nd!=na||(nd&3)) return 0;
 uint64_t c[4]={0};
 for(uint32_t row=nd;row;){row-=4; for(int l=0;l<4;l++){uint64_t m=c[l]&~d[row+l];a[row+l]=m;c[l]=m|u[row+l];i[row+l]=c[l];}}
 return 1;
}
uint64_t ref_unfold(uint64_t*d,uint32_t n) { for(uint32_t i=1;i<n;i++){ if(!d[i])return 0;d[i]^=d[i-1];}return 1; }
static uint64_t ref_compose(const uint64_t*s,uint32_t n,uint64_t*i,uint32_t ni,uint64_t*a,uint32_t na){
 if(!n)return 2; if(!ref_carry(s,n-1,s+1,n-1,i,ni,a,na))return 2;return ref_unfold(i,ni);
}
uint64_t ref_solve(const uint32_t*g,uint32_t ng,const uint32_t*e,uint32_t ne,const uint64_t*d,uint32_t nd,const uint64_t*u,uint32_t nu,uint64_t*in,uint32_t ni,uint64_t*a,uint32_t na,uint64_t lim){
 if(lim==U||(ng&3)||ng!=nd||ng!=nu||ng!=ni||ng!=na)return U;
 uint32_t endpoint=0;
 for(uint32_t r=0;r<ng;r+=4){
  for(int l=0;l<4;l++)if(in[r+l]||a[r+l])return U;
  for(int k=0;k<2;k++)if(g[r+k]!=X&&((g[r+k]&3)||g[r+k]>=ng))return U;
  if(g[r+2]!=endpoint||g[r+3]<endpoint||g[r+3]>ne||(g[r+3]&1))return U;
  for(uint32_t k=endpoint;k<g[r+3];k+=2)if((e[k]&3)||e[k]>=ng)return U;
  endpoint=g[r+3];
 }
 if(endpoint!=ne)return U;
 for(uint64_t pass=1;pass<=lim;pass++){
  int changed=0;
  for(uint32_t r=ng;r;){r-=4; uint64_t row[4]={0};
   for(int k=0;k<2;k++)if(g[r+k]!=X)for(int l=0;l<4;l++)row[l]|=in[g[r+k]+l];
   for(int l=0;l<4;l++)row[l]&=~d[r+l];
   for(uint32_t k=g[r+2];k<g[r+3];k+=2){uint32_t reg=e[k+1];
    for(int l=0;l<4;l++){uint64_t v=in[e[k]+l];if(reg<256&&reg/64==(uint32_t)l)v&=~(1ull<<(reg%64));row[l]|=v;}}
   for(int l=0;l<4;l++){uint64_t v=row[l]|u[r+l];changed|=(a[r+l]!=row[l]||in[r+l]!=v);a[r+l]=row[l];in[r+l]=v;}
  }
  if(!changed)return pass;
 }
 return 0;
}
static void same(uint64_t*a,uint64_t*b,size_t n){assert(!memcmp(a,b,n*sizeof(*a)));}
static void tests(void){
 uint64_t d[300],u[300],i[300],a[300],ri[300],ra[300],src[301],ti[300],ta[300];
 uint32_t g[300],e[600];
 for(int trial=0;trial<3000;trial++){
  uint32_t n=random64()%257;
  for(int k=0;k<300;k++){d[k]=random64();u[k]=random64();i[k]=ri[k]=random64();a[k]=ra[k]=random64();}
  assert(carry(d,n,u,n,i,n,a,n)==ref_carry(d,n,u,n,ri,n,ra,n));same(i,ri,300);same(a,ra,300);
#ifdef RUST_BASELINE
  assert(rust_carry(d,n,u,n,ri,n,ra,n)==(n%4?0:1));same(i,ri,300);same(a,ra,300);
#endif
  for(int k=0;k<300;k++)i[k]=ri[k]=(random64()%11?random64():0);
  memcpy(ti,i,sizeof i);
  uint64_t us=unfold(i,n);assert(us==ref_unfold(ri,n));same(i,ri,300);
#ifdef RUST_BASELINE
  assert(us==rust_unfold(ti,n));same(i,ti,300);
#endif
  for(int k=0;k<301;k++)src[k]=random64();
  for(int k=0;k<300;k++){i[k]=ri[k]=random64();a[k]=ra[k]=random64();}
  uint32_t ni=(trial%7==0?n+1:n);
  assert(compose(src,n+1,i,ni,a,n)==ref_compose(src,n+1,ri,ni,ra,n));same(i,ri,300);same(a,ra,300);
  uint64_t x=random64(),y=random64(); assert(arithmetic(x,y)==(((x+7)*(y-3))^((x<<(y&63))>>4)));
 }
 for(int trial=0;trial<2500;trial++){
  uint32_t rows=random64()%65,n=rows*4,ne=0;
  for(uint32_t r=0;r<n;r+=4){
   for(int k=0;k<2;k++)g[r+k]=(random64()%3?((random64()%rows)*4):X);
   g[r+2]=ne;
   for(uint32_t k=0,end=random64()%4;k<end;k++){e[ne++]=(random64()%rows)*4;e[ne++]=random64()%350;}
   g[r+3]=ne;
  }
  memset(i,0,sizeof i);memset(ri,0,sizeof ri);memset(a,0,sizeof a);memset(ra,0,sizeof ra);
  for(uint32_t k=0;k<n;k++){d[k]=random64();u[k]=random64();}
  uint64_t lim=random64()%16;
  switch(trial%13){
   case 0: if(n)g[0]=n;break;
   case 1: if(n)g[2]=2;break;
   case 2: if(n)g[3]=ne+2;break;
   case 3: if(ne)e[0]=1;break;
   case 4: if(n)i[n-1]=ri[n-1]=1;break;
   case 5: if(n)a[0]=ra[0]=1;break;
   case 6:lim=U;break;
   case 7:if(ne)e[0]=X;break;
   default:break;
  }
  memcpy(ti,i,sizeof i);memcpy(ta,a,sizeof a);
  uint64_t got=solve(g,n,e,ne,d,n,u,n,i,n,a,n,lim),want=ref_solve(g,n,e,ne,d,n,u,n,ri,n,ra,n,lim);
  if(got!=want){fprintf(stderr,"solve trial %d got %llu want %llu\n",trial,(unsigned long long)got,(unsigned long long)want);abort();}
  same(i,ri,300);same(a,ra,300);
#ifdef RUST_BASELINE
  assert(got==rust_solve(g,n,e,ne,d,n,u,n,ti,n,ta,n,lim));same(i,ti,300);same(a,ta,300);
#endif
 }
 for(uint32_t n=0;n<100;n++){
  for(uint32_t mid=0;mid<=n;mid++){memset(i,0,sizeof i);assert(partition(i,n,mid)==n);for(uint32_t k=0;k<n;k++)assert(i[k]==(k==0?99:k<mid?11:22));}
  for(uint32_t k=0;k<300;k++){d[k]=random64();u[k]=random64();i[k]=123;}
  assert(vector_or(i,n,d,n,u,n)==1);for(uint32_t k=0;k<n;k++)assert(i[k]==(d[k]|u[k]));assert(i[n]==123);
 }
 uint32_t narrow[3]={0xffffffff,1,9};
 assert(step32(narrow,3,2)==1&&narrow[0]==1&&narrow[1]==3&&narrow[2]==11);
 uint64_t ordered[2]={5,9};assert(order(ordered,2)==0&&ordered[0]==6&&ordered[1]==9);
 assert(bounds(ordered,2)==U&&ordered[0]==7&&ordered[1]==9);
 uint64_t x[8]={1,2,3,4,5,6,7,8},copy[8];memcpy(copy,x,sizeof x);
 assert(carry(x,4,u,4,x,4,a,4)==U);same(x,copy,8);
 assert(partition(x,8,9)==U);same(x,copy,8);
 assert(compose(x,0,i,0,a,0)==2);
 memset(i,0,sizeof i);memset(a,0,sizeof a);assert(solve(g,0,e,0,d,0,u,0,i,0,a,0,0)==0);
 assert(solve(g,0,e,0,d,0,u,0,i,0,a,0,1)==1);
 puts("PASS: 3000 carry/unfold/compose/arithmetic; 2500 solve cases; 5050 partitions; 100 SIMD; alias and bounds failures");
}

static void large_test(void){
 const uint32_t n=262144; uint32_t*g=calloc(n,4),*e=calloc(n/2,4);
 uint64_t*d=calloc(n,8),*u=calloc(n,8),*i=calloc(n,8),*a=calloc(n,8),*ri=calloc(n,8),*ra=calloc(n,8);
 assert(g&&e&&d&&u&&i&&a&&ri&&ra);
 for(uint32_t r=0;r<n;r+=4){g[r]=r;g[r+1]=r+4<n?r+4:X;g[r+2]=r/2;g[r+3]=r/2+2;e[r/2]=(r+12)%n;e[r/2+1]=r%350;}
 for(uint32_t k=0;k<n;k++){d[k]=random64();u[k]=random64();}
 uint64_t got=solve(g,n,e,n/2,d,n,u,n,i,n,a,n,3);
 assert(got==ref_solve(g,n,e,n/2,d,n,u,n,ri,n,ra,n,3));same(i,ri,n);same(a,ra,n);
 free(g);free(e);free(d);free(u);free(i);free(a);free(ri);free(ra);
 puts("PASS: 65,536-row graph with self edges and 65,536 edge pairs; full outputs match");
}
static double now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+1e-9*t.tv_nsec;}
static volatile uint64_t sink;
static void bench(void){
 const uint32_t n=4096;uint64_t*d=calloc(n,8),*u=calloc(n,8),*i=calloc(n,8),*a=calloc(n,8),*seed=calloc(n,8);
 uint32_t*g=calloc(n,4),*e=calloc(n,4);
 for(uint32_t k=0;k<n;k++){d[k]=random64();u[k]=random64();seed[k]=random64()|1;}
 for(uint32_t r=0;r<n;r+=4){g[r]=r+4<n?r+4:X;g[r+1]=X;g[r+2]=g[r+3]=0;}
 const int reps=2000;
 for(int round=0;round<5;round++){
  double t=now();for(int k=0;k<reps;k++)sink+=carry(d,n,u,n,i,n,a,n);double tc=now()-t;
  t=now();for(int k=0;k<reps;k++)sink+=ref_carry(d,n,u,n,i,n,a,n);double cc=now()-t;
  t=now();for(int k=0;k<reps;k++){memcpy(i,seed,n*8);sink+=unfold(i,n);}double tu=now()-t;
  t=now();for(int k=0;k<reps;k++){memcpy(i,seed,n*8);sink+=ref_unfold(i,n);}double cu=now()-t;
  t=now();for(int k=0;k<100;k++){memset(i,0,n*8);memset(a,0,n*8);sink+=solve(g,n,e,0,d,n,u,n,i,n,a,n,100);}double ts=now()-t;
  t=now();for(int k=0;k<100;k++){memset(i,0,n*8);memset(a,0,n*8);sink+=ref_solve(g,n,e,0,d,n,u,n,i,n,a,n,100);}double cs=now()-t;
  printf("round %d ns/call carry tide=%.1f C=%.1f unfold tide=%.1f C=%.1f solve tide=%.1f C=%.1f\n",round,tc*1e9/reps,cc*1e9/reps,tu*1e9/reps,cu*1e9/reps,ts*1e7,cs*1e7);
#ifdef RUST_BASELINE
  t=now();for(int k=0;k<reps;k++)sink+=rust_carry(d,n,u,n,i,n,a,n);double rc=now()-t;
  t=now();for(int k=0;k<reps;k++){memcpy(i,seed,n*8);sink+=rust_unfold(i,n);}double ru=now()-t;
  t=now();for(int k=0;k<100;k++){memset(i,0,n*8);memset(a,0,n*8);sink+=rust_solve(g,n,e,0,d,n,u,n,i,n,a,n,100);}double rs=now()-t;
  printf("round %d ns/call Rust carry=%.1f unfold=%.1f solve=%.1f\n",round,rc*1e9/reps,ru*1e9/reps,rs*1e7);
#endif
 }
 free(d);free(u);free(i);free(a);free(seed);free(g);free(e);
}
int main(int argc,char**argv){tests();large_test();if(argc>1&&!strcmp(argv[1],"--bench"))bench();return 0;}
