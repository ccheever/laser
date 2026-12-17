// Standalone differential tests; C routines are test oracles only.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>
#include <sys/mman.h>
#include <unistd.h>
#define U UINT64_MAX
#define N 256
#define DECL(name) uint64_t name(const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t)
DECL(expert_carry);
uint64_t expert_unfold(uint64_t*,uint32_t);
uint64_t expert_compose(const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
uint64_t expert_accumulate(const uint32_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t);
#define SOLVEARGS const uint32_t*g,uint32_t gn,const uint32_t*e,uint32_t en,const uint64_t*d,uint32_t dn,const uint64_t*u,uint32_t un,uint64_t*i,uint32_t in,uint64_t*a,uint32_t an,uint64_t lim
uint64_t expert_solve(SOLVEARGS);
static uint64_t rng=0x8b9daf24fe97ULL;
static uint64_t r(void){rng^=rng<<13; rng^=rng>>7; rng^=rng<<17; return rng;}
static uint64_t carry(const uint64_t*d,uint32_t dn,const uint64_t*u,uint32_t un,uint64_t*i,uint32_t in,uint64_t*a,uint32_t an){
 if(dn!=un||dn!=in||dn!=an||dn%4)return 0;
 uint64_t c[4]={0}; for(uint32_t j=dn;j;){j-=4;for(int k=0;k<4;k++){a[j+k]=c[k]&~d[j+k];i[j+k]=c[k]=a[j+k]|u[j+k];}}return 1;
}
static uint64_t unfold(uint64_t*d,uint32_t n){for(uint32_t j=1;j<n;j++){if(!d[j])return 0;d[j]^=d[j-1];}return 1;}
static uint64_t compose(const uint64_t*s,uint32_t n,uint64_t*i,uint32_t in,uint64_t*a,uint32_t an){if(!n||!carry(s,n-1,s+1,n-1,i,in,a,an))return 2;return unfold(i,in);}
static uint64_t accumulate(const uint32_t*ix,uint32_t n,const uint64_t*v,uint32_t vn,uint64_t*b,uint32_t bn){if(n!=vn)return U;for(uint32_t j=0;j<n;j++){if(ix[j]>=bn)return j;b[ix[j]]+=v[j];}return n;}
static int valid(uint32_t t,uint32_t n){return !(t%4)&&t<n;}
static uint64_t solve(SOLVEARGS){
 if(gn%4||en%2||dn!=gn||un!=gn||in!=gn||an!=gn||lim==U)return U;
 uint32_t end=0;
 for(uint32_t j=0;j<gn;j+=4){if((g[j]!=UINT32_MAX&&!valid(g[j],gn))||(g[j+1]!=UINT32_MAX&&!valid(g[j+1],gn))||g[j+2]!=end||g[j+3]<end||g[j+3]>en||g[j+3]%2)return U;end=g[j+3];}
 if(end!=en)return U;
 for(uint32_t j=0;j<en;j+=2)if(!valid(e[j],gn))return U;
 for(uint32_t j=0;j<gn;j++)if(i[j]||a[j])return U;
 for(uint64_t p=0;p<lim;p++){
  int changed=0;
  for(uint32_t j=gn;j;){j-=4;uint64_t z[4]={0};
   for(int s=0;s<2;s++)if(g[j+s]!=UINT32_MAX)for(int k=0;k<4;k++)z[k]|=i[g[j+s]+k];
   for(int k=0;k<4;k++)z[k]&=~d[j+k];
   for(uint32_t q=g[j+2];q<g[j+3];q+=2)for(int k=0;k<4;k++){uint64_t v=i[e[q]+k];uint32_t reg=e[q+1];if(reg<256&&reg/64==(unsigned)k)v&=~(1ULL<<(reg%64));z[k]|=v;}
   for(int k=0;k<4;k++){uint64_t v=z[k]|u[j+k];changed|=a[j+k]!=z[k]||i[j+k]!=v;a[j+k]=z[k];i[j+k]=v;}
  }
  if(!changed)return p+1;
 }
 return 0;
}
static void eq(uint64_t x,uint64_t y,const uint64_t*a,const uint64_t*b,size_t n,const char*who,int t){if(x!=y||memcmp(a,b,n*8)){fprintf(stderr,"FAIL %s case %d return %llu/%llu seed %llx\n",who,t,(unsigned long long)x,(unsigned long long)y,(unsigned long long)rng);exit(1);}}
int main(void){
 uint64_t d[N+4],u[N+4],i[N+4],a[N+4],ri[N+4],ra[N+4],v[N+4];uint32_t ix[N+4],g[N+4],e[N*8];
 for(int t=0;t<40000;t++){
  uint32_t n=r()%N,dn=n,un=n,in=n,an=n;
  for(int j=0;j<N+4;j++){d[j]=r();u[j]=r();i[j]=ri[j]=r();a[j]=ra[j]=r();v[j]=r();ix[j]=r()%N;}
  if(t%4==0)n=dn=un=in=an=(n/4)*4;
  if(t%5==0)un=r()%N;if(t%7==0)in=r()%N;if(t%11==0)an=r()%N;
  uint64_t x=expert_carry(d,dn,u,un,i,in,a,an),y=carry(d,dn,u,un,ri,in,ra,an);
  eq(x,y,i,ri,N+4,"carry incoming",t);eq(x,y,a,ra,N+4,"carry after",t);
  for(int j=0;j<N+4;j++)i[j]=ri[j]=(r()%10==0?0:r());
  if(t%3==0&&n>1)i[1]=ri[1]=i[0];
  x=expert_unfold(i,n);y=unfold(ri,n);eq(x,y,i,ri,N+4,"unfold",t);
  for(int j=0;j<N+4;j++)i[j]=ri[j]=r(),a[j]=ra[j]=r();
  if(t%2==0)in=an=n?n-1:0;
  x=expert_compose(d,n,i,in,a,an);y=compose(d,n,ri,in,ra,an);
  eq(x,y,i,ri,N+4,"compose incoming",t);eq(x,y,a,ra,N+4,"compose after",t);
  uint32_t bn=r()%N;un=(t%7==0?r()%N:n);
  for(int j=0;j<N+4;j++){i[j]=ri[j]=r();ix[j]=(t%3==0?0:(bn&&t%3==1?r()%bn:r()%N));}
  x=expert_accumulate(ix,n,v,un,i,bn);y=accumulate(ix,n,v,un,ri,bn);eq(x,y,i,ri,N+4,"accumulate",t);
 }
 for(int t=0;t<30000;t++){
  uint32_t gn=(r()%65)*4,en=0;
  for(uint32_t j=0;j<gn;j+=4){
   g[j]=(r()%3==0?UINT32_MAX:(r()%(gn/4))*4);g[j+1]=(r()%3==0?UINT32_MAX:(r()%(gn/4))*4);
   g[j+2]=en;int ne=r()%8;
   for(int k=0;k<ne;k++){e[en++]=(r()%(gn/4))*4;e[en++]=(t%3==0?r()%256:r()%400);}
   g[j+3]=en;
  }
  for(int j=0;j<N+4;j++){d[j]=r();u[j]=r();i[j]=ri[j]=(j<gn?0:r());a[j]=ra[j]=(j<gn?0:r());}
  if(t%4==0)for(uint32_t j=0;j<gn;j++){d[j]=0;u[j]=1ULL<<(r()%64);}
  uint32_t dn=gn,un=gn,in=gn,an=gn;uint64_t lim=r()%15;
  // Exercise each preflight rejection and confirm no partial writes.
  switch(t%23){case 0:dn++;break;case 1:un++;break;case 2:in++;break;case 3:an++;break;case 4:lim=U;break;case 5:if(gn)g[0]=gn;break;case 6:if(gn)g[1]=2;break;case 7:if(gn)g[2]=2;break;case 8:if(gn)g[gn-1]=en+2;break;case 9:if(en)e[0]=UINT32_MAX;break;case 10:if(en)e[0]=2;break;case 11:if(gn)i[gn-1]=ri[gn-1]=1;break;case 12:if(gn)a[gn-1]=ra[gn-1]=1ULL<<63;break;case 13:en++;break;case 14:gn++;break;}
  uint64_t x=expert_solve(g,gn,e,en,d,dn,u,un,i,in,a,an,lim),y=solve(g,gn,e,en,d,dn,u,un,ri,in,ra,an,lim);
  eq(x,y,i,ri,N+4,"solve incoming",t);eq(x,y,a,ra,N+4,"solve after",t);
 }
 // Exhaust every kill-mask position with a single isolated edge.
 for(unsigned reg=0;reg<512;reg++){
  uint32_t gg[8]={UINT32_MAX,UINT32_MAX,0,2,UINT32_MAX,UINT32_MAX,2,2};
  uint32_t ee[2]={4,reg};
  uint64_t dd[8],uu[8]={0},ii[8]={0},aa[8]={0},jj[8]={0},bb[8]={0};
  for(int k=0;k<8;k++)dd[k]=U;
  for(int k=4;k<8;k++)uu[k]=U;
  uint64_t x=expert_solve(gg,8,ee,2,dd,8,uu,8,ii,8,aa,8,5);
  uint64_t y=solve(gg,8,ee,2,dd,8,uu,8,jj,8,bb,8,5);
  eq(x,y,ii,jj,8,"isolated edge incoming",reg);eq(x,y,aa,bb,8,"isolated edge after",reg);
  ee[0]=0;uu[0]=U; // Self edge must read the pre-update row.
  memset(ii,0,sizeof ii);memset(aa,0,sizeof aa);memset(jj,0,sizeof jj);memset(bb,0,sizeof bb);
  x=expert_solve(gg,8,ee,2,dd,8,uu,8,ii,8,aa,8,5);
  y=solve(gg,8,ee,2,dd,8,uu,8,jj,8,bb,8,5);
  eq(x,y,ii,jj,8,"self edge incoming",reg);eq(x,y,aa,bb,8,"self edge after",reg);
 }
 // Propagation in the direction opposite to the descending traversal.
 for(unsigned lim=0;lim<68;lim++){
  for(unsigned j=0;j<N;j++){g[j]=0;d[j]=u[j]=i[j]=a[j]=ri[j]=ra[j]=0;}
  for(unsigned j=0;j<N;j+=4){g[j]=j?j-4:UINT32_MAX;g[j+1]=UINT32_MAX;}
  u[0]=1;
  uint64_t x=expert_solve(g,N,e,0,d,N,u,N,i,N,a,N,lim);
  uint64_t y=solve(g,N,e,0,d,N,u,N,ri,N,ra,N,lim);
  eq(x,y,i,ri,N,"long propagation incoming",lim);eq(x,y,a,ra,N,"long propagation after",lim);
  assert(x==(lim>=65?65:0));
 }
 // A protected page immediately after each input catches SIMD overreads.
 size_t page=(size_t)sysconf(_SC_PAGESIZE);
 unsigned char*mem=mmap(0,page*2,PROT_READ|PROT_WRITE,MAP_PRIVATE|MAP_ANON,-1,0);
 assert(mem!=MAP_FAILED);assert(!mprotect(mem+page,page,PROT_NONE));
 for(unsigned n=1;n<=33;n++)for(unsigned zero=0;zero<=n;zero++){
  uint64_t*buf=(uint64_t*)(mem+page)-n;
  for(unsigned j=0;j<n;j++)buf[j]=ri[j]=(j==zero?0:j+1);
  uint64_t x=expert_unfold(buf,n),y=unfold(ri,n);
  eq(x,y,buf,ri,n,"guarded unfold",n*100+zero);
 }
 assert(!munmap(mem,page*2));
 puts("PASS: 40,000 cases per basic entry; 30,000 solve cases; exhaustive masks, propagation, guarded unfold");
}
