// Refused loans must fail at the ABI boundary before changing a field.
#include "abi/web.h"
#include <assert.h>
#include <stdio.h>
int main(void) {
    unsigned checks = 0;
    WebItem row = {0}, dst = {0};
    WebDevice device = {0};
    WebEvent event = {0};
    WebDrive state = {0};
    uint32_t order = 0, result = 21;
    uint64_t stamp = 5;
    SlabView_WebItem src = {&row,1};
    LaserMutRows_WebItem empty = {&dst,0}, full = {&dst,1};
    LaserMutSliceU64 times = {&stamp,1}, none = {&stamp,0};
    LaserMutSliceU32 one = {&order,1}, zero = {&order,0};
    LaserSliceU32 missing = {&order,0};
    #define REFUSED(call) do { assert((call) == 4); assert(result==21 && stamp==5 && !dst.stamp && !state.ran); checks++; } while(0)
    REFUSED(laser_gw_enqueue(empty,1,&event,&device,false,&result));
    REFUSED(laser_gw_prepare(src,none,one,&result));
    REFUSED(laser_gw_prepare(src,times,zero,&result));
    REFUSED(laser_gw_drive(full,missing,&state,1,1,0,false,false,0,0,&result));
    REFUSED(laser_gw_suffix(src,zero,0,full,&result));
    REFUSED(laser_gw_suffix(src,one,0,empty,&result));
    printf("%u invalid loans refused\n", checks);
    return 0;
}
