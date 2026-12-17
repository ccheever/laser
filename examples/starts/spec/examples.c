#include <stdint.h>
#include <assert.h>
#include <stdio.h>
extern uint64_t checksum(const uint32_t*,uint32_t,uint64_t);
extern uint64_t partition(uint64_t*,uint32_t,uint64_t);
extern uint64_t partial(uint64_t*,uint32_t);
int main(void) {
    uint32_t a[]={1,2,3}; uint64_t x=5;
    for(unsigned i=0;i<3;i++) x=((x^a[i])*17)+(a[i]>>3);
    assert(checksum(a,3,5)==x);
    uint64_t b[]={1,2,3,4};
    assert(partition(b,4,2)==1);
    assert(b[0]==9 && b[1]==9 && b[2]==14 && b[3]==15);
    assert(partition(b,4,5)==99 && b[0]==9 && b[3]==15);
    assert(partial(b,4)==99 && b[0]==17 && b[1]==9);
    puts("PASS reusable calls, read32, dynamic operands, split/recovery, checked partial failure");
}
