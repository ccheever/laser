#include "area.h"
#include <stdlib.h>
#include <stdio.h>
#include <assert.h>
#include <time.h>
#include <string.h>
typedef uint32_t U;
typedef uint64_t L;
#define S(x,n) ((LaserSliceU32){x,n})
#define M(x,n) ((LaserMutSliceU32){x,n})
static U r=1;
static U next(void){ r^=r<<13; r^=r>>17; r^=r<<5; return r; }
static L now(void){ return clock_gettime_nsec_np(CLOCK_UPTIME_RAW); }
static void run(U w,U h,U sat,U bench) {
 U n=w*h, count=4*n;
 U *raw=calloc(count+8,4),*raw2=calloc(count+8,4),*ref=calloc(count+8,4);
 U *src=raw+1,*table=raw2+3;
 U ok=5; L got;
 for(U k=0;k<count+4;k++) src[k]=sat?~0u:next();
 memset(table,0x45,count*4);
 for(U m=0;m<3;m++){
  U *prior=raw+m;
  assert(!opal_extend(S(src,w),S(prior,4*w),M(table,4*w),&ok) && ok==1);
  for(U c=0;c<4;c++){U a=0;
   for(U i=0;i<w;i++){a+=(src[i]>>(8*c))&255; assert(table[4*i+c]==a+prior[4*i+c]);}
  }
 }
 U old=table[0];
 memcpy(ref,table,count*4);
 assert(!opal_extend(S(src,w),S(src,4*w+1),M(table,4*w),&ok)&&!ok&&table[0]==old);
 assert(!opal_extend(S(src,w),S(src,4*w),M(table,4*w-1),&ok)&&!ok&&table[0]==old);
 assert(!opal_construct(w,h,S(src,n-1),M(table,count),&ok)&&!ok&&table[0]==old);
 assert(!opal_construct(w,h,S(src,n),M(table,count-1),&ok)&&!ok&&table[0]==old);
 assert(!opal_construct(~0u,~0u,S(src,n),M(table,count),&ok)&&!ok&&table[0]==old);
 assert(!memcmp(ref,table,count*4));
 assert(!opal_construct(w,h,S(src,n),M(table,count),&ok)&&ok);
 for(U y=0;y<h;y++) for(U x=0;x<w;x++) for(U c=0;c<4;c++){
   U i=y*w+x,j=4*i+c;
   ref[j]=((src[i]>>(8*c))&255)+(x?ref[j-4]:0)+(y?ref[j-4*w]:0)-(x&&y?ref[j-4*w-4]:0);
   assert(table[j]==ref[j]);
 }
 assert(!table[count]&&!table[-1]);
 assert(!opal_query(w,h,S(table,count),0,0,w,h,4,&got)&&got==~0ULL);
 assert(!opal_query(w,h,S(table,count),w,0,0,h,0,&got)&&got==~0ULL);
 assert(!opal_query(w,h,S(table,count),0,0,w,h+1,0,&got)&&got==~0ULL);
 assert(!opal_query(w,h,S(table,count-1),0,0,w,h,0,&got)&&got==~0ULL);
 for(U k=0;k<100;k++){
   U x=next()%(w+1),y=next()%(h+1),a=next()%(x+1),b=next()%(y+1),c=next()%4;
   U expected=0;
   for(U i=b;i<y;i++) for(U j=a;j<x;j++)expected+=(src[i*w+j]>>(8*c))&255;
   assert(!opal_query(w,h,S(table,count),a,b,x,y,c,&got)&&got==expected);
   U corner[4]={0};
   for(U l=0;l<4;l++){ U X=l&1?a:x, Y=l&2?b:y; if(X&&Y)corner[l]=src[4*((Y-1)*w+X-1)+c]; }
   assert(!opal_query(w,h,S(src,count),a,b,x,y,c,&got)&&got==corner[0]-corner[1]-corner[2]+corner[3]);
 }
 if(bench){
  U cycles=1000000/w; L t=now();
  for(U k=0;k<cycles;k++) opal_extend(S(src,w),S(ref,4*w),M(table,4*w),&ok);
  double row=(now()-t)/(double)(cycles*w);
  cycles=2000000/n+1; t=now();
  for(U k=0;k<cycles;k++){
   opal_construct(w,h,S(src,n),M(table,count),&ok);
   for(U q=0;q<64;q++) opal_query(w,h,S(table,count),q%w,q%h,w,h,q%4,&got);
  }
  printf("%u %.3f %.3f ",w,row,(now()-t)/(double)(cycles*n));
 }
 free(raw);free(raw2);free(ref);
}
int main(void){
 U a=11,ok; L got;
 assert(!opal_query(0,1,S(&a,0),0,0,0,0,0,&got)&&got==~0ULL);
 assert(!opal_query(0x40000000,1,S(&a,0),0,0,0,0,0,&got)&&got==~0ULL);
 assert(!opal_query(~0u,~0u,S(&a,1),0,0,1,1,0,&got)&&got==~0ULL);
 assert(!opal_extend(S(&a,0),S(&a,0),M(&a,0),&ok)&&ok==1);
 assert(!opal_construct(0,1,S(&a,0),M(&a,0),&ok)&&!ok);
 for(U i=1;i<=36;i++) for(U s=0;s<=1;s++)run(i,1+i%17,s,0);
 run(17,19,0,1);run(256,128,0,1);run(1920,1080,0,1);
 puts("ok");
}
