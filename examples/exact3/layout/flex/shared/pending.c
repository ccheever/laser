#include <assert.h>
#include "test_pending.h"
int main(void) {
    uint32_t answer = UINT32_MAX;
    assert(laser_fx_check_pending(&answer) == 0 && !answer);
    uint64_t dst[18] = {1};
    LaserMutSliceU64 view = {dst, 17};
    assert(laser_fx_pending_guard(view, 1, 1, 0, 0, &answer) == 4);
    assert(laser_fx_pending_guard(view, 0, 0, 1, 16, &answer) == 4);
    assert(laser_fx_pending_guard(view, 0, 1, 2, 1, &answer) == 4);
    view.len = 18;
    assert(laser_fx_pending_guard(view, 0, 1, 3, 0, &answer) == 4);
    assert(dst[0] == 1);
}
