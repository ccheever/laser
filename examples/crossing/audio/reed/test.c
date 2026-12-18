#include "native/history.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <stdint.h>
static uint64_t rng=0x13d5c9e81234ULL;
static uint32_t random_word(void){rng^=rng<<13;rng^=rng>>7;rng^=rng<<17;return (uint32_t)rng;}
static void check(int ok,const char *msg){if(!ok){fprintf(stderr,"FAIL %s\n",msg);exit(1);}}
static uint32_t bits(int64_t x){return (uint32_t)(uint64_t)x;}
static int64_t signed_word(uint32_t x){return x<0x80000000U?(int64_t)x:(int64_t)x-4294967296LL;}
static double now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return (double)t.tv_sec+1e-9*t.tv_nsec;}
int main(void){
  uint32_t *h=aligned_alloc(64,65536*4), *input=aligned_alloc(64,65536*4), *ref=aligned_alloc(64,65536*4), *saved=aligned_alloc(64,65536*4);
  check(h&&input&&ref&&saved,"alloc");
  uint64_t queries=0, pushes=0;
  uint32_t sizes[]={32,64,96,512,4096,65536};
  for(unsigned ci=0;ci<sizeof sizes/sizeof *sizes;ci++){
    uint32_t cap=sizes[ci],out=99,cursor=0;
    memset(h,0x5a,cap*4);memset(ref,0,cap*4);
    check(reed_clear((LaserMutSliceU32){h,cap},&out)==0&&out==0,"clear");
    for(unsigned round=0;round<1000;round++){
      if(round%11==0)cursor=(random_word()%(cap/32))*32;
      uint32_t n=(1+random_word()%(cap/32))*32;
      uint32_t lim=round%7==0?0:round%7==1?16777216:random_word()%16777217;
      for(uint32_t i=0;i<n;i++) input[i]=random_word();
      uint32_t edges[]={0,1,0xffffffff,0x80000000,0x7fffffff,bits(lim),bits(-(int64_t)lim),bits((int64_t)lim+1),bits(-(int64_t)lim-1)};
      for(unsigned e=0;e<sizeof edges/sizeof *edges&&e<n;e++)input[e]=edges[e];
      memcpy(saved,input,n*4);
      uint32_t expect=cursor;
      for(uint32_t i=0;i<n;i++){int64_t v=signed_word(input[i]);if(v>lim)v=lim;if(v<-(int64_t)lim)v=-(int64_t)lim;ref[expect]=bits(v);if(++expect==cap)expect=0;}
      check(reed_push((LaserSliceU32){input,n},(LaserMutSliceU32){h,cap},cursor,lim,&out)==0&&out==expect,"push");
      check(memcmp(saved,input,n*4)==0,"input preserved");pushes++;
      cursor=out;
      for(unsigned q=0;q<32;q++){uint32_t age=q==0?0:q==1?cap-1:random_word()%cap;uint64_t got=0;uint32_t at=(cursor+cap-1-age)%cap;check(reed_peek((LaserSliceU32){h,cap},cursor,age,&got)==0&&got==ref[at],"peek");queries++;}
      if(round%97==0)for(uint32_t age=0;age<cap;age++){uint64_t got;check(reed_peek((LaserSliceU32){h,cap},cursor,age,&got)==0&&got==ref[(cursor+cap-1-age)%cap],"all ages");queries++;}
    }
  }
  for(uint32_t cap=0;cap<=65568;cap+=cap<128?1:32){
    int valid=cap>0&&cap<=65536&&(cap%32)==0;
    if(valid)continue;
    uint32_t out=0;memset(h,0x6b,65536*4);memcpy(saved,h,65536*4);
    check(reed_clear((LaserMutSliceU32){h,cap},&out)==0&&out==UINT32_MAX,"invalid clear");
    check(memcmp(saved,h,65536*4)==0,"invalid clear atomic");
  }
  uint32_t out,cap=512;reed_clear((LaserMutSliceU32){h,cap},&out);memcpy(saved,h,cap*4);
  uint32_t bad[][4]={{0,32,0,0},{31,32,0,0},{65568,32,0,0},{512,0,0,0},{512,31,0,0},{512,544,0,0},{512,32,1,0},{512,32,512,0},{512,32,0,16777217},{512,32,0,UINT32_MAX},{UINT32_MAX,32,0,0},{512,UINT32_MAX,0,0},{512,32,UINT32_MAX,0}};
  for(unsigned i=0;i<sizeof bad/sizeof *bad;i++){
    check(reed_push((LaserSliceU32){input,bad[i][1]},(LaserMutSliceU32){h,bad[i][0]},bad[i][2],bad[i][3],&out)==0&&out==UINT32_MAX,"invalid push");check(memcmp(saved,h,cap*4)==0,"invalid push atomic");
  }
  uint32_t badpeek[][3]={{0,0,0},{31,0,0},{65568,0,0},{512,1,0},{512,512,0},{512,0,512},{512,0,UINT32_MAX}};
  for(unsigned i=0;i<sizeof badpeek/sizeof *badpeek;i++){uint64_t got;check(reed_peek((LaserSliceU32){h,badpeek[i][0]},badpeek[i][1],badpeek[i][2],&got)==0&&got==UINT64_MAX,"invalid peek");}
  printf("PASS %llu pushes, %llu queries, invalid guards and input preservation\n",(unsigned long long)pushes,(unsigned long long)queries);
  uint32_t caps[]={512,4096,65536},blocks[]={96,480,16384};
  volatile uint64_t sink=0;
  for(int w=0;w<3;w++){
    cap=caps[w];uint32_t n=blocks[w];for(uint32_t i=0;i<n;i++)input[i]=random_word();
    unsigned count=2000000/(n/32);if(count<2000)count=2000;
    for(int kind=0;kind<3;kind++){
      uint32_t cursor=0;double start=now();
      for(unsigned r=0;r<count;r++){
        if(kind==2)reed_clear((LaserMutSliceU32){h,cap},&out);
        else {reed_push((LaserSliceU32){input,n},(LaserMutSliceU32){h,cap},cursor,(r*7919)&16777215,&out);cursor=out;if(kind==0)for(unsigned q=0;q<8;q++){uint64_t got;reed_peek((LaserSliceU32){h,cap},cursor,(r*31+q*73)%cap,&got);sink+=got;}}
      }
      double elapsed=now()-start;printf("C=%u N=%u %s %.3f ns/block iterations=%u\n",cap,n,kind==0?"push+8peek":kind==1?"push":"clear",elapsed*1e9/count,count);
    }
  }
  printf("sink=%llu\n",(unsigned long long)sink);free(h);free(input);free(ref);free(saved);return 0;
}
