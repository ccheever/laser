#include "native/history.h"
#include <stdlib.h>
#include <stdint.h>
#include <stdio.h>
int main(void){
  uint32_t caps[]={32,64,96,512,4096,65536};
  for(unsigned c=0;c<6;c++){
    uint32_t cap=caps[c],out;
    uint32_t *h=aligned_alloc(16,cap*4);
    if(reed_clear((LaserMutSliceU32){h,cap},&out)||out)return 1;
    for(uint32_t n=32;n<=cap;n=n<512?n+32:n*2){
      uint32_t *s=aligned_alloc(16,n*4);
      for(uint32_t i=0;i<n;i++)s[i]=i*1234567U;
      for(uint32_t start=0;start<cap;start=start<512?start+32:start+1024){
        if(reed_push((LaserSliceU32){s,n},(LaserMutSliceU32){h,cap},start,16777216,&out)||out!=(start+n)%cap)return 2;
        for(uint32_t age=0;age<cap;age++){uint64_t v;if(reed_peek((LaserSliceU32){h,cap},out,age,&v))return 3;}
      }
      free(s);
    }
    free(h);
  }
  puts("PASS exact-sized allocations under ASan and UBSan");return 0;
}
