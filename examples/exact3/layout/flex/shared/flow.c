#include <assert.h>
#include "test_flow.h"
int main(void) {
    uint32_t answer = UINT32_MAX;
    assert(laser_fx_check_flow(&answer) == 0 && !answer);
    uint64_t words[17] = {0};
    LaserSliceU64 row = {words, 16};
    assert(laser_fx_guard_flow(row, &answer) == 4);
    row.len = 17;
    for (int i=5; i<=10; i+=5) {
        words[i] = 2;
        assert(laser_fx_guard_flow(row, &answer) == 4);
        words[i] = 1;
    }
    assert(laser_fx_guard_flow(row, &answer) == 0 && !answer);
}
