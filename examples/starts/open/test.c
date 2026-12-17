#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <time.h>
#include <assert.h>
#include <inttypes.h>
#define U UINT64_MAX
extern uint64_t carry(const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
extern uint64_t unfold(uint64_t*,uint32_t);
extern uint64_t compose(const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
extern uint64_t solve(const uint32_t*,uint32_t,const uint32_t*,uint32_t,const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t);
extern uint64_t sum(const uint64_t*,uint32_t), order(uint64_t*,uint32_t), short_fn(uint64_t*,uint32_t) __asm__("_short");
extern uint64_t split(uint64_t*,uint32_t), partial(uint64_t*,uint32_t), shift(uint64_t,uint64_t),flags(uint64_t,uint64_t),exact(uint64_t),quotient(uint64_t,uint64_t);
extern uint64_t unfold_plain(uint64_t*,uint32_t),rust_unfold(uint64_t*,uint32_t);
static uint64_t rng=0x123456789abcdefULL;
static uint64_t rand64(void){ rng^=rng<<13; rng^=rng>>7; rng^=rng<<17; return rng; }
static uint64_t refcarry(const uint64_t*d,uint32_t dn,const uint64_t*u,uint32_t un,uint64_t*in,uint32_t ni,uint64_t*a,uint32_t na){
 if(dn!=un||dn!=ni||dn!=na||dn%4) return 0;
 uint64_t c[4]={0};
 for(uint32_t i=dn;i;i-=4) for(int j=0;j<4;j++){uint32_t k=i-4+j; a[k]=c[j]&~d[k]; in[k]=c[j]=a[k]|u[k];}
 return 1;
}
static uint64_t refunfold(uint64_t*d,uint32_t n){for(uint32_t i=1;i<n;i++){if(!d[i])return 0; d[i]^=d[i-1];}return 1;}
static uint64_t refsolve(const uint32_t*g,uint32_t n,const uint32_t*e,uint32_t ne,const uint64_t*d,uint32_t nd,const uint64_t*u,uint32_t nu,uint64_t*in,uint32_t ni,uint64_t*a,uint32_t na,uint64_t limit){
 if(n%4||ne%2||limit==U||nd!=n||nu!=n||ni!=n||na!=n)return U;
 uint32_t end=0;
 for(uint32_t i=0;i<n;i+=4){
  for(int j=0;j<2;j++)if(g[i+j]!=UINT32_MAX&&(g[i+j]%4||g[i+j]>=n))return U;
  if(g[i+2]!=end||g[i+2]%2||g[i+3]%2||g[i+3]<g[i+2]||g[i+3]>ne)return U;
  end=g[i+3];
 }
 if(end!=ne)return U;
 for(uint32_t i=0;i<ne;i+=2)if(e[i]%4||e[i]>=n)return U;
 for(uint32_t i=0;i<n;i++)if(in[i]||a[i])return U;
 for(uint64_t pass=1;pass<=limit;pass++){
  int changed=0;
  for(uint32_t r=n;r;r-=4){
   uint32_t i=r-4; uint64_t tmp[4]={0};
   for(int j=0;j<2;j++)if(g[i+j]!=UINT32_MAX)for(int k=0;k<4;k++)tmp[k]|=in[g[i+j]+k];
   for(int k=0;k<4;k++)tmp[k]&=~d[i+k];
   for(uint32_t z=g[i+2];z<g[i+3];z+=2)for(int k=0;k<4;k++){
    uint64_t x=in[e[z]+k]; if(e[z+1]<256&&e[z+1]/64==(uint32_t)k)x&=~(UINT64_C(1)<<(e[z+1]%64)); tmp[k]|=x;
   }
   for(int k=0;k<4;k++){uint64_t x=tmp[k]|u[i+k]; if(a[i+k]!=tmp[k]||in[i+k]!=x)changed=1; a[i+k]=tmp[k];in[i+k]=x;}
  }
  if(!changed)return pass;
 }
 return 0;
}
static void tests(void){
 uint64_t d[132],u[132],a[132],b[132],in[132],ri[132],rd[132];
 for(int z=0;z<3000;z++){
  unsigned n=rand64()%129;
  for(int i=0;i<132;i++){d[i]=rand64();u[i]=rand64();a[i]=b[i]=rand64();in[i]=ri[i]=rand64();}
  unsigned un=n,ni=n,na=n; if(z%5==0)un=rand64()%129;if(z%7==0)ni=rand64()%129;if(z%11==0)na=rand64()%129;
  assert(carry(d,n,u,un,in,ni,a,na)==refcarry(d,n,u,un,ri,ni,b,na));
  assert(!memcmp(in,ri,sizeof in)&&!memcmp(a,b,sizeof a));
  for(unsigned i=0;i<132;i++)in[i]=ri[i]=rd[i]=rand64();
  if(z%2&&n)in[rand64()%n]=0;
  memcpy(ri,in,sizeof in);memcpy(rd,in,sizeof in);
  uint64_t rustdata[132];memcpy(rustdata,in,sizeof in);
  uint64_t status=refunfold(ri,n);assert(unfold(in,n)==status);assert(unfold_plain(rd,n)==status);assert(rust_unfold(rustdata,n)==status);assert(!memcmp(rustdata,ri,sizeof ri));
  assert(!memcmp(in,ri,sizeof in)&&!memcmp(rd,ri,sizeof in));
  for(unsigned i=0;i<132;i++){d[i]=rand64();a[i]=b[i]=rand64();in[i]=ri[i]=rand64();}
  unsigned sn=n? n+1:0; uint64_t expected=2;
  if(sn&&refcarry(d,sn-1,d+1,sn-1,ri,n,b,n))expected=refunfold(ri,n);
  assert(compose(d,sn,in,n,a,n)==expected);assert(!memcmp(in,ri,sizeof in)&&!memcmp(a,b,sizeof a));
 }
 for(int z=0;z<4000;z++){
  uint32_t g[128],e[512];unsigned rows=rand64()%33,n=rows*4,ne=0;
  for(unsigned r=0;r<rows;r++){
   unsigned i=r*4;g[i]=rand64()%4? (rand64()%rows)*4:UINT32_MAX;g[i+1]=rand64()%3? (rand64()%rows)*4:UINT32_MAX;
   g[i+2]=ne; unsigned ec=rand64()%5;
   for(unsigned j=0;j<ec;j++){e[ne++]=(rand64()%rows)*4; const uint32_t regs[]={0,63,64,127,128,191,192,255,256,UINT32_MAX};e[ne++]=regs[rand64()%10];}
   g[i+3]=ne;
  }
  for(int i=0;i<132;i++){d[i]=rand64();u[i]=rand64();a[i]=b[i]=0;in[i]=ri[i]=0;}
  unsigned nd=n,nu=n,ni=n,na=n,gn=n,en=ne;uint64_t limit=rand64()%12;
  switch(z%17){
   case 0: limit=U;break;case 1: nd=n+1;break;case 2:nu=n+1;break;case 3:ni=n+1;break;case 4:na=n+1;break;
   case 5:if(rows)g[0]=n;break;case 6:if(rows)g[1]=1;break;case 7:if(rows)g[2]=2;break;
   case 8:if(rows)g[3]=1;break;case 9:if(ne)e[0]=UINT32_MAX;break;case 10:if(n)in[n/2]=ri[n/2]=1;break;
   case 11:if(n)a[n/2]=b[n/2]=1;break;case 12:if(n)gn=n-1;break;case 13:en=ne+1;break;
  }
  uint64_t r=refsolve(g,gn,e,en,d,nd,u,nu,ri,ni,b,na,limit);
  uint64_t s=solve(g,gn,e,en,d,nd,u,nu,in,ni,a,na,limit);
  if(r!=s||memcmp(in,ri,sizeof in)||memcmp(a,b,sizeof a)){fprintf(stderr,"solve mismatch case %d result %llu expected %llu\n",z,(unsigned long long)s,(unsigned long long)r);abort();}
 }
 uint64_t data[4]={10,20,30,40};assert(sum(data,4)==100);assert(order(data,4)==15&&data[0]==7);
 assert(short_fn(data,4)==13&&data[0]==7);assert(short_fn(data,0)==13&&data[0]==7);assert(order(data,0)==U&&data[0]==7);assert(split(data,4)==1&&data[0]==3&&data[2]==9);
 assert(partial(data,4)==U&&data[0]==31);assert(shift(1,1)==(UINT64_C(1)<<63));assert(shift(1,2)==0);
 assert(flags(U,1)==1&&flags(3,4)==0);assert(exact(19)==19);assert(quotient(19,0)==U&&quotient(19,3)==6);
 puts("PASS: 3,000 carry/unfold/compose cases; 4,000 solve cases; generality, ordering, short-circuit, split loans, partial failure, flags, exact instruction");
}
static uint64_t ticks(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC_RAW,&t);return (uint64_t)t.tv_sec*1000000000+t.tv_nsec;}
static volatile uint64_t sink;
static void bench(void){
 enum{N=16384,R=1000};static uint64_t d[N],base[N];
 for(unsigned i=0;i<N;i++)base[i]=rand64()|1;
 for(int trial=0;trial<7;trial++){
  uint64_t results[4];
  for(int j=0;j<4;j++){
   int strategy=(j+trial)%4;uint64_t start=ticks();
   for(int r=0;r<R;r++){memcpy(d,base,sizeof d);if(strategy==0)sink=unfold(d,N);else if(strategy==1)sink=unfold_plain(d,N);else if(strategy==2)sink=refunfold(d,N);else sink=rust_unfold(d,N);sink^=d[N-1];}
   results[strategy]=ticks()-start;
  }
  printf("bench paired %d pinned=%"PRIu64"ns plain=%"PRIu64"ns clang-reference=%"PRIu64"ns rust=%"PRIu64"ns (includes identical memcpy)\n",trial,results[0],results[1],results[2],results[3]);
 }
}
int main(int argc,char**argv){tests();if(argc>1)bench();return 0;}
