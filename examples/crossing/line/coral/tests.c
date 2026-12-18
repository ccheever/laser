// This file is only the ABI test driver. No part of either operation calls it.
#include "line.h"
#include "client.h"
#include <assert.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
static uint32_t state=912346514;
static uint32_t next(void) {
  state^=state<<13;
  state^=state>>17;
  return state^=state<<5;
}
enum {MAX=1048576};
static uint32_t large[MAX+1];
static unsigned fits,hits;
static void hit(const uint32_t *line,uint32_t cap,uint32_t n,uint32_t x) {
  uint32_t want=0;
  if (cap>MAX || n>cap) want=UINT32_MAX;
  else while(want<n && line[want]<=x) ++want;
  uint32_t got=~want;
  assert(!gold_hit((LaserSliceU32){line,cap},n,x,&got) && got==want);
  ++hits;
}
static uint32_t fit(const uint32_t *a,uint32_t n,uint32_t *line,uint32_t cap,uint32_t used,uint32_t limit) {
  static uint32_t before[4097],words[4097];
  assert(n<=4097 && cap<=4097);
  if (n) memcpy(before,a,4*n);
  if (cap) memcpy(words,line,4*cap);
  uint32_t original=used; uint64_t want=UINT64_MAX;
  if (used<=cap) {
    uint64_t width=used ? line[used-1]:0;
    for (uint32_t i=0;i<n && used<cap;++i) {
      if (width+a[i]>limit) break;
      words[used++]=(uint32_t)(width+=a[i]);
    }
    want=((uint64_t)used<<32)|width;
  }
  uint64_t got=~want;
  assert(!gold_fit((LaserSliceU32){a,n},(LaserMutSliceU32){line,cap}, original,limit,&got));
  assert(got==want);
  assert(!n || !memcmp(a,before,4*n));
  assert(!cap || !memcmp(line,words,4*cap));
  ++fits;
  return used;
}
int main(void) {
  fit(NULL,0,NULL,0,0,0);
  hit(NULL,0,0,0);
  hit(NULL,0,1,0);
  uint32_t a[4097]={0},b[4097]={0};
  fit(a,1,b,1,2,20);
  for (unsigned k=0;k<20000;++k) {
    unsigned cap=next()%120, n=next()%120, u=next()%(cap+1);
    uint32_t sum=0;
    for (unsigned i=0;i<cap;++i) b[i]=i<u ? (sum+=next()%5):next();
    for (unsigned i=0;i<n;++i) a[i]=(next()%4 ? next()%13:0);
    if (n && k%7==0) a[next()%n]=next();
    unsigned end=fit(a,n,b,cap,u,k%5 ? next()%450 : UINT32_MAX);
    hit(b,cap,end,next()%450);
    hit(b,cap,end,end ? b[next()%end]:0);
    if (end) fit(a,n,b,cap,next()%end,next()%450);
  }
  for (unsigned k=0;k<=96;++k) {
    memset(a,0,sizeof(a));
    a[k]=UINT32_MAX;
    b[0]=1;
    assert(fit(a,97,b,98,1,UINT32_MAX)==1+k);
    assert(fit(a,97,b,98,0,UINT32_MAX)==97);
  }
  unsigned sizes[]={17,257,4096};
  for (unsigned j=0;j<3;++j) for (unsigned mode=0;mode<3;++mode) {
    unsigned n=sizes[j],first=n/3;
    for (unsigned i=0;i<n;++i) a[i]=i%5?1:0;
    uint32_t idx=0;
    assert(!gold_compose((LaserSliceU32){a,first},(LaserMutSliceU32){b,n},UINT32_MAX,UINT32_MAX,&idx) && idx==first);
    uint32_t u=fit(a,first,b,n,0,UINT32_MAX);
    hit(b,n,u,b[u-1]);
    u=fit(a+first,n-first,b,n,u,mode==0?UINT32_MAX:mode==1?n*7/10:b[u-1]);
    for (unsigned q=0;q<7;++q) hit(b,n,u,q%2 ? b[next()%u] : next()%n);
  }
  for (unsigned i=0;i<=MAX;++i) large[i]=i/3;
  for (unsigned n=1;n<=MAX;n*=2) for (int d=-1;d<=1;++d) if(n+d<=MAX) {
    unsigned u=n+d;
    hit(large,MAX,u,0);
    hit(large,MAX,u,u/5);
    hit(large,MAX,u,UINT32_MAX);
  }
  hit(large,MAX+1,0,0);
  uint64_t out=0;
  assert(!gold_fit((LaserSliceU32){a,1},(LaserMutSliceU32){large,MAX+1},0,10,&out) && out==UINT64_MAX);
  for (unsigned i=0;i<=MAX;++i) assert(large[i]==i/3);
  size_t page=getpagesize();
  char *p=mmap(NULL,page*4,PROT_READ|PROT_WRITE,MAP_PRIVATE|MAP_ANON,-1,0);
  assert(p!=MAP_FAILED);
  assert(!mprotect(p+page,page,PROT_NONE) && !mprotect(p+3*page,page,PROT_NONE));
  uint32_t *src=(void *)(p+page),*dst=(void *)(p+3*page);
  for (int i=1;i<=128;++i) src[-i]=i%4;
  assert(!mprotect(p,page,PROT_READ));
  for (int n=1;n<=128;++n) {
    unsigned u=fit(src-n,n,dst-n,n,0,UINT32_MAX);
    hit(dst-n,n,u,0);
    hit(dst-n,n,u,UINT32_MAX);
  }
  assert(!mprotect(p+2*page,page,PROT_READ));
  fit(src-2,2,dst-128,128,70,0);
  hit(dst-128,128,128,30);
  assert(!munmap(p,4*page));
  printf("PASS %u fit and %u hit checks plus oversized shape\n",fits,hits);
}
