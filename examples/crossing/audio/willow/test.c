#include <string.h>
#include "history.h"
#include <stdio.h>
#include <assert.h>
#include <time.h>
#include <unistd.h>
#include <sys/mman.h>

enum { CAP=65536, BIG=65568, LIM=16777216 };
static _Alignas(16) uint32_t src[BIG], backup[BIG], ed[BIG], want[BIG];
static uint32_t seed=34;
static uint32_t random_word(void){
  seed ^= seed<<13; seed ^= seed>>17; seed ^= seed<<5; return seed;
}

static void verify(uint32_t c, uint32_t k) {
  assert(!memcmp(want,ed,sizeof ed));
  assert(!memcmp(src,backup,sizeof src));
  for(uint32_t a=0;a<c;a++) {
    uint64_t v;
    assert(!willow_peek((LaserSliceU32){ed,c},k,a,&v));
    assert(v==want[(c+k-1-a)%c]);
  }
}
static void valid(uint32_t c, uint32_t n) {
  uint32_t k;
  memset(ed,0xa5,sizeof ed); memset(want,0xa5,sizeof want);
  memset(want,0,c*4);
  assert(!willow_clear((LaserMutSliceU32){ed,c},&k) && k==0);
  verify(c,k);
  for(unsigned trial=0;trial<70;trial++){
    uint32_t l=trial%5==0?0:trial%5==1?LIM:trial%5==2?1:random_word()%(LIM+1);
    if(trial%7==0) k=c-n;
    if(trial%7==1) k=c-32;
    if(trial%7==2) k=32*(random_word()%(c/32));
    uint32_t edges[]={0,1,-1,0x80000000u,0x7fffffffu,l,-l,l+1,-l-1,l-1,1-l};
    for(uint32_t i=0;i<n;i++){
      uint32_t x=src[i]=i<11?edges[i]:i%2?random_word():random_word()%(2*LIM+1)-LIM;
      int64_t z=(int32_t)x, b=l;
      want[(k+i)%c]=(uint32_t)(z<-b?-b:z>b?b:z);
    }
    memcpy(backup,src,sizeof src);
    uint32_t next;
    assert(!willow_push((LaserSliceU32){src,n},(LaserMutSliceU32){ed,c},k,l,&next));
    assert(next==(k+n)%c);
    verify(c,next); k=next;
  }
}
static void invalid(uint32_t c,uint32_t n,uint32_t k,uint32_t l,uint32_t a) {
  uint32_t x;
  uint64_t y;
  if(!c||c>CAP||c%32) {
    assert(!willow_clear((LaserMutSliceU32){ed,c},&x)&&x==UINT32_MAX);
    assert(!memcmp(want,ed,sizeof ed));
  }
  if(!c||c>CAP||c%32||k>=c||k%32||!n||n%32||n>c||l>LIM)
    assert(!willow_push((LaserSliceU32){src,n},(LaserMutSliceU32){ed,c},k,l,&x)&&x==UINT32_MAX);
  if(!c||c>CAP||c%32||k>=c||k%32||a>=c)
    assert(!willow_peek((LaserSliceU32){ed,c},k,a,&y)&&y==UINT64_MAX);
  assert(!memcmp(want,ed,sizeof ed)&&!memcmp(backup,src,sizeof src));
}

// End both slices exactly at an inaccessible page. Treat samples as read-only.
static void guarded(uint32_t c, uint32_t n) {
  size_t page=(size_t)getpagesize(), len=4*CAP+page;
  char *a=mmap(NULL,len,PROT_READ|PROT_WRITE,MAP_ANON|MAP_PRIVATE,-1,0);
  char *b=mmap(NULL,len,PROT_READ|PROT_WRITE,MAP_ANON|MAP_PRIVATE,-1,0);
  assert(a!=MAP_FAILED && b!=MAP_FAILED);
  uint32_t *input=(uint32_t *)(a+4*CAP)-n;
  uint32_t *history=(uint32_t *)(b+4*CAP)-c;
  memcpy(input,src,4*n);
  assert(!mprotect(a,4*CAP,PROT_READ));
  assert(!mprotect(a+4*CAP,page,PROT_NONE));
  assert(!mprotect(b+4*CAP,page,PROT_NONE));
  uint32_t k;
  assert(!willow_clear((LaserMutSliceU32){history,c},&k) && k==0);
  uint32_t starts[]={0,c-n,c-32};
  for(unsigned j=0;j<3;j++){
    assert(!willow_push((LaserSliceU32){input,n},(LaserMutSliceU32){history,c},starts[j],LIM,&k));
    assert(k==(starts[j]+n)%c);
    uint64_t y;
    assert(!willow_peek((LaserSliceU32){history,c},0,0,&y) && y==history[c-1]);
  }
  assert(!munmap(a,len) && !munmap(b,len));
}
static double bench(uint32_t c, uint32_t n, unsigned op, uint32_t k) {
  uint32_t rounds= (1u<<25)/(op==2?c:n);
  uint64_t sum=0,y;
  uint32_t ages[]={0,1,31,32,n-1,n,c/2,c-1};
  struct timespec t;
  clock_gettime(CLOCK_MONOTONIC,&t);
  double start=t.tv_sec*1e9+t.tv_nsec;
  for(uint32_t i=0;i<rounds;i++){
    if(op==2) willow_clear((LaserMutSliceU32){ed,c},&k);
    else willow_push((LaserSliceU32){src,n},(LaserMutSliceU32){ed,c},k,i*7919u&(LIM-1),&k);
    if(op==1) for(unsigned j=0;j<8;j++){
      willow_peek((LaserSliceU32){ed,c},k,ages[j],&y);
      sum+=y;
    }
  }
  clock_gettime(CLOCK_MONOTONIC,&t);
  assert(sum!=UINT64_MAX);
  return (t.tv_sec*1e9+t.tv_nsec-start)/rounds;
}
int main(void) {
  for(unsigned i=32;i<=256;i+=32) for(unsigned j=32;j<=i;j+=32) valid(i,j);
  valid(CAP,CAP);
  uint32_t pairs[][2]={{512,96},{4096,480},{CAP,16384}};
  for(unsigned i=0;i<3;i++) {
    valid(pairs[i][0],pairs[i][1]);
    guarded(pairs[i][0],pairs[i][1]);
  }
  guarded(32,32);
  guarded(CAP,CAP);
  uint32_t bad[]={0,1,31,33,63,65,CAP+1,BIG};
  for(unsigned j=0;j<8;j++) {
    invalid(bad[j],32,0,1,0); invalid(64,bad[j],0,1,0);
    invalid(64,32,bad[j],1,0);
  }
  invalid(64,32,64,1,64); invalid(64,32,UINT32_MAX,1,UINT32_MAX);
  invalid(64,32,32,LIM+1,64); invalid(64,32,32,UINT32_MAX,64);
  puts("OK. nanoseconds per call group: C n start push push+8 clear");
  for(unsigned r=0;r<9;r++) for(unsigned i=0;i<3;i++){
    uint32_t c=pairs[i][0],n=pairs[i][1];
    uint32_t k=r%3==0?0:r%3==1?c-n:c-32;
    printf("%u %u %u %.2f %.2f %.2f\n",c,n,k,bench(c,n,0,k),bench(c,n,1,k),bench(c,n,2,k));
  }
}
