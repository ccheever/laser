#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <time.h>
typedef uint64_t U;
typedef uint32_t W;
extern U carry(const U*,W,const U*,W,U*,W,U*,W);
extern U carry_scalar(const U*,W,const U*,W,U*,W,U*,W);
extern U unfold(U*,W);
extern U compose(const U*,W,U*,W,U*,W);
extern U solve(const W*,W,const W*,W,const U*,W,const U*,W,U*,W,U*,W,U);
extern U sum_words(const U*,W), split(U*,W), controls(U*,W), partial(U*,W), dynamic_sum(const U*,W,U,U);
static U state=0x123456789abcdefULL;
static U rnd(void) {state^=state<<13;state^=state>>7;state^=state<<17;return state;}
static void require(int ok,const char *msg){if(!ok){fprintf(stderr,"FAIL: %s\n",msg);exit(1);}}
static U rc(const U*d,W dn,const U*u,W un,U*in,W ni,U*a,W na){
 if(dn!=un||dn!=ni||dn!=na||dn%4)return 0;
 U c[4]={0};for(W j=dn;j;j-=4)for(W l=0;l<4;l++){W i=j-4+l;U m=c[l]&~d[i];a[i]=m;in[i]=c[l]=m|u[i];}return 1;
}
static U ru(U*d,W n){for(W i=1;i<n;i++){if(!d[i])return 0;d[i]^=d[i-1];}return 1;}
static U rs(const W*g,W n,const W*e,W ne,const U*d,const U*u,U*in,U*a,U limit){
 if(limit==UINT64_MAX||n%4||ne%2)return UINT64_MAX;
 W expected=0;for(W i=0;i<n;i+=4){for(W k=0;k<2;k++)if(g[i+k]!=UINT32_MAX&&(g[i+k]%4||g[i+k]>=n))return UINT64_MAX;
 if(g[i+2]!=expected||g[i+3]<expected||g[i+3]>ne||g[i+3]%2)return UINT64_MAX;expected=g[i+3];}
 if(expected!=ne)return UINT64_MAX;
 for(W i=0;i<ne;i+=2)if(e[i]%4||e[i]>=n)return UINT64_MAX;
 for(W i=0;i<n;i++)if(in[i]||a[i])return UINT64_MAX;
 for(U pass=0;pass<limit;pass++){int changed=0;for(W row=n;row;row-=4){W i=row-4;U r[4]={0};
 for(W k=0;k<2;k++)if(g[i+k]!=UINT32_MAX)for(W l=0;l<4;l++)r[l]|=in[g[i+k]+l];
 for(W l=0;l<4;l++)r[l]&=~d[i+l];
 for(W edge=g[i+2];edge<g[i+3];edge+=2){W target=e[edge],reg=e[edge+1];for(W l=0;l<4;l++){U t=in[target+l];if(reg<256&&reg/64==l)t&=~(1ULL<<(reg%64));r[l]|=t;}}
 for(W l=0;l<4;l++){U v=r[l]|u[i+l];changed|=a[i+l]!=r[l]||in[i+l]!=v;a[i+l]=r[l];in[i+l]=v;}}
 if(!changed)return pass+1;}return 0;
}
static double now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+t.tv_nsec*1e-9;}
int main(void){
 U d[256],u[256],a[256],b[256],x[256],y[256],z[256],w[256];W g[128],e[256];
 for(W trial=0;trial<3000;trial++){
 W n=rnd()%129;for(W i=0;i<256;i++){d[i]=rnd();u[i]=rnd();a[i]=b[i]=rnd();x[i]=y[i]=rnd();}
 W dn=n,un=n,ni=n,na=n;if(trial%7==0)un++;
 U expected=rc(d,dn,u,un,x,ni,a,na);U actual=carry(d,dn,u,un,y,ni,b,na);
 require(actual==expected&&!memcmp(a,b,sizeof a)&&!memcmp(x,y,sizeof x),"carry randomized and dirty suffix");
 memcpy(z,y,sizeof y);memcpy(w,b,sizeof b);actual=carry_scalar(d,dn,u,un,z,ni,w,na);
 require(actual==expected&&!memcmp(a,w,sizeof a)&&!memcmp(x,z,sizeof x),"scalar schedule");
 for(W i=0;i<256;i++)x[i]=y[i]=rnd();if(n>1&&trial%3==0)x[n/2]=y[n/2]=0;
 expected=ru(x,n);actual=unfold(y,n);require(actual==expected&&!memcmp(x,y,sizeof x),"unfold partial failure");
 for(W i=0;i<256;i++){d[i]=rnd();a[i]=b[i]=rnd();x[i]=y[i]=rnd();}
 W cn=n?n-1:0;expected=2;if(n&&rc(d,cn,d+1,cn,x,cn,a,cn))expected=ru(x,cn);
 actual=compose(d,n,y,cn,b,cn);require(actual==expected&&!memcmp(a,b,sizeof a)&&!memcmp(x,y,sizeof x),"compose actual calls");
 }
 for(W trial=0;trial<2500;trial++){
 W rows=rnd()%25,n=rows*4,ne=0;
 for(W row=0;row<rows;row++){
 W i=row*4;g[i]=rnd()%3?4*(rnd()%rows):UINT32_MAX;g[i+1]=rnd()%3?4*(rnd()%rows):UINT32_MAX;g[i+2]=ne;
 W count=rnd()%4;for(W j=0;j<count;j++){e[ne++]=4*(rnd()%rows);e[ne++]=rnd()%330;}g[i+3]=ne;}
 for(W i=0;i<256;i++){d[i]=rnd();u[i]=rnd();x[i]=y[i]=a[i]=b[i]=0;}
 U limit=rnd()%15;
 switch(trial%11){case 0:if(n)g[0]=1;break;case 1:if(n)g[3]=ne+2;break;case 2:if(ne)e[0]=n;break;case 3:if(n)x[0]=y[0]=1;break;case 4:if(n)a[n-1]=b[n-1]=1;break;case 5:limit=UINT64_MAX;break;}
 U expected=rs(g,n,e,ne,d,u,x,a,limit);U actual=solve(g,n,e,ne,d,n,u,n,y,n,b,n,limit);
 require(actual==expected&&!memcmp(a,b,sizeof a)&&!memcmp(x,y,sizeof x),"solve geometry, self edges, latest reads, convergence");
 if(n){memset(y,0,sizeof y);memset(b,0,sizeof b);require(solve(g,n,e,ne,d,n-1,u,n,y,n,b,n,limit)==UINT64_MAX,"solve count rejection");require(y[0]==0&&b[0]==0,"count rejection before edits");}
 }
 U v[4]={1,2,3,4};require(sum_words(v,4)==10,"new abstraction sum");require(split(v,4)==1&&v[2]==4&&v[3]==6,"disjoint subloans");v[0]=7;require(controls(v,1)==1&&v[0]==1,"instruction controls");
 U encoded[4]={7,7,2,0};require(unfold(encoded,4)==0&&encoded[0]==7&&encoded[1]==0&&encoded[2]==2&&encoded[3]==0,"zero decoded legal");
 U part[3]={1,2,3};require(partial(part,3)==UINT64_MAX&&part[0]==99&&part[1]==2&&part[2]==3,"helper retains subview bound and partial edit");
 require(dynamic_sum(part,3,1,2)==5&&dynamic_sum(part,3,3,1)==UINT64_MAX,"dynamic views");
 printf("native: 3000 carry/scalar/unfold/compose + 2500 solve trials passed\n");
 W n=256;for(W i=0;i<n;i++){d[i]=rnd();u[i]=rnd();}volatile U sink=0;
 for(W variant=0;variant<2;variant++){double samples[7];for(W sample=0;sample<7;sample++){double t=now();for(W rep=0;rep<100000;rep++)sink+=variant?carry_scalar(d,n,u,n,x,n,a,n):carry(d,n,u,n,x,n,a,n);samples[sample]=(now()-t)*1e9/100000;}
 printf("carry %s ns/call:",variant?"scalar":"SIMD");for(W i=0;i<7;i++)printf(" %.2f",samples[i]);puts("");}
 return sink==1234567;
}
