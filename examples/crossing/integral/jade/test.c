#include <assert.h>
#include <stdio.h>
#include <time.h>
#include <stdlib.h>
#include "area.h"
#define RO(p,n) ((LaserSliceU32){.ptr=(p),.len=(n)})
#define RW(p,n) ((LaserMutSliceU32){.ptr=(p),.len=(n)})
typedef uint32_t u;
static double now(void){struct timespec ts;clock_gettime(CLOCK_MONOTONIC,&ts);return ts.tv_sec+ts.tv_nsec*1e-9;}
static void check(u w,u h,int bench){
 u n=w*h,res;
 u *a=calloc(4*n+80,4),*b=calloc(4*n+80,4);
 u *src=a+1,*table=b+3,*prev=src+2;
 for(u i=0;i<4*n+80;i++){a[i]=(i%3?arc4random():~0u);b[i]=777;}
 assert(!jade_extend(RO(src,w),RO(prev,4*w+1),RW(table,4*w),&res)&&res==0&&table[0]==777);
 assert(!jade_extend(RO(src,w),RO(prev,4*w),RW(table,4*w),&res)&&res==1);
 for(u c=0;c<4;c++){u s=0;for(u i=0;i<w;i++){s+=(src[i]>>(8*c))&255;assert(table[4*i+c]==s+prev[4*i+c]);}}
 assert(table[-1]==777&&table[4*w]==777);
 if(!w){free(a);free(b);return;}
 u start=table[0];
 assert(!jade_construct(~0u,~0u,RO(src,n),RW(table,4*n),&res)&&res==0&&table[0]==start);
 assert(!jade_construct(w,h,RO(src,n),RW(table,4*n-1),&res)&&res==0&&table[0]==start);
 assert(!jade_construct(w,h,RO(src,n),RW(table,4*n),&res)&&res==1);
 assert(table[-1]==777&&table[4*n]==777);
 for(u y=0;y<h;y++)for(u c=0;c<4;c++){u s=0;for(u x=0;x<w;x++){u i=y*w+x;s+=(src[i]>>(8*c))&255;assert(table[4*i+c]==s+(y?table[4*(i-w)+c]:0));}}
 uint64_t val;
 assert(!jade_query(w,h,RO(table,4*n),0,0,w,h,4,&val)&&val==UINT64_MAX);
 for(int j=0;j<64;j++){
  u x=arc4random_uniform(w+1),y=arc4random_uniform(h+1),X=x+arc4random_uniform(w-x+1),Y=y+arc4random_uniform(h-y+1),c=j%4,s=0;
  for(u r=y;r<Y;r++)for(u i=x;i<X;i++)s+=(src[r*w+i]>>(8*c))&255;
  assert(!jade_query(w,h,RO(table,4*n),x,y,X,Y,c,&val)&&val==s);
 }
 for(u c=0;c<4;c++){
  assert(!jade_query(w,h,RO(table,4*n),w,0,w,h,c,&val)&&val==0);
  assert(!jade_query(w,h,RO(table,4*n),1,0,0,h,c,&val)&&val==UINT64_MAX);
  if(w>1&&h>1){
   table[4*(w+1)+c]=0;
   table[4*w+c]=~0u;
   table[4+c]=1;
   table[c]=~0u;
   assert(!jade_query(w,h,RO(table,4*n),1,1,2,2,c,&val)&&val==UINT32_MAX);
  }
 }
 if(bench){
  unsigned reps=12000000/w;double t=now();
  for(unsigned k=0;k<reps;k++)jade_extend(RO(src,w),RO(prev,4*w),RW(table,4*w),&res);
  printf("%u row %.3f",w,(now()-t)*1e9/reps/w);
  reps=12000000/n;t=now();
  for(unsigned k=0;k<reps;k++){
   jade_construct(w,h,RO(src,n),RW(table,4*n),&res);
   for(int j=0;j<64;j++)jade_query(w,h,RO(table,4*n),w/4,h/4,w,h,j%4,&val);
  }
  printf(" image %.3f\n",(now()-t)*1e9/reps/n);
 }
 free(a);free(b);
}
int main(void){for(u w=0;w<=35;w++)check(w,7,0);check(17,19,1);check(256,128,1);check(1920,1080,1);}
