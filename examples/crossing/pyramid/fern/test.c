#define _DARWIN_C_SOURCE
#include "pyramid.h"
#include <assert.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

static unsigned state = 7137567;
static uint32_t rnd(void) {
  state ^= state<<13; state ^= state>>17; state ^= state<<5;
  return state;
}
static uint32_t avg(uint32_t a, uint32_t b, uint32_t c, uint32_t d) {
  uint32_t result=0;
  for (int k=0;k<32;k+=8) {
    uint32_t r=((a>>k)&255)+((b>>k)&255)+((c>>k)&255)+((d>>k)&255);
    result |= ((r+2)/4)<<k;
  }
  return result;
}
static void checkbad(uint32_t w,uint32_t h,uint32_t n,uint32_t m) {
  uint32_t out=13, dst[300],src[512]={0}; uint64_t q=0;
  assert(m<=300&&n<=512);
  memset(dst,0x55,sizeof dst);
  assert(fern_make(w,h,(LaserSliceU32){src,n}, (LaserMutSliceU32){dst,m}, &out)==0 && out==0);
  for (int i=0;i<300;i++) assert(dst[i]==0x55555555);
  if (n==256||w!=16||h!=16)
    assert(fern_read(w,h,(LaserSliceU32){dst,m},1,0,0,&q)==0&&q==UINT64_MAX);
}
static void invalid(void) {
  checkbad(16,16,0,0); checkbad(16,16,256,0);
  checkbad(0,16,0,0); checkbad(16,0,0,0);
  checkbad(32,8,256,85); checkbad(4,64,256,85);
  checkbad(65536,65536,0,0); checkbad(16,0x10000010,256,85);
  checkbad(0x10000010,16,256,85); checkbad(0xfffffff0,0xfffffff0,256,85);
  checkbad(16,16,255,85); checkbad(16,16,257,85);
  checkbad(16,16,256,84); checkbad(16,16,256,86);
  checkbad(0xffffffff,0xffffffff,1,0);
}
static volatile uint64_t seen=0;
static void once(unsigned w,unsigned h,unsigned variant,unsigned phase,int bench) {
  unsigned n=w*h, m=n/256*85, result=12;
  uint32_t *src=malloc((n+8)*4), *dst=malloc((m+8)*4), *ref=malloc(m*4);
  uint32_t *s=&src[phase%4+1], *d=&dst[(phase/4)%4+1];
  for (int i=0;i<n;i++) s[i]=variant==0?rnd():variant==1?~0u:variant==2?0:
                                   variant==3?(i*0x01010101u):rnd()&0x03030303u;
  memset(dst,0xdd,(m+8)*4);
  LaserSliceU32 input={s,n}, store={d,m};
  LaserMutSliceU32 output={d,m};
  assert(!fern_make(w,h,input,output,&result)&&result==1);
  assert(d[-1]==0xdddddddd && d[m]==0xdddddddd);
  uint32_t *p=s, *q=ref;
  for (unsigned lv=1;lv<=4;lv++) {
    unsigned rows=h>>lv, cols=w>>lv, stride=cols*2;
    for (unsigned y=0;y<rows;y++) for(unsigned x=0;x<cols;x++) {
      uint32_t *r=p+2*y*stride+2*x; uint64_t val=0;
      uint32_t expected=avg(r[0],r[1],r[stride],r[stride+1]);
      q[y*cols+x]=expected;
      assert(!fern_read(w,h,store,lv,x,y,&val) && val==expected);
      assert(d[q-ref+y*cols+x]==expected);
    }
    uint64_t v=0;
    assert(!fern_read(w,h,store,lv,cols,0,&v)&&v==UINT64_MAX);
    assert(!fern_read(w,h,store,lv,0,rows,&v)&&v==UINT64_MAX);
    assert(!fern_read(w,h,store,lv,UINT32_MAX,UINT32_MAX,&v)&&v==UINT64_MAX);
    p=q; q+=rows*cols;
  }
  uint64_t v=0;
  assert(!fern_read(w,h,store,0,0,0,&v)&&v==UINT64_MAX);
  assert(!fern_read(w,h,store,5,0,0,&v)&&v==UINT64_MAX);
  assert(!fern_read(w,h,store,UINT32_MAX,0,0,&v)&&v==UINT64_MAX);
  if(bench){
    uint32_t levels[64],xs[64],ys[64];
    for(int i=0;i<64;i++){
      unsigned lvl=1+rnd()%4; levels[i]=lvl;xs[i]=rnd()%(w>>lvl);ys[i]=rnd()%(h>>lvl);
    }
    int reps=20000000/n+2;
    for(int full=0;full<=1;full++){
      uint64_t sum=0;
      uint64_t start=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
      for(int k=0;k<reps;k++){
        fern_make(w,h,input,output,&result); sum+=result;
        if(full) for(int i=0;i<64;i++){
           fern_read(w,h,store,levels[i],xs[i],ys[i],&v); sum+=v;
        }
      }
      uint64_t dt=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-start;
      seen+=sum;
      printf(" %9.1f",dt/(double)reps);
    }
    printf("  ");
  }
  free(src); free(dst); free(ref);
}
int main(int argc,char**argv){
  invalid();
  for(int i=0;i<16;i++)for(int k=0;k<5;k++){
    once(16,16,k,i,0); once(48,32,k,i,0);
    once(16*(i+1),16*(17-i),k,i,0);
  }
  once(1920,1088,0,5,0);
  puts("ok. ns per make and make+64");
  for(int i=0;i<(argc>1?atoi(argv[1]):3);i++){
    once(48,32,0,i,1);once(640,384,0,i,1);once(1920,1088,0,i,1);puts("");
  }
}
