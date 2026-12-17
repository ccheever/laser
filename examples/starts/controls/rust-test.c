// Standalone local differential test: compile rust.o with the requested command,
// then clang -O2 test.c rust.o -o test && ./test
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>
#define U UINT64_MAX
#define X UINT32_MAX
extern uint64_t rust_carry(const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
extern uint64_t rust_unfold(uint64_t*,uint32_t);
extern uint64_t rust_compose(const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
extern uint64_t rust_solve(const uint32_t*,uint32_t,const uint32_t*,uint32_t,const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t);
extern uint64_t rust_accumulate(const uint32_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t);
static uint64_t state=0xd9e7156791345aefULL;
static uint64_t rnd(void) {state^=state<<13; state^=state>>7; state^=state<<17;return state;}
static uint64_t carry(const uint64_t*d,uint32_t nd,const uint64_t*u,uint32_t nu,uint64_t*in,uint32_t ni,uint64_t*a,uint32_t na){
 if(nd!=nu||nd!=ni||nd!=na||nd%4)return 0;
 uint64_t c[4]={0};
 for(uint32_t i=nd;i;){i-=4;for(int k=0;k<4;k++){a[i+k]=c[k]&~d[i+k];in[i+k]=c[k]=a[i+k]|u[i+k];}}
 return 1;
}
static uint64_t unfold(uint64_t*d,uint32_t n){
 for(uint32_t i=1;i<n;i++){if(!d[i])return 0;d[i]^=d[i-1];}return 1;
}
static uint64_t compose(const uint64_t*s,uint32_t ns,uint64_t*i,uint32_t ni,uint64_t*a,uint32_t na){
 if(!ns||!carry(s,ns-1,s+1,ns-1,i,ni,a,na))return 2;
 return unfold(i,ni);
}
static int target(uint32_t t,uint32_t n){return t<n&&t%4==0;}
static uint64_t solve(const uint32_t*g,uint32_t ng,const uint32_t*e,uint32_t ne,
 const uint64_t*d,uint32_t nd,const uint64_t*u,uint32_t nu,uint64_t*in,uint32_t ni,uint64_t*a,uint32_t na,uint64_t limit){
 if(ng%4||ne%2||nd!=ng||nu!=ng||ni!=ng||na!=ng||limit==U)return U;
 uint32_t end=0;
 for(uint32_t i=0;i<ng;i+=4){
  if((g[i]!=X&&!target(g[i],ng))||(g[i+1]!=X&&!target(g[i+1],ng)))return U;
  if(g[i+2]!=end||g[i+3]<end||g[i+3]>ne||g[i+3]%2)return U;
  end=g[i+3];
 }
 if(end!=ne)return U;
 for(uint32_t j=0;j<ne;j+=2)if(!target(e[j],ng))return U;
 for(uint32_t i=0;i<ng;i++)if(in[i]||a[i])return U;
 for(uint64_t pass=1;pass<=limit;pass++){
  int change=0;
  for(uint32_t i=ng;i;){i-=4;uint64_t row[4]={0};
   for(int k=0;k<4;k++){
    if(g[i]!=X)row[k]|=in[g[i]+k];
    if(g[i+1]!=X)row[k]|=in[g[i+1]+k];
    row[k]&=~d[i+k];
   }
   for(uint32_t j=g[i+2];j<g[i+3];j+=2){
    uint32_t r=e[j+1];
    for(uint32_t k=0;k<4;k++){
     uint64_t v=in[e[j]+k];
     if(r<256&&r/64==k)v&=~(UINT64_C(1)<<(r%64));
     row[k]|=v;
    }
   }
   for(int k=0;k<4;k++){
    uint64_t v=row[k]|u[i+k];
    change|=a[i+k]!=row[k]||in[i+k]!=v;
    a[i+k]=row[k];in[i+k]=v;
   }
  }
  if(!change)return pass;
 }
 return 0;
}
static uint64_t accumulate(const uint32_t*ix,uint32_t n,const uint64_t*v,uint32_t nv,uint64_t*b,uint32_t nb){
 if(n!=nv)return U;
 for(uint32_t i=0;i<n;i++){if(ix[i]>=nb)return i;b[ix[i]]+=v[i];}return n;
}
static void equal(const void*a,const void*b,size_t n){assert(memcmp(a,b,n)==0);}
static void basic_tests(void){
 uint64_t d[260],u[260],i[260],a[260],ri[260],ra[260];
 for(int t=0;t<30000;t++){
  for(int k=0;k<260;k++){d[k]=rnd();u[k]=rnd();i[k]=ri[k]=rnd();a[k]=ra[k]=rnd();}
  uint32_t n=rnd()%257,nu=n,ni=n,na=n;
  switch(t%10){case 0:nu=rnd()%257;break;case 1:ni=rnd()%257;break;case 2:na=rnd()%257;break;}
  uint64_t x=rust_carry(d,n,u,nu,i,ni,a,na),y=carry(d,n,u,nu,ri,ni,ra,na);
  assert(x==y);equal(i,ri,sizeof i);equal(a,ra,sizeof a);
  for(int k=0;k<260;k++)i[k]=ri[k]=(rnd()%9?rnd():0);
  x=rust_unfold(i,n);y=unfold(ri,n);assert(x==y);equal(i,ri,sizeof i);
  // Includes decoded zero followed by a nonzero encoded input.
  for(int k=0;k<260;k++)i[k]=ri[k]=7;
  assert(rust_unfold(i,n)==unfold(ri,n));equal(i,ri,sizeof i);
  n=rnd()%258;ni=n?n-1:0;na=ni;
  if(t%9==0)ni=rnd()%257;
  if(t%11==0)na=rnd()%257;
  x=rust_compose(d,n,i,ni,a,na);y=compose(d,n,ri,ni,ra,na);
  assert(x==y);equal(i,ri,sizeof i);equal(a,ra,sizeof a);
 }
 for(uint32_t n=0;n<=256;n++)for(uint32_t z=0;z<=n;z++){
  for(uint32_t k=0;k<260;k++)i[k]=ri[k]=k==z?0:1;
  assert(rust_unfold(i,n)==unfold(ri,n));equal(i,ri,sizeof i);
 }
}
static void solve_tests(void){
 uint32_t g[128],e[1024];uint64_t d[128],u[128],in[128],a[128],ri[128],ra[128];
 const uint32_t regs[]={0,1,63,64,65,127,128,191,192,255,256,257,1024,X};
 for(int t=0;t<40000;t++){
  uint32_t rows=rnd()%33,n=rows*4,ne=0;
  for(uint32_t k=0;k<128;k++){
   d[k]=rnd();u[k]=rnd();in[k]=a[k]=ri[k]=ra[k]=0;
   if(t%5==0)d[k]=0;
   if(t%11==0)d[k]=U;
   if(t%7==0)u[k]=1ULL<<(rnd()%64);
   if(t%13==0)u[k]=0;
  }
  for(uint32_t i=0;i<n;i+=4){
   g[i]=rnd()%3==0?X:4*(rnd()%rows);
   g[i+1]=rnd()%3==0?X:4*(rnd()%rows);
   g[i+2]=ne;
   uint32_t count=rnd()%9;
   for(uint32_t j=0;j<count;j++){
    e[ne++]=4*(rnd()%rows);e[ne++]=regs[rnd()%(sizeof regs/sizeof *regs)];
   }
   g[i+3]=ne;
  }
  uint64_t limit=t%3==0?40:rnd()%12;
  uint32_t nd=n,nu=n,ni=n,na=n;
  // Invalid geometry and dirty starts must leave every output unchanged.
  switch(t%29){
   case 0:limit=U;break;
   case 1:nd++;break;
   case 2:nu++;break;
   case 3:ni++;break;
   case 4:na++;break;
   case 5:if(n)g[0]=n;break;
   case 6:if(n)g[1]=1;break;
   case 7:if(n)g[2]=2;break;
   case 8:if(n)g[3]=1;break;
   case 9:if(n)g[n-1]=ne+2;break;
   case 10:if(ne)e[0]=X;break;
   case 11:if(ne)e[0]=1;break;
   case 12:if(n)in[rnd()%n]=1;break;
   case 13:if(n)a[rnd()%n]=1;break;
   case 14:ne++;break;
   case 15:if(n)n--;break;
   case 16:if(n>=8)g[6]=0;break;
   case 17:if(n)g[n-1]=0;break;
   case 18:if(!n)ne=2;break;
  }
  memcpy(ri,in,sizeof in);memcpy(ra,a,sizeof a);
  uint64_t x=rust_solve(g,n,e,ne,d,nd,u,nu,in,ni,a,na,limit);
  uint64_t y=solve(g,n,e,ne,d,nd,u,nu,ri,ni,ra,na,limit);
  if(x!=y){fprintf(stderr,"solve trial %d: %llu != %llu\n",t,(unsigned long long)x,(unsigned long long)y);abort();}
  equal(in,ri,sizeof in);equal(a,ra,sizeof a);
 }
}
static void accumulate_tests(void){
 uint32_t ix[256];uint64_t v[256],b[256],r[256];
 for(int t=0;t<40000;t++){
  uint32_t n=rnd()%257,nb=rnd()%257,nv=n;
  for(uint32_t i=0;i<256;i++){
   ix[i]=(t%3&&nb)?rnd()%nb:rnd()%258;
   v[i]=rnd();b[i]=r[i]=rnd();
  }
  if(t%5==0)nv=rnd()%257;
  if(t%7==0)for(uint32_t i=0;i<n;i++)ix[i]=0;
  uint64_t x=rust_accumulate(ix,n,v,nv,b,nb),y=accumulate(ix,n,v,nv,r,nb);
  assert(x==y);equal(b,r,sizeof b);
 }
}
int main(void){basic_tests();solve_tests();accumulate_tests();puts("All differential tests passed.");return 0;}
