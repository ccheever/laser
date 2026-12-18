// Standalone C oracle and local tuning harness. Allocation belongs to the
// harness. There are no reference computations in the timed loops.
#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
#include <time.h>
#include <assert.h>
#include <string.h>

typedef uint32_t U;
typedef uint64_t Q;
typedef struct {const U *p; U n;} R;
typedef struct {U *p; U n;} W;
typedef U Ext(R,R,W,U*);
typedef U Build(U,U,R,W,U*);
typedef U Query(U,U,R,U,U,U,U,U,Q*);
extern Ext natural_extend, tuned_extend;
extern Build natural_construct, tuned_construct;
extern Query natural_query, tuned_query;
typedef struct {Ext* ext; Build* build; Query* q;} Impl;
static const Impl variants[]={{natural_extend,natural_construct,natural_query},{tuned_extend,tuned_construct,tuned_query}};
static U seed = 7;
static U random32(void){return seed = 1664525*seed+1013904223;}
static U* alloc(U n){U *p=malloc(sizeof(U)*(n+2));assert(p); p[0]=0xdeadbeef; p[n+1]=0xdeadf00d;return p+1;}
static void done(U*p,U n){assert(p[-1]==0xdeadbeef && p[n]==0xdeadf00d); free(p-1);}
static U channel(U v,U c){return (v>>(c*8))&255;}
static U corner(U *t,U w,U x,U y,U c){return x&&y?t[4*(w*(y-1)+x-1)+c]:0;}
static Q ref(U *t,U w,U a,U b,U d,U e,U c){return (U)(corner(t,w,a,b,c)-corner(t,w,d,b,c)+corner(t,w,d,e,c)-corner(t,w,a,e,c));}
static void query(Impl im,U w,U h,R r,U a,U b,U d,U e,U c,Q expect){
 Q actual=1234; assert(im.q(w,h,r,a,b,d,e,c,&actual)==0 && actual==expect);
}
static void check(Impl im,U w,U h){
 U n=w*h, *pixels=alloc(n), *old=alloc(4*w), *dst=alloc(n*4), *expected=alloc(n*4), ok=17;
 R image={pixels,n}, above={old,4*w}, table={dst,n*4};
 W output={dst,n*4}, outrow={dst,4*w};
 memset(dst,0x47,n*16);
 for(U mode=0;mode<4;mode++){
  for(U i=0;i<n;i++)pixels[i]=mode==1?~0u:mode==2?0:random32();
  for(U i=0;i<4*w;i++)old[i]=mode?UINT32_MAX-(i%47):random32();
  const U* p=mode==3?old+w:pixels;
  R row={p,w};
  assert(im.ext(row,above,outrow,&ok)==0 && ok==1);
  for(U c=0;c<4;c++){
   U sum=0;
   for(U x=0;x<w;x++){
    sum+=channel(p[x],c); assert(dst[4*x+c]==old[4*x+c]+sum);
   }
  }
  ok=7;
  assert(im.build(w,h,image,output,&ok)==0 && ok==(w!=0));
  if(!w)continue;
  for(U y=0;y<h;y++)for(U x=0;x<w;x++)for(U c=0;c<4;c++){
   U i=4*(w*y+x)+c;
   U v=channel(pixels[w*y+x],c);
   if(y)v+=expected[i-4*w];if(x)v+=expected[i-4];if(x&&y)v-=expected[i-4*w-4];
   expected[i]=v; assert(dst[i]==v);
  }
  for(U k=0;k<2;k++){
   if(k)for(U i=0;i<4*n;i++)dst[i]=expected[i]=random32();
   for(U c=0;c<4;c++){
    query(im,w,h,table,0,0,w,h,c,expected[4*(n-1)+c]);
    query(im,w,h,table,w,h,w,h,c,0);
    for(U i=0;i<100;i++){
     U a=random32()%(w+1), b=random32()%(h+1), d=a+random32()%(w+1-a), e=b+random32()%(h+1-b);
     query(im,w,h,table,a,b,d,e,c,ref(expected,w,a,b,d,e,c));
    }
   }
   assert(!memcmp(dst,expected,16*n));
  }
 }
 if(n){
  R shorttable={dst,n*4-1};
  query(im,w,h,table,1,0,0,h,0,UINT64_MAX); query(im,w,h,table,0,1,w,0,0,UINT64_MAX);
  query(im,w,h,table,0,0,w+1,h,0,UINT64_MAX); query(im,w,h,table,0,0,w,h+1,0,UINT64_MAX);
  query(im,w,h,table,0,0,0,0,4,UINT64_MAX); query(im,w,h,shorttable,0,0,0,0,0,UINT64_MAX);
  query(im,0,0,table,0,0,0,0,0,UINT64_MAX); query(im,UINT32_MAX,UINT32_MAX,table,0,0,1,1,0,UINT64_MAX);
  assert(!im.ext((R){pixels,w-1},above,outrow,&ok)&&!ok);
  assert(!im.ext((R){pixels,w},(R){old,4*w-1},outrow,&ok)&&!ok);
  assert(!im.ext((R){pixels,w},above,(W){dst,4*w-1},&ok)&&!ok);
  assert(!im.build(w,h,(R){pixels,n-1},output,&ok)&&!ok);
  assert(!im.build(w,h,image,(W){dst,4*n-1},&ok)&&!ok);
  assert(!im.build(w,0,image,output,&ok)&&!ok);
  assert(!im.build(0x80000000u+w,2,image,output,&ok)&&!ok);
  assert(!im.build(0x40000000u,1,image,output,&ok)&&!ok);
  assert(!im.build(UINT32_MAX,UINT32_MAX,image,output,&ok)&&!ok);
  assert(!memcmp(dst,expected,16*n));
 }
 done(dst,n*4);done(pixels,n);done(old,4*w);done(expected,n*4);
}
static Q ns(void){return clock_gettime_nsec_np(CLOCK_UPTIME_RAW);}
static void bench(Impl im,U w,U h){
 U n=w*h,*p=alloc(n),*old=alloc(4*w),*t=alloc(4*n),ok;
 for(U i=0;i<n;i++)p[i]=random32();
 for(U i=0;i<4*w;i++)old[i]=random32();
 R src={p,n},row={p,w},prev={old,4*w},table={t,4*n};
 W dst={t,4*n},outrow={t,w*4};
 Q digest=0,lo=UINT64_MAX,second=UINT64_MAX;
 U it1=3000000/w,it2=2+4000000/n;
 for(int r=0;r<6;r++){
  Q s=ns();
  for(U i=0;i<it1;i++){im.ext(row,prev,outrow,&ok);digest+=ok;}
  Q diff=ns()-s;if(diff<lo)lo=diff;
  s=ns();
  for(U i=0;i<it2;i++){
   im.build(w,h,src,dst,&ok);
   for(U j=0;j<64;j++){Q z;im.q(w,h,table,j%w,j%h,w,h,j%4,&z);digest+=z;}
  }
  diff=ns()-s;if(diff<second)second=diff;
 }
 printf("%4u %.4f %.4f %llx\n",w,(double)lo/(it1*w),(double)second/(it2*n),digest);
 done(t,n*4);done(p,n);done(old,4*w);
}
static void wrap(Impl im,U w,U h){
 // At least one full channel must cross 2^32. Check both the horizontal
 // path for a long row and the vertical path on a square.
 U n=w*h,*src=alloc(n),*dst=alloc(n*4),ok;
 memset(src,255,n*4);
 assert((Q)n*255>UINT32_MAX);
 assert(!im.build(w,h,(R){src,n},(W){dst,n*4},&ok)&&ok);
 for(U y=0;y<h;y++)for(U x=0;x<w;x++)for(U c=0;c<4;c++){
  assert(dst[4*(y*w+x)+c]==(y+1)*(x+1)*255u);
 }
 query(im,w,h,(R){dst,n*4},0,0,w,h,3,n*255u);
 query(im,w,h,(R){dst,n*4},w-1,0,w,h,2,h*255u);
 done(src,n);done(dst,n*4);
}
int main(int argc,char**argv){
 if(argc>1 && !strcmp(argv[1],"wrap")){ for(U k=0;k<2;k++){wrap(variants[k],4105,4105);wrap(variants[k],16843011,1);} puts("Wrap cases passed");return 0;}
 if(argc>1){for(int k=1;k>=0;k--){seed=7;bench(variants[k],17,19);bench(variants[k],256,128);bench(variants[k],1920,1080);}return 0;}
 for(U k=0;k<2;k++){for(U w=0;w<=67;w++)check(variants[k],w,1+w%11);
  check(variants[k],17,19);check(variants[k],256,128);check(variants[k],1920,1080);}
 puts("Both implementations passed");
}
