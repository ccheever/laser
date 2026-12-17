#include <stdint.h>
#include <stdio.h>
#include <assert.h>
extern uint64_t unfold(uint64_t*,uint32_t);
extern uint64_t carry(const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
extern uint64_t compose(const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
extern uint64_t solve(const uint32_t*,uint32_t,const uint32_t*,uint32_t,const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t);
int main(void) {
 uint64_t a[]={5,3,2,0,9};
 assert(unfold(a,5)==0 && a[0]==5 && a[1]==6 && a[2]==4 && a[3]==0 && a[4]==9);
 uint64_t d[8]={0},u[8]={1,2,3,4,5,6,7,8},in[8]={0},out[8]={0};
 assert(carry(d,8,u,8,in,8,out,8)==1 && in[0]==5 && out[0]==5 && in[3]==12);
 uint32_t g[]={0xffffffff,0xffffffff,0,0},e[]={0};
 uint64_t def[4]={0},use[4]={1,2,3,4},ii[4]={0},aa[4]={0};
 assert(solve(g,4,e,0,def,4,use,4,ii,4,aa,4,3)==2 && ii[2]==3);
 puts("native smoke passed");
}
